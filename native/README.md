# ZenCord Core — 0.3.0-alpha.1

This is the independent Rust **plugin execution core**, not a Discord loader or a new installer. The library executes built-in feature logic on typed UI events and produces typed presentation actions for a trusted host. It is independent of Sunbird, .NET, and Node.js. No arbitrary Vencord JS execution or Phoenix integration is claimed.

| Vencord name | Implemented core behavior | Live Discord status |
| --- | --- | --- |
| CallTimer | Monotonic elapsed time, reset on session/call end | Not connected |
| ImageZoom | Bounded zoom transform | Not connected |
| UnlockedAvatarZoom | Separate avatar viewport transform | Not connected |
| PermissionsViewer | Read-only formatting of already visible permission labels | Not connected |
| TypingIndicator | Counts already visible typing indicators, respects mute/current channel filters | Not connected |
| DirectFileDownload | Explicit visible attachment action, no forced download | Not connected |

## Host contract

An authorized host declares capabilities, prompts for per-plugin consent, dispatches visible UI events, applies typed effects, and clears UI on disable, capability loss, safe mode, or session end. The host MUST enforce real access/permissions and validate opaque attachment handles against the current visible message on selection. No arbitrary URLs, privileged actions, raw network calls, account identifiers, credentials or hidden data are needed by the core. All plugins start disabled. Migration produces candidates only; it never grants permissions or enables plugins.

The engine is not a sandbox for third-party code; it accepts no executable plugins. Vencord API adaptation beyond these built-in names is not implemented. Host capability declarations alone are not proof of authorization. No in-client settings page exists yet.

## Test
From this directory: cargo test --locked, then cargo build --release --locked. CI tests on Windows and Ubuntu. There is intentionally no auto-publication of a client installer from this workflow.

See ../docs/native-runtime-review.md for the unresolved native integration gate. The existing Windows migration app remains available and is unchanged.
