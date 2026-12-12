#![forbid(unsafe_code)]
//! Host-independent, built-in plugin execution. No process attachment, network,
//! credential access, dynamic code loading, or Discord-specific private APIs.

mod plugins;
pub use plugins::{zoom, ZoomConfig, ZoomError};

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Capability {
    CallClock,
    ImageViewport,
    AvatarViewport,
    VisiblePermissions,
    TypingSummary,
    VisibleAttachmentAction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Plugin {
    CallTimer,
    ImageZoom,
    UnlockedAvatarZoom,
    PermissionsViewer,
    TypingIndicator,
    DirectFileDownload,
}

impl Plugin {
    pub const ALL: [Self; 6] = [
        Self::CallTimer,
        Self::ImageZoom,
        Self::UnlockedAvatarZoom,
        Self::PermissionsViewer,
        Self::TypingIndicator,
        Self::DirectFileDownload,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::CallTimer => "CallTimer",
            Self::ImageZoom => "ImageZoom",
            Self::UnlockedAvatarZoom => "UnlockedAvatarZoom",
            Self::PermissionsViewer => "PermissionsViewer",
            Self::TypingIndicator => "TypingIndicator",
            Self::DirectFileDownload => "DirectFileDownload",
        }
    }

    pub fn from_vencord_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }

    pub fn capability(self) -> Capability {
        match self {
            Self::CallTimer => Capability::CallClock,
            Self::ImageZoom => Capability::ImageViewport,
            Self::UnlockedAvatarZoom => Capability::AvatarViewport,
            Self::PermissionsViewer => Capability::VisiblePermissions,
            Self::TypingIndicator => Capability::TypingSummary,
            Self::DirectFileDownload => Capability::VisibleAttachmentAction,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginState {
    Unavailable,
    Disabled,
    Enabled,
    SafeMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnableError {
    UnsupportedCapability,
    SafeMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypingConfig {
    pub include_muted: bool,
    pub include_current_channel: bool,
}
impl Default for TypingConfig {
    fn default() -> Self {
        Self {
            include_muted: false,
            include_current_channel: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Viewport {
    Image,
    Avatar,
}

/// All data must already be visible to the signed-in user, and supplied by
/// a trusted, authorized UI host. IDs are opaque host-local handles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event<'a> {
    CallStarted { monotonic_ms: u64 },
    ClockTick { monotonic_ms: u64 },
    CallEnded,
    ZoomGesture {
        viewport: Viewport,
        current_percent: u16,
        wheel_steps: i16,
    },
    VisiblePermissions { labels: &'a [&'a str] },
    TypingSummary {
        visible_count: u16,
        muted: bool,
        current_channel: bool,
    },
    AttachmentSelected { id: &'a str, spoiler: bool, ephemeral: bool },
    SessionEnded,
}

/// UI instructions only; the host retains authority and must revalidate
/// context before acting. No network, URLs or privileged commands exist here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    Clear(Plugin),
    CallTimerText(String),
    SetZoom { viewport: Viewport, percent: u16 },
    PermissionLabels(Vec<String>),
    TypingCount(u16),
    OpenVisibleAttachment { id: String },
}

#[derive(Clone, Debug)]
pub struct Engine {
    capabilities: BTreeSet<Capability>,
    enabled: BTreeSet<Plugin>,
    safe_mode: bool,
    call_start_ms: Option<u64>,
    last_tick_ms: Option<u64>,
    image_zoom: ZoomConfig,
    avatar_zoom: ZoomConfig,
    typing: TypingConfig,
}

impl Engine {
    pub fn new(capabilities: impl IntoIterator<Item = Capability>) -> Self {
        Self {
            capabilities: capabilities.into_iter().collect(),
            enabled: BTreeSet::new(),
            safe_mode: false,
            call_start_ms: None,
            last_tick_ms: None,
            image_zoom: ZoomConfig::default(),
            avatar_zoom: ZoomConfig::default(),
            typing: TypingConfig::default(),
        }
    }

    pub fn state(&self, plugin: Plugin) -> PluginState {
        if !self.capabilities.contains(&plugin.capability()) {
            PluginState::Unavailable
        } else if self.safe_mode {
            PluginState::SafeMode
        } else if self.enabled.contains(&plugin) {
            PluginState::Enabled
        } else {
            PluginState::Disabled
        }
    }

    /// Migration offers candidates but never enables them. Only explicit
    /// per-plugin user consent may call set_enabled(true).
    pub fn candidates<'a>(&self, names: impl IntoIterator<Item = &'a str>) -> Vec<Plugin> {
        names.into_iter()
            .filter_map(Plugin::from_vencord_name)
            .filter(|p| self.state(*p) == PluginState::Disabled)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    pub fn set_enabled(&mut self, plugin: Plugin, enabled: bool) -> Result<Vec<Effect>, EnableError> {
        if !enabled {
            if plugin == Plugin::CallTimer {
                self.reset_call();
            }
            return Ok(if self.enabled.remove(&plugin) {
                vec![Effect::Clear(plugin)]
            } else {
                vec![]
            });
        }
        if !self.capabilities.contains(&plugin.capability()) {
            return Err(EnableError::UnsupportedCapability);
        }
        if self.safe_mode {
            return Err(EnableError::SafeMode);
        }
        self.enabled.insert(plugin);
        Ok(vec![])
    }

    pub fn set_safe_mode(&mut self, safe: bool) -> Vec<Effect> {
        self.safe_mode = safe;
        if safe {
            self.reset_call();
            let active = std::mem::take(&mut self.enabled);
            active.into_iter().map(Effect::Clear).collect()
        } else {
            // Require fresh explicit consent; don't resurrect disabled plugins.
            vec![]
        }
    }

    pub fn update_capabilities(&mut self, capabilities: impl IntoIterator<Item = Capability>) -> Vec<Effect> {
        self.capabilities = capabilities.into_iter().collect();
        let lost: Vec<_> = self.enabled.iter().copied()
            .filter(|p| !self.capabilities.contains(&p.capability()))
            .collect();
        let mut effects = Vec::new();
        for plugin in lost {
            self.enabled.remove(&plugin);
            if plugin == Plugin::CallTimer {
                self.reset_call();
            }
            effects.push(Effect::Clear(plugin));
        }
        effects
    }

    pub fn set_zoom_config(&mut self, viewport: Viewport, config: ZoomConfig) {
        match viewport {
            Viewport::Image => self.image_zoom = config,
            Viewport::Avatar => self.avatar_zoom = config,
        }
    }

    pub fn set_typing_config(&mut self, config: TypingConfig) {
        self.typing = config;
    }

    fn active(&self, plugin: Plugin) -> bool {
        self.state(plugin) == PluginState::Enabled
    }

    fn reset_call(&mut self) {
        self.call_start_ms = None;
        self.last_tick_ms = None;
    }

    pub fn dispatch(&mut self, event: Event<'_>) -> Vec<Effect> {
        if event == Event::SessionEnded {
            self.reset_call();
            let active = std::mem::take(&mut self.enabled);
            return active.into_iter().map(Effect::Clear).collect();
        }
        if self.safe_mode {
            return vec![];
        }
        match event {
            Event::CallStarted { monotonic_ms } if self.active(Plugin::CallTimer) => {
                self.call_start_ms = Some(monotonic_ms);
                self.last_tick_ms = Some(monotonic_ms);
                vec![Effect::CallTimerText("00:00".into())]
            }
            Event::ClockTick { monotonic_ms } if self.active(Plugin::CallTimer) => {
                let (Some(start), Some(previous)) = (self.call_start_ms, self.last_tick_ms) else {
                    return vec![];
                };
                if monotonic_ms < previous {
                    return vec![];
                }
                self.last_tick_ms = Some(monotonic_ms);
                vec![Effect::CallTimerText(plugins::format_elapsed(monotonic_ms - start))]
            }
            Event::CallEnded => {
                self.reset_call();
                if self.active(Plugin::CallTimer) {
                    vec![Effect::Clear(Plugin::CallTimer)]
                } else {
                    vec![]
                }
            }
            Event::ZoomGesture { viewport, current_percent, wheel_steps } => {
                let (plugin, config) = match viewport {
                    Viewport::Image => (Plugin::ImageZoom, self.image_zoom),
                    Viewport::Avatar => (Plugin::UnlockedAvatarZoom, self.avatar_zoom),
                };
                if !self.active(plugin) || wheel_steps == 0 {
                    return vec![];
                }
                vec![Effect::SetZoom {
                    viewport,
                    percent: zoom(current_percent, wheel_steps, config),
                }]
            }
            Event::VisiblePermissions { labels } if self.active(Plugin::PermissionsViewer) => {
                let sanitized = plugins::visible_labels(labels);
                vec![Effect::PermissionLabels(sanitized)]
            }
            Event::TypingSummary { visible_count, muted, current_channel }
                if self.active(Plugin::TypingIndicator) => {
                let allowed = (!muted || self.typing.include_muted)
                    && (!current_channel || self.typing.include_current_channel);
                if !allowed || visible_count == 0 {
                    vec![Effect::Clear(Plugin::TypingIndicator)]
                } else {
                    vec![Effect::TypingCount(visible_count.min(1000))]
                }
            }
            Event::AttachmentSelected { id, spoiler, ephemeral }
                if self.active(Plugin::DirectFileDownload) => {
                if spoiler || ephemeral || !plugins::valid_attachment_handle(id) {
                    return vec![];
                }
                vec![Effect::OpenVisibleAttachment { id: id.to_owned() }]
            }
            _ => vec![],
        }
    }
}
