# Accepted feature checklist

This tracks the large set of ideas accepted for winBar. “In branch” means code exists on the feature branch; it does not mean the feature has shipped. “Partial” names the missing behavior. Explorer-facing changes still need local interaction testing before release.

| # | Idea | Status |
| --- | --- | --- |
| 01 | Dynamic dock width | Planned; needs a reliable XAML measurement and click-safe layout. |
| 02 | Two glass islands | Planned; native taskbar background split needs multi-monitor testing. |
| 03 | Individual margins per monitor | Planned with the island layout. |
| 04 | Density presets | Planned with the island layout. |
| 05 | Width breakpoints | Planned with the island layout. |
| 06 | Active-monitor contents | Partial; per-monitor layouts already select appearance, tray groups, pinned behavior and app folders. |
| 07 | Auto-hide edge handle | In branch, opt-in. A click-through cue appears only while Windows auto-hide has hidden a horizontal taskbar; no new timer runs. Native interaction still needs testing. |
| 08 | Top or side dock | Planned; Windows taskbar positioning needs a safe fallback. |
| 09 | Reorder folder apps | In branch; drag and up/down controls in the folder editor. |
| 10 | Merge and split folders | In branch; taskbar drag adds apps to a folder, and right-clicking an app in the open folder removes it. Removing from a two-app folder restores both native buttons. Folder-to-folder merge remains planned. |
| 11 | Running indicators in folders | In branch. |
| 12 | Folder open behavior | In branch; per-folder hover or click. |
| 13 | Folder search | In branch for five or more apps. |
| 14 | Drop a file on a folder and choose an app | In branch for desktop EXE apps: open the folder and drop one file onto the desired app tile. Taskbar drag-to-open still needs native interaction testing. |
| 15 | Folder shortcut | In branch; optional Ctrl + Alt + F1–F12. |
| 16 | Recent app mark in a folder | In branch. |
| 17 | Wheel over an icon to cycle windows | In branch, opt-in for desktop apps with two or more windows; Explorer sends only wheel events and winBar discovers windows on demand. Native interaction still needs testing. |
| 18 | Preview actions | In branch for desktop apps: choose Window overview as the folder app click action, then minimize, close or pin an open window. Packaged apps remain unsupported. |
| 19 | Drag preview to another monitor | Partial; legacy previews support this. |
| 20 | App pair side by side | In branch; on-demand chooser with Undo. |
| 21 | Last window versus overview on click | In branch for folder app tiles, configurable per folder; closed apps still launch. Ordinary Windows taskbar buttons remain native. |
| 22 | Window parking shelf | Planned. |
| 23 | Virtual desktop taskbar filter | Planned; must preserve Windows' own desktop behavior. |
| 24 | Always on top from preview | In branch for desktop folder apps through their window overview. |
| 25 | Workspace capsule item | In branch; opens saved workspaces from the Alt quick-action capsule. |
| 26 | Restore workspace on monitor connect | In branch, opt-in. |
| 27 | Virtual desktop strip | Planned. |
| 30 | Focus session picker | In branch; 25, 50 and 90 minutes. |
| 33 | Separate Start/Search/Task View theme | Planned. |
| 34 | Automatic light/dark theme | In branch. |
| 35 | Wallpaper accent | In branch; cached 12×12 sample per display. |
| 36 | Remember an accent per app | In branch. |
| 37 | Running indicator styles | Planned. |
| 38 | Label modes | Partial; Windows grouping and label setting exists, custom per-app modes remain. |
| 39 | Custom icons | Planned. |
| 40 | Shareable theme packs | Existing JSON theme import/export. |
| 41 | Individual tray icon visibility and pinning | Planned; Windows owns individual notification icons. |
| 42 | Tray favorites capsule | Planned. |
| 43 | Tray search | Planned. |
| 44 | Quick actions capsule | In branch; Settings, Focus, Power, Sound, Mic and Workspaces. |
| 45 | Audio output picker | Planned; a supported Windows route is needed to change the default output. |
| 46 | Volume wheel | Partial; scrolling over the quick action capsule changes volume. Taskbar icon wheel remains. |
| 47 | Microphone mute/status | In branch; current default capture endpoint. |
| 48 | Energy and OEM performance modes | Partial; supported Windows power modes and a Samsung Settings entry are available. Direct vendor thermal controls remain vendor-specific. |
| 49 | Media source switcher | In branch. |
| 50 | Album cover | In branch. |
| 51 | Media seek rail | In branch. |
| 53 | World time card | In branch. |
| 56 | Battery remaining tooltip | In branch when Windows reports remaining time. |
| 57 | Active app scenes | In branch. |
| 60 | Fullscreen scene | In branch. |
| 64 | Custom shortcuts | In branch. |

## Release checks

- Build the managed app and native Explorer helper in Windows CI.
- Test the native folder tile, click and hover modes, Alt reveal, Explorer recovery and settings restore on a real Windows 11 session.
- Check idle CPU and memory with the optional features off and with a folder visible.
- Keep unsupported OEM controls and private Windows interfaces out of the default path.
