# STOP: history was rewritten on 2026-12-02. Re-sync before you commit or push

All branches and tags of this repository were force-pushed with new commit hashes (commit author
cleanup; file contents are unchanged). This applies to every clone made before that date, including
Maxim's and any agent working in it.

**Do not `git pull`, merge, rebase or push from an old clone.** That would bring the old commits back.

Check an existing clone. This prints a commit hash only if the clone still contains the old history:

```
git log --all --author=noreply@anthropic.com --oneline
```

Safest fix: keep the old folder aside and clone fresh.

```
git clone https://github.com/diffsource/winBar winBar-new
```

To carry over unpushed work, export it from the old folder as patches
(`git format-patch <last-old-pushed-commit>..<your-branch>`) and apply them in the new clone with
`git am`. Copy uncommitted changes over by hand. Do not delete the old folder or run
`git reset --hard` in it without asking your user first.

---

# Driving winBar from an AI agent

winBar (TaskbarTweaker.exe) is a Windows 11 taskbar customizer. It has no API: it reads
`%AppData%\TaskbarTweaker\settings.json` once at startup and rewrites it whenever its Settings UI changes.
To change what the user asks for, stop winBar, edit the JSON, start it again.

## Change a setting

```powershell
$exe  = "$PWD\rust\target\x86_64-pc-windows-msvc\release\TaskbarTweaker.exe"   # build first if missing, see below
$file = "$env:APPDATA\TaskbarTweaker\settings.json"
& $exe --exit | Out-Null                            # clean stop: restores the taskbar, waits up to 5 s
Copy-Item $file "$file.bak" -ErrorAction SilentlyContinue
$s = Get-Content $file -Raw | ConvertFrom-Json      # file may not exist yet: then start/exit once to create it, or write a new object
$s.Style = 4                                        # ...edit fields...
$s | ConvertTo-Json -Depth 20 | Set-Content $file -Encoding utf8
Start-Process $exe -ArgumentList --tray             # --tray = start hidden in the tray
```

Rules:
- Always run `--exit` before editing. A running instance overwrites the file on its next save.
- `--exit` only stops builds that include it (this repo). If `Get-Process TaskbarTweaker` still shows a process
  afterwards (e.g. an older release from Downloads), ask the user before `Stop-Process`: killing it skips the
  taskbar restore.
- Keep fields you do not touch. Out-of-range values are clamped on load; invalid JSON resets everything to defaults.
- Tell the user what you changed. Keep `settings.json.bak` so they can undo.

## Build

The only app and Explorer helper are the Rust projects in `rust/`. Keep the resulting
`TaskbarTweaker.exe` and `TaskbarTap.dll` together. The old C# app and C++ helper sources were
retired after Rust became the release build in v1.17.0. The Rust app has no .NET runtime dependency.

## Test

```powershell
python localization/check.py
cd rust
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace
cargo build --release --workspace
```
CI runs these checks on every push. Keep historical `tests/fixtures/*.json` files: the Rust
settings tests use them to verify compatibility with settings saved by older releases.

## Rust build (shipped since v1.17.0)

`rust/` holds the app and Explorer helper: taskbar styles, tray visibility, pinned hiding, themes and
`MonitorLayouts`, motion, hotkeys, hidden apps, profiles, the styled clock, the Alt capsule, the media rail, app folders
the folder shelf, scenes, scene rules and workspaces, with a native settings window, driven by the same
`settings.json`, with its own updater. It is the shipped app since v1.17.0. Read `rust/AGENTS.md` before changing
anything in `rust/`: architecture, DLL safety rules, live-test steps, release rules and the parity table. Releases:
`cd rust; .\release.ps1 -Final`, then a GitHub release `vX.Y.Z` with that `TaskbarTweaker.zip`.

```powershell
cd rust
cargo build --release          # target\x86_64-pc-windows-msvc\release\TaskbarTweaker.exe + TaskbarTap.dll
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace         # run `cargo build --workspace` first: the DLL smoke test loads the built DLL
```

- Needs the Rust toolchain from `rust/rust-toolchain.toml` and MSVC with the Windows SDK (`rc.exe` for the icon
  and version resource).
- Windows API bindings are generated. To use a new API, add its name to `rust/crates/gen/app.txt` or `tap.txt`
  and run `cargo run -p gen`; commit the regenerated `bindings.rs`. CI fails when they are out of date.
