# winBar Rust core: guide for agents

Read the root `AGENTS.md` first (history rewrite warning, settings.json fields). This file covers `rust/` only.

## Status

The Rust build covers the **core** of winBar: taskbar styles 0-5, themes, Windows accent, app and wallpaper tints,
Clarity, context style for maximized windows, Follow Windows light/dark, hide taskbar, right-area modes (tray, clock,
Quick Settings, language), pinned hiding with Alt, and per-monitor `MonitorLayouts`. Phase 2 is in: taskbar hover and entrance
motion, wheel window cycle, fullscreen reveal, edge handle and the Start with Windows tray toggle. Phase 3 is in:
hotkeys (observed, not registered), hidden programs, presentation mode, focus lens and focus sessions, and the two
profiles (tray menu and Ctrl+Alt+1/2). Phase 4 is in: styled clock with the
world-time and battery card, the Alt capsule (tray menu, focus session, power mode, volume, microphone,
workspaces) and the media rail with its card (no cover art, seek by click). Phase 5 is in: app folders
(identity and legacy positional `AppStacks`, folder tiles in the DLL, the open folder as a Direct2D popup, drag one icon
onto another to make a folder, Ctrl+Alt+F1-F12, AutoCompact, tray "Launch app stack") and the folder shelf
(Ctrl+Alt+O, `--folders` forwards to the running Rust winBar). Phase 6 is in: scenes (tray menu) and automatic scene
rules with undo of the automatic scene, workspaces (tray, the capsule's workspaces segment, `--workspace <id>`, restore
when an external monitor connects) and window pairs with undo (tray). Phase 7 is in: a native settings window
(`ui.rs`, `pages.rs`) with every page of the C# window, the welcome tour as its first page, shared designs (import and
export, `SharedThemes`), app folder options, the folder shelf list, scene capture and rules, per-monitor layouts,
workspace capture, shortcut editing and English, German, Swiss German and Simplified Chinese text. It opens from the tray icon (click or
menu), the open-settings shortcut, the capsule and a normal start (not `--tray`). Phase 8 is in: the release updater
(same asset contract and staging folder as `ReleaseUpdater.cs`, WinHTTP and CNG instead of crates, `tar.exe` to
unpack) and the Holm installer, both on the Updates page. It also has `--exit` and `--tray`.

The C# build is still the shipped app. The Rust build is **not** a replacement until the parity table below is done.

## Layout

