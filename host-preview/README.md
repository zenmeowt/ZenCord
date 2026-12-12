# ZenCord native host — restricted Windows x64 proof

This is a source-development branch, **not a supported installer**. It uses the pinned Sunbird EUPL-1.2 source at f5d3c13b336d0e002cf5079dc3b22d51c22dd738. The proof adapts the existing native GPUI row-rendering implementation to insert a constant ZenCord UI marker. This is an actual native rendering path, not a web overlay or simulated host. It deliberately does not integrate the earlier six Rust feature cores or Vencord plugins yet.

The patched Windows launcher takes an explicit local Phoenix folder and starts only the adjacent preview DLL, with explicit opt-in. It does not install Sunbird, download software, migrate credentials, change Discord's files or kill a running Discord instance. The loader's desktop entry calls only the limited GPUI preparation routine; it does not start the upstream JS/Wasm runtime, gateway/HTTP hooks, access/expiry/staff overrides, debug console, auto-updater or gated settings UI. The row detour forwards the original call and adds only a fixed string, without reading message bodies or account data. Other upstream modules remain in the build tree and have **not** been independently audited; this is not a security certification.

## Source build and review

The CI workflow checks out the exact upstream commit, verifies each original Git blob, applies the small patch set, preserves the upstream LICENSE, and compiles the Windows x64 launcher and loader. It does not distribute executable artifacts or create releases. Review the exact diff in the build log. No local runtime test is performed by CI.

Before any experimental distribution: verify the Windows build, audit the complete linked dependencies and reachable code, verify official Phoenix eligibility remains unchanged, run a live eligible test account on a supported build, check renderer stability, safe exit, resource usage and rollback. A normal Discord launch should never load this preview. Do not use this with a production account before review. Do not disable security software to run it. The separate Vencord-compatible engine and in-client plugin manager still require actual adapters.

License: Sunbird-derived modifications and derived source are EUPL-1.2, subject to upstream attribution and license terms. Original independent ZenCord components remain MIT. See https://github.com/sunbird-tools/sunbird/blob/f5d3c13b336d0e002cf5079dc3b22d51c22dd738/LICENSE.