- Only one winBar runs at a time. `--exit` stops it cleanly.
- The Rust DLL (`TaskbarTweakerTapR2`) stays inactive in an Explorer that still has an R1 or older C++ DLL loaded.
  To test the Rust DLL in that situation, Explorer must restart, which closes File Explorer windows: ask the user first.
- `bench\measure.ps1` records memory and CPU of the running build and Explorer to `bench\results.jsonl`.

## settings.json fields

Integers unless noted. Defaults in brackets.

| Field | Meaning |
| --- | --- |
| `Style` [0] | Normal taskbar look: 0 Windows default, 1 fully transparent, 2 tinted color, 3 Blur, 4 Acrylic, 5 contrast-adaptive (Clarity) |
| `DockShape` [0] | Taskbar silhouette: 0 standard, 1 Edge Islands with opaque black islands around the visible controls; a detached Start button gets its own island. Independent of `Style`; switching back restores the saved color and opacity settings. Profiles, scenes and full-config export include it. |
| `MatchStartLogo` (bool) [false] | Use a taskbar-contrast Start logo; white on Edge Islands. The native Start button input and accessibility remain intact. Profiles and scenes include it. |
| `Color` [0x40000000] | Tint as a signed 32-bit ARGB int; the alpha byte is the opacity. Used by styles 2, 3, 4. Example `0xA02A405A` is `-1607843750` |
| `ContextStyle` (bool) [false] | Use `MaximizedStyle` while a window is maximized |
| `MaximizedStyle` [2] | Same values as `Style` |
| `AutoContrast` (bool) | Adapt the tint to the Windows accent and light/dark mode |
| `WallpaperAccent` (bool) | Read and cache a calm tint from the wallpaper assigned to each connected monitor; falls back to `Color` when unavailable |
| `AppAccent` (bool) | Sample a subtle tint from the active app icon |
| `AppAccentColors` (object) | Optional remembered RGB tint (integer) by fully qualified EXE path; sampled only when the foreground process changes |
| `FollowWindowsTheme` (bool), `LightThemeId` / `DarkThemeId` (strings) | Apply a selected built-in theme when Windows changes its system light/dark mode |
| `HideTaskbar` (bool) | Hide the taskbar completely |
| `ClockLayout` [0] | Styled clock: 0 off, 1 time, 2 time and date |
| `ClockOnPrimaryOnly` (bool) | Styled clock only on the primary monitor |
| `SecondaryTimeZoneId` (string/null) | Windows time zone id shown on clock hover, e.g. `"Pacific Standard Time"` |
| `WorldTimeZoneIds` (string[]) | Up to two additional Windows time zone IDs on the clock hover card; empty slots are allowed |
| `ShowMediaRail` (bool) | Slim media progress line with controls on hover |
| `RightModes` (int[4]) | Clock, Quick Settings, tray icons, language indicator. Each: 0 always, 1 Alt or nearby pointer, 2 off, 3 only with Alt |
| `HidePinnedUntilAlt` (bool) | Hide pinned apps until Alt is held |
| `SearchOnlyWithAlt` (bool) [false] | Collapse native Search until Alt is held in Standard shape. Edge Islands keeps it and native Task View collapsed and opens a separate Search/Task View launcher above the taskbar while Alt is held, so Explorer never crowds Start and the app row. Profiles, scenes and full-config export include it. |
| `EdgeHandle` (bool) [false] | Click-through cue at the screen edge while Windows auto-hide hides a horizontal taskbar |
| `EdgeHandleStyle` [0] | Edge cue style: 0 accent line, 1 centered home indicator; requires `EdgeHandle` and Windows auto-hide |
| `KeepPinnedCount` [0] | 0-5 pinned favorites that stay visible when the above is on |
| `WheelCycleWindows` (bool) [false] | Scroll over a desktop app icon to cycle its open windows; window discovery happens only on a wheel notch |
| `FocusLens` (bool) | Show only the active app; reveal other running apps with Alt |
| `HoverAnimation` [0] | Icon hover: 0 off, 1 magnify, 2 lift, 3 quick pop |
| `EntranceAnimation` [0] | Auto-hide reveal: 0 Windows default, 1 rise, 2 fade, 3 glide and fade |
| `EntranceDurationMs` [200] | Duration of winBar's visual entrance in milliseconds, clamped to 80–450; Windows controls its own auto-hide slide |
| `AppStacks` (object) | Up to four groups. New groups store `Members` with taskbar `AppId`, display `Name`, and optional safe `LaunchPath`; `Start`/`Count` remain only for older positional groups. The first member anchors the folder. `FolderColor` is a nullable opaque ARGB int; null follows the theme. `ContentMode` is 0 for all selected favorites, 1 for selected apps only while running, or 2 for running first and closed favorites below. `AppClickMode` is 0 for most recent window or 1 for window overview. `RunningMarkStyle` is 0 dot, 1 pill, 2 halo or 3 none, drawn only in the open folder. `OpenOnClick` selects click rather than hover. `ShortcutFunctionKey` is 0 (off) or F1–F12 with Ctrl+Alt; `LastUsedAppId` marks the last launched member. Do not write host executables such as `ApplicationFrameHost.exe` as launch paths. |
| `HiddenPrograms` (string[]) | Full EXE paths whose taskbar buttons are hidden |
| `PresentationHiddenPrograms` (string[]) | Full EXE paths hidden only in presentation mode (Ctrl+Alt+P) |
| `FolderStackPaths` (string[]) | Up to 20 folders for the folder shelf (Ctrl+Alt+O) |
| `Shortcuts` (object) | Five winBar actions. Each `HotkeyChord` stores `Modifiers` (3 Ctrl+Alt, 5 Ctrl+Shift, 6 Alt+Shift) and `Key` (A–Z, 0–9, F1–F12); combinations must be unique, and Ctrl+Alt+F1–F12 are reserved for app folders. An invalid set resets all five to defaults. See `rust/crates/app/src/settings.rs`. |
| `AutoUpdates` (bool) [true] | Background updates from GitHub releases |
| `Language` (string) | `"English"`, `"Deutsch"`, `"Schwiizerdütsch"`, `"简体中文"` or `"System"`; System follows German and Simplified Chinese Windows languages, otherwise English |
| `WelcomeSeen` (bool) | Set true to skip the welcome tour |