| Path | What it is |
| --- | --- |
| `crates/proto` | `no_std` crate shared by app and DLL: window class names, message ids, `WBM6` per-monitor snapshot encode/decode. Must stay byte-compatible with `MonitorTapProtocol.cs` and `tap/TaskbarTap.cpp`. |
| `crates/app/src/main.rs` | Shell: command line, single instance, hidden window, message loop, tray icon and menu, timers, WinEvent hooks, raw Alt input. |
| `crates/app/src/engine.rs` | Decides the look and sends it: window accents, helper messages, `WBM6` snapshot, injection of the helper into Explorer. `Needs` says which timers and hooks the current settings require. |
| `crates/app/src/settings.rs` | `settings.json` as a `serde_json` map: reads with the C# clamps, writes only changed keys, keeps unknown fields, backs up an invalid file before the first save, saves atomically. Theme table. |
| `crates/app/src/colors.rs` | Tint sources: Windows accent, app icon, wallpaper (WIC), Clarity pixel sampling. All cached. |
| `crates/app/src/autohide.rs` | Auto-hide extras: entrance animation trigger, fullscreen reveal (raise and mark not-fullscreen), edge handle pills. |
| `crates/app/src/hider.rs` | Hidden programs, presentation programs and the focus lens through `ITaskbarList::DeleteTab`. Scans only on input changes and new windows (shell hook). |
| `crates/app/src/cycle.rs` | Wheel window cycle: AppId to EXE via UI Automation, window list, activate next or previous. |
| `crates/app/src/gfx.rs` | Layered popup `Surface`: Direct2D DC render target into a premultiplied DIB, `UpdateLayeredWindow`. Mouse input is posted to the shell as `WM_SURFACE_MOUSE`. |
| `crates/app/src/clock.rs` | Styled clock pills and the world-time/battery card. Repaints at each new minute (one-shot timer), not per tick. |
| `crates/app/src/capsule.rs` | Alt capsule, Core Audio volume and microphone, Windows power mode. |
| `crates/app/src/media.rs` | Media rail and card. The media session API runs on its own MTA thread, started only while `ShowMediaRail` is on; events post `WM_MEDIA`. |
| `crates/app/src/stacks.rs` | App folders and folder shelf: folder palette, `WBS1` payload, the open folder and shelf popups, launching. Hover, clicks and drops come from the DLL (`MSG_STACK_HOVER`, `WBD1`). |
| `crates/app/src/workspace.rs` | Workspace restore (worker thread, 500 ms retries for 10 s), window pairs with undo, local time for scene rules. Scenes and rules themselves are in `settings.rs` and `engine.rs` (`evaluate_scenes`, one-shot timer only while rules exist). |
| `crates/app/src/ui.rs` | Settings window: page list, native controls (checkbox, dropdown, button, edit), scrolling, DPI, dialog keys. A page is rebuilt from `pages::build` after every change; changes run from a posted message, never inside a control's notification. |
| `crates/app/src/pages.rs` | The settings pages as rows with their changes, the welcome tour, common dialogs (color, files, folder) and all UI text in three languages. |
| `crates/app/src/net.rs` | WinHTTP GET with redirects, streaming SHA-256 (CNG), GitHub digest and version parsing, file version info. Blocking: worker threads only. |
| `crates/app/src/update.rs` | Release updater: check (start and every 12 h while `AutoUpdates`), download, digest, ZIP central-directory check, unpack with `tar.exe`, FileVersion check, `ready.json`; `launch_staged` at startup. |
| `crates/app/src/holm.rs` | Holm installer: latest stable release, the user's yes on the main thread, download with progress, digest, product name and version, Mark of the Web, Start menu shortcut. |
| `crates/app/src/win.rs` | Small Win32 helpers: screens, taskbars, registry, process paths, `SetWindowCompositionAttribute`. |
| `crates/tap` | `TaskbarTap.dll`, loaded into Explorer via `InitializeXamlDiagnosticsEx`. `lib.rs`: COM entry points and panic guard. `xaml.rs`: XAML tree tracking and the effects. `motion.rs`: hover springs, entrance animation, wheel notches. `stacks.rs`: folder tile badge and stack rules. |
| `crates/gen` | Generates `bindings.rs` for app and tap from `app.txt` / `tap.txt` with `windows-bindgen`. |
| `release.ps1` | Builds the release and packages the asset (`-Final` names it `TaskbarTweaker.zip`). Publishes nothing. |
| `../bench` | `measure.ps1` and recorded results. |
| `../tests/RustCompatTests.cs`, `../tests/fixtures` | C# side of the settings round-trip test. |

## How the app works

- One thread, one `GetMessageW` loop, `Engine` in a `thread_local`. Never block that thread; injection runs on a worker
  thread and posts `WM_INJECTED` back.
- **No permanent timer.** Work happens on window messages (`TaskbarCreated`, display, theme and setting changes),
  WinEvents (foreground, minimize, location of the foreground window only, Explorer showing a taskbar), the shell hook
  for new windows (only while programs are hidden) and raw keyboard input (always on, for hotkeys; Alt refreshes only
  when `Needs.alt`). Timers exist only while `Needs` asks for them: pointer 100 ms (Peek modes; it refreshes only when the pointer
  crosses a bar or right-area edge), injection retry 1 s, Clarity 2 s, legacy pinned resend 5 s.
- When you add a feature, add what it needs to `Needs` and switch it in `apply_needs` in `main.rs`. Do not add a
  timer that always runs: idle CPU is the point of this rebuild.
- Every refresh is deduplicated: `Sent` and `applied` remember what Explorer already has. Keep that for new messages.
- A panic in the window procedure restores the taskbar and quits.

## How the DLL works

