# AGENTS.md — FLC-IC

## Project context

FLC-IC is a fork of https://github.com/phenomen/flc, initially based on tag `flc-v9.0.8`. Its goal is to accelerate Foundry VTT asset loading using imported and automatically maintained local assets, without compromising freshness, access controls or normal client behavior.

Target Foundry VTT version: v14. Initial implementation platform: Windows 11 / WebView2. macOS and Linux use CEF in the baseline and are later targets. Preserve existing functionality on all platforms.

## Sources of truth

- Read `dev-docs/PRD.md` and `dev-docs/TECH_DESIGN.md` completely before implementation.
- Inspect the actual source, lockfiles, CI configuration and dependency APIs before choosing implementation details.
- PRD defines product requirements; TECH_DESIGN defines intended architecture. If they conflict with each other, the task or actual runtime capabilities, report the conflict and propose a resolution before implementing the affected behavior.
- Do not silently change requirements, scope, architecture or acceptance criteria. Do not treat proposed architecture or untested APIs as verified facts.

## Git and upstream

- `origin`: KirKozyrev/flc-ic; `upstream`: phenomen/flc.
- `main` is reserved for clean upstream synchronization; `asset-cache` is the fork integration branch; `poc/local-asset-cache` is experimental.
- Work on the current authorized task branch. Do not switch branches, merge, rebase, commit, push, publish releases or modify remotes without explicit authorization.
- Never force-push or discard unrelated changes. Inspect `git status` before editing.
- Keep changes small, reviewable and isolated from upstream code. Preserve MIT license and attribution.
- Before distributing a fork build, disable or replace the upstream updater; never publish using upstream identity, signing keys or release endpoints.

## Engineering rules

- Preserve the existing Rust/Tauri and Svelte/TypeScript architecture and conventions. Baseline uses Tauri 3 alpha; do not assume Tauri 2 APIs are compatible.
- Use the existing package manager and lockfiles; verify commands against repository scripts and CI (baseline includes Bun). Do not upgrade dependencies or introduce a new framework without justification and approval.
- Keep cache policy, storage, archive import, HTTP validation and platform interception separate. Keep platform-specific code behind appropriate conditional compilation.
- Use typed interfaces, explicit errors and bounded resource consumption. Avoid unnecessary abstractions and unrelated refactoring.
- Keep disk/network work off the UI thread; use streaming for large assets where supported. Handle cancellation and cleanup.
- Do not modify Foundry server code or require a companion module for the initial MVP unless the approved design changes.

## Cache correctness and security

- The server remains authoritative. Local SHA-256 verifies integrity, not freshness. Use real server validators and approved revalidation policy. Never manufacture an ETag from a local hash.
- Only intercept explicitly eligible requests for the selected server. Preserve origin, URL semantics, authentication and HTTP response behavior. Do not normalize distinct resource URLs into the same cache key.
- On missing, corrupt, unsupported or unverifiable entries, follow the approved network fallback policy. Never serve stale content in place of authorization failures, deletion or other server errors.
- Preserve normal login, WebSockets, APIs, scripts, styles, module behavior and incognito isolation. Do not weaken TLS, CORS, CSP or WebView permissions. Never expose privileged cache commands to remote Foundry pages.
- Validate archive schema, paths, sizes, hashes and limits. Reject traversal, absolute paths, symlinks, duplicate/conflicting paths and decompression bombs. Stage imports and updates; publish only verified complete data atomically, with recovery after interruption.
- Do not log credentials, cookies, authorization headers, signed URL secrets or private content. Do not add telemetry.

## Current milestone: P0 Proof of Concept

Until the owner accepts P0, do not implement the production importer, database, management UI, automatic cache accumulation, CEF support or release automation.

1. Audit the pinned source and identify the actual Windows game-window creation and interception APIs. Verify the baseline build before editing.
2. Implement a minimal opt-in interception experiment for one exact test image URL, with local substitution and ordinary network fallback when the local file is unavailable. Use an isolated test scene and a public test asset; do not generalize this bypass to production resources.
3. Separately test freshness with the genuine server file and its original validator. Confirm unchanged and changed responses, missing files, authorization failures and unsupported validation behavior. Never use a visually altered test file as a valid cached representation in this test.
4. Confirm other requests and normal Foundry behavior remain unaffected. Report actual network bytes and timings where measured.
5. Document exact setup, build/run commands, test configuration, results, limitations and recommendations. If the required native interception API is unavailable, stop and report alternatives instead of silently adopting a proxy, TLS interception or insecure workaround.

## Testing and completion

- Run applicable existing lint, type checks, Rust checks/tests and build commands. Discover exact commands from the repository. Add focused tests for new behavior.
- Separate automated tests from manual Windows/Foundry tests. Do not claim tests passed if they were not run. Record failures and environmental blockers.
- For every task report: summary, changed files, architectural decisions, commands executed and outcomes, acceptance criteria met/not met, risks and next step.
- Do not advance to the next milestone without explicit approval. Do not install system-wide tools, use real player credentials or alter a live Foundry server without permission.

## Documentation and communication

Use English identifiers and follow existing source conventions. Communicate task summaries and manual instructions in Russian. Keep PRD and TECH_DESIGN changes explicit and reviewable. Never include secrets or machine-specific private paths in committed configuration.

## Docker-first Development

- Use the `dev` service in `compose.yaml`; see `dev-docs/DEVELOPMENT.md` for setup and known baseline issues.
- Install dependencies, run frontend checks and builds, and run platform-independent Rust checks inside the container.
- Do not install development dependencies on the Windows host without separate approval.
- Keep platform-specific Linux dependencies and build outputs in the Compose named volumes. Never mix Linux and Windows `node_modules`, Cargo targets, or generated schemas. The portable frontend `build/` directory must be regenerated for the active build; do not run builds for different platforms concurrently in one checkout.
- Windows baseline builds are planned through GitHub Actions. Test WebView2 on a real Windows system; Linux checks do not replace Windows integration tests.
- Preserve the application manifests, lockfiles, runtime selection and existing checks when diagnosing environment failures. Report baseline failures without bypassing them.
