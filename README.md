# winBar — a lightweight Windows 11 taskbar customizer

[![Build](https://github.com/diffsource/winBar/actions/workflows/build.yml/badge.svg)](https://github.com/diffsource/winBar/actions/workflows/build.yml) [![Latest release](https://img.shields.io/github/v/release/diffsource/winBar?label=release)](https://github.com/diffsource/winBar/releases/latest)

**Make the Windows 11 taskbar feel quieter.** winBar is a lightweight taskbar customizer with glass themes, taskbar app folders, one-click window workspaces, per-monitor layouts, a focus lens, an on-demand system tray, and a styled clock. Pearl follows a light Windows desktop, while Clarity stays legible over bright windows without giving up a clear look on dark backgrounds. It runs locally, with no account or telemetry.

[Download the latest release](https://github.com/diffsource/winBar/releases/latest/download/TaskbarTweaker.zip) · [See all releases](https://github.com/diffsource/winBar/releases) · [Report an issue](https://github.com/diffsource/winBar/issues)

![Six winBar taskbar themes for Windows 11: Pearl, Glass, Glacier, Ink, Adaptive, and Clarity](docs/themes.png)

## Get started

1. Download [TaskbarTweaker.zip](https://github.com/diffsource/winBar/releases/latest/download/TaskbarTweaker.zip) and extract it completely.
2. Run `TaskbarTweaker.exe`. Keep `TaskbarTap.dll` next to it. The native Rust build does not need the .NET runtime.

A short welcome tour appears on first use. To reopen settings later, **hold Alt and move your pointer onto the taskbar**, press **Ctrl + Alt + S**, or use the **winBar tray icon**. Closing Settings leaves winBar running. Choose **Exit** from the tray icon menu to stop it and restore the taskbar.

Settings open in **English** on new installations. In **Settings → Behavior → Language**, choose **Deutsch**, **Schwiizerdütsch**, **简体中文** (Simplified Chinese), or **Same as Windows**. The Windows option follows German and Simplified Chinese UI languages and falls back to English for other languages.

### Settings you can scan

The native settings window groups pages under **Look and feel**, **Taskbar**, **Layouts**, and **System**. Search the sidebar for a feature or setting name, then open the matching page. Select the small **i** beside a complex choice for an explanation. Changes apply immediately; sliders also work with the arrow keys.

![winBar Settings with grouped navigation, Edge Islands preview, and dark controls](docs/settings.png)

### If winBar does not start

- **"Entry Point Not Found"** naming `PowerGetUserConfiguredACPowerMode` or a similar function: versions 1.17.0 to 1.19.0 need a Windows function that some versions lack. Use a newer release.
- **"Windows protected your PC"**: the EXE is not code-signed, so SmartScreen warns about it. If you downloaded it from this repository's releases, choose **More info → Run anyway**. Smart App Control can block unsigned apps completely and has no exception for a single app.
- Extract the ZIP first. Starting the EXE from inside the ZIP leaves `TaskbarTap.dll` behind.

## What you can customize

| Feature | What it does |
| --- | --- |
| **Glass themes** | Choose Pearl, Glass, Glacier, Ink, Adaptive, or Clarity. Follow Windows light/dark mode, fine-tune color and opacity, sample a tint from each display's wallpaper or the active app icon, or share a visual-only theme as JSON. |
| **Edge Islands shape** | Choose **Settings → Appearance → Taskbar shape → Edge Islands** for opaque black islands shaped to meet the screen edge. A detached Start button gets its own compact island. Switch back to **Standard taskbar** to use your saved theme colors again. |
| **Search and Start on your terms** | Under **Settings → Taskbar items**, show Search only with Alt. With Edge Islands, Alt opens a separate Search and Task View pill above the app row; Search launches Windows Search, and Task View follows its Windows switch. Standard shape still reveals Windows' native Search control. Under **Appearance**, optionally match the Start logo to the taskbar: white on Edge Islands, contrast-aware on tinted styles, and Windows' original icon when the backdrop is fully transparent. |
| **App folders** | Drag one taskbar app onto another to create a folder. Search and scroll inside larger folders, drag an app back onto the taskbar, and optionally open live window previews. Drop one folder tile onto another to merge them. Alt reveals the original taskbar buttons. Choose Favorites, Running only, or Mixed, plus a running-app mark and optional keyboard shortcut. Up to four folders are supported. |
| **Icon hover motion** | Open **Settings → Animations** and pick Off, Magnify, Lift, or Quick pop. The compositor animates only while you hover an app icon, and follows Windows reduced-motion settings. |
| **Taskbar entrance** | Open **Settings → Animations** and choose Windows default, Rise, Fade, or Glide and fade. The speed control changes winBar's effect duration; Windows controls its own auto-hide slide. Reduced-motion settings are respected. |
| **Window workspaces** | Save selected apps and their visible window positions. Restore the arrangement from Settings, the tray menu, or your own pinned taskbar shortcut. Optionally restore a workspace when an external monitor connects. |
| **Per-monitor layouts** | Give each connected display its own appearance, clock, right-side visibility, pinned-app behavior, and selection of app stacks. |
| **Focus lens** | Keep the active app prominent and reveal other running app buttons with Alt. Pinned favorites remain within reach. |
| **Focus sessions** | Choose 25, 50, or 90 minutes to quiet the system area and keep the active app prominent. The view restores automatically when time is up, and Alt can still reveal hidden apps. |
| **Quick actions** | Hold Alt over the taskbar for a compact Settings, Focus, Power, Sound, Microphone and Workspaces capsule. Scroll over the volume segment to change output volume in 5% steps. The mic dot shows its current mute state; click to toggle it. The workspace button restores a saved layout or opens workspace management. Audio is queried only while the capsule is visible. |
| **Window cycling** | Optional mouse wheel gesture over a desktop app icon switches between that app's open windows. Window discovery runs only when you scroll. |
| **Auto-hide edge indicator** | Choose a small accent cue or a centered home indicator when the Windows taskbar is hidden. Both let pointer input reach the screen edge and stay out of fullscreen apps. |
| **Folder window overview** | Choose whether an app tile switches to its recent window or opens live Windows previews for its open windows. |
| **Window pairs** | Choose two open windows in Layouts and place them side by side on any display. Undo restores their previous positions; there is no background window watcher. |
| **Right side on demand** | Set clock, Quick Settings, tray icons, and language indicator independently to **Always**, **Alt or nearby pointer**, **Only with Alt**, or **Off**. Alt-only items hide again after you leave the tray. |
| **Clock and media** | Show a styled clock with a hover card for up to three remote time zones and battery status. An optional slim media line opens a compact player with playback and click-to-seek controls. |
| **Folder shelf** | Open up to 20 selected folders from a compact popup with **Ctrl + Alt + O**, the tray menu, or your own pinned taskbar button. |
| **Scenes** | Save taskbar arrangements and switch manually or with day and time rules. Work and Personal profiles remain available. |
| **Keyboard shortcuts** | Change the shortcuts for Settings, the folder shelf, presentation mode, and Work/Personal profiles under **Settings → Actions**. |
| **Power mode** | Choose Windows efficiency, balanced, or performance from the winBar tray menu. |
| **Presentation mode** | Hide the right side and selected private app buttons with **Ctrl + Alt + P** while sharing your screen. |
| **Hide app buttons** | Choose running programs or EXE files whose taskbar buttons should be hidden. The apps keep running; remove them from the hidden list to restore their buttons. |
| **Automatic updates** | Check stable GitHub releases in the background, verify the download, and use the new version on the next normal launch. No forced restart. |
| **Full configuration backup** | Export winBar's settings file from **Settings → Updates → Configuration**, then import it on another PC or restore it later. Import makes a separate backup of the current settings first. Windows' own taskbar switches stay with Windows. |
| **Settings in your language** | Configure appearance, animations, apps, the right area, profiles, and updates in English, German, Swiss German, or Simplified Chinese. Switch languages without restarting. |

You can also set taskbar alignment, grouping, auto-hide, Search, Widgets, Copilot, Chat/Teams, the desktop corner, and other Windows taskbar options. Some Windows settings need an Explorer restart before they appear.

### App stacks in action

Drag one taskbar icon to the center of another, pause briefly, then release to create a folder. A quick move between icons still uses Windows' normal reorder gesture. The icon you drop onto becomes the folder's anchor. Drag one folder tile onto another to merge their apps; a merge that would exceed 12 apps does nothing. Open a folder tile by hover or click. **Settings → App folders** lets you change its content mode: **Favorites** keeps every selected app ready to launch, **Running apps** shows selected apps only while open, and **Mixed** puts open apps first. You can also choose a running-app mark and **Ctrl + Alt + F1–F12** shortcut. Small folders open as a compact pill; larger folders use a scrollable icon grid with search. Drag an app from the folder onto the taskbar to take it out; if Windows auto-hide is active, drop it at that taskbar's screen edge. A closed favorite starts so it has a taskbar button. Right-click an app to remove it without launching it; removing one from a two-app folder dissolves that folder. With **Window overview** selected, clicking an app with several windows opens live previews. Hold Alt to reveal the native taskbar buttons while the folder is still intact.

### Useful shortcuts

| Keys | Action |
| --- | --- |
| **Alt** while moving onto the taskbar | Reveal the settings button and on-demand elements |
| **Ctrl + Alt + S** | Open winBar Settings, even if the taskbar is hidden |
| **Ctrl + Alt + 1 / 2** | Apply the saved Work / Personal profile |
| **Ctrl + Alt + O** | Open the folder shelf |
| **Ctrl + Alt + P** | Toggle presentation mode |
| **Win + A / Win + N** | Open Windows Quick Settings / notifications directly |

Change the default winBar shortcuts under **Settings → Actions → Keyboard shortcuts**.

## A few practical details

- **Windows 11 x64** is the target. The Explorer helper uses Windows 11 XAML internals, so a Windows update may temporarily break some effects. If a new version changes the helper, restart Explorer when convenient to load the new DLL.
- **Acrylic and blur:** Choose **Glass** or select **Acrylic** under Appearance for the normal taskbar. **Blur** uses a lightly tinted backdrop; **Acrylic** uses a stronger frosted tint. Both respond to the opacity slider on Windows 11 through the Explorer helper. The separate maximized-window style applies only while an app is maximized. Switching from a fully transparent color to Acrylic starts with a visible tint; dragging opacity to 0% keeps the effect nearly transparent. Settings use a native matte dark surface with no web runtime.
- **Edge Islands shape:** This optional silhouette keeps the native app buttons and their click targets. Its black surface is separate from the color and opacity controls for the standard shape. Saved profiles, scenes, full configuration backups, and shared design files can carry the selection.
- **Clarity theme:** Its contrast decision samples five screen pixels just above each taskbar at most once every two seconds. It does not scan the whole screen, and it needs no background service. The automatic tint is intentional; select another theme for manual color and opacity.
- **Automatic light/dark themes:** winBar reads the Windows system theme when it changes. Pearl and Glass are the initial light and dark choices; you can choose other built-in themes for either mode. Selecting a theme or changing its color manually turns off automatic switching. App-icon tint sampling runs only when the foreground app changes.
- **Wallpaper tint:** winBar asks Windows for the wallpaper assigned to each display and reduces each image to a 12×12 color sample. It caches the result until Windows reports a desktop change; a display without a readable image keeps the existing tint. There is no wallpaper scan in the idle loop.
- The shipped Rust app supports English, German, Swiss German, and Simplified Chinese in Settings, the welcome tour, tray menus, and built-in dialogs. **Same as Windows** detects German and Simplified Chinese and otherwise uses English. Names you create for stacks, scenes, and workspaces stay as you wrote them.
- **App stacks and on-demand pinned apps** use Windows 11 XAML internals and are experimental. New stacks use the taskbar's app IDs, including for running apps. Existing position-based stacks remain readable until you choose apps for them in the editor. Stacks take precedence over the older pinned-app reveal option.
- **Fullscreen taskbar reveal:** If a borderless maximized app covers the last pixel of an auto-hidden taskbar, hold the pointer at that screen edge briefly. winBar corrects Explorer's fullscreen classification for that window and restores the taskbar above it without switching focus; regular maximized windows use Windows' normal reveal.
- **Icon hover motion** also uses the Explorer helper. After updating from an older release, restart Explorer when convenient so it loads the new helper. Off is the default.
- **Folder contents** use Windows' AppsFolder icons when available and show app initials as a fallback. Older position-based stacks retain their live DWM window previews. Taskbar app discovery runs when you open the editor or finish a drag; it does not scan in the background.
- **Window workspaces** launch only apps you select. They save window titles, EXE paths, and positions in local settings, then make a bounded window search after you click Restore or when an explicitly enabled external-monitor rule fires. They do not close other windows; apps that block external positioning may need manual adjustment. A pinned workspace button is a Windows shortcut created by winBar and pinned by you through Explorer.
- **Per-monitor layouts** use Windows display device names such as `\\.\DISPLAY1`. A changed dock or display arrangement may require you to choose the display again. If winBar cannot identify an Explorer element's taskbar unambiguously, that element keeps the global setting.
- **Folder shelf taskbar button:** In Settings, add folders and choose **Create taskbar shortcut**. winBar creates a Start-menu shortcut and shows it in Explorer so you can pin it to the Windows taskbar. Clicking the pinned shortcut opens the folder shelf near that position; its small helper process exits when you close the popup. Windows controls where the pinned button appears.
- **Auto compact** estimates crowding from taskbar width, configured stacks, and running windows. It does not rearrange your Windows pins.
- **Hiding an app** affects its running taskbar buttons by full EXE path. It does not unpin the app, and some programs manage their own buttons.
- **Individual tray app icons** still follow Windows Taskbar Settings. winBar controls the clock, Quick Settings cluster, app-icon area, and language indicator as groups; Windows does not expose the Wi-Fi, volume, and battery icons there as separate controls.
- **The clock** sits over the Windows clock and lets clicks reach Windows. It scales with each monitor's display setting and stays hidden while an auto-hidden taskbar is offscreen or during full-screen use. World times and battery information appear only on hover; remaining battery time depends on what Windows reports.
- **Power modes** use the Windows 11 power-mode API, which is separate from the active power plan. If your Windows version lacks it, only this menu does not work. Vendor-specific thermal and performance modes remain in the manufacturer's tools.
- **Sound and mic quick actions** use the current Windows default audio endpoints. The capsule does not poll audio while hidden. A device's own hardware mute switch can still take priority over software mute.
- **Presentation mode** changes taskbar visibility only. It does not hide open windows or replace your screen-sharing app's privacy controls.
- **Scenes** apply one taskbar arrangement at a time. Automatic rules currently use days and local time windows. The music line and folder shelf are optional and do no media or folder work while disabled.
- **Automatic updates** download from this repository's stable GitHub Releases. They are enabled by default and can be switched off in Settings. The first release with this feature is v1.0.2; earlier versions need one manual update. A staged update starts next time you launch winBar, so the current session is uninterrupted.
- **Holm Local notch (optional)** — **Settings → Updates → Holm notch** connects to [mschr703's Holm Local fork](https://github.com/mschr703/Holm), an Apache-2.0 fork of [Holm](https://github.com/ademerci/Holm). When you choose **Install Holm**, winBar looks only for a stable release from that fork containing `Holm-win-x64.zip`, verifies GitHub's SHA-256 digest, checks the package paths and executable version, then installs `Holm.exe` with its license and dependency notices to `%LocalAppData%\Programs\Holm`. If the fork has no matching release, installation stays unavailable; winBar never substitutes an upstream download. Use **Check for update…** here for later releases. The executable retains its download mark; Windows security controls can warn about or block unsigned builds. To remove it, quit Holm and delete its folder and Start menu shortcut.
- **Spotlite search (optional)** — Go to **Settings → Updates → Spotlite search** and choose **Install Spotlite…**. Once you confirm, winBar downloads [Spotlite](https://github.com/diffsource/spotlite), checks the SHA-256 checksum, product name and version, and installs it to `%LocalAppData%\Programs\Spotlite`. Press **Alt + Space** to search for apps, files and folders. Spotlite runs separately and can update itself. To update it through winBar, quit Spotlite from its tray icon first and choose **Check for update…** in the same section.
- Settings are stored in `%AppData%\TaskbarTweaker\settings.json`. A full configuration export includes app and folder paths, profiles, scenes, and workspaces, so review it before sharing. A theme export contains appearance values only. Importing a full configuration creates a dated backup of the previous settings file.

## Build from source

You need the Rust toolchain from `rust/rust-toolchain.toml`, MSVC x64, and the Windows SDK. From the `rust` directory:

```powershell
cd rust
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace
cargo build --release --workspace
```

The two release files are in `rust/target/x86_64-pc-windows-msvc/release/`. Distribute `TaskbarTweaker.exe` together with `TaskbarTap.dll`; the [Windows build workflow](https://github.com/diffsource/winBar/actions/workflows/build.yml) publishes the pair as an artifact.

## How it works

winBar uses Windows taskbar settings and `SetWindowCompositionAttribute` for appearance. A small native DLL runs inside Explorer to adjust the Windows 11 taskbar's XAML layer. Selected running app buttons use `ITaskbarList`. The Alt interaction is checked every 100 ms; heavier window checks run less often. Media uses Windows playback events, scene rules are evaluated at time or display changes, and the folder shelf scans nothing in the background. Updates are checked every 12 hours. There is no background service or installer. The Explorer integration uses undocumented Windows interfaces and may be flagged by security software.

## Help shape winBar

Have a bug report or a focused idea for a cleaner taskbar? [Open an issue](https://github.com/diffsource/winBar/issues). If winBar is useful to you, starring the repository helps other Windows users find it.

## License

winBar is licensed under the [PolyForm Noncommercial License 1.0.0](LICENSE). You may use, copy, modify and share it for any noncommercial purpose, including personal use and use by charities, schools and public institutions. Selling winBar or modified versions, or using it for commercial purposes, is not permitted without separate permission. Keep the license and the `Required Notice` line from `LICENSE` with any copy you share.

Built by [diffsource](https://github.com/diffsource).
