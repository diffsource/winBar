# winBar Rust app: guide for agents

Read `../AGENTS.md` first for repository history, settings fields, and live-test rules.

## Status and layout

The Rust app and Rust Explorer helper are the only build and release path. The switch happened in v1.17.0; the retired C# app and C++ helper sources were removed. Keep compatibility with `settings.json` from older releases and with an older helper that may still be loaded in Explorer until it restarts.

| Path | Responsibility |
| --- | --- |
| `crates/proto` | Wire messages and snapshots shared by the app and Explorer DLL. Preserve protocol numbers and layouts used by older releases. |
| `crates/app/src/main.rs` | Single instance, message loop, tray menu, timers, hotkeys and command line. |
| `crates/app/src/engine.rs` | Chooses taskbar effects, sends deduplicated snapshots, and injects the helper into Explorer. |
| `crates/app/src/settings.rs` | Loads and atomically saves settings. Preserves unknown fields and makes a backup of invalid files. |
| `crates/app/src/pages.rs`, `ui.rs` | Native settings pages, dialogs, controls and localized labels. |
| `crates/app/src/zh_cn.rs`, `../localization/zh-CN.json` | Simplified Chinese text; `../localization/check.py` checks fixed UI strings. |
| `crates/app/src/clock.rs`, `media.rs`, `capsule.rs`, `stacks.rs` | Taskbar overlays and app folders. |
| `crates/app/src/update.rs`, `companion.rs`, `net.rs` | Background update and optional Holm and Spotlite downloads. Network work stays on worker threads. |
| `crates/tap` | DLL running inside Explorer. Handles taskbar XAML, hover motion and folder tiles. |
| `crates/gen` | Windows binding generator. |
| `../tests/fixtures` | Historical C# settings fixtures used by Rust compatibility tests. Keep them. |

## Runtime and safety

- The app has one `GetMessageW` thread. Do not block it. Hooks, Windows messages and input events drive work; timers run only when the current settings need them. Add a new need to `Engine::Needs` instead of a permanent polling loop.
- Keep `Engine::Sent` deduplication so unchanged settings do not resend messages to Explorer.
- A panic in the window procedure restores the taskbar and quits.
- The DLL runs inside Explorer. A crash there can kill the desktop. `#![deny]` in `crates/tap/src/lib.rs` forbids `unwrap`, `expect`, `panic!` and slice indexing. Every entry point goes through `guard()`; after a panic the DLL restores its changes and becomes dormant.
- XAML objects stay on their UI thread. Never hold the `STATE` lock across a XAML call. The DLL remains pinned rather than unloading.
- The Rust DLL class is `TaskbarTweakerTapR2`. If an R1 or older C++ helper is already loaded in Explorer, the new DLL stays inactive and the app uses the older wire protocol until Explorer restarts. Keep this migration behavior even though the old source is gone.
- For a new Windows API, edit `crates/gen/app.txt` or `tap.txt`, run `cargo run -p gen`, and commit the regenerated bindings. CI checks the generated files.
- Keep settings validation, clamps, unknown-field preservation and the historical fixture tests when changing persistence.
- Fixed user-facing English text passed through `t`, `tr` or `Page::l` needs a Chinese entry in `../localization/zh-CN.json`. Use `pages::text_dynamic` when a version, path or error is inserted; looking up an already formatted English string cannot work. Run the catalog audit.

## Build and test

```powershell
python ..\localization\check.py
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace  # the DLL smoke test loads the built DLL
cargo build --release --workspace
```

The Rust toolchain from `rust-toolchain.toml`, MSVC x64 and the Windows SDK are required. No .NET SDK or runtime is needed. CI runs all checks on Windows. The two distributable files are `target\x86_64-pc-windows-msvc\release\TaskbarTweaker.exe` and `TaskbarTap.dll`.

If `Store::save` changes the expected fixture output, set `WINBAR_BLESS_FIXTURES=1` for the Rust test that writes the fixtures, inspect the diff, unset it and rerun the tests. Do not regenerate fixtures merely to make a regression pass.

## Live test on the user's PC

Ask before each live test because it changes the taskbar. Stop the running build with its `--exit` command; never force-kill it without asking, because that skips taskbar restoration. Back up `%AppData%\TaskbarTweaker\settings.json`, run a separate copy of the tested EXE and DLL, then stop it, restore the backup and start the user's normal copy again. Change settings only while winBar is stopped.

Restarting Explorer closes open File Explorer windows. Ask before a restart. `..\bench\measure.ps1` records idle memory and CPU; keep user paths out of committed results.

## Releases

Create a new release only when the user asks. Bump `version` in `Cargo.toml`, run `./release.ps1 -Final`, and publish `vX.Y.Z` with the resulting `TaskbarTweaker.zip`. The ZIP must contain exactly the EXE and DLL at its top level, and the EXE FileVersion must equal the tag as `X.Y.Z.0`. Both updater paths use the latest stable GitHub release with this asset contract. Do not force a restart after an update download; the verified copy takes over on the next normal launch.
