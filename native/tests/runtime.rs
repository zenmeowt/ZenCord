use zencord_core::{Capability as C, Effect, EnableError, Engine, Event, Plugin as P, PluginState, TypingConfig, Viewport, ZoomConfig};

fn full() -> Engine {
    Engine::new(P::ALL.into_iter().map(P::capability))
}

#[test]
fn migration_does_not_activate_plugins() {
    let engine = full();
    assert_eq!(engine.candidates(["CallTimer", "CallTimer", "FakeNitro", "MessageLogger", "ImageZoom"]), vec![P::CallTimer, P::ImageZoom]);
    assert_eq!(engine.state(P::CallTimer), PluginState::Disabled);
}

#[test]
fn capability_is_required() {
    let mut engine = Engine::new([C::CallClock]);
    assert_eq!(engine.state(P::PermissionsViewer), PluginState::Unavailable);
    assert_eq!(engine.set_enabled(P::PermissionsViewer, true), Err(EnableError::UnsupportedCapability));
    assert!(engine.dispatch(Event::VisiblePermissions { labels: &["Manage Roles"] }).is_empty());
}

#[test]
fn clock_is_monotonic_and_clears_on_end() {
    let mut engine = full();
    engine.set_enabled(P::CallTimer, true).unwrap();
    assert_eq!(engine.dispatch(Event::CallStarted { monotonic_ms: 1_000 }), vec![Effect::CallTimerText("00:00".into())]);
    assert_eq!(engine.dispatch(Event::ClockTick { monotonic_ms: 3_662_000 }), vec![Effect::CallTimerText("01:01:01".into())]);
    assert!(engine.dispatch(Event::ClockTick { monotonic_ms: 1 }).is_empty());
    assert_eq!(engine.dispatch(Event::CallEnded), vec![Effect::Clear(P::CallTimer)]);
    assert!(engine.dispatch(Event::ClockTick { monotonic_ms: 4_000_000 }).is_empty());
}

#[test]
fn safe_mode_clears_and_requires_fresh_consent() {
    let mut engine = full();
    engine.set_enabled(P::ImageZoom, true).unwrap();
    assert_eq!(engine.set_safe_mode(true), vec![Effect::Clear(P::ImageZoom)]);
    assert_eq!(engine.set_enabled(P::ImageZoom, true), Err(EnableError::SafeMode));
    assert!(engine.dispatch(Event::ZoomGesture { viewport: Viewport::Image, current_percent: 100, wheel_steps: 1 }).is_empty());
    assert!(engine.set_safe_mode(false).is_empty());
    assert_eq!(engine.state(P::ImageZoom), PluginState::Disabled);
}

#[test]
fn capability_loss_disables_without_reactivation() {
    let mut engine = full();
    engine.set_enabled(P::CallTimer, true).unwrap();
    engine.dispatch(Event::CallStarted { monotonic_ms: 10 });
    assert_eq!(engine.update_capabilities([]), vec![Effect::Clear(P::CallTimer)]);
    engine.update_capabilities([C::CallClock]);
    assert_eq!(engine.state(P::CallTimer), PluginState::Disabled);
    engine.set_enabled(P::CallTimer, true).unwrap();
    assert!(engine.dispatch(Event::ClockTick { monotonic_ms: 200 }).is_empty());
}

#[test]
fn zoom_is_bounded_and_viewports_are_independent() {
    let mut engine = full();
    engine.set_enabled(P::ImageZoom, true).unwrap();
    assert!(engine.dispatch(Event::ZoomGesture { viewport: Viewport::Avatar, current_percent: 100, wheel_steps: 1 }).is_empty());
    engine.set_zoom_config(Viewport::Image, ZoomConfig::new(20, 250).unwrap());
    assert_eq!(engine.dispatch(Event::ZoomGesture { viewport: Viewport::Image, current_percent: 100, wheel_steps: i16::MAX }), vec![Effect::SetZoom { viewport: Viewport::Image, percent: 250 }]);
    assert_eq!(engine.dispatch(Event::ZoomGesture { viewport: Viewport::Image, current_percent: 250, wheel_steps: i16::MIN }), vec![Effect::SetZoom { viewport: Viewport::Image, percent: 100 }]);
    engine.set_enabled(P::UnlockedAvatarZoom, true).unwrap();
    assert_eq!(engine.dispatch(Event::ZoomGesture { viewport: Viewport::Avatar, current_percent: 100, wheel_steps: 1 }), vec![Effect::SetZoom { viewport: Viewport::Avatar, percent: 125 }]);
    assert!(ZoomConfig::new(0, 200).is_err());
    assert!(ZoomConfig::new(20, 500).is_err());
}