Ready-made themes set `Style`, `Color`, `AutoContrast`, `ContextStyle`, `MaximizedStyle` together. Also set `AppAccent` to false.
Shared design files use Version 1 for the standard shape and Version 2 with `DockShape` for Edge Islands. Existing Version 1 files remain readable.

| Theme | Style | Color (hex / int) | AutoContrast | ContextStyle | MaximizedStyle |
| --- | --- | --- | --- | --- | --- |
| Glass | 4 | `A02A405A` / -1607843750 | false | true | 2 |
| Glacier | 3 | `B05D7895` / -1336051563 | false | true | 2 |
| Ink | 2 | `E8172435` / -401136587 | false | false | 2 |
| Adaptive | 3 | `A02A405A` / -1607843750 | true | true | 2 |
| Clarity | 5 | `241C3047` / 605827143 | false | false | 2 |

Complex objects: for `AppStacks`, `Scenes`, `SceneRules`, `Workspaces`, `MonitorLayouts` and `Profiles`, read
`rust/crates/app/src/settings.rs` before editing. For window positions, prefer to let the user capture them in the UI.

## Windows taskbar options (registry, not settings.json)

winBar's Taskbar page writes these HKCU DWORDs directly. `Adv` = `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced`.

| Value | Key | Meaning |
| --- | --- | --- |
| `TaskbarAl` | Adv | Alignment: 0 left, 1 center |
| `SearchboxTaskbarMode` | `HKCU\Software\Microsoft\Windows\CurrentVersion\Search` | 0 hidden, 1 icon, 2 box, 3 button |
| `TaskbarGlomLevel` | Adv | 0 always combine, 1 when full, 2 never |
| `ShowTaskViewButton`, `TaskbarDa` (Widgets), `ShowCopilotButton`, `TaskbarMn` (Chat), `TaskbarBadges`, `TaskbarFlashing`, `ShowSecondsInSystemClock`, `TaskbarSd` (show-desktop corner), `MMTaskbarEnabled` (all monitors) | Adv | 0 off, 1 on |
| `TaskbarEndTask` | Adv`\TaskbarDeveloperSettings` | "End task" in the right-click menu: 0/1 |

```powershell
reg add "HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced" /v TaskbarAl /t REG_DWORD /d 0 /f
```
Some values need an Explorer restart to show. Ask the user before restarting Explorer: it closes all File Explorer windows.
