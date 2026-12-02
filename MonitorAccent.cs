using System.Runtime.InteropServices;

internal sealed record MonitorTaskbar(IntPtr Handle, Rectangle Bounds, Screen Screen);

internal static class MonitorTaskbars
{
    [StructLayout(LayoutKind.Sequential)] struct NativeRect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string className, string? title);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string className, string? title);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr handle, out NativeRect rect);

    public static IReadOnlyList<MonitorTaskbar> Enumerate()
    {
        var result = new List<MonitorTaskbar>();
        var main = FindWindow("Shell_TrayWnd", null);
        if (main != IntPtr.Zero) Add(main);
        var handle = IntPtr.Zero;
        while ((handle = FindWindowEx(IntPtr.Zero, handle, "Shell_SecondaryTrayWnd", null)) != IntPtr.Zero) Add(handle);
        return result;

        void Add(IntPtr hwnd)
        {
            if (!GetWindowRect(hwnd, out var rect) || rect.Right <= rect.Left || rect.Bottom <= rect.Top) return;
            var bounds = Rectangle.FromLTRB(rect.Left, rect.Top, rect.Right, rect.Bottom);
            var screen = ScreenFor(bounds);
            if (screen != null) result.Add(new MonitorTaskbar(hwnd, bounds, screen));
        }
    }

    public static Screen? ScreenFor(Rectangle bounds)
    {
        var screens = Screen.AllScreens;
        int index = ScreenIndex(bounds, screens.Select(screen => screen.Bounds).ToArray());
        return index < 0 ? null : screens[index];
    }

    // Auto-hidden taskbars sit mostly outside their monitor. Match the screen edge
    // that the bar rests on, including the one-pixel edge used while hidden.
    internal static int ScreenIndex(Rectangle bar, IReadOnlyList<Rectangle> screens)
    {
        bool horizontal = bar.Width >= bar.Height;
        int best = -1, bestDistance = int.MaxValue, bestOverlap = 0;
        for (int i = 0; i < screens.Count; i++)
        {
            var screen = screens[i];
            int overlap = horizontal
                ? Math.Max(0, Math.Min(bar.Right, screen.Right) - Math.Max(bar.Left, screen.Left))
                : Math.Max(0, Math.Min(bar.Bottom, screen.Bottom) - Math.Max(bar.Top, screen.Top));
            if (overlap == 0) continue;
            int distance = horizontal
                ? Math.Min(Math.Min(Math.Abs(bar.Top - screen.Top), Math.Abs(bar.Bottom - screen.Bottom)),
                    Math.Min(Math.Abs(bar.Bottom - screen.Top - 1), Math.Abs(bar.Top - screen.Bottom + 1)))
                : Math.Min(Math.Min(Math.Abs(bar.Left - screen.Left), Math.Abs(bar.Right - screen.Right)),
                    Math.Min(Math.Abs(bar.Right - screen.Left - 1), Math.Abs(bar.Left - screen.Right + 1)));
            if (distance < bestDistance || (distance == bestDistance && overlap > bestOverlap))
            {
                best = i;
                bestDistance = distance;
                bestOverlap = overlap;
            }
        }
        return best;
    }
}

internal static class MonitorAccent
{
    [StructLayout(LayoutKind.Sequential)] struct AccentPolicy { public int AccentState, AccentFlags, GradientColor, AnimationId; }
    [StructLayout(LayoutKind.Sequential)] struct WinCompAttrData { public int Attribute; public IntPtr Data; public int SizeOfData; }
    [DllImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    static extern bool SetWindowCompositionAttribute(IntPtr handle, ref WinCompAttrData data);

    static readonly Dictionary<IntPtr, (int State, int Color)> applied = [];
    static readonly int[] accentFor = [0, 2, 2, 3, 4, 2];
    public static bool UsesManualTint(int style) => style is 2 or 3 or 4;

    // Windows treats a zero-alpha acrylic tint inconsistently. One alpha step keeps
    // the user's 0% opacity effectively transparent without jumping to a dark tint.
    public static int EnsureAcrylicColor(int argb)
    {
        if ((argb & unchecked((int)0xFF000000)) != 0) return argb;
        int rgb = argb & 0x00FFFFFF;
        return 0x01000000 | (rgb == 0 ? 0x002A405A : rgb);
    }

    public static (int State, int Abgr) Resolve(Screen screen, MonitorVisual visual, bool activeOnThisScreen,
        bool foregroundMaximized, int? foregroundAppTint)
    {
        int style = Math.Clamp(visual.ContextStyle && foregroundMaximized && activeOnThisScreen
            ? visual.MaximizedStyle : visual.Style, 0, 5);
        int color = style == 5 ? ContrastClear.TintFor(screen) :
            visual.WallpaperAccent ? WallpaperAccent.TintFor(screen, visual.Color)
            : visual.AppAccent && activeOnThisScreen && foregroundAppTint is int tint
            ? (visual.Color & unchecked((int)0xFF000000)) | tint
            : visual.AutoContrast ? Taskbar.SystemTint(visual.Color) : visual.Color;
        int state = accentFor[style];
        if (state == 4) color = EnsureAcrylicColor(color);
        return (state, style == 1 ? 0 : Taskbar.ToAbgr(color));
    }

    public static void Apply(IEnumerable<MonitorTaskbar> bars, Func<Screen, MonitorVisual> selectVisual,
        Screen? foregroundScreen, bool foregroundMaximized, int? foregroundAppTint, bool nativeBrush)
    {
        var current = new HashSet<IntPtr>();
        foreach (var bar in bars)
        {
            current.Add(bar.Handle);
            var visual = selectVisual(bar.Screen);
            bool activeOnThisScreen = foregroundScreen != null &&
                string.Equals(foregroundScreen.DeviceName, bar.Screen.DeviceName, StringComparison.OrdinalIgnoreCase);
            var (state, abgr) = Resolve(bar.Screen, visual, activeOnThisScreen, foregroundMaximized, foregroundAppTint);
            // The XAML fill owns tint and opacity. Keep the window transparent beneath
            // it, otherwise its backdrop becomes solid before the brush samples it.
            if (nativeBrush && (state is 2 or 3 or 4)) { state = 2; abgr = 0; }
            if (applied.TryGetValue(bar.Handle, out var previous) && previous == (state, abgr)) continue;
            // A previous global Taskbar.SetAccent call may have styled this HWND.
            // Explicitly clear it even when this is our first per-monitor pass.
            if (Set(bar.Handle, state, abgr) || (state == 4 && Set(bar.Handle, 2, abgr)))
                applied[bar.Handle] = (state, abgr);
        }
        foreach (var stale in applied.Keys.Where(handle => !current.Contains(handle)).ToArray()) applied.Remove(stale);
    }

    // Next Apply sets every taskbar again, without clearing the current look first.
    public static void Forget() => applied.Clear();

    public static void Reset()
    {
        foreach (var handle in applied.Keys.ToArray()) Set(handle, 0, 0);
        applied.Clear();
    }

    static bool Set(IntPtr handle, int state, int abgr)
    {
        var policy = new AccentPolicy { AccentState = state, AccentFlags = state == 4 ? 0 : 2, GradientColor = abgr };
        var pointer = Marshal.AllocHGlobal(Marshal.SizeOf<AccentPolicy>());
        try
        {
            Marshal.StructureToPtr(policy, pointer, false);
            var data = new WinCompAttrData { Attribute = 19, Data = pointer, SizeOfData = Marshal.SizeOf<AccentPolicy>() };
            return SetWindowCompositionAttribute(handle, ref data);
        }
        finally { Marshal.FreeHGlobal(pointer); }
    }
}