#[test]
fn visible_permissions_are_read_only_and_bounded() {
    let mut engine = full();
    engine.set_enabled(P::PermissionsViewer, true).unwrap();
    assert_eq!(engine.dispatch(Event::VisiblePermissions { labels: &["Send Messages", "Read", "Read", "", "bad\nlabel"] }), vec![Effect::PermissionLabels(vec!["Read".into(), "Send Messages".into()])]);
}

#[test]
fn typing_respects_config_and_clears_stale_labels() {
    let mut engine = full();
    engine.set_enabled(P::TypingIndicator, true).unwrap();
    assert_eq!(engine.dispatch(Event::TypingSummary { visible_count: 4, muted: true, current_channel: false }), vec![Effect::Clear(P::TypingIndicator)]);
    assert_eq!(engine.dispatch(Event::TypingSummary { visible_count: 4, muted: false, current_channel: true }), vec![Effect::TypingCount(4)]);
    engine.set_typing_config(TypingConfig { include_muted: false, include_current_channel: false });
    assert_eq!(engine.dispatch(Event::TypingSummary { visible_count: 4, muted: false, current_channel: true }), vec![Effect::Clear(P::TypingIndicator)]);
    assert_eq!(engine.dispatch(Event::TypingSummary { visible_count: 0, muted: false, current_channel: false }), vec![Effect::Clear(P::TypingIndicator)]);
}

#[test]
fn attachment_action_requires_explicit_selection_and_visible_item() {
    let mut engine = full();
    let event = Event::AttachmentSelected { id: "visible_123", spoiler: false, ephemeral: false };
    assert!(engine.dispatch(event.clone()).is_empty());
    engine.set_enabled(P::DirectFileDownload, true).unwrap();
    assert_eq!(engine.dispatch(event), vec![Effect::OpenVisibleAttachment { id: "visible_123".into() }]);
    for event in [
        Event::AttachmentSelected { id: "visible_123", spoiler: true, ephemeral: false },
        Event::AttachmentSelected { id: "visible_123", spoiler: false, ephemeral: true },
        Event::AttachmentSelected { id: "https://example.com", spoiler: false, ephemeral: false },
        Event::AttachmentSelected { id: "", spoiler: false, ephemeral: false },
    ] { assert!(engine.dispatch(event).is_empty()); }
}

#[test]
fn session_end_clears_all_and_resets_call() {
    let mut engine = full();
    engine.set_enabled(P::CallTimer, true).unwrap();
    engine.set_enabled(P::TypingIndicator, true).unwrap();
    engine.dispatch(Event::CallStarted { monotonic_ms: 100 });
    assert_eq!(engine.dispatch(Event::SessionEnded), vec![Effect::Clear(P::CallTimer), Effect::Clear(P::TypingIndicator)]);
    assert_eq!(engine.state(P::CallTimer), PluginState::Disabled);
    engine.set_enabled(P::CallTimer, true).unwrap();
    assert!(engine.dispatch(Event::ClockTick { monotonic_ms: 200 }).is_empty());
}

#[test]
fn disabling_clears_ui_once() {
    let mut engine = full();
    engine.set_enabled(P::TypingIndicator, true).unwrap();
    assert_eq!(engine.set_enabled(P::TypingIndicator, false), Ok(vec![Effect::Clear(P::TypingIndicator)]));
    assert_eq!(engine.set_enabled(P::TypingIndicator, false), Ok(vec![]));
}
