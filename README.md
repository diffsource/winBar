# winBar — a lightweight Windows 11 taskbar customizer

[![Build](https://github.com/diffsource/winBar/actions/workflows/build.yml/badge.svg)](https://github.com/diffsource/winBar/actions/workflows/build.yml) [![Latest release](https://img.shields.io/github/v/release/diffsource/winBar?label=release)](https://github.com/diffsource/winBar/releases/latest)

**Make the Windows 11 taskbar feel quieter.** winBar is a lightweight taskbar customizer with glass themes, taskbar app folders, one-click window workspaces, per-monitor layouts, a focus lens, an on-demand system tray, and a styled clock. Pearl follows a light Windows desktop, while Clarity stays legible over bright windows without giving up a clear look on dark backgrounds. It runs locally, with no account or telemetry.

[Download the latest release](https://github.com/diffsource/winBar/releases/latest/download/TaskbarTweaker.zip) · [See all releases](https://github.com/diffsource/winBar/releases) · [Report an issue](https://github.com/diffsource/winBar/issues)

![Six winBar taskbar themes for Windows 11: Pearl, Glass, Glacier, Ink, Adaptive, and Clarity](docs/themes.png)

## Get started

1. Install the [.NET 10 Desktop Runtime for Windows x64](https://dotnet.microsoft.com/download/dotnet/10.0) if you do not already have it.
2. Download [TaskbarTweaker.zip](https://github.com/diffsource/winBar/releases/latest/download/TaskbarTweaker.zip) and extract it completely.
3. Run `TaskbarTweaker.exe`. Keep `TaskbarTap.dll` next to it.

A short welcome tour appears on first use. To reopen settings later, **hold Alt and move your pointer onto the taskbar**, press **Ctrl + Alt + S**, or use the **winBar tray icon**. Closing Settings leaves winBar running. Choose **Exit** from the tray icon menu to stop it and restore the taskbar.

Settings open in **English** on new installations. Use the language selector at the bottom of the sidebar for **Deutsch**, **Schwiizerdütsch** (Swiss German dialect) or **System**. System follows the Windows UI language when it is German or English and uses English for other languages.

### Settings you can scan

Each page has a small visual explanation: compare the normal and maximized taskbar, see what Alt reveals, or preview the clock and system area. Related controls sit together under short headings. For color and acrylic styles, click anywhere on the opacity bar and drag to change it; the arrow keys work too.

<img src="docs/settings.png" alt="winBar Windows 11 taskbar settings with Glass theme cards, normal and maximized taskbar previews, and a draggable opacity slider" width="760">

## What you can customize

| Feature | What it does |
| --- | --- |
| **Glass themes** | Choose Pearl, Glass, Glacier, Ink, Adaptive, or Clarity. Let winBar follow Windows light/dark mode, fine-tune color and opacity, sample a tint from each display's wallpaper or the active app icon, remember custom colors for selected apps, or share a visual-only theme as JSON. |
| **App folders** | Drag one taskbar app onto another to create a folder, or choose running and pinned apps in Settings. A tiny four-app tile takes the anchor's place. Drop one folder tile onto another to merge them. Open a compact pill or searchable grid on hover or click; drag an app back onto the visible taskbar or right-click it to remove it. Alt reveals the original taskbar buttons. Set each folder to Favorites, Running only, or Mixed; arrange its apps, color, running-app mark and optional keyboard shortcut. Up to four folders are supported. |
| **Icon hover motion** | Open **Settings → Animations** and pick Off, Magnify, Lift, or Quick pop. The compositor animates only while you hover an app icon, and follows Windows reduced-motion settings. |
| **Taskbar entrance** | Open **Settings → Animations** and choose Windows default, Rise, Fade, or Glide and fade. Drag the speed control and preview it even while the bar is hidden. winBar starts its visual effect with Windows' auto-hide reveal, so the two movements no longer play one after the other. The slider changes winBar's effect duration; Windows controls its own slide. Reduced-motion settings are respected. |
| **Window workspaces** | Save selected apps and their visible window positions. Restore the arrangement from Settings, the tray menu, or your own pinned taskbar shortcut. Optionally restore a workspace when an external monitor connects. |
| **Per-monitor layouts** | Give each connected display its own appearance, clock, right-side visibility, pinned-app behavior, and selection of app stacks. |
| **Focus lens** | Keep the active app prominent and reveal other running app buttons with Alt. Pinned favorites remain within reach. |
| **Focus sessions** | Choose 25, 50, or 90 minutes to quiet the system area and keep the active app prominent. The view restores automatically when time is up, and Alt can still reveal hidden apps. |
| **Quick actions** | Hold Alt over the taskbar for a compact Settings, Focus, Power, Sound, Microphone and Workspaces capsule. Scroll over the volume segment to change output volume in 5% steps. The mic dot shows its current mute state; click to toggle it. The workspace button restores a saved layout or opens workspace management. Audio is queried only while the capsule is visible. |
| **Window cycling** | Optional mouse wheel gesture over a desktop app icon switches between that app's open windows. Window discovery runs only when you scroll. |
| **Auto-hide edge handle** | An optional tiny, click-through cue shows where the hidden taskbar will appear. It stays out of fullscreen apps and adds no polling loop. |
| **Open with a folder app** | Open an app folder and drop one file onto a desktop app tile to launch that app with the file. |
| **Folder window overview** | Choose whether an app tile switches to its recent window or opens a live window overview with minimize, close, and always-on-top actions. |
| **Window pairs** | Choose two open windows in Layouts and place them side by side on any display. Undo restores their previous positions; there is no background window watcher. |
| **Right side on demand** | Set clock, Quick Settings, tray icons, and language indicator independently to **Always**, **Alt or nearby pointer**, **Only with Alt**, or **Off**. Tray items fade and glide softly when revealed; Alt-only items hide again about half a second after you leave the tray. |
| **Clean preset** | Hide Search, Widgets, Task View, badges, and tray clutter together. Click again to restore the previous values. |
| **Clock and media** | Show a styled clock with a hover card for up to three remote time zones and battery status. An optional slim media line opens a compact player with cover art, source switching, playback and seek controls. |
| **Folder shelf** | Open up to 20 selected folders from a compact popup with **Ctrl + Alt + O**, the tray menu, or your own pinned taskbar button. |
| **Scenes** | Save complete taskbar arrangements and switch manually, by monitor count, a specific connected display, a local time window, the active app, or fullscreen use. Existing Work/Personal profiles remain available. |
| **Keyboard shortcuts** | Change the shortcuts for Settings, the folder shelf, presentation mode, and Work/Personal profiles under **Settings → Help and maintenance**. |
| **Power mode** | Choose Windows efficiency, balanced, or performance from the winBar tray menu. On compatible Samsung laptops, open Samsung Settings from the same menu for the separate Samsung performance mode. |
| **Presentation mode** | Hide the right side and selected private app buttons with **Ctrl + Alt + P** while sharing your screen. |
| **Hide app buttons** | Choose running programs or EXE files whose taskbar buttons should be hidden. The apps keep running; remove them from the hidden list to restore their buttons. |
| **Automatic updates** | Check stable GitHub releases in the background, verify the download, and use the new version on the next normal launch. No forced restart. |
| **Illustrated settings** | Compare normal and Alt views, preview clock styles and display layouts, and drag the opacity bar from anywhere. Appearance, Taskbar, Clock, Apps, System area, Layouts, Help, and Updates each have their own page. Switch English, German, Swiss German, or system language without restarting. |

You can also set taskbar alignment, grouping, auto-hide, Search, Widgets, Copilot, Chat/Teams, the desktop corner, and other Windows taskbar options. Some Windows settings need an Explorer restart before they appear.

### App stacks in action

Drag one taskbar icon onto another, or open **Settings → Apps → App stacks** and choose running or pinned apps. No installation path or pin position is needed. The icon you drop onto becomes the folder anchor. Drag one folder tile onto another to merge their apps; the target folder keeps its color and order, and a merge that would exceed 12 apps does nothing. Open the folder tile by hover or click; five or more apps use a searchable, scrollable grid. Choose a color in the stack editor, or let the folder follow the current theme. Each folder has a **Folder contents** selector: **Favorites** keeps every selected app ready to launch, **Running apps** shows selected apps only while they are open, and **Mixed** puts open apps first and keeps closed favorites below them. Choose a dot, short pill, icon halo, or no mark for running apps in that folder; a slim underline marks the last launched app. These marks paint only while the folder is open. Reorder folder members in the editor, drag an app onto the visible taskbar to take it out, or right-click it to remove it. Dropping a closed, unpinned favorite opens it so its ordinary button appears. Removing an app from a two-app folder dissolves the folder and restores both ordinary taskbar buttons. You can also assign **Ctrl + Alt + F1–F12** to open a folder from the keyboard. Hold Alt to reveal the native taskbar buttons directly.

### Useful shortcuts

| Keys | Action |
| --- | --- |
| **Alt** while moving onto the taskbar | Reveal the settings button and on-demand elements |
| **Ctrl + Alt + S** | Open winBar Settings, even if the taskbar is hidden |
| **Ctrl + Alt + 1 / 2** | Apply the saved Work / Personal profile |
| **Ctrl + Alt + O** | Open the folder shelf |
| **Ctrl + Alt + P** | Toggle presentation mode |
| **Win + A / Win + N** | Open Windows Quick Settings / notifications directly |

The winBar shortcuts above are defaults; change them under **Settings → Help and maintenance → Keyboard shortcuts**.

## A few practical details

- **Windows 11 x64** is the target. The Explorer helper uses Windows 11 XAML internals, so a Windows update may temporarily break some effects. If a new version changes the helper, restart Explorer when convenient to load the new DLL.
- **Acrylic and blur:** Choose **Glass** or select **Acrylic** under Appearance for the normal taskbar. **Blur** uses a lightly tinted backdrop; **Acrylic** uses a stronger frosted tint. Both respond to the opacity slider on Windows 11 through the Explorer helper. The separate maximized-window style applies only while an app is maximized. Switching from a fully transparent color to Acrylic starts with a visible tint; dragging opacity to 0% keeps the effect nearly transparent. The Settings window requests Windows 11 Desktop Acrylic for its frame; the controls use a matching lightweight painted surface.
- **Clarity theme:** Its contrast decision samples five screen pixels just above each taskbar at most once every two seconds. It does not scan the whole screen, and it needs no background service. The automatic tint is intentional; select another theme for manual color and opacity.
- **Automatic light/dark themes:** winBar reads the Windows system theme when it changes. Pearl and Glass are the initial light and dark choices; you can choose other built-in themes for either mode. Selecting a theme or changing its color manually turns off automatic switching. The optional per-app color list reads an app's EXE path only when its foreground process changes.
- **Wallpaper tint:** winBar asks Windows for the wallpaper assigned to each display and reduces each image to a 12×12 color sample. It caches the result until Windows reports a desktop change; a display without a readable image keeps the existing tint. There is no wallpaper scan in the idle loop.
- Settings, the welcome tour, and built-in dialogs support English, German, and Swiss German. The **System** language option uses English as a fallback for other Windows UI languages. Names you create for stacks, scenes, and workspaces stay as you wrote them.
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
- **Power modes** use the Windows 11 power-mode API, which is separate from the active power plan. Samsung Settings manages its own thermal/performance modes; winBar detects its registered entry point but does not change Samsung's private mode directly. Other vendors keep their own hardware controls.
- **Sound and mic quick actions** use the current Windows default audio endpoints. The capsule does not poll audio while hidden. A device's own hardware mute switch can still take priority over software mute.
- **Presentation mode** changes taskbar visibility only. It does not hide open windows or replace your screen-sharing app's privacy controls.
- **Scenes** can react to the number of connected monitors or the Windows device name of a specific display; they apply one taskbar arrangement at a time. A display renamed or reconnected under another device name may need its rule updated. The music line and folder shelf are optional and do no media or folder work while disabled.
- **Automatic updates** download from this repository's stable GitHub Releases. They are enabled by default and can be switched off in Settings. The first release with this feature is v1.0.2; earlier versions need one manual update. A staged update starts next time you launch winBar, so the current session is uninterrupted.
- **Holm notch (optional):** **Settings → Help and maintenance → Holm notch** can install [Holm](https://github.com/ademerci/Holm), a separate MIT-licensed Dynamic Island-style notch by another developer. winBar downloads `Holm.exe` from Holm's latest stable GitHub release only when you click **Install Holm**, checks it against GitHub's SHA-256 checksum and the release version, installs it to `%LocalAppData%\Programs\Holm`, adds a Start menu shortcut and starts it. The file keeps its download mark, so Windows SmartScreen may ask before the first start. Holm updates itself after that; to remove it, quit Holm and delete that folder and the shortcut.
- Settings are stored in `%AppData%\TaskbarTweaker\settings.json`. Exported profiles and scenes can include full EXE paths; review them before sharing. Exported **themes** contain appearance values only.

## Build from source

You need the [.NET 10 SDK](https://dotnet.microsoft.com/download/dotnet/10.0) and Visual Studio with **Desktop development with C++** (MSVC x64). From the repository root:

```powershell
dotnet publish -c Release -o publish -p:PublishSingleFile=true --self-contained false
```

This builds `TaskbarTap.dll` from `tap/TaskbarTap.cpp`. Distribute `publish/TaskbarTweaker.exe` together with `publish/TaskbarTap.dll`. The [Windows build workflow](https://github.com/diffsource/winBar/actions/workflows/build.yml) also produces both files as an artifact.

## How it works

winBar uses Windows taskbar settings and `SetWindowCompositionAttribute` for appearance. A small native DLL runs inside Explorer to adjust the Windows 11 taskbar's XAML layer. Selected running app buttons use `ITaskbarList`. The Alt interaction is checked every 100 ms; heavier window checks run less often. Media uses Windows playback events, scene rules are evaluated at time or display changes, and the folder shelf scans nothing in the background. Updates are checked every 12 hours. There is no background service or installer. The Explorer integration uses undocumented Windows interfaces and may be flagged by security software.

## Help shape winBar

Have a bug report or a focused idea for a cleaner taskbar? [Open an issue](https://github.com/diffsource/winBar/issues). If winBar is useful to you, starring the repository helps other Windows users find it.

## License

winBar is licensed under the [PolyForm Noncommercial License 1.0.0](LICENSE). You may use, copy, modify and share it for any noncommercial purpose, including personal use and use by charities, schools and public institutions. Selling winBar or modified versions, or using it for commercial purposes, is not permitted without separate permission. Keep the license and the `Required Notice` line from `LICENSE` with any copy you share.

Built by [diffsource](https://github.com/diffsource).
