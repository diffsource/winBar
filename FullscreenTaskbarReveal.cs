using System.Runtime.InteropServices;

[ComImport, Guid("602D4995-B13A-429B-A66E-1935E44F4317"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface ITaskbarList2
{
    void HrInit();
    void AddTab(IntPtr window);
    void DeleteTab(IntPtr window);
    void ActivateTab(IntPtr window);
    void SetActiveAlt(IntPtr window);
    void MarkFullscreenWindow(IntPtr window, [MarshalAs(UnmanagedType.Bool)] bool fullscreen);
}

// Borderless maximized windows can be misclassified as fullscreen by Explorer
// and cover even the last taskbar pixel. The existing UI tick checks the edge;
// there is no extra hook, polling thread, or background service.
internal sealed class FullscreenTaskbarReveal : IDisposable
{
    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool SetProp(IntPtr window, string name, IntPtr value);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr GetProp(IntPtr window, string name);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr RemoveProp(IntPtr window, string name);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint pid);
    [DllImport("user32.dll")] static extern bool IsZoomed(IntPtr window);
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr window, IntPtr after,
        int x, int y, int width, int height, uint flags);

    const string NonRude = "NonRudeHWND";
    long edgeSince;
    long nextAutoHideCheck;
    long nextRaise;
    bool autoHide;
    IntPtr edgeBar;
    IntPtr markedWindow;
    uint markedPid;
    bool ownsProp;
    ITaskbarList2? shellTaskbar;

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
        var foreground = Taskbar.ForegroundWindow;
        if (markedWindow != IntPtr.Zero && markedWindow != foreground) ReleaseMarkedWindow();
        if (markedWindow == foreground && !IsZoomed(foreground)) ReleaseMarkedWindow();
        if (taskbarHidden) { ReleaseMarkedWindow(); ResetEdge(); return; }
        if (now >= nextAutoHideCheck)
        {
            autoHide = Taskbar.AutoHide;
            nextAutoHideCheck = now + 1000;
        }
        if (!autoHide) { ReleaseMarkedWindow(); ResetEdge(); return; }

        var screen = Screen.FromPoint(pointer).Bounds;
        if (pointer.Y > screen.Top + 1 && pointer.Y < screen.Bottom - 2) { ResetEdge(); return; }
        var bar = MonitorTaskbars.Enumerate().FirstOrDefault(candidate =>
            AtHiddenEdge(pointer, candidate.Screen.Bounds, candidate.Bounds));
        if (bar == null) { ResetEdge(); return; }
        if (!Taskbar.CoveredByFullscreenWindow(bar.Bounds) || !IsZoomed(foreground))
        {
            if (markedWindow == foreground) ReleaseMarkedWindow();
            ResetEdge();
            return;
        }
        if (edgeBar != bar.Handle) { edgeBar = bar.Handle; edgeSince = now; nextRaise = 0; }
        if (now - edgeSince < 220 || now < nextRaise) return;

        if (markedWindow != foreground) MarkNotFullscreen(foreground);
        // Explorer's fullscreen bookkeeping can immediately lower the bar
        // again. Restore its normal topmost layer after correcting the window.
        SetWindowPos(bar.Handle, new IntPtr(-1), 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0010);
        nextRaise = now + 1000;
    }

    void MarkNotFullscreen(IntPtr foreground)
    {
        if (GetWindowThreadProcessId(foreground, out markedPid) == 0 || markedPid == 0) return;
        ownsProp = GetProp(foreground, NonRude) == IntPtr.Zero &&
            SetProp(foreground, NonRude, new IntPtr(1));
        markedWindow = foreground;
        try
        {
            shellTaskbar ??= (ITaskbarList2)new TaskbarListClass();
            shellTaskbar.HrInit();
            shellTaskbar.MarkFullscreenWindow(foreground, false);
        }
        catch (Exception ex) when (ex is COMException or InvalidCastException)
        { /* The property still prevents automatic fullscreen detection. */ }
    }

    void ReleaseMarkedWindow()
    {
        if (ownsProp && markedWindow != IntPtr.Zero &&
            GetWindowThreadProcessId(markedWindow, out uint pid) != 0 && pid == markedPid &&
            GetProp(markedWindow, NonRude) == new IntPtr(1))
            RemoveProp(markedWindow, NonRude);
        ownsProp = false;
        markedWindow = IntPtr.Zero;
        markedPid = 0;
    }

    void ResetEdge() { edgeBar = IntPtr.Zero; edgeSince = 0; nextRaise = 0; }

    public void Dispose()
    {
        ReleaseMarkedWindow();
        if (shellTaskbar != null) Marshal.ReleaseComObject(shellTaskbar);
        shellTaskbar = null;
    }
}