- It runs **inside Explorer**. A crash there kills the user's desktop. Rules, enforced by `#![deny]` in `lib.rs`:
  no `unwrap`, `expect`, `panic!` or slice indexing; every entry point goes through `guard()` (catch_unwind; after a
  panic it restores what it changed and goes dormant).
- XAML objects stay on their UI thread (`UiWeak` checks the thread). Never hold the `STATE` lock across a XAML call.
- The DLL never unloads (`DllCanUnloadNow` returns `S_FALSE`, module is pinned).
- Window class `TaskbarTweakerTapR1`. If the C++ helper (`TaskbarTweakerTap16`/`Tap15`) is already in Explorer, the
  Rust DLL stays inactive, and the app drives the C++ helper through the same protocol. To run the Rust DLL, Explorer
  must restart without the C++ helper.
- The app stops injecting after Explorer restarts twice within 60 s of an injection.

## Common changes

**New setting.** Add the field to `Settings` and `Settings::from_document` in `settings.rs`, with the same default and
clamp as `Program.cs` (`Settings.Parse`). Add a test next to the existing ones. Do not change how unknown fields are
kept.

**New Windows API.** Add the name to `crates/gen/app.txt` (or `tap.txt`), run `cargo run -p gen`, commit the
regenerated `bindings.rs`. For XAML types in `tap.txt`, list only the members you use (`Type::{Member}`); the full type
set makes the file 35k lines. CI fails if the committed bindings differ from the generator output.

windows-bindgen 0.101 limits in `tap`: generated event helpers (`button.PointerEntered(..)`) do not compile when the
delegate lives in another module, and filtered classes have no `new()`. Subscribe with `AddHandler` and a boxed
delegate (see `AgileHandler` in `xaml.rs`), and activate with `windows_core::factory` (see `motion.rs`).

**New message to the DLL.** Add the id to `proto`, handle it in `xaml.rs::on_message`, send it from `engine.rs` with
dedupe. The C++ helper ignores unknown messages, so check the reply where it matters.

**Porting a C# feature.** Read the C# code first and port behaviour, not structure. Keep the C# comments' reasons.
Event-drive anything that polls in C#.

## Build and test

```powershell
cd rust
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace; cargo test --workspace     # the smoke test loads the built DLL
cargo build --release                               # target\x86_64-pc-windows-msvc\release\
dotnet test ..\tests\winBar.Tests.csproj -c Release  # includes the Rust/C# settings round trip
```

Changed what `Store::save` writes? Regenerate the fixtures: set `WINBAR_BLESS_FIXTURES=1`, run `dotnet test` first, then
`cargo test`, then unset it and run both again.

## Live test on the user's PC

Ask the user before each live test. It changes their taskbar.

1. Stop the running build cleanly: `& <running exe> --exit`. Never `Stop-Process` it without asking (that skips the
   taskbar restore).
2. Back up: `Copy-Item $env:APPDATA\TaskbarTweaker\settings.json settings.json.bak`.
3. Copy `TaskbarTweaker.exe` and `TaskbarTap.dll` from `target\...\release` to a separate folder and run that copy
   with `--tray` (a running exe locks the build output).
4. Change settings only while winBar is stopped. In Windows PowerShell 5.1, do not pass JSON as a command-line argument
   to another program: it strips the quotes. Write it to a file.
5. Afterwards: `--exit` the Rust build, restore `settings.json.bak`, start the user's normal build again with `--tray`.

Explorer restarts (needed to test the Rust DLL) close all File Explorer windows. Ask every time.

Measure with `..\bench\measure.ps1 -Label <name> -Seconds 600` and keep the PC idle. Results go to
`..\bench\results.jsonl`; summarise them in `..\bench\results.md`. Never write user paths or names into results.

## Releases

Both updaters install the newest **non-prerelease** GitHub release that has an asset named `TaskbarTweaker.zip` with
exactly `TaskbarTweaker.exe` and `TaskbarTap.dll`, exe FileVersion `x.y.z.0` equal to the tag.

