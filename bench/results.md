# Rust core vs C# build

Raw runs from `measure.ps1` are in `results.jsonl`.

## 2026-12-04, first live run (Rust app driving the C++ helper DLL)

Settings: Style 1 (transparent), all `RightModes` 1 (Peek), auto-hide taskbar, one monitor.

| | C# 1.16.6 (10 min idle) | Rust (snapshot after 73 s) |
| --- | --- | --- |
| Private memory | 48.4 MB | 1.6 MB |
| Working set | 141.5 MB | 10.7 MB at start, 0.7 MB after 73 s |
| Threads | 13 | 3 at start, 1 later |
| Handles | 842 | 144 |
| CPU | 2344 ms per 10 min | 312 ms in 73 s, including startup, injection checks and active pointer testing; not an idle figure |
| Startup to idle | not measured | 372 ms |
| `--exit` incl. taskbar restore | not measured | 159 ms |

Checked by eye on the taskbar:
- Style 1: background fully transparent.
- Peek: clock and tray appear when the pointer nears the right end and hide again when it leaves.
- Glass theme (Style 4): acrylic slate tint.
- `--exit`: Windows default bar and tray restored.
- A settings.json written for C# was read unchanged; the Rust build did not rewrite it.

Not checked yet: Alt reveal, context style on a maximized window, other styles, multi-monitor, Rust DLL in Explorer,
a 10-minute idle CPU run of the Rust build. After this run, the Peek timer was changed to refresh only when the
pointer crosses a bar or right-area edge, so the CPU figure above predates that change.
