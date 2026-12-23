# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.13.2](https://github.com/RAprogramm/telegram-webapp-sdk/compare/v0.13.1...v0.13.2) - 2026-12-23

### Added

- bind the remaining documented WebApp members
- fail the build on untracked WebApp members

### CI/CD

- deps(ci)(deps): bump Swatinem/rust-cache
- deps(ci)(deps): bump the ci-minor-patch group across 1 directory with 2 updates
- bump action pins, group rolling-ref updates, refresh the lockfile
- build cargo-codspeed from crates.io
- install cargo-codspeed with cargo-binstall
- pin the cargo-codspeed version in the benchmark job
- measure wasm coverage from the browser test run
- keep the vendored runtime out of the coverage denominator
- instrument the leptos feature in the wasm coverage job
- verify cargo-codspeed by its output, not its exit status
- exclude the manifest alias that breaks grouped cargo updates
- deps(ci)(deps): bump Swatinem/rust-cache

### Changed

- cover the telegram theme parameter mapping
- cover the mock webapp environment injection
- cover the yew hooks and native button components
- cover the bottom, back, settings and main button bindings
- cover the permissions, navigation and dialog bindings
- cover the leptos button components and reactive hooks
- cover the viewport bindings, the logger and the task help text
- cover the yew button components and their unmount cleanup
- cover the leptos bottom button failure paths
- cover the serverless error hints and the wire-type mappings
- cover the yew context polling hook in its own binary
- cover the broken bridge error paths in init and events
- cover the leptos button failures and the yew hook fallbacks
- cover the sensor constructors, the haptic table and the yew button fallbacks
- run the doc checks against a scratch root and cover the late context hook
- cover the not-callable storage methods and the async bridge failures
- cover the event handle drop when the bridge refuses the lookup
- cover the theme params lookup the bridge refuses

### Dependencies

- deps(cargo)(deps): bump the cargo-minor-patch group across 1 directory with 2 updates

### Documentation

- record the full documented WebApp surface

### Fixed

- probe the Mini Apps docs for the latest WebApp API version
- send serverless payloads as plain JSON objects

### Maintenance

- take the lockfile refresh cargo produced
- build the library as an rlib
- refresh the lockfile
- vendor the minicov profiling runtime for wasm coverage
- license the vendored profiling runtime

## [0.13.1](https://github.com/RAprogramm/telegram-webapp-sdk/compare/v0.13.0...v0.13.1) - 2026-11-15

### CI/CD

- deps(ci)(deps): bump the ci-minor-patch group with 3 updates

### Fixed

- tolerate an empty release-plz PR output in the docs-sync step
- drop semver cooldown days from the github-actions ecosystem

## [0.13.0](https://github.com/RAprogramm/telegram-webapp-sdk/compare/v0.12.0...v0.13.0) - 2026-11-15

### Added

- add chat_join_request_query_id and Serverless endpoint bindings
- replace the Python site builder with the xtask workspace member
- make InitError and EndpointError teach how to recover
- add telegram-miniapp-rust agent skill
- add golden-path minimal example and Recipes wiki pages
- add examples/serverless demo on Telegram Serverless
- add conformance check of WEBAPP_API.md against the bridge script
- add docs-check gate for API names referenced in documentation

### Changed

- make the wasm browser suite green and gate CI on it

### Documentation

- track WebApp 10.1 coverage, document Serverless, add AGENTS.md
- rework AGENTS.md for agent consumption and add nested guides

### Fixed

- call biometric requestAccess/authenticate with official JS argument order
- serialize secondary button params as a flat JS object
- drop useless Element conversion in yew bottom button test
- align storage, button colors and sharing with the official bridge
- sync wiki MSRV with the manifest and gate it in check-all
- enable rustls in xtask reqwest so CI can fetch the bridge script
- keep generated docs in sync across releases
- read head_branch from the release-plz PR output

### Maintenance

- pin the toolchain and move the lint floor into the workspace manifest

## [0.11.3](https://github.com/RAprogramm/telegram-webapp-sdk/compare/v0.11.2...v0.11.3) - 2026-07-19

### CI/CD