The switch happened with **v1.17.0**: the Rust build is the shipped app, and C# installs update to it. For a release,
bump `version` in `Cargo.toml` (and `TaskbarTweaker.csproj`, so both builds agree), run `.\release.ps1 -Final`, and
create the GitHub release `vX.Y.Z` (not a pre-release) with that ZIP. New releases only when the user asks.

At the switch the user chose to release before these checks were done: the handover from a running Rust winBar to a
staged Rust update (first possible with the release after v1.17.0), the Holm install, 100 % scaling, multi-monitor and
a 10-minute idle run. Watch the first update round.

### Release switch (done, kept for reference)

1. Live test on the user's PC (ask first: Explorer restarts): every page of the settings window at 100 % and 150 %+
   scaling, the Rust DLL in Explorer, Alt reveal, context style, multi-monitor, a 10-minute idle CPU run
   (`bench\measure.ps1`), and one update round: stage a newer test release, then start winBar from the tray.
2. Bump `version` in `Cargo.toml` (and `TaskbarTweaker.csproj`, so both builds agree) above the latest release.
3. `.\release.ps1 -Final`, then create the GitHub release `vX.Y.Z` (not a pre-release) with that ZIP. GitHub computes
   the digest the updaters check.
4. Update this file and the root `AGENTS.md`: the Rust build is the shipped app; keep the C# build buildable until
   one release has gone out without problems.

## Parity

All phases are ported; what remains is the release switch above and the live checks below.

Core shortcut: the Rust DLL shows and hides tray parts (clock, Quick Settings, tray icons, language) at once; the C++
helper fades and slides them (`ApplyTrayVisibility`, 115 ms out, 180 ms in, with a generation counter). Port it with a
`CompositionScopedBatch` that sets the final visibility when it completes.

Also still open for the core: the Rust DLL has not run inside Explorer yet; Alt reveal, context style, multi-monitor,
a 10-minute idle CPU run of the Rust build, and all of phase 2 (hover, entrance, edge handle, fullscreen reveal,
wheel cycle, autostart; in the Rust DLL also whether XAML accepts the boxed `AddHandler` delegate), all of phase 3 and all
of phase 4 (surfaces, DPI placement, media events) are not verified live. Phase 4 shortcuts: no capsule tooltips, no cover art,
no seek drag, no Samsung power entry (see `../bench/results.md`). All of phase 5 is not verified live either (folder
tiles and their hit area, hover and click opening, drag-to-folder drops, popup placement and icons). Phase 5 shortcuts:
no search box (folders grow instead of scrolling), no drag in or out of an open folder ("Remove from folder" is on the
right-click menu), the window overview is a menu of window titles, packaged apps count as running only through their
launch path, and `--folders` needs a running Rust winBar. Phase 6 is not verified live (rule timing, monitor connect,
workspace placement on mixed DPI). Phase 6 shortcuts: window pairs are chosen from two menus, and the display is the
one under the pointer. Phase 7 was checked live on one 2880 × 1800 display at 200 % scaling with the Rust DLL: all 14 pages render,
a style change reaches the taskbar, the right area appears with a nearby pointer, idle with the window open is about
60 ms CPU per minute and 4.6 MB private memory. Not verified: other scalings, screen reader names, keyboard order.
Phase 7 look: native controls painted in the C# palette (`ui.rs`: navy sidebar with logo and icons, white section
cards, custom-drawn switches and buttons, colored title bar), so keyboard and screen readers still see standard
controls. Phase 7 shortcuts: no hover fades or switch animation, native dropdowns, a flat logo color instead of the
gradient, no theme preview cards; no "remember
app colors" editor, one-click cleanup profile, Holm section, unpin-all or entrance preview; app folder members are
edited on the taskbar (drag, right-click), not in a picker; scene rules offer scene, days and times (no monitor or app
conditions); time zones show their Windows ids; reset keeps language and shortcuts instead of asking per group.
Phase 8 is verified against the real latest release (download, digest, unpack, version: the ignored test
`stages_the_latest_github_release`) and the manual check reports "Up to date" live. Untested: the handover from a
running winBar to a staged copy (needs a newer release) and the Holm install.
