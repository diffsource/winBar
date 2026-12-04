using System.Runtime.InteropServices;

// Explorer lowers an auto-hidden taskbar behind a fullscreen window. Some
// borderless windows also cover its one-pixel activation edge. The existing
// UI tick checks only the edge; there is no extra hook or polling thread.
internal sealed class FullscreenTaskbarReveal
{
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr window, IntPtr after,
        int x, int y, int width, int height, uint flags);
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point point);
    [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr window, uint flags);

    long edgeSince;
    long nextAutoHideCheck;
    long nextRaise;
    bool autoHide;
    IntPtr edgeBar;

    internal static bool AtHiddenEdge(Point pointer, Rectangle screen, Rectangle bar)
    {
        if (bar.Width < bar.Height * 3 || Rectangle.Intersect(bar, screen).Height > 3 ||
            pointer.X < Math.Max(screen.Left, bar.Left) || pointer.X >= Math.Min(screen.Right, bar.Right)) return false;
        bool bottom = Math.Abs(bar.Top - screen.Bottom) < Math.Abs(bar.Bottom - screen.Top);
        return bottom ? pointer.Y >= screen.Bottom - 2 && pointer.Y < screen.Bottom
            : pointer.Y >= screen.Top && pointer.Y < screen.Top + 2;
    }

    public void Poll(Point pointer, bool taskbarHidden)
    {
        long now = Environment.TickCount64;
        if (taskbarHidden) { Reset(); return; }
        if (now >= nextAutoHideCheck)
        {
            autoHide = Taskbar.AutoHide;
            nextAutoHideCheck = now + 1000;
        }
        if (!autoHide) { Reset(); return; }

        // Inspect fullscreen state only after the pointer reaches a hidden
        // taskbar edge, so ordinary windows and normal mouse movement are free.
        var screen = Screen.FromPoint(pointer).Bounds;
        if (pointer.Y > screen.Top + 1 && pointer.Y < screen.Bottom - 2) { Reset(); return; }
        var bar = MonitorTaskbars.Enumerate().FirstOrDefault(candidate =>
            AtHiddenEdge(pointer, candidate.Screen.Bounds, candidate.Bounds));
        if (bar == null || !Taskbar.CoveredByFullscreenWindow(bar.Bounds)) { Reset(); return; }
        if (edgeBar != bar.Handle) { edgeBar = bar.Handle; edgeSince = now; nextRaise = 0; }
        if (now - edgeSince < 220 || now < nextRaise) return;

        // A child of Shell_TrayWnd counts as exposed. Otherwise move Explorer
        // above the ordinary fullscreen window without taking keyboard focus.
        var hit = WindowFromPoint(pointer);
        if (hit != bar.Handle && GetAncestor(hit, 2) != bar.Handle)
            SetWindowPos(bar.Handle, IntPtr.Zero, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0010);
        nextRaise = now + 700;
    }

    void Reset() { edgeBar = IntPtr.Zero; edgeSince = 0; nextRaise = 0; }
}
