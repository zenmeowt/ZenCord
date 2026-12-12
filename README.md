# ZenCord
**v0.1.0-experimental.2 — research preview.** Unofficial Vencord-to-Phoenix migration toolkit for a separately installed Sunbird host. Not an independent native client mod, not a Vencord runtime, and not tested against live Discord. Client mods may violate Discord terms.

## Getting started
Node.js 22+, no dependencies.
```sh
npm test
npm run build
npm run migrate -- /path/to/settings.json
npm run audit -- /path/to/Vencord/src/plugins --json
```
Open dist/manager.html in a browser. Select your Vencord settings locally; nothing is uploaded, executed, or persisted. The manager lists enabled entries, marks infrastructure separately, and recommends catalog plugins for manual installation in Settings → Sunbird. Names in the upstream catalog were checked against its public repository; functionality and availability on your exact host build remain unverified. No settings are automatically transferred or plugins automatically activated.

## Plugin prototypes
- zencord-reading-time.js: local reading-time accessory, disabled by default.
- zencord-attachment-actions.js: opens a single non-spoiler, non-ephemeral Discord CDN attachment in the browser on explicit user selection. Does not force a download. Partial DirectFileDownload replacement.
Both use documented high-level Sunbird UI APIs without gateway/session/network permissions. Built as individual JavaScript files; inspect them and install via Sunbird's local plugin manager if you choose. No native binary patches or access to credentials. Exact host behavior is untested.

## Compatibility
The migration planner classifies source settings, not executable code. The original static source auditor detects common Webpack, DOM, React, Electron and network patterns; heuristic results never imply safe execution. Native adapter currently covers only high-level message actions/accessories. Unsupported plugins remain manual research tasks. No premium bypass, hidden-access changes or message retention are implemented. Do not upload your settings or logs to issues.

## Upstream
[Vencord](https://github.com/Vendicated/Vencord) GPL-3.0-or-later; [Sunbird](https://github.com/sunbird-tools/sunbird) EUPL-1.2. Reference and separate host only; no upstream source bundled. ZenCord original code is MIT. No affiliation with Discord or upstream projects.

## Release
Build on Windows and Linux with GitHub Actions. Use the manual release workflow for experimental prereleases once tests pass. See RELEASE.md. No native installer, automatic updater or Vencord plugin execution yet.
