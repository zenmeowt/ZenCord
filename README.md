# ZenCord
**Experimental Vencord-to-Discord Phoenix migration research.** Unofficial; not affiliated with Discord, Vencord or Sunbird.

## Independent native execution core (development)
[ZenCord Core](native/README.md) implements six built-in feature cores, explicit capabilities, consent, lifecycle and safe mode in Rust. It is independent of Sunbird but **not attached to Phoenix**. No new client installer is published by the core workflow. The missing authorized host adapter is still a blocker.

## Standalone Windows desktop preview
[ZenCord Desktop](desktop/README.md) is a native Windows x64 migration application with a per-user installer and portable executable. It requires no Sunbird, Node.js, browser, or separately installed .NET runtime. It imports Vencord settings locally, filters compatibility statuses, and exports a sanitized report. **It does not attach to Discord or execute plugins.** Download the Desktop prerelease from [Releases](https://github.com/zenmeowt/ZenCord/releases) when the build succeeds.

The proposed independent in-client runtime remains a separate milestone. [Native runtime review](docs/native-runtime-review.md) documents upstream access, credential, update and security blockers. We will not distribute an unverified client loader as if it were a working Vencord replacement.

## Original research toolkit (v0.1.0-experimental.2)
Node.js 22+, no npm dependencies.
```sh
npm test
npm run build
npm run migrate -- /path/to/settings.json
npm run audit -- /path/to/Vencord/src/plugins --json
```
Open dist/manager.html locally. The static auditor reports dependency signals; no execution or automatic migration. The prior Sunbird-hosted plugin prototypes (reading time and attachment actions) remain available and require a separately installed Sunbird host. They are not bundled in Desktop. They are tested with simulated APIs only.

## License
Original ZenCord code: MIT. [Vencord](https://github.com/Vendicated/Vencord), GPL-3.0-or-later, and [Sunbird](https://github.com/sunbird-tools/sunbird), EUPL-1.2, are references; no upstream source or runtime bundled. Client mods may violate Discord's terms.
