# Accepted feature checklist

This is the historical feature checklist from before the Rust-only source switch. Its “Shipped” and “Partial” labels describe earlier releases and are not a current Rust parity claim. Check the current [README](../README.md) and Rust source for supported behavior; in particular, the Rust folder popup does not yet include search, drag-out, or live window thumbnails.

| # | Idea | Status |
| --- | --- | --- |
| 01 | Dynamic dock width | Planned; needs a reliable XAML measurement and click-safe layout. |
| 02 | Two glass islands | Planned; native taskbar background split needs multi-monitor testing. |
| 03 | Individual margins per monitor | Planned with the island layout. |
| 04 | Density presets | Planned with the island layout. |
| 05 | Width breakpoints | Planned with the island layout. |
| 06 | Active-monitor contents | Partial; per-monitor layouts already select appearance, tray groups, pinned behavior and app folders. |
| 07 | Auto-hide edge handle | Shipped, opt-in. A click-through cue appears while Windows auto-hide has hidden a horizontal taskbar, including behind a normal maximized window; no new timer runs. Its hidden-state placement and transparent hit test were checked locally. Fullscreen suppression still needs interaction testing. |
| 08 | Top or side dock | Planned; Windows taskbar positioning needs a safe fallback. |
| 09 | Reorder folder apps | Shipped; drag and up/down controls in the folder editor. |
| 10 | Merge and split folders | Shipped; dragging one folder anchor onto another merges their apps into the target folder, provided the result has at most 12 apps. Right-clicking an app in the open folder removes it; a two-app folder then dissolves. The merge logic has automated coverage and the native folder-to-folder drag passed a live Windows 11 test. |
| 11 | Running indicators in folders | Shipped. |
| 12 | Folder open behavior | Shipped; per-folder hover or click. |
| 13 | Folder search | Shipped for five or more apps. |
| 14 | Drop a file on a folder and choose an app | Partial; open the folder and drop one file onto a desktop EXE tile. Drag-to-open directly from the taskbar remains unimplemented. |
| 15 | Folder shortcut | Shipped; optional Ctrl + Alt + F1–F12. |
| 16 | Recent app mark in a folder | Shipped. |
| 17 | Wheel over an icon to cycle windows | Shipped, opt-in for desktop apps with two or more windows; Explorer sends only wheel events and winBar discovers windows on demand. Native interaction still needs testing. |
| 18 | Preview actions | Partial; desktop apps support Window overview with minimize, close and pin actions. Packaged apps remain unsupported. |
| 19 | Drag preview to another monitor | Partial; legacy previews support this. |
| 20 | App pair side by side | Shipped; on-demand chooser with Undo. |
| 21 | Last window versus overview on click | Partial; folder app tiles offer this choice and closed apps still launch. Ordinary Windows taskbar buttons remain native. |
| 22 | Window parking shelf | Planned. |
| 23 | Virtual desktop taskbar filter | Planned; must preserve Windows' own desktop behavior. |
| 24 | Always on top from preview | Partial; available for desktop folder apps through their window overview. |
| 25 | Workspace capsule item | Shipped; opens saved workspaces from the Alt quick-action capsule. |
| 26 | Restore workspace on monitor connect | Shipped, opt-in. |
| 27 | Virtual desktop strip | Planned. |
| 30 | Focus session picker | Shipped; 25, 50 and 90 minutes. |
| 33 | Separate Start/Search/Task View theme | Planned. |
| 34 | Automatic light/dark theme | Shipped. |
| 35 | Wallpaper accent | Shipped; cached 12×12 sample per display. |
| 36 | Remember an accent per app | Shipped. |
| 37 | Running indicator styles | Partial; each app folder offers dot, pill, halo or no running mark. Native taskbar button indicators still use Windows' style. The folder marks paint only while the folder is open. |
| 38 | Label modes | Partial; Windows grouping and label setting exists, custom per-app modes remain. |
| 39 | Custom icons | Planned. |
| 40 | Shareable theme packs | Existing JSON theme import/export. |
| 41 | Individual tray icon visibility and pinning | Planned; Windows owns individual notification icons. |
| 42 | Tray favorites capsule | Planned. |
| 43 | Tray search | Planned. |
| 44 | Quick actions capsule | Shipped; Settings, Focus, Power, Sound, Mic and Workspaces. |
| 45 | Audio output picker | Planned; a supported Windows route is needed to change the default output. |
| 46 | Volume wheel | Partial; scrolling over the quick action capsule changes volume. Taskbar icon wheel remains. |
| 47 | Microphone mute/status | Shipped; current default capture endpoint. |
| 48 | Energy and OEM performance modes | Partial; supported Windows power modes and a Samsung Settings entry are available. Direct vendor thermal controls remain vendor-specific. |
| 49 | Media source switcher | Shipped. |
| 50 | Album cover | Shipped. |
| 51 | Media seek rail | Shipped. |
| 53 | World time card | Shipped. |
| 56 | Battery remaining tooltip | Shipped when Windows reports remaining time. |
| 57 | Active app scenes | Shipped. |
| 60 | Fullscreen scene | Shipped. |
| 64 | Custom shortcuts | Shipped. |

## Release checks

- Build the managed app and native Explorer helper in Windows CI.
- Test the native folder tile, click and hover modes, Alt reveal, Explorer recovery and settings restore on a real Windows 11 session.
- Check idle CPU and memory with the optional features off and with a folder visible.
- Keep unsupported OEM controls and private Windows interfaces out of the default path.