- *(ci)* bump taiki-e/install-action from 2.82.10 to 2.83.2 ([#263](https://github.com/RAprogramm/telegram-webapp-sdk/issues/263))

### Dependencies

- deps(cargo)(deps): bump regex ([#262](https://github.com/RAprogramm/telegram-webapp-sdk/issues/262))

## [0.11.2](https://github.com/RAprogramm/telegram-webapp-sdk/compare/v0.11.1...v0.11.2) - 2026-07-08

### Documentation

- enforce missing_docs and document public API ([#260](https://github.com/RAprogramm/telegram-webapp-sdk/issues/260))

## [0.11.1](https://github.com/RAprogramm/telegram-webapp-sdk/compare/v0.11.0...v0.11.1) - 2026-07-08

### CI/CD

- harden dependabot config and pin release-plz actions to SHA ([#243](https://github.com/RAprogramm/telegram-webapp-sdk/issues/243))
- *(ci)* bump release-plz/action ([#244](https://github.com/RAprogramm/telegram-webapp-sdk/issues/244))
- enforce cargo-deny and pin remaining actions to SHA ([#254](https://github.com/RAprogramm/telegram-webapp-sdk/issues/254))
- run cargo-semver-checks in the release pipeline ([#258](https://github.com/RAprogramm/telegram-webapp-sdk/issues/258))

### Changed

- move update_readme tool out of the library crate ([#256](https://github.com/RAprogramm/telegram-webapp-sdk/issues/256))

### Documentation

- publish EN/RU documentation site to GitHub Pages ([#248](https://github.com/RAprogramm/telegram-webapp-sdk/issues/248))
- make README a single source of truth ([#250](https://github.com/RAprogramm/telegram-webapp-sdk/issues/250))
- build docs.rs with all features ([#252](https://github.com/RAprogramm/telegram-webapp-sdk/issues/252))

## [0.11.0](https://github.com/RAprogramm/telegram-webapp-sdk/compare/v0.10.0...v0.11.0) - 2026-07-08

### Changed

- **MSRV raised to 1.96** (required by `masterror` 0.29).

### Dependencies

- Update all dependencies to latest; bump `masterror` 0.27 → 0.29, refresh `wasm-bindgen` 0.2.126, `web-sys`/`js-sys` 0.3.103, `wasm-bindgen-futures` 0.4.76, `serde_json` 1.0.150, `regex` 1.12.4, `reqwest` 0.13.4 ([#236](https://github.com/RAprogramm/telegram-webapp-sdk/issues/236)).

### CI/CD

- automate releases with release-plz ([#238](https://github.com/RAprogramm/telegram-webapp-sdk/issues/238))

### Maintenance

- stop tracking demo/dist build artifacts ([#240](https://github.com/RAprogramm/telegram-webapp-sdk/issues/240))

## [0.10.0] - 2026-05-13
### Fixed
- `api::device_storage`, `api::secure_storage`, `api::location_manager` now use the PascalCase sub-object keys (`DeviceStorage` / `SecureStorage` / `LocationManager`) that `Telegram.WebApp` actually exposes. Previously every call to these modules failed at runtime in production because the crate looked up camelCase mirrors that don't exist; tests passed only because their mocks repeated the same wrong key (#223).

### Removed
- **BREAKING:** `api::cloud_storage::set_items` — `cloudStorage.setItems` is not part of `Telegram.WebApp`. Use a loop over `set_item` (#223).
- **BREAKING:** `api::cloud_storage::clear` — `cloudStorage.clear` is not part of `Telegram.WebApp` (only `DeviceStorage` / `SecureStorage` ship `clear`). Iterate over `get_keys` + `remove_items` for a bulk wipe (#223).

## [0.9.1] - 2026-05-13
### Docs
- README and `WEBAPP_API.md` aligned with the post-0.9.0 surface: `async fn` examples for one-shot calls, full Yew/Leptos system-button trio (`BottomButton`/`BackButton`/`SettingsButton`) and reactive hooks (`use_viewport`/`use_theme`/`use_safe_area`), new `Async API` and `Reactive hooks` sections, accurate features list, license corrected to MIT-only, version strings bumped to `0.9`, API coverage block bumped to 9.6, coverage badge and `WEBAPP_API.md` coverage commit pinned to the matching head (#219).

## [0.9.0] - 2026-05-13
### Added
- **Leptos (`leptos` feature):** reactive hooks `use_viewport`, `use_theme`, `use_safe_area` returning `ReadSignal<*State>`. State structs `ViewportState`, `ThemeState`, `SafeAreaState`. Subscription auto-cleans on scope disposal (#211).
- **Yew (`yew` feature):** matching `#[hook]`s `use_viewport`, `use_theme`, `use_safe_area` returning `*State` directly. Subscription cleared on unmount (#213).

### Changed
- New optional dependency `send_wrapper` gated behind the `leptos` feature (required by Leptos 0.7+'s `Send + Sync` bound on `on_cleanup`).
- `TelegramThemeParams` now derives `PartialEq` + `Eq` so reactive state structs can derive `PartialEq` for change detection.

## [0.8.0] - 2026-05-13
### Added
- `async fn` siblings for every one-shot Telegram callback, so prod code can `await` Telegram prompts the same way `@telegram-apps/sdk-react` does in TypeScript: `request_write_access`, `request_emoji_status_access`, `set_emoji_status`, `open_invoice`, `download_file`, `read_text_from_clipboard`, `share_message`, `request_chat`, `check_home_screen_status`, `show_confirm`, `show_popup`, `show_scan_qr_popup`, `invoke_custom_method`. `invoke_custom_method` rejects the future on JS-side errors (#207).

### Changed
- **BREAKING:** every existing callback method renamed to `*_with_callback` so the bare name can host the new async sibling. Migration: append `_with_callback` to existing call sites, or switch to `.await`.

## [0.7.1] - 2026-05-13
### Changed
- One-shot Telegram callbacks now use `Closure::once_into_js`, so the boxed closure is deallocated after JS invokes it instead of leaking per call. Affects `request_write_access`, `request_emoji_status_access`, `set_emoji_status`, `open_invoice`, `download_file`, `read_text_from_clipboard`, `share_message`, `request_chat`, `check_home_screen_status`, `show_confirm`, `show_popup`, `show_scan_qr_popup`, `invoke_custom_method`. Callback bounds widened `Fn → FnOnce` (strict expansion — existing call sites unaffected) (#203).

### Tests
- Backfilled `wasm_bindgen_test` coverage for `viewport_height`, `viewport_width`, `viewport_stable_height`, `expand_viewport`, `show_alert`, `show_confirm`, `close_scan_qr_popup`, `on_content_safe_area_changed` (#201).

## [0.7.0] - 2026-05-13
### Changed
- **MSRV:** minimum supported Rust version raised `1.94.1 → 1.95.0` (#198).

### Fixed
- `TelegramWebApp::show_scan_qr_popup` now wraps the prompt text in `{ text }` so the caption above the QR scanner reaches Telegram (#195).

### Added
- `TelegramWebApp::invoke_custom_method(method, params, callback)` — wraps `WebApp.invokeCustomMethod` and translates the `(error, result)` JS callback into `Result<JsValue, JsValue>` (#197).
- `TelegramWebApp::close_with_options(&CloseOptions)` and `webapp::CloseOptions { return_back }` for `WebApp.close(options)` (Bot API 7.6+ for `return_back`) (#197).
- `OpenLinkOptions::try_browser` field (Bot API 7.6+) (#197).
- `TelegramWebApp` property getters: `color_scheme`, `header_color`, `background_color`, `bottom_bar_color`, `raw_version`, `platform` (#197).
- `wasm_bindgen_test` coverage for `dom::Document` and `ElementExt` (#193).

## [0.6.0] - 2026-05-13
### Added
- `dom` module with `Document` and `ElementExt` ergonomic helpers for vanilla WASM users (#184).
- `full` feature aggregating `macros`, `yew`, `leptos`, `mock` (#184).
- `TelegramWebApp::request_chat(req_id, callback)` and `BackgroundEvent::RequestedChatSent` / `RequestedChatFailed` events — Bot API 9.6 (#185).
- `examples/vanilla` (Trunk-based pure-WASM mini-app) and `examples/integration` (teloxide backend + standalone WASM frontend) (#184).

### Removed
- **BREAKING:** `api::user::request_phone_number` — no such method in `Telegram.WebApp` (#185).
- **BREAKING:** `api::user::open_contact` — no such method in `Telegram.WebApp` (#185).
- **BREAKING:** `TelegramWebApp::join_voice_chat` — no such method in `Telegram.WebApp` (#185).
- **BREAKING:** `BackgroundEvent::PhoneRequested` — Telegram never emits `phoneRequested`; use `BackgroundEvent::ContactRequested` (#185).
- Dead `src/dom/event.rs::EventHandler` and empty feature flags in `examples/integration/frontend` (#188).

### Changed
- `web-sys` features now include `Node`, `EventTarget`, `MouseEvent` for the `dom` module (#184).
- Workspace members extended with `examples/vanilla`, `examples/bots/rust_bot`, `examples/integration/backend` (#184).
- README WebApp API badge bumped to 9.6 (#185).
- `WEBAPP_API.md` now tracks `iconCustomEmojiId` (9.5) and `requestChat` (9.6); `covered_version` bumped to 9.6 (#185).

### Migration Guide
- Replace `request_phone_number()` / `open_contact()` calls with `request_contact()` and a `BackgroundEvent::ContactRequested` listener.
- Drop any `join_voice_chat` calls — voice chats were never reachable through the WebApp JS bridge.
- Replace `BackgroundEvent::PhoneRequested` subscriptions with `BackgroundEvent::ContactRequested`.

## [0.3.0] - 2025-11-04
### Removed
- **BREAKING:** Removed server-side validation logic from SDK
  - Removed `validate_init_data` module
  - Removed `ValidationKey` enum
  - Removed `TelegramWebApp::validate_init_data()` method
  - Removed `verify_init_data_hash()` function
- **BREAKING:** Removed crypto dependencies: `hmac-sha256`, `hex`, `base64`, `ed25519-dalek`

### Changed
- Updated README to recommend `init-data-rs` crate for server-side validation
- Bot tokens should never be exposed to client-side code
- Validation now requires server-side implementation only

### Migration Guide
For server-side validation, use the `init-data-rs` crate:
```rust
use init_data_rs::{validate, InitData};

async fn authenticate(init_data_str: &str, bot_token: &str)
  -> Result<InitData, Box<dyn std::error::Error>> {
    let init_data: InitData = validate(init_data_str, bot_token, Some(3600))?;
    Ok(init_data)
}
```

## [0.2.18] - 2025-11-03
### Added
- Comprehensive demo documentation (demo/README.md)
- Rust bot example with teloxide and masterror
- Local development guide with cloudflared/ngrok
- Complete WebApp architecture explanation

## [0.2.17] - 2025-11-02
### Fixed
- Improved initialization API with environment detection
- Added typed errors for better error handling

## [0.2.16] - 2025-10-25
### Fixed
- Made `use_telegram_context` Yew hook reactive to properly handle cases when
  the Telegram SDK initializes after component mount. The hook now uses
  `requestAnimationFrame` to efficiently poll for context availability and
  automatically updates when the context becomes ready. ([#141](https://github.com/RAprogramm/telegram-webapp-sdk/issues/141), [#142](https://github.com/RAprogramm/telegram-webapp-sdk/pull/142))

## [0.2.15] - 2025-10-05
### Fixed
- Restored compatibility with the latest nightly toolchains by probing support
  for `doc_cfg` and `doc_auto_cfg`, ensuring docs.rs builds succeed after the
  upstream removal of `doc_auto_cfg`.

### Changed
- Emitted explicit `cargo:rustc-check-cfg` declarations for both documentation
  capability flags so that future compilers surface helpful diagnostics when
  the build script conditions fall out of sync.

## [0.2.14] - 2025-10-03
### Fixed
- Guarded the nightly-only `doc_auto_cfg` attribute behind a compiler channel
  probe so documentation builds on docs.rs no longer fail on stable toolchains.

### Changed
- Added a lightweight build-time check using `version_check` to conditionally
  enable nightly-only documentation features without impacting stable
  consumers.

## [0.2.13] - 2025-10-01
### Changed
- Upgraded to `masterror` 0.24 across the workspace, ensuring the SDK and demo
  benefit from the latest error handling improvements.

## [0.2.12] - 2025-09-24
### Changed
- Centralized the `masterror` 0.11 dependency in workspace metadata so all
  members, including the demo, use the same error handling crate without
  lingering `thiserror` references.

## [0.2.11] - 2025-09-23
### Changed
- Upgraded to `masterror` 0.11 across the workspace, fully removing any
  remaining reliance on `thiserror` derives.

## [0.2.10] - 2025-09-22
### Added
- Propagated `query_id` from `initData` into `TelegramInitData` and exposed it
  through the global context, including a wasm integration test that verifies
  the parsed value.

### Changed
- Extended the mock environment and documentation to surface the optional
  `query_id` parameter, ensuring examples highlight how to handle inline query
  responses.

## [0.2.9] - 2025-09-22
### Fixed
- Corrected launch parameter parsing to honor the first query entry,
  percent-decode values (including `tgWebAppPlatform`), and preserve
  boolean flags.

### Added
- Regression tests covering decoded query parameters for `get_launch_params`.

## [0.2.8] - 2025-09-21
### Changed
- Expanded the README with appearance, viewport, and biometric examples while
  updating dependency snippets to version `0.2.8`.
- Clarified the documented WebApp API coverage in `WEBAPP_API.md` and recorded
  the refreshed verification date.

## [0.2.7] - 2025-09-21
### Changed
- Removed the crate's direct dependency on `thiserror`, relying on `masterror`
  for error derives exclusively.

## [0.2.6] - 2025-09-21
### Changed
- Upgraded to `masterror` 0.10 and refreshed internal tooling error handling to
  accommodate the derive updates.

## [0.2.5] - 2025-09-20
### Changed
- Replaced `thiserror` derives with the new `masterror::Error` re-export and
  upgraded to `masterror` 0.5 for macro support.

## [0.2.4] - 2025-09-20
### Added
- Introduced `deny.toml` to codify `cargo deny` policies for advisories, license
  vetting, and source validation so security checks can run reproducibly.

### Changed
- Raised crate version to `0.2.4`.

## [0.2.3] - 2025-09-20
### Added
- Support for additional bottom button capabilities (`enable`, `disable`,
  `showProgress`, `hideProgress`, `setParams`, state accessors) covering the
  latest Telegram WebApp SDK behavior.
- New `BottomButtonParams` and `SecondaryButtonParams` helpers for ergonomic
  parameter updates, plus `SecondaryButtonPosition` and safe area accessors.
- `TelegramWebApp` utilities for safe area queries, fullscreen/activity state,
  vertical swipe detection and version checks.
- Optional `open_link` configuration via `OpenLinkOptions`.

### Changed
- Raised crate version to `0.2.3`.
- Updated documentation to reflect expanded API coverage.

## [0.2.2] - 2025-09-20
### Changed
- `update_readme` now discovers the latest Telegram WebApp API version directly
  from the upstream Bot API source, ensuring badges and summaries always report
  the current release.
- `WEBAPP_API.md` metadata includes an explicit probe URL for version
  discovery and tracks the latest Bot API release 9.2.

## [0.2.1] - 2025-09-20
### Added
- `update_readme` maintenance tool to sync Telegram WebApp API version badges
  and summary in the README from `WEBAPP_API.md` metadata.

### Changed
- README now displays Telegram WebApp API coverage status and the commit that
  implements the tracked version.

## [0.2.0] - 2025-09-12
### Changed
- Integrated macros into the main crate; `telegram-webapp-sdk-macros` crate removed.
- Replaced attribute macros with declarative macros `telegram_app!`, `telegram_page!`, and `telegram_router!`.

## [0.1.1] - 2025-09-12
### Added
- Implemented `CloudStorage.setItems`.

## [0.1.0] - 2025-09-12
### Added
- Initial release with core WebApp utilities, Yew and Leptos integrations,
  mock environment, and basic Bot API type definitions.
- User API wrappers: `request_contact`, `request_phone_number`, and `open_contact`.
- Accelerometer, gyroscope, and device orientation sensor APIs with start/stop,
  value reading and event callbacks.
- Home screen utilities: `add_to_home_screen` and `check_home_screen_status`.
