# Standalone Phoenix integration — blocking audit

Reviewed upstream Sunbird revision `f5d3c13b336d0e002cf5079dc3b22d51c22dd738` (EUPL-1.2). No upstream code or binary has been included in this Desktop preview.

The original proposal to fork the complete runtime has blockers:

- [Desktop runtime initialization](https://github.com/sunbird-tools/sunbird/blob/f5d3c13b336d0e002cf5079dc3b22d51c22dd738/crates/runtime-desktop/src/lib.rs) includes eligibility/access gate overrides, expiry modifications, and staff preparation. Those are not requirements of ordinary user customization.
- [Staff feature](https://github.com/sunbird-tools/sunbird/blob/f5d3c13b336d0e002cf5079dc3b22d51c22dd738/crates/runtime-desktop/src/staff.rs) modifies a client-local staff flag.
- [Launcher update path](https://github.com/sunbird-tools/sunbird/blob/f5d3c13b336d0e002cf5079dc3b22d51c22dd738/crates/inject/src/discord.rs) includes saved credential migration. ZenCord must not enumerate, copy, or expose Discord credentials.
- [Runtime updater](https://github.com/sunbird-tools/sunbird/blob/f5d3c13b336d0e002cf5079dc3b22d51c22dd738/crates/runtime/src/update.rs) is tied to upstream update origins. Renaming the launcher would not create an independent distribution.

## Release gates for any future native runtime

1. Obtain an authorized integration path that does not alter eligibility, permissions, subscription features, account access, credentials, expiry or official update behavior.
2. Complete source and dependency review of the scoped host, including debug/remote execution, plugin permissions and network isolation; remove unneeded capabilities.
3. Implement a narrow, documented UI-only API and plugin lifecycle; keep compatibility adapters explicit and deny unsupported operations.
4. Verify on a supported Windows Phoenix build with an eligible test account and non-production data; measure crashes, RAM, CPU, rollback, uninstall and update behavior.
5. Publish reproducible sources, license notices, pinned dependencies, signed/verified release artifacts and clear experimental labeling. If derivative upstream code is distributed, comply with EUPL-1.2; do not assume MIT covers derivative code.

The migration planner is independent now. It is not the native compatibility engine. Existing browser and Sunbird-hosted previews are preserved for research. No premium bypass, hidden-access modification or deleted-message retention is implemented by this Desktop build.
