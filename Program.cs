using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text.Json;
using Microsoft.Win32;

static class Program
{
    [STAThread]
    static void Main(string[] args)
    {
        if (ReleaseUpdater.LaunchStagedUpdate(args)) return;
        Debug.Assert(Taskbar.ToAbgr(unchecked((int)0x80112233)) == unchecked((int)0x80332211));
        Debug.Assert(SwissGermanTranslations.Of("Fenster öffnen") == "Fänschter öffne");
        Debug.Assert(SwissGermanTranslations.Of("Mail · 3 Fenster (erste 2)") == "Mail · 3 Fänschter (erschti 2)");
        Debug.Assert(SwissGermanTranslations.ToGerman("Mail · 3 Fänschter (erschti 2)") == "Mail · 3 Fenster (erste 2)");
        Debug.Assert(SwissGermanTranslations.ToGerman("Profil") == "Profil");
        ApplicationConfiguration.Initialize();
        Application.AddMessageFilter(new ComboWheelFilter());
        if (args.Contains("--folders")) { FolderStackTaskbarLauncher.RunPopup(); return; }
        if (args.Contains("--exit")) { ExitRunning(); return; }
        if (args.Length == 2 && args[0] == "--workspace" && Guid.TryParse(args[1], out var workspaceId))
        {
            var scene = Settings.Load().Workspaces.FirstOrDefault(item => item.Id == workspaceId);
            if (scene != null)
            {
                using var stop = new CancellationTokenSource(TimeSpan.FromSeconds(15));
                try { Task.Run(() => WorkspaceController.RestoreAsync(scene, stop.Token)).GetAwaiter().GetResult(); }
                catch (OperationCanceledException) { }
            }
            return;
        }
        Application.Run(new MainForm(args.Contains("--tray")));
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern uint RegisterWindowMessage(string name);
    [DllImport("user32.dll")] static extern bool PostMessage(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);
    public static readonly uint ExitMessage = RegisterWindowMessage("winBar.Exit");
    public static readonly uint TaskbarCreatedMessage = RegisterWindowMessage("TaskbarCreated");

    // Lets scripts and agents stop the tray instance cleanly (taskbar restored), e.g. before editing settings.json.
    static void ExitRunning()
    {
        var others = Process.GetProcessesByName(Process.GetCurrentProcess().ProcessName)
            .Where(p => p.Id != Environment.ProcessId).ToList();
        PostMessage(new IntPtr(0xFFFF), ExitMessage, IntPtr.Zero, IntPtr.Zero); // HWND_BROADCAST
        foreach (var p in others) p.WaitForExit(5000);
    }
}

static class Taskbar
{
    [StructLayout(LayoutKind.Sequential)] struct AccentPolicy { public int AccentState, AccentFlags, GradientColor, AnimationId; }
    [StructLayout(LayoutKind.Sequential)] struct WinCompAttrData { public int Attribute; public IntPtr Data; public int SizeOfData; }
    [StructLayout(LayoutKind.Sequential)] struct RECT { public int L, T, R, B; }
    [StructLayout(LayoutKind.Sequential)] struct APPBARDATA { public int cbSize; public IntPtr hWnd; public uint uCallbackMessage, uEdge; public RECT rc; public IntPtr lParam; }

    [DllImport("user32.dll")] static extern int SetWindowCompositionAttribute(IntPtr h, ref WinCompAttrData d);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string c, string? w);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string c, string? w);
    [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h, int cmd);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out NativeRect rect);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern bool IsZoomed(IntPtr h);
    [DllImport("user32.dll", EntryPoint = "GetWindowLongW")] static extern int GetWindowLong(IntPtr h, int index);
    [DllImport("dwmapi.dll")] static extern int DwmGetColorizationColor(out uint color, out bool opaqueBlend);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h, uint msg, IntPtr w, string l, uint flags, uint timeout, out IntPtr res);
    [DllImport("shell32.dll")] static extern IntPtr SHAppBarMessage(uint msg, ref APPBARDATA d);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);
    [UnmanagedFunctionPointer(CallingConvention.Winapi)]
    delegate void WinEventProc(IntPtr hook, uint eventType, IntPtr window, int objectId, int childId, uint eventThread, uint eventTime);
    [DllImport("user32.dll")] static extern IntPtr SetWinEventHook(uint eventMin, uint eventMax, IntPtr module,
        WinEventProc callback, uint processId, uint threadId, uint flags);
    [DllImport("user32.dll")] static extern bool UnhookWinEvent(IntPtr hook);
    [DllImport("Windows.UI.Xaml.dll", CharSet = CharSet.Unicode)] static extern int InitializeXamlDiagnosticsEx(string endPoint, uint pid, string? diagDll, string tapDll, Guid tapClsid, string? initData);

    public static int ToAbgr(int argb) => (int)((uint)argb & 0xFF00FF00) | ((argb & 0xFF) << 16) | ((argb >> 16) & 0xFF);

    static IEnumerable<IntPtr> Handles()
    {
        var main = FindWindow("Shell_TrayWnd", null);
        if (main != IntPtr.Zero) yield return main;
        var h = IntPtr.Zero;
        while ((h = FindWindowEx(IntPtr.Zero, h, "Shell_SecondaryTrayWnd", null)) != IntPtr.Zero) yield return h;
    }

    // Undocumented API (same as TranslucentTB). state: 0 off, 1 gradient, 2 transparent gradient, 3 blur, 4 acrylic.
    public static void SetAccent(int state, int abgr)
    {
        var policy = new AccentPolicy { AccentState = state, AccentFlags = 2, GradientColor = abgr };
        int size = Marshal.SizeOf(policy);
        var ptr = Marshal.AllocHGlobal(size);
        try
        {
            Marshal.StructureToPtr(policy, ptr, false);
            var data = new WinCompAttrData { Attribute = 19, Data = ptr, SizeOfData = size };
            foreach (var h in Handles()) SetWindowCompositionAttribute(h, ref data);
        }
        finally { Marshal.FreeHGlobal(ptr); }
    }

    // Windows 11 draws the taskbar background in XAML over the window, hiding the accent above.
    // tap\TaskbarTap.dll (loaded into explorer like TranslucentTB does) fades that XAML background out.
    static readonly Guid TapClsid = new("3F0F7A5E-8E3B-4C1D-9B2A-6D1E5C7A9B42");
    static readonly string TapDll = Path.Combine(AppContext.BaseDirectory, "TaskbarTap.dll");
    static int injecting;
    static uint injectedPid;
    static long nextInject;
    static long fastInjectUntil = Environment.TickCount64 + 30_000;
    static IntPtr lastTapWindow;
    static IntPtr previewReceiver, lastPreviewRegisteredWindow;
    static bool? lastBackground, lastPinned;
    static int lastTrayMask = -1;
    static int lastKeepPinned = -1;
    static ulong lastStackRanges = ulong.MaxValue;
    static int lastStackFlags = -1;
    static long nextPinnedRefresh;

    // Class name carries a version: an older TaskbarTap.dll still loaded in explorer does not know newer messages.
    static IntPtr NewTapWindow() => FindWindowEx(new IntPtr(-3), IntPtr.Zero, "TaskbarTweakerTap16", null); // HWND_MESSAGE
    static IntPtr LegacyTapWindow() => FindWindowEx(new IntPtr(-3), IntPtr.Zero, "TaskbarTweakerTap15", null);
    // Keep using the prior helper until Explorer next starts. Loading two
    // visual-tree callbacks into one Explorer process would duplicate effects.
    static IntPtr TapWindow() { var current = NewTapWindow(); return current != IntPtr.Zero ? current : LegacyTapWindow(); }
    public static bool WheelNeedsExplorerRestart => NewTapWindow() == IntPtr.Zero && LegacyTapWindow() != IntPtr.Zero;
    public static IntPtr NativeTapWindow => TapWindow();
    static IntPtr lastBrushWindow;
    static int lastBrushState = -1, lastBrushColor;
    public static void SetXamlBrush(int state, int abgr)
    {
        var window = TapWindow();
        if (window == IntPtr.Zero) { lastBrushWindow = IntPtr.Zero; return; }
        if (window == lastBrushWindow && state == lastBrushState && abgr == lastBrushColor) return;
        PostMessage(window, 0x8006, (IntPtr)state, (IntPtr)abgr);
        lastBrushWindow = window;
        lastBrushState = state;
        lastBrushColor = abgr;
    }
    static IntPtr lastHoverWindow;
    static int lastHoverMode = -1;
    public static void SetHoverAnimation(int mode)
    {
        var window = TapWindow();
        if (window == IntPtr.Zero) { lastHoverWindow = IntPtr.Zero; return; }
        mode = Math.Clamp(mode, 0, 3);
        if (window == lastHoverWindow && mode == lastHoverMode) return;
        if (PostMessage(window, 0x8007, (IntPtr)mode, IntPtr.Zero))
        {
            lastHoverWindow = window;
            lastHoverMode = mode;
        }
    }
    static IntPtr lastWheelWindow;
    static bool? lastWheelEnabled;
    public static void SetWheelCycle(bool enabled)
    {
        var window = NewTapWindow();
        if (window == IntPtr.Zero) { lastWheelWindow = IntPtr.Zero; return; }
        if (window == lastWheelWindow && enabled == lastWheelEnabled) return;
        if (PostMessage(window, 0x8009, enabled ? 1 : 0, IntPtr.Zero))
        {
            lastWheelWindow = window;
            lastWheelEnabled = enabled;
        }
    }
    static readonly Dictionary<IntPtr, bool> entranceWasHidden = [];
    static readonly Dictionary<IntPtr, long> entranceShowPendingSince = [];
    static readonly WinEventProc entranceCallback = OnEntranceWindowEvent;
    static GCHandle entranceCallbackHandle;
    static IntPtr entranceHook;
    static uint entranceExplorerPid;
    static int entranceMode, entranceDuration;
    static long nextAutoHideCheck;
    static bool cachedAutoHide;
    static void StopEntranceHook()
    {
        if (entranceHook != IntPtr.Zero) UnhookWinEvent(entranceHook);
        entranceHook = IntPtr.Zero;
        entranceExplorerPid = 0;
        if (entranceCallbackHandle.IsAllocated) entranceCallbackHandle.Free();
    }
    public static void StopEntranceTracking()
    {
        StopEntranceHook();
        entranceWasHidden.Clear();
        entranceShowPendingSince.Clear();
    }
    static void EnsureEntranceHook()
    {
        GetWindowThreadProcessId(FindWindow("Shell_TrayWnd", null), out uint pid);
        if (entranceHook != IntPtr.Zero && entranceExplorerPid == pid) return;
        StopEntranceHook();
        entranceWasHidden.Clear();
        entranceShowPendingSince.Clear();
        if (pid == 0) return;
        // Explorer's window-location event arrives as its native auto-hide reveal begins.
        // The callback runs on this WinForms UI thread; no polling animation timer is needed.
        entranceCallbackHandle = GCHandle.Alloc(entranceCallback);
        entranceHook = SetWinEventHook(0x800B, 0x800B, IntPtr.Zero, entranceCallback, pid, 0, 0x0002);
        if (entranceHook == IntPtr.Zero) entranceCallbackHandle.Free();
        else entranceExplorerPid = pid;
    }
    static void OnEntranceWindowEvent(IntPtr hook, uint eventType, IntPtr window, int objectId, int childId,
        uint eventThread, uint eventTime)
    {
        try
        {
            if (hook != entranceHook || objectId != 0 || childId != 0 || !Handles().Contains(window)) return;
            ObserveEntrance(window, animate: true);
        }
        catch { /* An Explorer or display transition must not unwind through a native callback. */ }
    }
    static void ObserveEntrance(IntPtr window, bool animate)
    {
        if (!IsWindowVisible(window) || !GetWindowRect(window, out var rect)) return;
        var bar = Rectangle.FromLTRB(rect.Left, rect.Top, rect.Right, rect.Bottom);
        var visible = Rectangle.Intersect(bar, Screen.FromHandle(window).Bounds);
        bool hidden = visible.Height <= 2 || visible.Width <= 2;
        bool revealing = visible.Height > 2 && visible.Width > 2;
        if (!entranceWasHidden.TryGetValue(window, out bool wasHidden) || hidden)
        {
            entranceWasHidden[window] = hidden;
            entranceShowPendingSince.Remove(window);
            return;
        }
        if (!revealing || !wasHidden) return;
        if (!animate)
        {
            // Let the window event start the effect. A timer tick must not consume
            // the reveal first and make a later event look like a second movement.
            long now = Environment.TickCount64;
            if (!entranceShowPendingSince.TryGetValue(window, out long firstSeen))
                entranceShowPendingSince[window] = now;
            else if (now - firstSeen > 300)
            {
                entranceWasHidden[window] = false;
                entranceShowPendingSince.Remove(window);
            }
            return;
        }
        bool late = entranceShowPendingSince.TryGetValue(window, out long firstVisible) &&
            Environment.TickCount64 - firstVisible > 300;
        entranceWasHidden[window] = false;
        entranceShowPendingSince.Remove(window);
        var tap = TapWindow();
        if (!late && tap != IntPtr.Zero)
            PostMessage(tap, 0x8008, window, (IntPtr)((entranceDuration << 8) | entranceMode));
    }
    public static void PollEntrance(int mode, int durationMs, bool enabled)
    {
        entranceMode = Math.Clamp(mode, 0, 3);
        entranceDuration = Math.Clamp(durationMs, 80, 450);
        if (entranceMode == 0 || !enabled) { StopEntranceTracking(); return; }
        if (Environment.TickCount64 >= nextAutoHideCheck)
        {
            cachedAutoHide = AutoHide;
            nextAutoHideCheck = Environment.TickCount64 + 1000;
        }
        if (!cachedAutoHide) { StopEntranceTracking(); return; }
        EnsureEntranceHook();
        var handles = Handles().ToArray();
        foreach (var stale in entranceWasHidden.Keys.Except(handles).ToArray()) entranceWasHidden.Remove(stale);
        foreach (var stale in entranceShowPendingSince.Keys.Except(handles).ToArray()) entranceShowPendingSince.Remove(stale);
        foreach (var h in handles) ObserveEntrance(h, animate: false);
    }
    public static void ExplorerRestarted()
    {
        nextInject = 0;
        fastInjectUntil = Environment.TickCount64 + 30_000;
    }

    public static bool SupportsMonitorLayouts => Environment.OSVersion.Version.Build >= 22000 && File.Exists(TapDll);

    public static void SetPreviewReceiver(IntPtr handle)
    {
        if (previewReceiver == handle) return;
        if (handle == IntPtr.Zero)
        {
            var tap = TapWindow();
            if (tap != IntPtr.Zero) PostMessage(tap, 0x8004, IntPtr.Zero, IntPtr.Zero);
        }
        previewReceiver = handle;
        lastPreviewRegisteredWindow = IntPtr.Zero;
    }

    // hideBackground: fade XAML background; trayMask: tray parts; hidePinned: show pinned-only buttons on demand.
    public static void Tap(bool hideBackground, int trayMask, bool hidePinned, int keepPinned, ulong stackRanges = 0, int stackFlags = 0,
        bool requireHelper = false)
    {
        var w = TapWindow();
        if (w != IntPtr.Zero)
        {
            if (w != lastTapWindow) { lastTapWindow = w; lastPreviewRegisteredWindow = IntPtr.Zero; lastBackground = lastPinned = null; lastTrayMask = lastKeepPinned = lastStackFlags = -1; lastStackRanges = ulong.MaxValue; }
            if (previewReceiver != IntPtr.Zero && w != lastPreviewRegisteredWindow)
            {
                PostMessage(w, 0x8004, previewReceiver, IntPtr.Zero);
                lastPreviewRegisteredWindow = w;
            }
            if (lastBackground != hideBackground) { PostMessage(w, 0x8000, hideBackground ? 1 : 0, IntPtr.Zero); lastBackground = hideBackground; }
            if (lastTrayMask != trayMask) { PostMessage(w, 0x8001, trayMask, IntPtr.Zero); lastTrayMask = trayMask; }
            if (lastPinned != hidePinned || lastKeepPinned != keepPinned || (hidePinned && Environment.TickCount64 >= nextPinnedRefresh))
            {
                PostMessage(w, 0x8002, (keepPinned << 1) | (hidePinned ? 1 : 0), IntPtr.Zero);
                lastPinned = hidePinned;
                lastKeepPinned = keepPinned;
                nextPinnedRefresh = Environment.TickCount64 + 5000;
            }
            if (lastStackRanges != stackRanges || lastStackFlags != stackFlags)
            {
                PostMessage(w, 0x8003, (IntPtr)unchecked((long)stackRanges), (IntPtr)stackFlags);
                lastStackRanges = stackRanges;
                lastStackFlags = stackFlags;
            }
            return;
        }
        if (lastTapWindow != IntPtr.Zero) { MonitorTapProtocol.Invalidate(); IdentityStackProtocol.Invalidate(); }
        lastTapWindow = IntPtr.Zero;
        lastPreviewRegisteredWindow = IntPtr.Zero;
        if ((!requireHelper && !hideBackground && trayMask == 0 && !hidePinned && stackRanges == 0) ||
            Environment.OSVersion.Version.Build < 22000 || !File.Exists(TapDll)) return;
        if (Environment.TickCount64 < nextInject || Interlocked.Exchange(ref injecting, 1) == 1) return;
        // Explorer may still be starting: retry every second just after sign-in or a restart, later every 5 s.
        nextInject = Environment.TickCount64 + (Environment.TickCount64 < fastInjectUntil ? 1000 : 5000);
        GetWindowThreadProcessId(FindWindow("Shell_TrayWnd", null), out var pid);
        // Injected fine but no window: an old DLL from the same path is loaded. Re-injecting would only stack it up.
        if (pid == 0 || pid == injectedPid) { injecting = 0; return; }
        Task.Run(() =>
        {
            // Explorer only accepts its own endpoint names (VisualDiagConnection1, 2, ...) and rejects others with
            // ERROR_NOT_FOUND; names are reusable, so scan from 1 instead of counting up across explorer restarts.
            try
            {
                for (int i = 1; i <= 100; i++)
                {
                    int hr = InitializeXamlDiagnosticsEx($"VisualDiagConnection{i}", pid, null, TapDll, TapClsid, null);
                    if (hr == 0) injectedPid = pid;
                    if (hr != unchecked((int)0x80070490)) break;
                }
            }
            catch (Exception ex) when (ex is DllNotFoundException or EntryPointNotFoundException) { }
            finally { injecting = 0; }
        });
    }

    public static void Show(bool visible) { foreach (var h in Handles()) ShowWindow(h, visible ? 5 : 0); }

    public static IEnumerable<Rectangle> VisibleBounds()
    {
        foreach (var h in Handles())
            if (IsWindowVisible(h) && GetWindowRect(h, out var r) && r.Right > r.Left && r.Bottom > r.Top)
                yield return Rectangle.FromLTRB(r.Left, r.Top, r.Right, r.Bottom);
    }

    public static bool CoveredByFullscreenWindow(Rectangle bar)
    {
        var foreground = GetForegroundWindow();
        if (foreground == IntPtr.Zero || foreground == FindWindow("Shell_TrayWnd", null) || !GetWindowRect(foreground, out var r)) return false;
        var screen = (MonitorTaskbars.ScreenFor(bar) ?? Screen.FromRectangle(bar)).Bounds;
        return LooksFullscreen(Rectangle.FromLTRB(r.Left, r.Top, r.Right, r.Bottom), screen,
            IsZoomed(foreground), GetWindowLong(foreground, -16)); // GWL_STYLE
    }

    internal static bool LooksFullscreen(Rectangle window, Rectangle screen, bool maximized, int style)
    {
        if (window.Left > screen.Left + 2 || window.Top > screen.Top + 2 ||
            window.Right < screen.Right - 2 || window.Bottom < screen.Bottom - 2) return false;
        const int wsCaption = 0x00C00000;
        // A normal maximized window extends its resize frame just past the
        // monitor edge or retains a caption. F11 and borderless games usually
        // remove that frame, even when Windows reports them as maximized.
        bool ordinaryMaximized = maximized && (((style & wsCaption) == wsCaption) ||
            window.Left < screen.Left - 2 || window.Top < screen.Top - 2 ||
            window.Right > screen.Right + 2 || window.Bottom > screen.Bottom + 2);
        return !ordinaryMaximized;
    }

    public static bool ActiveWindowMaximized => IsZoomed(GetForegroundWindow());
    public static IntPtr ForegroundWindow => GetForegroundWindow();

    static long nextTintRead;
    static int cachedTintRgb;
    static bool tintAvailable;
    public static void InvalidateSystemTint() => nextTintRead = 0;

    public static int SystemTint(int manualColor)
    {
        if (Environment.TickCount64 >= nextTintRead)
        {
            nextTintRead = Environment.TickCount64 + 30000;
            tintAvailable = DwmGetColorizationColor(out uint accent, out _) == 0;
            if (tintAvailable)
            {
                bool light = Registry.GetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "SystemUsesLightTheme", 0) is int mode && mode != 0;
                int baseColor = light ? 0xF2F4F7 : 0x1A2232;
                int Blend(int shift)
                {
                    int a = (int)(accent >> shift) & 0xFF;
                    int b = (baseColor >> shift) & 0xFF;
                    return (a * 35 + b * 65) / 100;
                }
                cachedTintRgb = (Blend(16) << 16) | (Blend(8) << 8) | Blend(0);
            }
        }
        return tintAvailable ? (manualColor & unchecked((int)0xFF000000)) | cachedTintRgb : manualColor;
    }

    [StructLayout(LayoutKind.Sequential)] struct NativeRect { public int Left, Top, Right, Bottom; }

    static APPBARDATA Abd() => new() { cbSize = Marshal.SizeOf<APPBARDATA>(), hWnd = FindWindow("Shell_TrayWnd", null) };
    public static bool AutoHide
    {
        get { var d = Abd(); return ((long)SHAppBarMessage(4, ref d) & 1) != 0; }       // ABM_GETSTATE
        set { var d = Abd(); d.lParam = value ? 1 : 2; SHAppBarMessage(10, ref d); }    // ABM_SETSTATE
    }

    public static void Notify() => SendMessageTimeout(0xFFFF, 0x1A, IntPtr.Zero, "TraySettings", 2, 1000, out _);

    public static async Task RestartExplorer()
    {
        foreach (var p in Process.GetProcessesByName("explorer")) { try { p.Kill(); } catch { /* other user's explorer */ } }
        await Task.Delay(2500);
        if (Process.GetProcessesByName("explorer").Length == 0) Process.Start("explorer.exe");
    }
}

record Tweak(string Label, string Key, string Name, int Default, string[]? Options = null)
{
    public int Get() { using var k = Registry.CurrentUser.OpenSubKey(Key); return k?.GetValue(Name) is int v ? v : Default; }
    public void Set(int v) { using var k = Registry.CurrentUser.CreateSubKey(Key); k.SetValue(Name, v, RegistryValueKind.DWord); }
}

class Settings
{
    public int Style { get; set; }
    public int Color { get; set; } = 0x40000000;
    public bool HideTaskbar { get; set; }
    public bool EdgeHandle { get; set; }
    public int TrayHide { get; set; } // bit mask, see TaskbarTap.cpp kParts
    public bool ShowDesignClock { get; set; } // compatibility with settings saved before ClockLayout existed
    public int ClockLayout { get; set; } // 0 off, 1 time, 2 time and date
    public bool ClockOnPrimaryOnly { get; set; }
    public string? SecondaryTimeZoneId { get; set; }
    public List<string> WorldTimeZoneIds { get; set; } = [];
    public ShortcutConfig Shortcuts { get; set; } = new();
    public bool ShowMediaRail { get; set; }
    public bool HidePinnedUntilAlt { get; set; }
    public bool FocusLens { get; set; }
    public bool WheelCycleWindows { get; set; }
    public int HoverAnimation { get; set; }
    public int EntranceAnimation { get; set; }
    public int EntranceDurationMs { get; set; } = 200;
    public int KeepPinnedCount { get; set; }
    public bool TrayOnDemand { get; set; }
    public int[]? RightModes { get; set; }
    public bool AutoContrast { get; set; }
    public bool WallpaperAccent { get; set; }
    public bool FollowWindowsTheme { get; set; }
    public string LightThemeId { get; set; } = "pearl";
    public string DarkThemeId { get; set; } = "glass";
    public bool AppAccent { get; set; }
    public Dictionary<string, int> AppAccentColors { get; set; } = [];
    public bool ContextStyle { get; set; }
    public int MaximizedStyle { get; set; } = 2;
    public CleanBackup? CleanBackup { get; set; }
    public List<string> HiddenPrograms { get; set; } = [];
    public List<string> PresentationHiddenPrograms { get; set; } = [];
    public List<SavedProfile?> Profiles { get; set; } = [null, null];
    public bool WelcomeSeen { get; set; }
    public bool AutoUpdates { get; set; } = true;
    public string Language { get; set; } = Localization.English;
    public AppStackConfig AppStacks { get; set; } = new();
    public List<string> FolderStackPaths { get; set; } = [];
    public List<string> SharedThemes { get; set; } = [];
    public List<SceneSnapshot> Scenes { get; set; } = [];
    public List<SceneRule> SceneRules { get; set; } = [];
    public List<WorkspaceScene> Workspaces { get; set; } = [];
    public List<MonitorLayout> MonitorLayouts { get; set; } = [];

    public static readonly string Dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "TaskbarTweaker");
    static string FilePath => Path.Combine(Dir, "settings.json");
    public static Settings Load()
    {
        try { return Parse(File.ReadAllText(FilePath)); }
        catch { return new() { RightModes = RightAreaModes.Default() }; }
    }

    // Reads settings JSON and repairs out-of-range or missing values. Throws on invalid JSON.
    internal static Settings Parse(string json)
    {
        {
            var s = JsonSerializer.Deserialize<Settings>(json) ?? new();
            if (s.ShowDesignClock && s.ClockLayout == 0) s.ClockLayout = 2;
            s.ClockLayout = Math.Clamp(s.ClockLayout, 0, 2);
            s.HoverAnimation = Math.Clamp(s.HoverAnimation, 0, 3);
            s.EntranceAnimation = Math.Clamp(s.EntranceAnimation, 0, 3);
            s.EntranceDurationMs = Math.Clamp(s.EntranceDurationMs, 80, 450);
            s.Style = Math.Clamp(s.Style, 0, 5);
            s.MaximizedStyle = Math.Clamp(s.MaximizedStyle, 0, 5);
            s.KeepPinnedCount = Math.Clamp(s.KeepPinnedCount, 0, 5);
            s.RightModes = RightAreaModes.Normalize(s.RightModes, s.TrayHide, s.TrayOnDemand);
            s.AppStacks ??= new();
            s.AppStacks.Normalize();
            s.FolderStackPaths ??= [];
            s.PresentationHiddenPrograms ??= [];
            s.SharedThemes ??= [];
            s.Language ??= Localization.English;
            s.Scenes ??= [];
            s.SceneRules ??= [];
            s.Workspaces ??= [];
            s.MonitorLayouts ??= [];
            s.WorldTimeZoneIds = (s.WorldTimeZoneIds ?? []).Take(2).Select(id => id ?? "").ToList();
            if (s.Shortcuts == null || !s.Shortcuts.IsValid()) s.Shortcuts = new();
            s.AppAccentColors = (s.AppAccentColors ?? []).Where(item => Path.IsPathFullyQualified(item.Key))
                .GroupBy(item => item.Key, StringComparer.OrdinalIgnoreCase).Take(40)
                .ToDictionary(group => group.Key, group => group.Last().Value & 0xFFFFFF, StringComparer.OrdinalIgnoreCase);
            s.Profiles ??= [null, null];
            while (s.Profiles.Count < 2) s.Profiles.Add(null);
            if (s.Profiles.Count > 2) s.Profiles.RemoveRange(2, s.Profiles.Count - 2);
            return s;
        }
    }
    public void Save() { Directory.CreateDirectory(Dir); File.WriteAllText(FilePath, JsonSerializer.Serialize(this)); }
}

class CleanBackup
{
    public Dictionary<string, int> Values { get; set; } = [];
    public int TrayHide { get; set; }
    public bool TrayOnDemand { get; set; }
    public int[]? RightModes { get; set; }
}

class SavedProfile
{
    public int Version { get; set; } = 1;
    public int Style { get; set; }
    public int Color { get; set; }
    public bool AutoContrast { get; set; }
    public bool WallpaperAccent { get; set; }
    public bool AppAccent { get; set; }
    public bool ContextStyle { get; set; }
    public int MaximizedStyle { get; set; } = 2;
    public int ClockLayout { get; set; }
    public bool ClockOnPrimaryOnly { get; set; }
    public string? SecondaryTimeZoneId { get; set; }
    public bool ShowMediaRail { get; set; }
    public bool HidePinnedUntilAlt { get; set; }
    public bool FocusLens { get; set; }
    public bool WheelCycleWindows { get; set; }
    public int HoverAnimation { get; set; }
    public int EntranceAnimation { get; set; }
    public int EntranceDurationMs { get; set; } = 200;
    public AppStackConfig? AppStacks { get; set; }
    public int KeepPinnedCount { get; set; }
    public int TrayHide { get; set; }
    public bool TrayOnDemand { get; set; }
    public int[]? RightModes { get; set; }
    public bool AutoHide { get; set; }
    public bool EdgeHandle { get; set; }
    public Dictionary<string, int> Tweaks { get; set; } = [];
    public List<string> HiddenPrograms { get; set; } = [];
}

class MainForm : Form
{
    const string Adv = @"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
    const string Search = @"Software\Microsoft\Windows\CurrentVersion\Search";
    const string Taskband = @"Software\Microsoft\Windows\CurrentVersion\Explorer\Taskband";
    const string RunKey = @"Software\Microsoft\Windows\CurrentVersion\Run";

    static readonly Tweak[] Tweaks =
    [
        new("Ausrichtung", Adv, "TaskbarAl", 1, ["Links", "Mitte"]),
        new("Suche", Search, "SearchboxTaskbarMode", 1, ["Ausgeblendet", "Nur Symbol", "Suchfeld", "Schaltfläche"]),
        new("Gruppieren / Beschriftung", Adv, "TaskbarGlomLevel", 0, ["Immer gruppieren, keine Beschriftung", "Wenn Taskleiste voll", "Nie gruppieren"]),
        new("Aufgabenansicht-Button", Adv, "ShowTaskViewButton", 1),
        new("Widgets", Adv, "TaskbarDa", 1),
        new("Copilot-Button", Adv, "ShowCopilotButton", 1),
        new("Chat/Teams-Button", Adv, "TaskbarMn", 1),
        new("Badges (Zähler auf Icons)", Adv, "TaskbarBadges", 1),
        new("Blinkende Apps", Adv, "TaskbarFlashing", 1),
        new("Sekunden in der Uhr", Adv, "ShowSecondsInSystemClock", 0),
        new("Desktop-anzeigen-Ecke ganz rechts", Adv, "TaskbarSd", 1),
        new("Taskleiste auf allen Monitoren", Adv, "MMTaskbarEnabled", 1),
        new("\"Task beenden\" im Rechtsklickmenü", Adv + @"\TaskbarDeveloperSettings", "TaskbarEndTask", 0),
    ];
    static readonly Dictionary<string, (string English, string German)> TweakHints = new()
    {
        ["TaskbarAl"] = ("Where the app icons sit: on the left like Windows 10, or centered.", "Wo die App-Symbole sitzen: links wie bei Windows 10 oder mittig."),
        ["SearchboxTaskbarMode"] = ("How Windows Search appears on the taskbar.", "Wie die Windows-Suche auf der Taskleiste erscheint."),
        ["TaskbarGlomLevel"] = ("Whether the windows of one app share a single button, and when window names are shown.", "Ob die Fenster einer App einen gemeinsamen Button teilen und wann Fensternamen angezeigt werden."),
        ["ShowTaskViewButton"] = ("Button for Task View, the overview of open windows and desktops.", "Button für die Aufgabenansicht, die Übersicht über offene Fenster und Desktops."),
        ["TaskbarDa"] = ("Weather and news panel on the left of the taskbar.", "Wetter- und Newsbereich links auf der Taskleiste."),
        ["ShowCopilotButton"] = ("Button that opens Copilot.", "Button, der Copilot öffnet."),
        ["TaskbarMn"] = ("Teams chat button on older Windows 11 versions.", "Teams-Chat-Button auf älteren Windows-11-Versionen."),
        ["TaskbarBadges"] = ("Small counters on app icons, for example for unread mail.", "Kleine Zähler auf App-Symbolen, zum Beispiel für ungelesene Mails."),
        ["TaskbarFlashing"] = ("Apps that need your attention blink orange.", "Apps, die deine Aufmerksamkeit brauchen, blinken orange."),
        ["ShowSecondsInSystemClock"] = ("Shows seconds in the Windows clock. Uses a little more power.", "Zeigt Sekunden in der Windows-Uhr. Braucht etwas mehr Energie."),
        ["TaskbarSd"] = ("Clicking the far right edge of the taskbar shows the desktop.", "Ein Klick auf den äußersten rechten Rand der Taskleiste zeigt den Desktop."),
        ["MMTaskbarEnabled"] = ("Shows a taskbar on every monitor, not only on the main one.", "Zeigt auf jedem Monitor eine Taskleiste, nicht nur auf dem Hauptmonitor."),
        ["TaskbarEndTask"] = ("Adds \"End task\" to the right-click menu of taskbar apps, to close apps that stopped responding.", "Fügt dem Rechtsklickmenü von Taskleisten-Apps \"Task beenden\" hinzu, um hängende Apps zu schließen."),
    };
    static readonly Dictionary<string, int> CleanValues = new()
    {
        ["SearchboxTaskbarMode"] = 0,
        ["ShowTaskViewButton"] = 0,
        ["TaskbarDa"] = 0,
        ["ShowCopilotButton"] = 0,
        ["TaskbarMn"] = 0,
        ["TaskbarBadges"] = 0,
        ["TaskbarFlashing"] = 0,
    };

    readonly Settings s = Settings.Load();
    ThemePicker? themePickerControl;
    CheckBox? followThemeToggle;
    Action? refreshAppearance;
    readonly System.Windows.Forms.Timer timer = new() { Interval = 100 };
    readonly AltSettingsButton altButton;
    readonly DesignClock clock = new();
    readonly TaskbarEdgeHandle edgeHandle = new();
    readonly FullscreenTaskbarReveal fullscreenReveal = new();
    readonly MediaRail mediaRail;
    IStackPopup? stackPreview;
    IntPtr stackPreviewBar;
    int stackPreviewSlot = -1;
    readonly CancellationTokenSource workspaceStop = new();
    readonly ProgramHider programHider = new();
    ReleaseUpdater? updater;
    bool updateReady;
    readonly NotifyIcon tray;
    readonly SettingsShell settingsShell;
    readonly HashSet<string> builtPages = new(StringComparer.Ordinal);
    readonly List<SettingsIllustration> illustrations = [];
    TableLayoutPanel grid = null!;
    bool startHidden, exiting, reverting, openHotkeyWasDown, pinnedRevealed, rightRevealed, lastPinnedHidden, lastMaximized, updaterStarted;
    bool presentationMode, presentationHotkeyWasDown, folderHotkeyWasDown;
    DateTimeOffset? focusSessionEnd;
    CheckBox? presentationToggle;
    ToolStripMenuItem? presentationMenu;
    long nextProgramScan, nextVisualRefresh, nextClockRefresh, rightRevealUntil, nextStackDensity;
    int lastEffectiveTrayMask = -1;
    ulong appliedStackRanges = ulong.MaxValue;
    int appliedStackFlags = -1;
    bool stackCollapseActive = true;
    bool nativeLayoutReady;
    IntPtr seenTapWindow;
    long nextMonitorRefresh;
    long nextSceneCheck;
    long pendingDisplayCheckUntil;
    int lastMonitorCount = Screen.AllScreens.Length;
    bool restoringDockWorkspace;
    string? activeAutoSceneId;
    SceneSnapshot? beforeAutoScene;
    int lastProfileHotkey;
    int lastStackShortcutMask;
    void UpdateClocks()
    {
        if (s.HideTaskbar || presentationMode || (s.ClockLayout == 0 &&
            !s.MonitorLayouts.Any(layout => layout.Version == 1 && layout.ClockEnabled && layout.ClockLayout > 0)))
        {
            clock.HideAll();
            return;
        }
        clock.SetWorldZones(s.WorldTimeZoneIds);
        var pointer = Cursor.Position;
        bool altDown = AltSettingsButton.AltDown;
        clock.Update((screen, bar) =>
        {
        var visual = MonitorLayouts.Resolve(screen, s, s.MonitorLayouts, nativeLayoutReady);
        if (visual.ClockLayout == 0) return new MonitorClock(0, visual.SecondaryTimeZoneId); // nothing to place
        var overrideLayout = nativeLayoutReady ? MonitorLayouts.ForScreen(screen, s.MonitorLayouts) : null;
        var modes = overrideLayout?.NativeVisibilityEnabled == true && overrideLayout.RightModes is { Length: 4 }
            ? overrideLayout.RightModes : s.RightModes!;
        bool pointerRevealed = bar != Rectangle.Empty && RightAreaModes.HasMousePeek(modes) && NearRightArea(bar, pointer);
        var layout = !s.HideTaskbar && !presentationMode && visual.ClockAllowed &&
            RightAreaModes.ClockVisible(modes, rightRevealed || altDown, pointerRevealed) ? visual.ClockLayout : 0;
            return new MonitorClock(layout, visual.SecondaryTimeZoneId);
        });
    }

    bool HasNativeLayoutOverrides() => s.MonitorLayouts.Any(layout => layout.Version == 1 &&
        (layout.AppearanceEnabled || layout.NativeVisibilityEnabled || layout.NativePinnedEnabled || layout.NativeStacksEnabled));

    bool SendMonitorLayouts(bool altDown, Point pointer)
    {
        var tap = Taskbar.NativeTapWindow;
        if (tap == IntPtr.Zero) return false;
        var bars = MonitorTaskbars.Enumerate();
        if (bars.Count == 0 || bars.Count > 8) return false;
        var foreground = Taskbar.ForegroundWindow;
        var foregroundScreen = foreground == IntPtr.Zero ? null : Screen.FromHandle(foreground);
        bool maximized = Taskbar.ActiveWindowMaximized;
        bool sampleAppIcon = s.AppAccent || s.MonitorLayouts.Any(layout => layout.AppAccent);
        int? appTint = sampleAppIcon || s.AppAccentColors.Count > 0
            ? AppAccent.ForegroundColor(foreground, sampleAppIcon, s.AppAccentColors) : null;
        var entries = new List<MonitorTapEntry>(bars.Count);
        foreach (var bar in bars)
        {
            var layout = MonitorLayouts.ForScreen(bar.Screen, s.MonitorLayouts);
            var visual = MonitorLayouts.Resolve(bar.Screen, s, s.MonitorLayouts, true);
            bool activeHere = foregroundScreen != null &&
                string.Equals(foregroundScreen.DeviceName, bar.Screen.DeviceName, StringComparison.OrdinalIgnoreCase);
            int style = visual.ContextStyle && maximized && activeHere ? visual.MaximizedStyle : visual.Style;
            var (accentState, accentColor) = MonitorAccent.Resolve(bar.Screen, visual, activeHere, maximized, appTint);
            var modes = layout?.NativeVisibilityEnabled == true && layout.RightModes is { Length: 4 }
                ? layout.RightModes : s.RightModes!;
            bool pointerOnBar = bar.Bounds.Contains(pointer);
            bool pointerRevealed = RightAreaModes.HasMousePeek(modes) && NearRightArea(bar.Bounds, pointer);
            bool focusActive = focusSessionEnd is { } focusEnd && DateTimeOffset.UtcNow < focusEnd;
            uint trayMask = (uint)(presentationMode || focusActive ? 31 : RightAreaModes.HiddenMask(modes,
                altDown || rightRevealed, pointerRevealed));
            // Copy only for a per-monitor stack override; this runs every 200 ms for every taskbar.
            var stacks = s.AppStacks;
            if (layout?.NativeStacksEnabled == true)
            {
                stacks = stacks.Copy();
                stacks.Enabled = true;
                var visible = (layout.VisibleStackIds ?? []).ToHashSet(StringComparer.OrdinalIgnoreCase);
                foreach (var group in stacks.Groups) group.Enabled = visible.Contains(group.Id.ToString("N"));
            }
            ulong spans = stacks.PackRanges();
            bool hidePinned = layout?.NativePinnedEnabled == true ? layout.HidePinnedUntilAlt && !altDown :
                s.HidePinnedUntilAlt && !pinnedRevealed;
            if (spans != 0 || stacks.IdentityMask != 0) hidePinned = false;
            uint keepPinned = (uint)(layout?.NativePinnedEnabled == true ? Math.Clamp(layout.KeepPinnedCount, 0, 5) : s.KeepPinnedCount);
            // Alt, pointer and collapse only matter to stacks; leaving them out for bars without stacks
            // keeps the tap from reapplying every taskbar item each time the pointer crosses the bar.
            bool stacksHere = spans != 0 || stacks.IdentityMask != 0;
            uint flags = (uint)((style > 0 ? 1 : 0) | (hidePinned ? 2 : 0) | (stacksHere && altDown ? 4 : 0) |
                (stacksHere && pointerOnBar ? 8 : 0) | (stacksHere && stackCollapseActive ? 16 : 0));
            entries.Add(new MonitorTapEntry(bar.Handle, spans, trayMask, flags, keepPinned,
                (uint)accentState, unchecked((uint)accentColor), (uint)stacks.IdentityMask));
        }
        return MonitorTapProtocol.Send(tap, entries);
    }
    IEnumerable<string> CurrentHiddenPrograms => (s.HiddenPrograms ?? []).Concat(presentationMode ? s.PresentationHiddenPrograms ?? [] : []);

    bool? lastSystemLight;

    // Applies the light/dark theme only when Windows' mode actually changed (or the user just
    // changed the follow settings). winBar's own WM_SETTINGCHANGE broadcasts also land here and
    // must not undo a profile, scene or accent choice the user made under the same Windows mode.
    void SyncWindowsTheme(bool force = false)
    {
        if (!s.FollowWindowsTheme) { lastSystemLight = null; return; }
        bool light = Registry.GetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "SystemUsesLightTheme", 0) is int value && value != 0;
        if (!force && lastSystemLight == light) return;
        lastSystemLight = light;
        var theme = ThemeCatalog.Find(light ? s.LightThemeId : s.DarkThemeId) ??
            ThemeCatalog.Find(light ? "pearl" : "glass")!;
        if (ThemeCatalog.Match(s)?.Id == theme.Id) return;
        ThemeCatalog.ApplyTo(s, theme);
        s.Save();
        themePickerControl?.SetSelectedTheme(theme.Id);
        refreshAppearance?.Invoke();
        RefreshIllustrations();
        nextVisualRefresh = nextMonitorRefresh = 0;
    }

    void DisableWindowsThemeFollow()
    {
        if (!s.FollowWindowsTheme) return;
        s.FollowWindowsTheme = false;
        if (followThemeToggle != null) followThemeToggle.Checked = false;
    }

    internal static Icon AppIcon(Size size)
    {
        using var stream = typeof(MainForm).Assembly.GetManifestResourceStream("winbar.ico")!;
        return new Icon(stream, size);
    }

    public MainForm(bool startHidden)
    {
        this.startHidden = startHidden;
        Localization.Configure(s.Language);
        MainSettingsTranslations.Register();
        settingsShell = new SettingsShell();
        Text = Localization.T("winBar · Settings", "winBar · Einstellungen");
        ClientSize = new Size(LogicalToDeviceUnits(960), Math.Min(LogicalToDeviceUnits(700), Screen.PrimaryScreen!.WorkingArea.Height * 9 / 10));
        MinimumSize = new Size(LogicalToDeviceUnits(740), LogicalToDeviceUnits(500));
        StartPosition = FormStartPosition.CenterScreen;
        Icon = AppIcon(SystemInformation.IconSize);
        Controls.Add(settingsShell);
        altButton = new AltSettingsButton(OpenWindow, ChooseFocusSession, ShowPowerQuickMenu, ShowWorkspaceQuickMenu);
        mediaRail = new MediaRail(this);

        Header("Aussehen");
        Section("Choose a theme", "Design auswählen");
        foreach (var json in s.SharedThemes.Take(16))
            try { ThemeCatalog.RegisterShared(ThemePackage.Import(json)); }
            catch (Exception ex) when (ex is InvalidDataException or JsonException) { }
        SyncWindowsTheme();
        var themePicker = new ThemePicker();
        themePickerControl = themePicker;
        themePicker.SetSelectedTheme(ThemeCatalog.Match(s)?.Id);
        themePicker.ThemeSelected += theme =>
        {
            DisableWindowsThemeFollow();
            ThemeCatalog.ApplyTo(s, theme);
            s.Save();
            refreshAppearance?.Invoke();
            RefreshIllustrations();
            nextVisualRefresh = 0;
        };
        themePicker.Tag = Ui.OutsideCard;
        Add(themePicker);
        Section("Automatic light and dark", "Automatisch hell und dunkel");
        var followWindowsTheme = Check("Follow Windows light/dark mode", s.FollowWindowsTheme);
        followThemeToggle = followWindowsTheme;
        Hint("When Windows switches between light and dark mode, winBar switches to the matching theme below.",
            "Wenn Windows zwischen hellem und dunklem Modus wechselt, wechselt winBar zum passenden Design darunter.");
        var themeChoices = ThemeCatalog.All.Take(6).Select(theme => theme.Name).ToArray();
        var themeIds = ThemeCatalog.All.Take(6).Select(theme => theme.Id).ToArray();
        var lightTheme = Combo("Light mode theme", themeChoices,
            Math.Max(0, Array.IndexOf(themeIds, s.LightThemeId)));
        var darkTheme = Combo("Dark mode theme", themeChoices,
            Math.Max(0, Array.IndexOf(themeIds, s.DarkThemeId)));
        lightTheme.Enabled = darkTheme.Enabled = s.FollowWindowsTheme;
        followWindowsTheme.CheckedChanged += (_, _) =>
        {
            if (reverting) return;
            s.FollowWindowsTheme = followWindowsTheme.Checked;
            lightTheme.Enabled = darkTheme.Enabled = followWindowsTheme.Checked;
            s.Save(); SyncWindowsTheme(force: true);
        };
        lightTheme.SelectedIndexChanged += (_, _) =>
        {
            if (reverting) return;
            s.LightThemeId = themeIds[lightTheme.SelectedIndex];
            s.Save(); SyncWindowsTheme(force: true);
        };
        darkTheme.SelectedIndexChanged += (_, _) =>
        {
            if (reverting) return;
            s.DarkThemeId = themeIds[darkTheme.SelectedIndex];
            s.Save(); SyncWindowsTheme(force: true);
        };
        var themeActions = new FlowLayoutPanel { AutoSize = true, WrapContents = true, Margin = Padding.Empty };
        var exportTheme = new ModernButton { Text = "Design teilen…", AutoSize = true };
        exportTheme.Click += (_, _) =>
        {
            using var file = new System.Windows.Forms.SaveFileDialog { Filter = "winBar-Design (*.json)|*.json", FileName = "winbar-design.json" };
            if (file.ShowDialog(this) != DialogResult.OK) return;
            var name = Path.GetFileNameWithoutExtension(file.FileName);
            if (string.IsNullOrWhiteSpace(name)) name = "Eigenes Design";
            name = name[..Math.Min(name.Length, 32)];
            var color = Color.FromArgb(s.Color | unchecked((int)0xFF000000));
            var current = ThemeCatalog.Match(s) ?? new ThemeDefinition("custom", name, "Eigenes winBar-Design",
                s.Style, s.Color, s.AutoContrast, s.ContextStyle, s.MaximizedStyle, color, color, color);
            try { ThemePackage.ExportFile(file.FileName, current); }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
            { MessageBox.Show($"Design konnte nicht gespeichert werden:\n{ex.Message}", Text, MessageBoxButtons.OK, MessageBoxIcon.Warning); }
        };
        var importTheme = new ModernButton { Text = "Design laden…", AutoSize = true };
        importTheme.Click += (_, _) =>
        {
            using var file = new System.Windows.Forms.OpenFileDialog { Filter = "winBar-Design (*.json)|*.json", CheckFileExists = true };
            if (file.ShowDialog(this) != DialogResult.OK) return;
            try
            {
                var theme = ThemePackage.ImportFile(file.FileName);
                if (!ThemeCatalog.RegisterShared(theme)) throw new InvalidDataException("Zu viele Designs gespeichert.");
                var json = ThemePackage.Export(theme);
                s.SharedThemes.RemoveAll(saved =>
                {
                    try { return ThemePackage.Import(saved).Id == theme.Id; }
                    catch (InvalidDataException) { return false; }
                });
                s.SharedThemes.Add(json);
                DisableWindowsThemeFollow();
                ThemeCatalog.ApplyTo(s, theme);
                s.Save();
                themePicker.RefreshThemes();
                refreshAppearance?.Invoke();
                nextVisualRefresh = 0;
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or InvalidDataException)
            { MessageBox.Show($"Design konnte nicht geladen werden:\n{ex.Message}", Text, MessageBoxButtons.OK, MessageBoxIcon.Warning); }
        };
        themeActions.Controls.AddRange([exportTheme, importTheme]);
        themeActions.Tag = Ui.OutsideCard;
        Add(themeActions);
        Guide(SettingsIllustrationKind.Appearance);
        Section("Style and color", "Stil und Farbe");
        var style = Combo("Stil", ["Standard", "Komplett transparent", "Farbe (getönt)", "Blur", "Acrylic", "Kontrast-Transparent"], s.Style);
        (string, string)[] styleHints =
        [
            ("Windows draws the taskbar as usual.", "Windows zeichnet die Taskleiste wie gewohnt."),
            ("No background at all; only icons and text stay visible.", "Gar kein Hintergrund; nur Symbole und Text bleiben sichtbar."),
            ("A flat color layer in the color and opacity below.", "Eine flache Farbfläche in der Farbe und Deckkraft darunter."),
            ("Blurs whatever is behind the taskbar and adds a light tint.", "Zeichnet alles hinter der Taskleiste unscharf und tönt es leicht."),
            ("Frosted glass like Windows menus: blur plus a stronger tint.", "Milchglas wie in Windows-Menüs: Unschärfe plus kräftigere Tönung."),
            ("Transparent, but darkens on bright wallpapers so icons stay readable.", "Transparent, wird aber auf hellen Hintergründen dunkler, damit Symbole lesbar bleiben."),
        ];
        OptionHint(style, styleHints);
        var colorBtn = new ModernButton { FlatStyle = FlatStyle.Flat, AutoSize = true };
        colorBtn.Click += (_, _) =>
        {
            using var dlg = new ColorDialog { Color = Color.FromArgb(s.Color | unchecked((int)0xFF000000)), FullOpen = true };
            if (dlg.ShowDialog() == DialogResult.OK) { DisableWindowsThemeFollow(); s.Color = (s.Color & unchecked((int)0xFF000000)) | (dlg.Color.ToArgb() & 0xFFFFFF); s.Save(); ShowColor(); RefreshIllustrations(); nextVisualRefresh = 0; }
        };
        var colorLbl = Caption("Farbe");
        Add(colorBtn, colorLbl);
        var alphaLbl = Caption("");
        var alpha = new OpacitySlider { Value = (s.Color >> 24) & 0xFF };
        alpha.ValueChanged += (_, _) =>
        {
            if (reverting) return;
            DisableWindowsThemeFollow();
            s.Color = (alpha.Value << 24) | (s.Color & 0xFFFFFF);
            if (!alpha.IsDragging) s.Save();
            ShowAlpha(); ShowColor(); RefreshIllustrations(); nextVisualRefresh = 0;
        };
        alpha.DragCompleted += (_, _) => s.Save();
        Add(alpha, alphaLbl);
        var opacityHint = new Label { AutoSize = true, ForeColor = SystemColors.GrayText };
        Add(opacityHint, Caption(""));
        style.SelectedIndexChanged += (_, _) =>
        {
            if (reverting) return;
            DisableWindowsThemeFollow();
            s.Style = style.SelectedIndex;
            if (s.Style == 4) NormalizeAcrylicColor();
            s.Save(); ShowStyle(); RefreshIllustrations(); nextVisualRefresh = 0;
        };
        ShowColor(); ShowAlpha(); ShowStyle();

        void ShowColor()
        {
            var c = Color.FromArgb(s.Color | unchecked((int)0xFF000000));
            bool usesTint = MonitorAccent.UsesManualTint(s.Style) ||
                (s.ContextStyle && MonitorAccent.UsesManualTint(s.MaximizedStyle));
            bool canChoose = usesTint && !s.AutoContrast && !s.AppAccent && !s.WallpaperAccent;
            colorBtn.BackColor = canChoose ? c : Color.FromArgb(239, 243, 249);
            colorBtn.ForeColor = canChoose && c.GetBrightness() <= 0.5f ? Color.White : Color.FromArgb(39, 58, 83);
            colorBtn.Text = canChoose ? $"#{c.R:X2}{c.G:X2}{c.B:X2}  –  {Localization.T("change…", "ändern…")}" :
                !usesTint ? s.Style == 5 ? Localization.T("Color adapts automatically", "Farbe passt sich automatisch an") :
                    Localization.T("Choose a tinted style", "Getönten Stil wählen") :
                s.AutoContrast ? Localization.T("Color follows Windows", "Farbe folgt Windows") :
                s.WallpaperAccent ? Localization.T("Color follows the wallpaper", "Farbe folgt dem Hintergrundbild") :
                Localization.T("Color follows the active app", "Farbe folgt der aktiven App");
            themePicker.SetSelectedTheme(ThemeCatalog.Match(s)?.Id);
        }
        void ShowAlpha() => alphaLbl.Text = Localization.T("Opacity", "Deckkraft");
        void NormalizeAcrylicColor()
        {
            if ((s.Color & unchecked((int)0xFF000000)) != 0) return;
            int rgb = s.Color & 0xFFFFFF;
            s.Color = unchecked((int)0xA0000000) | (rgb == 0 ? 0x002A405A : rgb);
            alpha.Value = (s.Color >> 24) & 0xFF;
            ShowColor(); ShowAlpha();
        }
        // Only Farbe/Blur/Acrylic use the color; "transparent" always sends 0.
        void ShowStyle()
        {
            bool usesTint = MonitorAccent.UsesManualTint(s.Style) ||
                (s.ContextStyle && MonitorAccent.UsesManualTint(s.MaximizedStyle));
            colorBtn.Enabled = colorLbl.Enabled = usesTint && !s.AutoContrast && !s.AppAccent && !s.WallpaperAccent;
            alpha.Enabled = alphaLbl.Enabled = usesTint;
            opacityHint.Text = !usesTint && (s.Style == 5 || (s.ContextStyle && s.MaximizedStyle == 5))
                ? Localization.T("Contrast clear stays subtle on dark backgrounds and adds a dark tint on bright ones.",
                    "Kontrast-Transparent bleibt auf dunklem Hintergrund dezent und tönt auf hellem dunkler.")
                : !usesTint
                ? Localization.T("Choose Tinted color, Blur or Acrylic to adjust opacity.", "Wähle Getönt, Blur oder Acrylic, um die Deckkraft einzustellen.")
                : Localization.T("Drag anywhere on the bar or use the arrow keys.", "Ziehe an einer beliebigen Stelle oder nutze die Pfeiltasten.");
            ShowColor();
        }

        Section("Color sources", "Farbquellen");
        var autoContrast = Check("Tönung an Windows-Akzent und hell/dunkel anpassen", s.AutoContrast);
        Hint("Takes the tint from your Windows accent color and adjusts it when Windows switches between light and dark.",
            "Übernimmt die Tönung aus deiner Windows-Akzentfarbe und passt sie an, wenn Windows zwischen hell und dunkel wechselt.");
        var wallpaperAccent = Check(Localization.T("Tint from each display's wallpaper", "Tönung aus dem Hintergrundbild je Monitor"), s.WallpaperAccent);
        Hint("Each monitor gets a calm tint taken from its own wallpaper.", "Jeder Monitor bekommt eine ruhige Tönung aus seinem eigenen Hintergrundbild.");
        var appAccent = Check("Tönung aus dem Symbol der aktiven App ableiten", s.AppAccent);
        autoContrast.CheckedChanged += (_, _) =>
        {
            if (reverting) return;
            s.AutoContrast = autoContrast.Checked;
            if (s.AutoContrast) { s.WallpaperAccent = false; wallpaperAccent.Checked = false; }
            s.Save(); ShowStyle(); RefreshIllustrations(); nextVisualRefresh = 0;
        };
        wallpaperAccent.CheckedChanged += (_, _) =>
        {
            if (reverting) return;
            s.WallpaperAccent = wallpaperAccent.Checked;
            if (s.WallpaperAccent)
            {
                s.AutoContrast = s.AppAccent = false;
                reverting = true; autoContrast.Checked = appAccent.Checked = false; reverting = false;
                WallpaperAccent.Invalidate();
            }
            s.Save(); ShowStyle(); RefreshIllustrations(); nextVisualRefresh = nextMonitorRefresh = 0;
        };
        appAccent.CheckedChanged += (_, _) =>
        {
            if (reverting) return;
            s.AppAccent = appAccent.Checked;
            if (s.AppAccent) { s.WallpaperAccent = false; wallpaperAccent.Checked = false; }
            AppAccent.Invalidate(); s.Save(); ShowStyle(); RefreshIllustrations(); nextVisualRefresh = 0;
        };
        var appAccentColors = new ModernButton { Text = Localization.T("Remember app colors…", "App-Farben merken…"),
            AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        appAccentColors.Click += (_, _) =>
        {
            using var dialog = new AppAccentColorsDialog(s.AppAccentColors);
            if (dialog.ShowDialog(this) != DialogResult.OK) return;
            s.AppAccentColors = dialog.Colors;
            AppAccent.Invalidate();
            s.Save(); nextVisualRefresh = nextMonitorRefresh = 0;
        };
        var appColorAction = new FlowLayoutPanel { AutoSize = true, WrapContents = false, Margin = Padding.Empty };
        appColorAction.Controls.Add(appAccentColors);
        Add(appColorAction, Caption(Localization.T("App colors", "App-Farben")));
        Hint("For tinted styles. The active app icon is read only when you switch apps; the color stays subtle.",
            "Bei getönten Looks. Das App-Symbol wird nur beim Programmwechsel gelesen; die Farbe bleibt dezent.",
            alignWithControl: true);

        Section("Quick styles", "Schnell-Looks");
        var looks = new FlowLayoutPanel { AutoSize = true, WrapContents = true, Margin = Padding.Empty };
        foreach (var (label, lookStyle, lookColor) in new (string, int, int)[]
        {
            ("Clear", 1, 0),
            ("Frost", 3, unchecked((int)0xA01B2940)),
            ("Solid", 2, unchecked((int)0xE0222936)),
        })
        {
            var button = new ModernButton { Text = label, AutoSize = true, Padding = new Padding(10, 4, 10, 4) };
            button.Click += (_, _) =>
            {
                DisableWindowsThemeFollow();
                s.Color = lookColor;
                s.Style = lookStyle;
                s.AutoContrast = s.WallpaperAccent = s.AppAccent = false;
                AppAccent.Invalidate();
                s.Save();
                refreshAppearance?.Invoke();
                ShowColor(); ShowAlpha(); ShowStyle(); RefreshIllustrations();
                nextVisualRefresh = nextMonitorRefresh = 0;
            };
            looks.Controls.Add(button);
        }
        Add(looks);
        Hint("Each button sets style, color and opacity in one click.", "Jeder Button setzt Stil, Farbe und Deckkraft mit einem Klick.");
        Section("Maximized windows", "Maximierte Fenster");
        var contextStyle = Check("Bei maximierten Fenstern anderen Stil verwenden", s.ContextStyle);
        Hint("While a window fills the screen, the taskbar uses the style below, for example solid instead of transparent.",
            "Solange ein Fenster maximiert ist, nutzt die Taskleiste den Stil darunter, zum Beispiel deckend statt transparent.");
        var maximizedStyle = Combo("Stil bei maximiertem Fenster", ["Standard", "Transparent", "Farbe (getönt)", "Blur", "Acrylic", "Kontrast-Transparent"], s.MaximizedStyle);
        maximizedStyle.Enabled = s.ContextStyle;
        contextStyle.CheckedChanged += (_, _) => { if (reverting) return; s.ContextStyle = contextStyle.Checked; maximizedStyle.Enabled = s.ContextStyle; s.Save(); ShowStyle(); RefreshIllustrations(); nextVisualRefresh = 0; };
        maximizedStyle.SelectedIndexChanged += (_, _) =>
        {
            if (reverting) return;
            s.MaximizedStyle = maximizedStyle.SelectedIndex;
            if (s.MaximizedStyle == 4) NormalizeAcrylicColor();
            s.Save(); ShowStyle(); RefreshIllustrations(); nextVisualRefresh = 0;
        };

        Header("Verhalten");
        Section("Visibility", "Sichtbarkeit");
        var autoHide = Check("Automatisch ausblenden", Taskbar.AutoHide);
        autoHide.CheckedChanged += (_, _) => { if (!reverting) Taskbar.AutoHide = autoHide.Checked; };
        Hint("Windows hides the taskbar until you move the pointer to the screen edge.",
            "Windows blendet die Taskleiste aus, bis du den Mauszeiger an den Bildschirmrand bewegst.");
        var edgeHandleToggle = Check(Localization.T("Show a subtle edge handle while the taskbar is hidden",
            "Schmalen Griff am Rand zeigen, wenn die Taskleiste verborgen ist"), s.EdgeHandle);
        edgeHandleToggle.CheckedChanged += (_, _) =>
        {
            if (reverting) return;
            s.EdgeHandle = edgeHandleToggle.Checked;
            s.Save();
            edgeHandle.Update(s.EdgeHandle && !presentationMode, s.HideTaskbar, s);
        };
        Hint("Only appears with Windows auto-hide. The handle never blocks the screen edge.",
            "Erscheint nur beim automatischen Ausblenden. Der Griff blockiert den Bildschirmrand nicht.");
        var animationLink = new ModernButton { Text = "Entrance and icon animations…", AutoSize = true };
        animationLink.Click += (_, _) => settingsShell.ShowPage("motion");
        Add(animationLink);
        var hide = Check("Taskleiste komplett verstecken (solange App läuft)", s.HideTaskbar);
        hide.CheckedChanged += (_, _) => { if (reverting) return; s.HideTaskbar = hide.Checked; if (!hide.Checked) Taskbar.Show(true); s.Save(); };
        Hint("The taskbar stays hidden, even at the screen edge. Turn this off or quit winBar to bring it back.",
            "Die Taskleiste bleibt versteckt, auch am Bildschirmrand. Schalte dies aus oder beende winBar, um sie zurückzuholen.");
        Guide(SettingsIllustrationKind.Taskbar);
        Section("Startup", "Autostart");
        var auto = Check("Mit Windows starten (im Tray)", Autostart);
        auto.CheckedChanged += (_, _) => { if (!reverting) Autostart = auto.Checked; };
        Hint("winBar starts hidden in the notification area when you sign in, so your settings apply right away.",
            "winBar startet beim Anmelden unsichtbar im Infobereich, damit deine Einstellungen sofort gelten.");
        Section("One-click cleanup", "Aufräumen mit einem Klick");
        var cleanControls = new List<Control>();
        var refreshControls = new List<Action>();
        refreshControls.Add(() => autoHide.Checked = Taskbar.AutoHide);
        refreshControls.Add(() => auto.Checked = Autostart);
        var cleanButton = new ModernButton { AutoSize = true, Primary = true };
        cleanButton.Click += (_, _) => ToggleClean();
        Add(cleanButton, Caption("Clean-Profil"));
        Add(new Label { Text = "Blendet Suche, Widgets, Aufgabenansicht, Badges und Tray-Symbole gemeinsam aus. Ein zweiter Klick stellt deine vorherigen Werte wieder her.", AutoSize = true, ForeColor = SystemColors.GrayText });

        Header("Animationen");
        Section("Taskbar entrance", "Taskleisten-Einblendung");
        var previewEntrance = new ModernButton { Text = "Preview entrance", AutoSize = true, Enabled = s.EntranceAnimation != 0 };
        int DurationFromSlider(int value) => 450 - (int)Math.Round(value * 370.0 / 255);
        int SliderFromDuration(int duration) => (int)Math.Round((450 - Math.Clamp(duration, 80, 450)) * 255.0 / 370);
        var entranceSpeed = new OpacitySlider
        {
            Value = SliderFromDuration(s.EntranceDurationMs),
            FormatValue = value => $"{DurationFromSlider(value)} ms",
            AccessibleName = Localization.T("Entrance speed", "Einblendgeschwindigkeit"),
            Enabled = s.EntranceAnimation != 0
        };
        var entranceAnimation = Combo("Entrance animation", ["Windows default", "Rise", "Fade", "Glide and fade"], s.EntranceAnimation);
        OptionHint(entranceAnimation,
            ("Windows slides the taskbar in as usual.", "Windows schiebt die Taskleiste wie gewohnt herein."),
            ("The taskbar rises up from the screen edge.", "Die Taskleiste gleitet vom Bildschirmrand nach oben."),
            ("The taskbar fades in.", "Die Taskleiste wird sanft eingeblendet."),
            ("The taskbar glides in while it fades in.", "Die Taskleiste gleitet herein und wird dabei eingeblendet."));
        entranceAnimation.SelectedIndexChanged += (_, _) =>
        {
            if (reverting) return;
            s.EntranceAnimation = entranceAnimation.SelectedIndex;
            previewEntrance.Enabled = s.EntranceAnimation != 0;
            entranceSpeed.Enabled = s.EntranceAnimation != 0;
            s.Save();
            Taskbar.PollEntrance(s.EntranceAnimation, s.EntranceDurationMs, !s.HideTaskbar);
            nextVisualRefresh = 0;
        };
        entranceSpeed.ValueChanged += (_, _) =>
        {
            if (reverting) return;
            s.EntranceDurationMs = DurationFromSlider(entranceSpeed.Value);
            if (!entranceSpeed.IsDragging) s.Save();
        };
        entranceSpeed.DragCompleted += (_, _) => s.Save();
        Add(entranceSpeed, Caption("Entrance speed"));
        Add(new Label { Text = "Drag right for faster motion. This controls winBar's visual entrance; Windows keeps its own auto-hide timing.", AutoSize = true, ForeColor = SystemColors.GrayText });
        var entrancePreview = new EntranceMotionPreview();
        Add(entrancePreview);
        Add(new Label { Text = "Plays when an auto-hidden taskbar appears. Off when Windows reduces motion; no animation runs while the bar stays visible.", AutoSize = true, ForeColor = SystemColors.GrayText });
        previewEntrance.Click += (_, _) => entrancePreview.Play(s.EntranceAnimation, s.EntranceDurationMs);
        Add(previewEntrance);
        Section("Icon hover", "Icon-Hover");
        var hoverAnimation = Combo("Hover animation", ["Off", "Magnify", "Lift", "Quick pop"], s.HoverAnimation);
        OptionHint(hoverAnimation,
            ("Icons stay still when you point at them.", "Symbole bleiben still, wenn du darauf zeigst."),
            ("The icon under the pointer smoothly zooms in.", "Das Symbol unter dem Mauszeiger zoomt sanft heran."),
            ("The icon under the pointer floats up a little.", "Das Symbol unter dem Mauszeiger schwebt ein Stück nach oben."),
            ("The icon under the pointer pops up with a soft bounce.", "Das Symbol unter dem Mauszeiger springt mit einem weichen Federn hervor."));
        hoverAnimation.SelectedIndexChanged += (_, _) =>
        {
            if (reverting) return;
            s.HoverAnimation = hoverAnimation.SelectedIndex;
            s.Save();
            Taskbar.SetHoverAnimation(s.HoverAnimation);
        };
        Add(new Label { Text = "The effect runs only while an app icon is hovered and follows Windows reduced-motion settings.", AutoSize = true, ForeColor = SystemColors.GrayText });

        Header("Uhr und Medien");
        Guide(SettingsIllustrationKind.Clock);
        Section("Clock", "Uhr");
        var clockLayout = Combo("Design-Uhr", ["Aus", "Nur Uhrzeit", "Uhrzeit und Datum"], s.ClockLayout);
        OptionHint(clockLayout,
            ("Windows shows its normal clock.", "Windows zeigt seine normale Uhr."),
            ("winBar draws a larger, styled clock with the time only.", "winBar zeichnet eine größere, gestaltete Uhr nur mit der Uhrzeit."),
            ("winBar draws a styled clock with time and date.", "winBar zeichnet eine gestaltete Uhr mit Uhrzeit und Datum."));
        clockLayout.SelectedIndexChanged += (_, _) =>
        {
            if (reverting) return;
            s.ClockLayout = clockLayout.SelectedIndex;
            s.ShowDesignClock = s.ClockLayout != 0;
            s.Save();
            RefreshIllustrations();
            UpdateClocks();
        };
        var primaryClock = Check("Design-Uhr nur auf dem Hauptmonitor", s.ClockOnPrimaryOnly);
        primaryClock.CheckedChanged += (_, _) => { if (reverting) return; s.ClockOnPrimaryOnly = primaryClock.Checked; s.Save(); UpdateClocks(); };
        Add(new Label { Text = "Die Uhr liegt über der Windows-Uhr. Klicks gehen weiterhin an Windows.", AutoSize = true, ForeColor = SystemColors.GrayText });
        var timeZones = TimeZoneInfo.GetSystemTimeZones().ToArray();
        var timeZoneOptions = new[] { "Aus" }.Concat(timeZones.Select(zone => zone.DisplayName)).ToArray();
        int selectedZone = Array.FindIndex(timeZones, zone => zone.Id == s.SecondaryTimeZoneId) + 1;
        var secondaryZone = Combo("Zweite Zeitzone bei Hover", timeZoneOptions, selectedZone);
        secondaryZone.SelectedIndexChanged += (_, _) =>
        {
            if (reverting) return;
            s.SecondaryTimeZoneId = secondaryZone.SelectedIndex == 0 ? null : timeZones[secondaryZone.SelectedIndex - 1].Id;
            s.Save();
            UpdateClocks();
        };
        var worldZoneControls = new List<ComboBox>(2);
        for (int extra = 0; extra < 2; extra++)
        {
            int slot = extra;
            string current = s.WorldTimeZoneIds.ElementAtOrDefault(slot) ?? "";
            var worldZone = Combo($"World time {extra + 1}", timeZoneOptions,
                Array.FindIndex(timeZones, zone => zone.Id == current) + 1);
            worldZoneControls.Add(worldZone);
            worldZone.SelectedIndexChanged += (_, _) =>
            {
                if (reverting) return;
                while (s.WorldTimeZoneIds.Count <= slot) s.WorldTimeZoneIds.Add("");
                s.WorldTimeZoneIds[slot] = worldZone.SelectedIndex == 0 ? "" : timeZones[worldZone.SelectedIndex - 1].Id;
                s.Save(); UpdateClocks();
            };
        }
        Add(new Label { Text = "Hover over the clock for world times and battery status. Up to three remote time zones appear in one compact card.",
            AutoSize = true, ForeColor = SystemColors.GrayText });
        Section("Media", "Medien");
        var mediaToggle = Check("Schmale Musik-Leiste bei Wiedergabe zeigen", s.ShowMediaRail);
        mediaToggle.CheckedChanged += (_, _) => { if (reverting) return; s.ShowMediaRail = mediaToggle.Checked; s.Save(); mediaRail.Update(s.ShowMediaRail, s.HideTaskbar); };
        Hint("While music or video plays, a thin progress line sits on the taskbar. Point at it for playback controls.",
            "Während Musik oder Video läuft, liegt eine dünne Fortschrittslinie auf der Taskleiste. Zeige darauf für die Wiedergabe-Tasten.");

        Header("Apps");
        Guide(SettingsIllustrationKind.Apps);
        Section("Pinned apps", "Angeheftete Apps");
        var pinned = Check("Angeheftete Apps erst mit Alt zeigen (experimentell)", s.HidePinnedUntilAlt);
        var favorites = Combo("Immer sichtbar", ["Keine", "Erstes Symbol", "Erste 2 Symbole", "Erste 3 Symbole", "Erste 4 Symbole", "Erste 5 Symbole"], s.KeepPinnedCount);
        favorites.Enabled = s.HidePinnedUntilAlt;
        pinned.CheckedChanged += (_, _) => { if (reverting) return; s.HidePinnedUntilAlt = pinned.Checked; favorites.Enabled = pinned.Checked; s.Save(); RefreshIllustrations(); nextVisualRefresh = 0; };
        favorites.SelectedIndexChanged += (_, _) => { if (reverting) return; s.KeepPinnedCount = favorites.SelectedIndex; s.Save(); RefreshIllustrations(); nextVisualRefresh = 0; };
        Add(new Label { Text = "Ordne deine Favoriten in Windows an den Anfang der angehefteten Apps. Laufende Apps bleiben sichtbar. Mit Alt erscheinen die übrigen Symbole, bis die Maus die Taskleiste verlässt.", AutoSize = true, ForeColor = SystemColors.GrayText });
        var wheelCycle = Check(Localization.T("Scroll over an app icon to switch its windows", "Mit dem Mausrad über einem App-Symbol durch dessen Fenster wechseln"), s.WheelCycleWindows);
        var wheelRestart = Hint("Restart Explorer once after updating to activate this gesture.",
            "Starte Explorer nach dem Update einmal neu, um diese Geste zu aktivieren.");
        wheelRestart.Visible = s.WheelCycleWindows && Taskbar.WheelNeedsExplorerRestart;
        wheelCycle.CheckedChanged += (_, _) =>
        {
            if (reverting) return;
            s.WheelCycleWindows = wheelCycle.Checked;
            wheelRestart.Visible = wheelCycle.Checked && Taskbar.WheelNeedsExplorerRestart;
            s.Save();
            nextVisualRefresh = 0;
        };
        Hint("Optional. Works for desktop apps with two or more open windows; precise wheels count one full notch.",
            "Optional. Funktioniert bei Desktop-Apps mit mindestens zwei offenen Fenstern; feine Mausräder zählen eine ganze Rastung.");
        Section("Focus and privacy", "Fokus und Privatsphäre");
        var focusLens = Check("Fokus-Linse: Nur aktive App und angeheftete Favoriten zeigen", s.FocusLens);
        focusLens.CheckedChanged += (_, _) =>
        {
            if (reverting) return;
            s.FocusLens = focusLens.Checked;
            s.Save();
            RefreshIllustrations();
            programHider.SetFocusLens(s.FocusLens, AltSettingsButton.AltDown, Taskbar.ForegroundWindow);
        };
        Add(new Label { Text = "Alt zeigt alle laufenden Apps. Wenn kein App-Fenster aktiv ist, bleiben alle erreichbar.", AutoSize = true, ForeColor = SystemColors.GrayText });
        var focusSessionButton = new ModernButton { Text = Localization.T("Start a focus session…", "Fokuszeit starten…"),
            AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        focusSessionButton.Click += (_, _) => ChooseFocusSession();
        Add(focusSessionButton);
        Section("Screen sharing", "Bildschirmfreigabe");
        presentationToggle = Check("Bildschirmfreigabe-Modus: rechten Bereich und private Apps verbergen", false);
        presentationToggle.CheckedChanged += (_, _) => SetPresentationMode(presentationToggle.Checked);
        var choosePrivate = new ModernButton { Text = "Private Apps auswählen…", AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        choosePrivate.Click += (_, _) =>
        {
            using var dialog = new HiddenProgramsDialog(s.PresentationHiddenPrograms);
            if (dialog.ShowDialog(this) != DialogResult.OK) return;
            s.PresentationHiddenPrograms = dialog.SelectedPaths;
            s.Save();
            if (presentationMode) programHider.Update(CurrentHiddenPrograms);
        };
        Add(choosePrivate);
        Hint("Ctrl+Alt+P toggles this mode. Private apps stay open; turn the mode off to show their buttons again.",
            "Strg+Alt+P schaltet diesen Modus um. Private Apps bleiben geöffnet; schalte ihn aus, um ihre Buttons wieder zu sehen.");
        Section("App stacks", "App-Stapel");
        var stackSettings = new ModernButton { Text = "App-Stapel einrichten…", AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        stackSettings.Click += (_, _) =>
        {
            using var dialog = new StackSettingsDialog(s.AppStacks);
            if (dialog.ShowDialog(this) != DialogResult.OK) return;
            s.AppStacks = dialog.Config;
            s.Save();
            pinned.Enabled = !s.AppStacks.Enabled;
            favorites.Enabled = !s.AppStacks.Enabled && s.HidePinnedUntilAlt;
            nextVisualRefresh = 0;
        };
        Add(stackSettings);
        Add(new Label { Text = Localization.T("Drag one taskbar app onto another to create a folder, or choose apps in the editor. Hover the folder to open it; Alt reveals its taskbar buttons.",
            "Ziehe eine Taskbar-App auf eine andere, um einen Ordner zu erstellen. Hover öffnet ihn; Alt zeigt die Taskbar-Buttons."), AutoSize = true, ForeColor = SystemColors.GrayText });
        pinned.Enabled = !s.AppStacks.Enabled;
        favorites.Enabled = !s.AppStacks.Enabled && s.HidePinnedUntilAlt;
        Section("Folder shelf", "Ordnerstapel");
        var folderList = new ListBox { Height = LogicalToDeviceUnits(82), IntegralHeight = false, Anchor = AnchorStyles.Left | AnchorStyles.Right };
        void RefreshFolders()
        {
            folderList.Items.Clear();
            foreach (var path in s.FolderStackPaths) folderList.Items.Add(path);
        }
        RefreshFolders();
        Add(folderList);
        var folderActions = new FlowLayoutPanel { AutoSize = true, WrapContents = true, Margin = Padding.Empty };
        var addFolder = new ModernButton { Text = "Ordner hinzufügen…", AutoSize = true };
        addFolder.Click += (_, _) =>
        {
            using var dialog = new FolderBrowserDialog { Description = "Ordner für deinen Stapel auswählen" };
            if (dialog.ShowDialog(this) != DialogResult.OK || s.FolderStackPaths.Count >= 20 ||
                s.FolderStackPaths.Contains(dialog.SelectedPath, StringComparer.OrdinalIgnoreCase)) return;
            s.FolderStackPaths.Add(dialog.SelectedPath);
            s.Save();
            RefreshFolders();
        };
        var removeFolder = new ModernButton { Text = "Entfernen", AutoSize = true };
        removeFolder.Click += (_, _) =>
        {
            if (folderList.SelectedIndex < 0) return;
            s.FolderStackPaths.RemoveAt(folderList.SelectedIndex);
            s.Save();
            RefreshFolders();
        };
        var openFolders = new ModernButton { Text = "Ordnerstapel öffnen", AutoSize = true };
        openFolders.Click += (_, _) => OpenFolderStack();
        var pinFolders = new ModernButton { Text = "Taskleisten-Button erstellen…", AutoSize = true };
        pinFolders.Click += (_, _) =>
        {
            try
            {
                var path = FolderStackTaskbarLauncher.CreateShortcut();
                FolderStackTaskbarLauncher.RevealShortcut(path);
                MessageBox.Show(this, "Die Verknüpfung wurde erstellt. Klicke sie im Explorer mit rechts an und wähle ‚An Taskleiste anheften‘.",
                    "winBar", MessageBoxButtons.OK, MessageBoxIcon.Information);
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or System.Reflection.TargetInvocationException or InvalidOperationException or System.ComponentModel.Win32Exception)
            { MessageBox.Show(this, $"Taskleisten-Verknüpfung konnte nicht erstellt werden:\n{ex.Message}", "winBar", MessageBoxButtons.OK, MessageBoxIcon.Warning); }
        };
        folderActions.Controls.AddRange([addFolder, removeFolder, openFolders, pinFolders]);
        Add(folderActions);
        Add(new Label { Text = "Ein kleines Fach für bis zu 20 Ordner. Strg+Alt+O öffnet es ohne Einstellungen.", AutoSize = true, ForeColor = SystemColors.GrayText });
        Section("Hidden app buttons", "Ausgeblendete App-Symbole");
        var hiddenStatus = new Label { AutoSize = true, Font = new Font("Segoe UI Semibold", 10), ForeColor = Ui.Ink };
        void ShowHiddenStatus()
        {
            var names = (s.HiddenPrograms ?? []).Select(Path.GetFileNameWithoutExtension)
                .Where(name => !string.IsNullOrWhiteSpace(name))
                .Distinct(StringComparer.CurrentCultureIgnoreCase).Take(4).ToArray();
            hiddenStatus.Text = names.Length == 0 ? Localization.T("No apps hidden", "Keine Apps ausgeblendet") :
                $"{Localization.T("Hidden now", "Aktuell ausgeblendet")}: {string.Join(", ", names)}" +
                ((s.HiddenPrograms?.Count ?? 0) > names.Length ? "…" : "");
        }
        Add(hiddenStatus);
        ShowHiddenStatus();
        var choosePrograms = new ModernButton { Text = "Programme auf der Taskleiste ausblenden…", AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        choosePrograms.Click += (_, _) =>
        {
            using var dialog = new HiddenProgramsDialog(s.HiddenPrograms ?? []);
            if (dialog.ShowDialog(this) != DialogResult.OK) return;
            s.HiddenPrograms = dialog.SelectedPaths;
            s.Save();
            programHider.Update(CurrentHiddenPrograms);
            ShowHiddenStatus();
        };
        Add(choosePrograms);
        Hint("These apps keep running, but their taskbar buttons disappear. Remove an app here to bring its button back.",
            "Diese Apps laufen weiter, aber ihre Taskleisten-Buttons verschwinden. Entferne eine App hier, um ihren Button zurückzubringen.");
        programHider.Update(CurrentHiddenPrograms);

        Header("Elemente", includeSection: false);
        Section("Layout and search", "Layout und Suche");
        var resets = new List<Action>();
        foreach (var t in Tweaks)
        {
            if (t.Name == "ShowTaskViewButton") Section("System buttons", "Systemschaltflächen");
            else if (t.Name == "TaskbarBadges") Section("Status and alerts", "Status und Hinweise");
            else if (t.Name == "TaskbarSd") Section("More Windows controls", "Weitere Windows-Funktionen");
            if (t.Options is { } opts)
            {
                var c = Combo(t.Label, opts, t.Get());
                c.SelectedIndexChanged += (_, _) => Apply(t, c.SelectedIndex, () => c.SelectedIndex = Math.Clamp(t.Get(), 0, opts.Length - 1));
                resets.Add(() => c.SelectedIndex = Math.Clamp(t.Default, 0, opts.Length - 1));
                refreshControls.Add(() => c.SelectedIndex = Math.Clamp(t.Get(), 0, opts.Length - 1));
                if (CleanValues.ContainsKey(t.Name)) cleanControls.Add(c);
            }
            else
            {
                var c = Check(t.Label, t.Get() != 0);
                c.CheckedChanged += (_, _) => Apply(t, c.Checked ? 1 : 0, () => c.Checked = t.Get() != 0);
                resets.Add(() => c.Checked = t.Default != 0);
                refreshControls.Add(() => c.Checked = t.Get() != 0);
                if (CleanValues.ContainsKey(t.Name)) cleanControls.Add(c);
            }
            if (TweakHints.TryGetValue(t.Name, out var tweakHint)) Hint(tweakHint.English, tweakHint.German);
        }
        Add(new Label { Text = "Manche Änderungen greifen erst nach Explorer-Neustart.", AutoSize = true, ForeColor = SystemColors.GrayText, Margin = new Padding(3, 8, 3, 0) });

        Header("Rechter Bereich");
        Guide(SettingsIllustrationKind.SystemArea);
        Section("Choose what stays visible", "Sichtbare Elemente wählen");
        (string Label, int Bit)[] trayParts =
        [
            ("Uhr und Datum", 1),
            ("Schnelleinstellungen (WLAN, Lautstärke, Akku)", 2),
            ("Tray-Icons und ^-Pfeil", 4),
            ("Sprachanzeige", 8),
        ];
        var rightModeControls = new ComboBox[4];
        for (int i = 0; i < trayParts.Length; i++)
        {
            int index = i;
            var c = Combo(trayParts[i].Label, ["Immer sichtbar", "Bei Alt oder Mausnähe", "Nur mit Alt", "Aus"],
                RightAreaModes.ToUiIndex(s.RightModes![i]));
            rightModeControls[i] = c;
            c.SelectedIndexChanged += (_, _) =>
            {
                if (reverting) return;
                s.RightModes![index] = RightAreaModes.FromUiIndex(c.SelectedIndex);
                s.Save();
                RefreshIllustrations();
                nextVisualRefresh = nextClockRefresh = 0;
            };
            resets.Add(() => c.SelectedIndex = RightAreaModes.Always);
            refreshControls.Add(() => c.SelectedIndex = RightAreaModes.ToUiIndex(s.RightModes![index]));
            if (i is 2 or 3) cleanControls.Add(c);
        }
        Hint("Always visible: shown all the time. On Alt or nearby pointer: appears while you hold Alt or move the pointer close. Only with Alt: appears only while you hold Alt. Off: never shown.",
            "Immer sichtbar: wird ständig gezeigt. Bei Alt oder Mausnähe: erscheint, solange du Alt hältst oder die Maus in der Nähe ist. Nur mit Alt: erscheint nur, solange du Alt hältst. Aus: wird nie gezeigt.");
        // Windows Settings or a script may change these registry values while winBar runs. Show the current
        // values whenever the window comes up, so a stale choice is never written back by accident.
        Activated += (_, _) =>
        {
            if (reverting) return;
            reverting = true;
            try { foreach (var refresh in refreshControls) refresh(); }
            finally { reverting = false; }
            ShowHiddenStatus();
        };
        UpdateCleanUi();
        void UpdateCleanUi()
        {
            bool active = s.CleanBackup != null;
            cleanButton.Text = active
                ? Localization.T("Restore previous view", "Vorherige Ansicht wiederherstellen")
                : Localization.T("Activate clean profile", "Clean-Profil aktivieren");
            foreach (var control in cleanControls) control.Enabled = !active;
        }
        void ToggleClean()
        {
            var targets = Tweaks.Where(t => CleanValues.ContainsKey(t.Name)).ToArray();
            try
            {
                if (s.CleanBackup == null)
                {
                    var backup = new CleanBackup { TrayHide = s.TrayHide, TrayOnDemand = s.TrayOnDemand, RightModes = [.. s.RightModes!] };
                    foreach (var t in targets) backup.Values[t.Name] = t.Get();
                    try { foreach (var t in targets) t.Set(CleanValues[t.Name]); }
                    catch
                    {
                        foreach (var t in targets) try { t.Set(backup.Values[t.Name]); } catch { }
                        throw;
                    }
                    s.TrayHide |= 4 | 8;
                    s.TrayOnDemand = true;
                    s.RightModes![2] = s.RightModes[3] = RightAreaModes.Peek;
                    s.CleanBackup = backup;
                }
                else
                {
                    foreach (var t in targets)
                        if (s.CleanBackup.Values.TryGetValue(t.Name, out int value)) t.Set(value);
                    s.TrayHide = (s.TrayHide & ~(4 | 8)) | (s.CleanBackup.TrayHide & (4 | 8));
                    s.TrayOnDemand = s.CleanBackup.TrayOnDemand;
                    var saved = RightAreaModes.Normalize(s.CleanBackup.RightModes, s.CleanBackup.TrayHide, s.CleanBackup.TrayOnDemand);
                    s.RightModes![2] = saved[2];
                    s.RightModes[3] = saved[3];
                    s.CleanBackup = null;
                }
                Taskbar.Notify();
                s.Save();
                reverting = true;
                foreach (var refresh in refreshControls) refresh();
                reverting = false;
                UpdateCleanUi(); RefreshIllustrations();
                nextVisualRefresh = 0;
            }
            catch (Exception ex) when (ex is UnauthorizedAccessException or System.Security.SecurityException)
            {
                reverting = false;
                MessageBox.Show($"Clean-Profil konnte nicht angewendet werden:\n{ex.Message}", Text, MessageBoxButtons.OK, MessageBoxIcon.Warning);
            }
        }
        Add(new Label { Text = "Greift direkt in die Windows-Oberfläche ein und kann nach Windows-Updates nicht mehr funktionieren. Nach einem App-Update einmal Explorer neu starten.", AutoSize = true, MaximumSize = new Size(LogicalToDeviceUnits(520), 0), ForeColor = SystemColors.GrayText, Margin = new Padding(3, 8, 3, 0) });

        Header("Profile");
        Guide(SettingsIllustrationKind.Layouts);
        var profileSlot = Combo("Profil", ["Arbeit", "Privat"], 0);
        Hint("A profile stores your whole look and taskbar options. Save one per slot, then switch between them in one step.",
            "Ein Profil speichert dein ganzes Aussehen und deine Taskleisten-Optionen. Speichere eins pro Platz und wechsle dann mit einem Schritt.");
        var profileStatus = new Label { AutoSize = true, ForeColor = SystemColors.GrayText };
        Add(profileStatus);
        void ShowProfileStatus() => profileStatus.Text = s.Profiles[profileSlot.SelectedIndex] == null
            ? Localization.T("Nothing saved in this slot yet.", "Noch kein Profil in diesem Platz gespeichert.")
            : Localization.T("Saved · Ctrl+Alt+1 for Work, Ctrl+Alt+2 for Personal", "Gespeichert · Strg+Alt+1 für Arbeit, Strg+Alt+2 für Privat");
        profileSlot.SelectedIndexChanged += (_, _) => ShowProfileStatus();
        ShowProfileStatus();
        var profileButtons = new FlowLayoutPanel { AutoSize = true, WrapContents = true, Margin = Padding.Empty };
        var saveProfile = new ModernButton { Text = "Aktuelle Ansicht speichern", AutoSize = true };
        var applyProfile = new ModernButton { Text = "Anwenden", AutoSize = true };
        var exportProfile = new ModernButton { Text = "Exportieren…", AutoSize = true };
        var importProfile = new ModernButton { Text = "Importieren…", AutoSize = true };
        profileButtons.Controls.AddRange([saveProfile, applyProfile, exportProfile, importProfile]);
        Add(profileButtons);

        SavedProfile CaptureProfile() => new()
        {
            Style = s.Style, Color = s.Color, AutoContrast = s.AutoContrast, WallpaperAccent = s.WallpaperAccent,
            AppAccent = s.AppAccent,
            ContextStyle = s.ContextStyle, MaximizedStyle = s.MaximizedStyle,
            ClockLayout = s.ClockLayout, ClockOnPrimaryOnly = s.ClockOnPrimaryOnly,
            SecondaryTimeZoneId = s.SecondaryTimeZoneId, ShowMediaRail = s.ShowMediaRail,
            HidePinnedUntilAlt = s.HidePinnedUntilAlt, KeepPinnedCount = s.KeepPinnedCount,
            FocusLens = s.FocusLens, WheelCycleWindows = s.WheelCycleWindows,
            HoverAnimation = s.HoverAnimation, EntranceAnimation = s.EntranceAnimation,
            EntranceDurationMs = s.EntranceDurationMs, RightModes = [.. s.RightModes!],
            AppStacks = s.AppStacks.Copy(),
            TrayHide = s.TrayHide, TrayOnDemand = s.TrayOnDemand, AutoHide = Taskbar.AutoHide,
            EdgeHandle = s.EdgeHandle,
            Tweaks = Tweaks.ToDictionary(t => t.Name, t => t.Get()),
            HiddenPrograms = [.. (s.HiddenPrograms ?? [])],
        };
        void WriteProfileTweaks(SavedProfile profile)
        {
            var values = profile.Tweaks ?? [];
            foreach (var tweak in Tweaks)
                if (values.TryGetValue(tweak.Name, out int value))
                    tweak.Set(tweak.Options is { } options ? Math.Clamp(value, 0, options.Length - 1) : value == 0 ? 0 : 1);
        }
        void AssignProfile(SavedProfile profile)
        {
            s.Style = Math.Clamp(profile.Style, 0, 5);
            s.Color = profile.Color;
            s.AutoContrast = profile.AutoContrast;
            s.WallpaperAccent = profile.WallpaperAccent;
            s.AppAccent = profile.AppAccent;
            s.ContextStyle = profile.ContextStyle;
            s.MaximizedStyle = Math.Clamp(profile.MaximizedStyle, 0, 5);
            s.ClockLayout = Math.Clamp(profile.ClockLayout, 0, 2);
            s.ShowDesignClock = s.ClockLayout != 0;
            s.ClockOnPrimaryOnly = profile.ClockOnPrimaryOnly;
            s.SecondaryTimeZoneId = profile.SecondaryTimeZoneId;
            s.ShowMediaRail = profile.ShowMediaRail;
            s.HidePinnedUntilAlt = profile.HidePinnedUntilAlt;
            s.KeepPinnedCount = Math.Clamp(profile.KeepPinnedCount, 0, 5);
            s.FocusLens = profile.FocusLens;
            s.WheelCycleWindows = profile.WheelCycleWindows;
            s.HoverAnimation = Math.Clamp(profile.HoverAnimation, 0, 3);
            s.EntranceAnimation = Math.Clamp(profile.EntranceAnimation, 0, 3);
            s.EntranceDurationMs = Math.Clamp(profile.EntranceDurationMs, 80, 450);
            s.AppStacks = (profile.AppStacks ?? new AppStackConfig()).Copy();
            s.RightModes = RightAreaModes.Normalize(profile.RightModes, profile.TrayHide, profile.TrayOnDemand);
            s.TrayHide = profile.TrayHide & 31;
            s.TrayOnDemand = profile.TrayOnDemand;
            s.EdgeHandle = profile.EdgeHandle;
            s.HiddenPrograms = (profile.HiddenPrograms ?? []).Where(p => !string.IsNullOrWhiteSpace(p) && Path.IsPathFullyQualified(p)).ToList();
            s.CleanBackup = null;
        }
        void SyncProfileUi()
        {
            reverting = true;
            try
            {
                style.SelectedIndex = s.Style;
                alpha.Value = (s.Color >> 24) & 0xFF;
                autoContrast.Checked = s.AutoContrast;
                wallpaperAccent.Checked = s.WallpaperAccent;
                appAccent.Checked = s.AppAccent;
                contextStyle.Checked = s.ContextStyle;
                maximizedStyle.SelectedIndex = s.MaximizedStyle;
                autoHide.Checked = Taskbar.AutoHide;
                edgeHandleToggle.Checked = s.EdgeHandle;
                clockLayout.SelectedIndex = s.ClockLayout;
                primaryClock.Checked = s.ClockOnPrimaryOnly;
                secondaryZone.SelectedIndex = Array.FindIndex(timeZones, zone => zone.Id == s.SecondaryTimeZoneId) + 1;
                mediaToggle.Checked = s.ShowMediaRail;
                pinned.Checked = s.HidePinnedUntilAlt;
                favorites.SelectedIndex = s.KeepPinnedCount;
                focusLens.Checked = s.FocusLens;
                wheelCycle.Checked = s.WheelCycleWindows;
                hoverAnimation.SelectedIndex = s.HoverAnimation;
                entranceAnimation.SelectedIndex = s.EntranceAnimation;
                entranceSpeed.Value = SliderFromDuration(s.EntranceDurationMs);
                foreach (var refresh in refreshControls) refresh();
            }
            finally { reverting = false; }
            entranceSpeed.Enabled = s.EntranceAnimation != 0;
            previewEntrance.Enabled = s.EntranceAnimation != 0;
            maximizedStyle.Enabled = s.ContextStyle;
            pinned.Enabled = !s.AppStacks.Enabled;
            favorites.Enabled = !s.AppStacks.Enabled && s.HidePinnedUntilAlt;
            ShowColor(); ShowAlpha(); ShowStyle(); UpdateCleanUi(); RefreshIllustrations();
            themePicker.SetSelectedTheme(ThemeCatalog.Match(s)?.Id);
            programHider.Update(CurrentHiddenPrograms);
            programHider.SetFocusLens(s.FocusLens, AltSettingsButton.AltDown, Taskbar.ForegroundWindow);
            UpdateClocks();
            mediaRail.Update(s.ShowMediaRail, s.HideTaskbar);
            nextVisualRefresh = 0;
        }
        refreshAppearance = SyncProfileUi;
        void ApplyProfile(int slot)
        {
            var profile = s.Profiles[slot];
            if (profile == null) return;
            var before = CaptureProfile();
            try
            {
                WriteProfileTweaks(profile);
                Taskbar.AutoHide = profile.AutoHide;
                AssignProfile(profile);
                s.Save();
            }
            catch (Exception ex) when (ex is UnauthorizedAccessException or System.Security.SecurityException or IOException)
            {
                try { WriteProfileTweaks(before); Taskbar.AutoHide = before.AutoHide; AssignProfile(before); s.Save(); } catch { }
                MessageBox.Show($"Profil konnte nicht angewendet werden:\n{ex.Message}", Text, MessageBoxButtons.OK, MessageBoxIcon.Warning);
                return;
            }
            Taskbar.Notify();
            AppAccent.Invalidate();
            SyncProfileUi();
        }
        saveProfile.Click += (_, _) => { s.Profiles[profileSlot.SelectedIndex] = CaptureProfile(); s.Save(); ShowProfileStatus(); };
        applyProfile.Click += (_, _) => ApplyProfile(profileSlot.SelectedIndex);
        exportProfile.Click += (_, _) =>
        {
            var profile = s.Profiles[profileSlot.SelectedIndex];
            if (profile == null) { MessageBox.Show("Speichere zuerst die aktuelle Ansicht in diesem Profil.", Text); return; }
            using var pick = new System.Windows.Forms.SaveFileDialog { Filter = "winBar-Profil (*.json)|*.json", FileName = profileSlot.SelectedIndex == 0 ? "winbar-arbeit.json" : "winbar-privat.json" };
            if (pick.ShowDialog(this) != DialogResult.OK) return;
            try { File.WriteAllText(pick.FileName, JsonSerializer.Serialize(profile, new JsonSerializerOptions { WriteIndented = true })); }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
            { MessageBox.Show($"Profil konnte nicht exportiert werden:\n{ex.Message}", Text, MessageBoxButtons.OK, MessageBoxIcon.Warning); }
        };
        importProfile.Click += (_, _) =>
        {
            using var pick = new System.Windows.Forms.OpenFileDialog { Filter = "winBar-Profil (*.json)|*.json", CheckFileExists = true };
            if (pick.ShowDialog(this) != DialogResult.OK) return;
            try
            {
                var profile = JsonSerializer.Deserialize<SavedProfile>(File.ReadAllText(pick.FileName));
                if (profile is not { Version: 1 }) throw new FormatException("Unbekannte Profil-Version.");
                s.Profiles[profileSlot.SelectedIndex] = profile;
                s.Save();
                ShowProfileStatus();
            }
            catch (Exception ex) when (ex is IOException or JsonException or FormatException or UnauthorizedAccessException)
            {
                MessageBox.Show($"Profil konnte nicht importiert werden:\n{ex.Message}", Text, MessageBoxButtons.OK, MessageBoxIcon.Warning);
            }
        };

        void ApplyScene(SceneSnapshot scene)
        {
            var options = scene.ApplyTo(s);
            AppAccent.Invalidate();
            s.RightModes = RightAreaModes.Normalize(options.RightModes, s.TrayHide, s.TrayOnDemand);
            s.FocusLens = options.FocusLens;
            s.SecondaryTimeZoneId = options.SecondaryTimeZoneId;
            if (options.AppStacksEnabled is bool enabled) s.AppStacks.Enabled = enabled;
            if (options.VisibleStackIds != null)
            {
                var visible = options.VisibleStackIds.ToHashSet(StringComparer.OrdinalIgnoreCase);
                foreach (var group in s.AppStacks.Groups) group.Enabled = visible.Contains(group.Id.ToString("N"));
            }
            if (options.MonitorLayouts != null) { s.MonitorLayouts = options.MonitorLayouts; nextMonitorRefresh = 0; }
            Taskbar.AutoHide = options.AutoHide;
            s.Save();
            Taskbar.Notify();
            SyncProfileUi();
        }

        void EvaluateAutomaticScenes()
        {
            var localNow = DateTime.Now;
            var screens = Screen.AllScreens;
            if (screens.Length > lastMonitorCount && screens.Length > 1 && !restoringDockWorkspace)
            {
                var workspace = s.Workspaces.FirstOrDefault(item => item.RestoreOnMonitorConnect);
                if (workspace != null)
                {
                    restoringDockWorkspace = true;
                    _ = RestoreDockWorkspaceAsync(workspace);
                }
            }
            lastMonitorCount = screens.Length;
            bool foregroundRules = s.SceneRules.Any(item => item.Enabled &&
                (!string.IsNullOrWhiteSpace(item.ForegroundAppPath) || item.FullscreenOnly));
            var foreground = foregroundRules ? Taskbar.ForegroundWindow : IntPtr.Zero;
            string? foregroundPath = foregroundRules ? AppWindows.ForegroundPath(foreground) : null;
            bool fullscreen = foregroundRules && Taskbar.CoveredByFullscreenWindow(Screen.FromHandle(foreground).Bounds);
            var rule = SceneRuleEvaluator.Select(s.SceneRules, localNow, screens.Length,
                screens.Select(screen => screen.DeviceName).ToArray(), foregroundPath, fullscreen);
            var scene = rule == null ? null : s.Scenes.FirstOrDefault(item => item.Id == rule.SceneId);
            if (scene != null && scene.Id != activeAutoSceneId)
            {
                beforeAutoScene ??= SceneSnapshot.Capture("Vor automatischer Szene", s, s.RightModes, s.FocusLens,
                    s.SecondaryTimeZoneId, s.AppStacks.Groups.Where(group => group.Enabled).Select(group => group.Id.ToString("N")),
                    s.MonitorLayouts);
                try { ApplyScene(scene); activeAutoSceneId = scene.Id; }
                catch (Exception ex) when (ex is InvalidDataException or UnauthorizedAccessException or IOException) { }
            }
            else if (scene == null && activeAutoSceneId != null)
            {
                if (beforeAutoScene != null)
                    try { ApplyScene(beforeAutoScene); }
                    catch (Exception ex) when (ex is InvalidDataException or UnauthorizedAccessException or IOException) { }
                activeAutoSceneId = null;
                beforeAutoScene = null;
            }
            var boundary = SceneRuleEvaluator.NextTimeBoundary(s.SceneRules, localNow);
            int delay = boundary == null ? 60000 : (int)Math.Clamp((boundary.Value - localNow).TotalMilliseconds + 150, 1000, 60000);
            if (foregroundRules) delay = Math.Min(delay, 2000);
            if (Environment.TickCount64 < pendingDisplayCheckUntil) delay = Math.Min(delay, 2000);
            nextSceneCheck = Environment.TickCount64 + delay;
        }

        async Task RestoreDockWorkspaceAsync(WorkspaceScene workspace)
        {
            try { await WorkspaceController.RestoreAsync(workspace, workspaceStop.Token); }
            catch (OperationCanceledException) { }
            finally { restoringDockWorkspace = false; }
        }

        Header("Szenen");
        var manageScenes = new ModernButton { Text = "Szenen und automatische Regeln…", AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        manageScenes.Click += (_, _) =>
        {
            using var dialog = new SceneManagerDialog(s, s.Scenes, s.SceneRules, s.RightModes, s.FocusLens,
                s.SecondaryTimeZoneId, s.AppStacks.Groups.Where(group => group.Enabled).Select(group => group.Id.ToString("N")));
            if (dialog.ShowDialog(this) != DialogResult.OK) return;
            s.Scenes = dialog.Scenes;
            s.SceneRules = dialog.Rules;
            if (dialog.ActivatedScene != null)
            {
                activeAutoSceneId = null;
                beforeAutoScene = null;
            }
            if (dialog.ActivatedScene != null)
                try { ApplyScene(dialog.ActivatedScene); }
                catch (Exception ex) when (ex is InvalidDataException or UnauthorizedAccessException or IOException)
                { MessageBox.Show($"Szene konnte nicht aktiviert werden:\n{ex.Message}", Text, MessageBoxButtons.OK, MessageBoxIcon.Warning); }
            s.Save();
            nextSceneCheck = 0;
        };
        Add(manageScenes);
        Add(new Label { Text = "Eine Szene speichert Look, sichtbare Apps, Uhr und rechten Bereich. Regeln reagieren auf Monitore, Uhrzeit, aktive App oder Vollbild.", AutoSize = true, ForeColor = SystemColors.GrayText });

        Header("Monitore");
        var monitorSettings = new ModernButton { Text = "Layout pro Monitor…", AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        monitorSettings.Click += (_, _) =>
        {
            using var dialog = new MonitorLayoutDialog(s, s.MonitorLayouts, Taskbar.SupportsMonitorLayouts);
            if (dialog.ShowDialog(this) != DialogResult.OK) return;
            s.MonitorLayouts = dialog.Layouts;
            s.Save();
            nextVisualRefresh = nextClockRefresh = nextMonitorRefresh = 0;
            UpdateClocks();
        };
        Add(monitorSettings);
        Add(new Label { Text = "Jeder Bildschirm kann eigenes Design, Uhr, rechte Seite und App-Stapel bekommen.", AutoSize = true, ForeColor = SystemColors.GrayText });

        Header("Arbeitsbereiche");
        var workspaces = new ModernButton { Text = "Arbeitsbereiche einrichten…", AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        workspaces.Click += (_, _) => { using var dialog = new WorkspaceManagerDialog(s); dialog.ShowDialog(this); };
        Add(workspaces);
        var pairWindows = new ModernButton { Text = Localization.T("Pair two open windows…", "Zwei offene Fenster anordnen…"),
            AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        pairWindows.Click += (_, _) => { using var dialog = new WindowPairDialog(); dialog.ShowDialog(this); };
        Add(pairWindows);
        Add(new Label { Text = "Apps und Fensteranordnung auf Knopfdruck wiederherstellen. Kein Hintergrund-Scan.", AutoSize = true, ForeColor = SystemColors.GrayText });

        Header("Aktionen");
        Section("Keyboard shortcuts", "Tastenkürzel");
        var shortcutButton = new ModernButton { Text = Localization.T("Customize shortcuts…", "Tastenkürzel anpassen…"),
            AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        shortcutButton.Click += (_, _) =>
        {
            using var dialog = new ShortcutSettingsDialog(s.Shortcuts);
            if (dialog.ShowDialog(this) != DialogResult.OK) return;
            s.Shortcuts = dialog.Config;
            s.Save();
        };
        Add(shortcutButton);
        var tour = new ModernButton { Text = "Kurzanleitung anzeigen", AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        tour.Click += (_, _) => { using var welcome = new WelcomeForm(); welcome.ShowDialog(this); };
        Add(tour);
        Section("Maintenance", "Wartung");
        var buttons = new FlowLayoutPanel { AutoSize = true, WrapContents = true, Margin = Padding.Empty, Anchor = AnchorStyles.Top | AnchorStyles.Left | AnchorStyles.Right };
        var restart = new ModernButton { Text = "Explorer neu starten", AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        restart.Click += async (_, _) =>
        {
            restart.Enabled = false; // one restart at a time
            try { await Taskbar.RestartExplorer(); }
            finally { restart.Enabled = true; }
        };
        var unpin = new ModernButton { Text = "Alle angehefteten Apps lösen (mit Backup)…", AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        unpin.Click += async (_, _) => await UnpinAll();
        var reset = new ModernButton { Text = "Alles zurücksetzen…", AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        bool resetRunning = false;
        // Shared by this button and the sidebar one; PerformClick would be ignored while this page is hidden.
        async Task ResetAll()
        {
            if (resetRunning) return;
            resetRunning = true;
            try { await ResetCore(); }
            finally { resetRunning = false; }
        }
        reset.Click += async (_, _) => await ResetAll();
        async Task ResetCore()
        {
            using var dialog = new ResetChoiceDialog();
            if (dialog.ShowDialog(this) != DialogResult.OK) return;
            try { File.Copy(Path.Combine(Settings.Dir, "settings.json"), Path.Combine(Settings.Dir, "settings.json.bak"), true); }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { /* nothing saved yet */ }
            var defaults = new Settings();
            // Setting the controls runs their normal handlers, which write registry/settings.
            if (dialog.Selected(ResetChoiceDialog.Appearance))
            {
                DisableWindowsThemeFollow();
                style.SelectedIndex = 0;
                autoContrast.Checked = false;
                wallpaperAccent.Checked = false;
                appAccent.Checked = false;
                contextStyle.Checked = false;
                maximizedStyle.SelectedIndex = 2;
                hoverAnimation.SelectedIndex = 0;
                entranceAnimation.SelectedIndex = 0;
                entranceSpeed.Value = SliderFromDuration(defaults.EntranceDurationMs);
                s.AppAccentColors = [];
                AppAccent.Invalidate();
                s.Color = defaults.Color;
                alpha.Value = (s.Color >> 24) & 0xFF;
            }
            if (dialog.Selected(ResetChoiceDialog.WindowsTaskbar))
            {
                Taskbar.AutoHide = false;
                autoHide.Checked = false;
                edgeHandleToggle.Checked = false;
                hide.Checked = false;
                s.TrayHide = 0;
                s.TrayOnDemand = false;
                s.CleanBackup = null;
                foreach (var r in resets) r(); // registry options and the four system area modes
            }
            if (dialog.Selected(ResetChoiceDialog.Clock))
            {
                clockLayout.SelectedIndex = 0;
                s.ShowDesignClock = false;
                primaryClock.Checked = false;
                secondaryZone.SelectedIndex = 0;
                foreach (var worldZone in worldZoneControls) worldZone.SelectedIndex = 0;
                mediaToggle.Checked = false;
            }
            if (dialog.Selected(ResetChoiceDialog.Apps))
            {
                pinned.Checked = false;
                favorites.SelectedIndex = 0;
                focusLens.Checked = false;
                wheelCycle.Checked = false;
                s.HiddenPrograms = [];
                s.PresentationHiddenPrograms = [];
                s.AppStacks = new AppStackConfig();
                s.FolderStackPaths = [];
                RefreshFolders();
            }
            if (dialog.Selected(ResetChoiceDialog.Layouts))
            {
                // An active automatic scene would otherwise re-apply its "before" snapshot and undo the reset.
                activeAutoSceneId = null;
                beforeAutoScene = null;
                s.SceneRules = [];
                s.Scenes = [];
                s.Workspaces = [];
                s.MonitorLayouts = [];
                s.Profiles = [null, null];
                ShowProfileStatus();
            }
            if (dialog.Selected(ResetChoiceDialog.Shortcuts)) s.Shortcuts = new ShortcutConfig();
            s.Save();
            refreshAppearance?.Invoke(); // every control shows the stored values
            nextVisualRefresh = nextMonitorRefresh = nextClockRefresh = 0;
            if (dialog.Selected(ResetChoiceDialog.WindowsTaskbar)) await Taskbar.RestartExplorer();
        }
        buttons.Controls.AddRange([restart, reset, unpin]);
        Add(buttons);

        Section("Holm notch", "Holm-Notch");
        Add(new Label
        {
            Text = Localization.T(
                "Holm adds a Dynamic Island-style notch to the top of the screen for media, downloads and quick tools. It is a separate open-source app by another developer (MIT license). winBar downloads it from GitHub only when you click Install.",
                "Holm ergänzt oben am Bildschirm eine Notch im Stil der Dynamic Island für Medien, Downloads und kleine Werkzeuge. Holm ist eine eigenständige Open-Source-App eines anderen Entwicklers (MIT-Lizenz). winBar lädt sie nur dann von GitHub, wenn du auf Installieren klickst."),
            AutoSize = true, MaximumSize = new Size(LogicalToDeviceUnits(520), 0), ForeColor = SystemColors.GrayText
        });
        var holmButtons = new FlowLayoutPanel { AutoSize = true, WrapContents = true, Margin = Padding.Empty, Anchor = AnchorStyles.Top | AnchorStyles.Left | AnchorStyles.Right };
        var holmInstall = new ModernButton { AutoSize = true, Primary = true, Padding = new Padding(8, 4, 8, 4) };
        var holmGitHub = new ModernButton { Text = Localization.T("View on GitHub", "Auf GitHub ansehen"), AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        holmButtons.Controls.AddRange([holmInstall, holmGitHub]);
        Add(holmButtons);
        var holmStatus = new Label { AutoSize = true, MaximumSize = new Size(LogicalToDeviceUnits(520), 0), ForeColor = SystemColors.GrayText };
        Add(holmStatus);
        string Lang(string english, string german) => Localization.T(english, german);
        void ShowHolmState()
        {
            bool installed = HolmInstaller.IsInstalled;
            holmInstall.Text = installed ? Localization.T("Open Holm", "Holm öffnen") : Localization.T("Install Holm", "Holm installieren");
            holmStatus.Text = installed
                ? Lang($"Installed in {HolmInstaller.InstallDirectory}. Holm keeps itself up to date.",
                    $"Installiert in {HolmInstaller.InstallDirectory}. Holm hält sich selbst aktuell.")
                : Lang("Not installed by winBar.", "Nicht über winBar installiert.");
        }
        ShowHolmState();
        holmGitHub.Click += (_, _) =>
        {
            try { HolmInstaller.OpenRepository(); }
            catch (System.ComponentModel.Win32Exception ex) { holmStatus.Text = ex.Message; }
        };
        holmInstall.Click += async (_, _) =>
        {
            if (HolmInstaller.IsInstalled)
            {
                try { HolmInstaller.Launch(); }
                catch (Exception ex) when (ex is System.ComponentModel.Win32Exception or IOException)
                {
                    holmStatus.Text = Lang($"Holm could not be started: {ex.Message}", $"Holm konnte nicht gestartet werden: {ex.Message}");
                }
                return;
            }
            if (HolmInstaller.AnyRunning())
            {
                holmStatus.Text = Lang("Holm is already running on this PC, for example from the Microsoft Store. Use that copy.",
                    "Holm läuft bereits auf diesem PC, zum Beispiel aus dem Microsoft Store. Nutze diese Installation.");
                return;
            }
            holmInstall.Enabled = false;
            try
            {
                holmStatus.Text = Lang("Checking Holm's latest release…", "Suche das neueste Holm-Release…");
                var release = await HolmInstaller.GetLatestAsync(CancellationToken.None);
                string size = release.Size is long bytes ? $" ({bytes / 1048576.0:0} MB)" : "";
                string question = Lang(
                    $"Install Holm {release.Label}{size}?\n\nHolm is made by another developer and is not part of winBar. winBar downloads Holm.exe from {HolmInstaller.RepositoryUrl}, checks it against GitHub's SHA-256 checksum, installs it to\n{HolmInstaller.InstallDirectory}\nand starts it. Holm updates itself after that.",
                    $"Holm {release.Label}{size} installieren?\n\nHolm stammt von einem anderen Entwickler und gehört nicht zu winBar. winBar lädt Holm.exe von {HolmInstaller.RepositoryUrl}, prüft die Datei mit der SHA-256-Prüfsumme von GitHub, installiert sie nach\n{HolmInstaller.InstallDirectory}\nund startet sie. Danach aktualisiert sich Holm selbst.");
                if (MessageBox.Show(this, question, Text, MessageBoxButtons.OKCancel, MessageBoxIcon.Question) != DialogResult.OK)
                {
                    ShowHolmState();
                    return;
                }
                var progress = new Progress<int>(percent =>
                {
                    if (holmStatus.IsDisposed) return;
                    holmStatus.Text = percent < 0 ? Lang("Downloading Holm…", "Lade Holm…") : Lang($"Downloading Holm… {percent} %", $"Lade Holm… {percent} %");
                });
                await HolmInstaller.InstallAsync(release, progress, CancellationToken.None);
                ShowHolmState();
                HolmInstaller.Launch();
                holmStatus.Text = Lang($"Holm {release.Label} is installed and running. Hover over the notch at the top of the screen to open it.",
                    $"Holm {release.Label} ist installiert und läuft. Fahre mit der Maus über die Notch oben am Bildschirm, um sie zu öffnen.");
            }
            catch (Exception ex) when (ex is HttpRequestException or IOException or InvalidDataException or System.Text.Json.JsonException or
                UnauthorizedAccessException or KeyNotFoundException or InvalidOperationException or FormatException or
                System.ComponentModel.Win32Exception or TaskCanceledException)
            {
                if (!holmStatus.IsDisposed)
                    holmStatus.Text = Lang($"Holm could not be installed: {ex.Message}", $"Holm konnte nicht installiert werden: {ex.Message}");
            }
            finally
            {
                if (!holmInstall.IsDisposed) holmInstall.Enabled = true;
            }
        };

        Header("Updates");
        var autoUpdates = Check("Updates automatisch installieren", s.AutoUpdates);
        Hint("winBar checks GitHub for new stable versions in the background and installs them the next time it starts.",
            "winBar sucht im Hintergrund auf GitHub nach neuen stabilen Versionen und installiert sie beim nächsten Start.");
        var updateStatus = new Label
        {
            Text = Localization.T($"Version {typeof(Program).Assembly.GetName().Version?.ToString(3)} · Updates install while this window is closed; winBar restarts in a second.",
                $"Version {typeof(Program).Assembly.GetName().Version?.ToString(3)} · Updates werden installiert, wenn dieses Fenster geschlossen ist; winBar startet kurz neu."),
            AutoSize = true, MaximumSize = new Size(LogicalToDeviceUnits(520), 0), ForeColor = SystemColors.GrayText
        };
        Add(updateStatus);
        var checkUpdates = new ModernButton { Text = "Jetzt nach Updates suchen", AutoSize = true, Padding = new Padding(8, 4, 8, 4) };
        checkUpdates.Click += async (_, _) => { if (updater != null) await updater.CheckNowAsync(true); };
        Add(checkUpdates);
        var installUpdate = new ModernButton { Text = Localization.T("Restart and update now", "Jetzt neu starten und aktualisieren"), AutoSize = true, Primary = true, Visible = false };
        installUpdate.Click += (_, _) => InstallUpdate();
        Add(installUpdate);
        updater = new ReleaseUpdater(message =>
        {
            if (!IsDisposed && IsHandleCreated) BeginInvoke(() => updateStatus.Text = message);
        }, () => s.AutoUpdates, () =>
        {
            if (!IsDisposed && IsHandleCreated) BeginInvoke(() => { updateReady = true; installUpdate.Visible = true; });
        });
        autoUpdates.CheckedChanged += (_, _) =>
        {
            if (reverting) return;
            s.AutoUpdates = autoUpdates.Checked;
            s.Save();
            if (s.AutoUpdates && updater != null) _ = updater.CheckNowAsync(false);
            else { ReleaseUpdater.DiscardReadyUpdate(); updateReady = false; installUpdate.Visible = false; updateStatus.Text = Localization.T("Automatic updates disabled.", "Automatische Updates ausgeschaltet."); }
        };

        var menu = new ContextMenuStrip();
        TrayMenuStyle.Apply(menu);
        menu.Items.Add("Öffnen", null, (_, _) => OpenWindow());
        menu.Items.Add("Ordnerstapel", null, (_, _) => OpenFolderStack());
        presentationMenu = new ToolStripMenuItem("Bildschirmfreigabe-Modus", null, (_, _) => SetPresentationMode(!presentationMode));
        menu.Items.Add(presentationMenu);
        var stackMenu = new ToolStripMenuItem("App-Stapel starten");
        menu.Items.Add(stackMenu);
        var workspaceMenu = new ToolStripMenuItem("Arbeitsbereich öffnen");
        menu.Items.Add(workspaceMenu);
        var powerMenu = new ToolStripMenuItem(Localization.T("Power mode", "Energiemodus"));
        menu.Items.Add(powerMenu);
        var focusMenu = new ToolStripMenuItem(Localization.T("Focus session", "Fokuszeit"));
        menu.Items.Add(focusMenu);
        menu.Opening += (_, _) =>
        {
            focusMenu.DropDownItems.Clear();
            if (focusSessionEnd is { } end && end > DateTimeOffset.UtcNow)
            {
                int remaining = Math.Max(1, (int)Math.Ceiling((end - DateTimeOffset.UtcNow).TotalMinutes));
                focusMenu.Text = Localization.T($"Focus · {remaining} min left", $"Fokus · noch {remaining} Min.");
                focusMenu.DropDownItems.Add(Localization.T("End focus session", "Fokuszeit beenden"), null,
                    (_, _) => EndFocusSession());
            }
            else
            {
                focusMenu.Text = Localization.T("Focus session", "Fokuszeit");
                focusMenu.DropDownItems.Add(Localization.T("Choose duration…", "Dauer wählen…"), null,
                    (_, _) => ChooseFocusSession());
            }
            powerMenu.DropDownItems.Clear();
            var selectedPower = PowerMode.Current();
            foreach (var (mode, english, german) in new[]
            {
                (WindowsPowerMode.Efficiency, "Best efficiency", "Beste Energieeffizienz"),
                (WindowsPowerMode.Balanced, "Balanced", "Ausbalanciert"),
                (WindowsPowerMode.Performance, "Best performance", "Beste Leistung")
            })
            {
                var choice = new ToolStripMenuItem(Localization.T(english, german)) { Checked = selectedPower == mode };
                choice.Click += (_, _) =>
                {
                    if (!PowerMode.Set(mode))
                        MessageBox.Show(Localization.T("Windows could not change the power mode on this device.",
                            "Windows konnte den Energiemodus auf diesem Gerät nicht ändern."), Text);
                };
                powerMenu.DropDownItems.Add(choice);
            }
            powerMenu.Enabled = selectedPower != null;
            if (PowerMode.SamsungSettingsAvailable())
            {
                powerMenu.DropDownItems.Add(new ToolStripSeparator());
                var samsung = new ToolStripMenuItem(Localization.T("Samsung performance mode…", "Samsung-Leistungsmodus…"));
                samsung.Click += (_, _) =>
                {
                    try { Process.Start(new ProcessStartInfo("samsungsettings15:") { UseShellExecute = true }); }
                    catch (System.ComponentModel.Win32Exception) { }
                };
                powerMenu.DropDownItems.Add(samsung);
                powerMenu.Enabled = true;
            }
            stackMenu.DropDownItems.Clear();
            foreach (var group in s.AppStacks.Groups.Where(group => group.Enabled && group.LaunchPaths.Count > 0))
            {
                var chosen = group;
                stackMenu.DropDownItems.Add(group.Name, null, (_, _) => LaunchStack(chosen));
            }
            stackMenu.Enabled = stackMenu.DropDownItems.Count > 0;
            workspaceMenu.DropDownItems.Clear();
            foreach (var scene in s.Workspaces)
            {
                var chosen = scene;
                workspaceMenu.DropDownItems.Add(scene.Name, null, async (_, _) =>
                {
                    try { await WorkspaceController.RestoreAsync(chosen, workspaceStop.Token); }
                    catch (OperationCanceledException) { }
                });
            }
            workspaceMenu.Enabled = workspaceMenu.DropDownItems.Count > 0;
            Localization.Apply(menu);
            TrayMenuStyle.Refresh(menu);
        };
        menu.Items.Add("Beenden", null, (_, _) => ExitApp());
        tray = new NotifyIcon { Icon = AppIcon(SystemInformation.SmallIconSize), Text = "winBar", Visible = true, ContextMenuStrip = menu };
        tray.MouseClick += (_, e) => { if (e.Button == MouseButtons.Left) OpenWindow(); };

        settingsShell.LanguageChoice.SelectedIndex = s.Language switch
        {
            Localization.German => 1,
            Localization.SwissGerman => 2,
            Localization.System => 3,
            _ => 0
        };
        settingsShell.RestartExplorerButton.Click += async (_, _) =>
        {
            var button = settingsShell.RestartExplorerButton;
            button.Enabled = false; // one restart at a time
            try { await Taskbar.RestartExplorer(); }
            finally { button.Enabled = true; }
        };
        settingsShell.ResetButton.Click += async (_, _) => await ResetAll();
        settingsShell.LanguageChoice.SelectedIndexChanged += (_, _) =>
        {
            if (reverting) return;
            s.Language = settingsShell.LanguageChoice.SelectedIndex switch
            {
                1 => Localization.German,
                2 => Localization.SwissGerman,
                3 => Localization.System,
                _ => Localization.English
            };
            s.Save();
            Localization.Configure(s.Language);
            reverting = true;
            try { Localization.Apply(this); Localization.Apply(menu); themePicker.RefreshThemes(); settingsShell.Invalidate(true); }
            finally { reverting = false; }
            ShowStyle(); ShowAlpha(); ShowProfileStatus(); ShowHiddenStatus(); UpdateCleanUi();
        };
        reverting = true;
        try { Localization.Apply(this); Localization.Apply(menu); }
        finally { reverting = false; }

        // Poll only the Alt interaction frequently. The Explorer style and window list need less frequent work.
        timer.Tick += (_, _) =>
        {
            Taskbar.SetPreviewReceiver(Handle);
            if (!updaterStarted) { updaterStarted = true; updater?.Start(); }
            // Restart only while winBar sits in the tray, so nobody loses an open settings page.
            if (updateReady && s.AutoUpdates && !Visible && !exiting) InstallUpdate();
            long now = Environment.TickCount64;
            // The helper just loaded (or Explorer restarted): send the full look now instead of within 1-2 s,
            // so the taskbar switches once to the right background instead of passing through stages.
            var tapWindow = Taskbar.NativeTapWindow;
            if (tapWindow != seenTapWindow) { seenTapWindow = tapWindow; nextVisualRefresh = nextMonitorRefresh = 0; }
            if (focusSessionEnd is { } focusEnd && DateTimeOffset.UtcNow >= focusEnd) EndFocusSession();
            if (now >= nextSceneCheck) EvaluateAutomaticScenes();
            altButton.Update(!s.HideTaskbar);
            bool altDown = AltSettingsButton.AltDown;
            ulong stackRanges = s.AppStacks.PackRanges();
            bool hasStacks = stackRanges != 0 || s.AppStacks.IdentityMask != 0; // same as HasGroups without packing twice
            bool anyRightPeek = RightAreaModes.HasPeek(s.RightModes!) ||
                s.MonitorLayouts.Any(layout => layout.NativeVisibilityEnabled && layout.RightModes is { Length: 4 } modes && RightAreaModes.HasPeek(modes));
            var bars = (pinnedRevealed || s.HidePinnedUntilAlt || hasStacks || anyRightPeek) ? Taskbar.VisibleBounds().ToArray() : [];
            var pointer = Cursor.Position;
            fullscreenReveal.Poll(pointer, s.HideTaskbar);
            if (altDown) pinnedRevealed = true;
            else if (pinnedRevealed && !bars.Any(r => r.Contains(pointer))) pinnedRevealed = false;
            bool pinnedHidden = !hasStacks && s.HidePinnedUntilAlt && !pinnedRevealed;
            bool nearRight = RightAreaModes.HasMousePeek(s.RightModes!) && bars.Any(r => NearRightArea(r, pointer));
            bool overRevealedTray = bars.Any(r => NearRightArea(r, pointer));
            RightAreaModes.UpdateAltReveal(ref rightRevealed, ref rightRevealUntil,
                altDown, overRevealedTray, now);
            bool focusActive = focusSessionEnd is { } activeEnd && DateTimeOffset.UtcNow < activeEnd;
            int effectiveTrayMask = presentationMode || focusActive ? 31 : RightAreaModes.HiddenMask(s.RightModes!, rightRevealed, nearRight);
            programHider.SetFocusLens(s.FocusLens || focusActive, altDown, Taskbar.ForegroundWindow);
            if (hasStacks && now >= nextStackDensity)
            {
                nextStackDensity = now + 2000;
                if (!s.AppStacks.AutoCompact) stackCollapseActive = true;
                else
                {
                    int width = bars.Where(bar => bar.Width > bar.Height * 3).Select(bar => bar.Width).DefaultIfEmpty(0).Max();
                    int pins = s.AppStacks.Groups.Where(group => group.Enabled && group.Members.Count == 0)
                        .Select(group => group.Start + group.Count - 1).DefaultIfEmpty(0).Max();
                    int estimated = pins * 44 + AppWindows.List().Count * 44 + 270;
                    int percent = width > 0 ? estimated * 100 / width : 0;
                    int threshold = Math.Clamp(s.AppStacks.CompactAtPercent, 45, 95);
                    if (percent >= threshold) stackCollapseActive = true;
                    else if (percent <= threshold - 8) stackCollapseActive = false;
                }
            }
            int stackFlags = !hasStacks ? 0 :
                (altDown ? 1 : 0) | (bars.Any(bar => bar.Contains(pointer)) ? 2 : 0) |
                (stackCollapseActive ? 4 : 0) | (s.AppStacks.IdentityMask << 3);
            bool maximized = Taskbar.ActiveWindowMaximized;
            // Before the visual pass, so the first native layout and the matching window accent land in one tick.
            if (now >= nextMonitorRefresh || maximized != lastMaximized)
            {
                bool ready = SendMonitorLayouts(altDown, pointer);
                // 200 ms only for features that follow Alt, the pointer or the active app; otherwise once a second.
                bool fastPoll = hasStacks || anyRightPeek || s.HidePinnedUntilAlt || s.ContextStyle || s.AppAccent ||
                    s.AppAccentColors.Count > 0 || HasNativeLayoutOverrides();
                nextMonitorRefresh = now + (!ready ? 2000 : fastPoll ? 200 : 1000);
                if (ready != nativeLayoutReady)
                {
                    nativeLayoutReady = ready;
                    nextVisualRefresh = nextClockRefresh = 0;
                }
            }
            if (now >= nextVisualRefresh || pinnedHidden != lastPinnedHidden || maximized != lastMaximized ||
                effectiveTrayMask != lastEffectiveTrayMask || stackRanges != appliedStackRanges || stackFlags != appliedStackFlags)
            {
                nextVisualRefresh = now + 1000;
                lastPinnedHidden = pinnedHidden;
                lastMaximized = maximized;
                lastEffectiveTrayMask = effectiveTrayMask;
                appliedStackRanges = stackRanges;
                appliedStackFlags = stackFlags;
                int activeStyle = s.ContextStyle && maximized ? s.MaximizedStyle : s.Style;
                Taskbar.Tap(activeStyle > 0, effectiveTrayMask, pinnedHidden, s.KeepPinnedCount,
                    stackRanges, stackFlags, HasNativeLayoutOverrides() || hasStacks || s.HoverAnimation != 0 || s.EntranceAnimation != 0 || s.WheelCycleWindows);
                Taskbar.SetHoverAnimation(s.HoverAnimation);
                Taskbar.SetWheelCycle(s.WheelCycleWindows);
                IdentityStackProtocol.Send(Taskbar.NativeTapWindow, s.AppStacks, s);
                var foreground = Taskbar.ForegroundWindow;
                var foregroundScreen = foreground == IntPtr.Zero ? null : Screen.FromHandle(foreground);
                bool sampleAppIcon = s.AppAccent || s.MonitorLayouts.Any(layout => layout.AppAccent);
                int? appTint = sampleAppIcon || s.AppAccentColors.Count > 0
                    ? AppAccent.ForegroundColor(foreground, sampleAppIcon, s.AppAccentColors) : null;
                var primary = Screen.PrimaryScreen!;
                var globalVisual = MonitorLayouts.Resolve(primary, s, null);
                bool foregroundOnPrimary = foregroundScreen != null &&
                    string.Equals(foregroundScreen.DeviceName, primary.DeviceName, StringComparison.OrdinalIgnoreCase);
                var (globalState, globalColor) = MonitorAccent.Resolve(primary, globalVisual, foregroundOnPrimary, maximized, appTint);
                Taskbar.SetXamlBrush(globalState, globalColor);
                MonitorAccent.Apply(MonitorTaskbars.Enumerate(),
                    screen => MonitorLayouts.Resolve(screen, s, s.MonitorLayouts, nativeLayoutReady),
                    foregroundScreen, maximized, appTint, nativeLayoutReady || tapWindow != IntPtr.Zero);
                if (s.HideTaskbar) Taskbar.Show(false);
            }
            Taskbar.PollEntrance(s.EntranceAnimation, s.EntranceDurationMs, !s.HideTaskbar);
            if (now >= nextClockRefresh)
            {
                nextClockRefresh = now + 500;
                UpdateClocks();
                edgeHandle.Update(s.EdgeHandle && !presentationMode, s.HideTaskbar, s);
                mediaRail.Update(s.ShowMediaRail && !presentationMode && !focusActive, s.HideTaskbar);
            }
            bool openHotkeyDown = AltSettingsButton.HotkeyDown(s.Shortcuts.OpenSettings);
            if (openHotkeyDown && !openHotkeyWasDown) OpenWindow();
            openHotkeyWasDown = openHotkeyDown;
            bool presentationHotkeyDown = AltSettingsButton.HotkeyDown(s.Shortcuts.Presentation);
            if (presentationHotkeyDown && !presentationHotkeyWasDown) SetPresentationMode(!presentationMode);
            presentationHotkeyWasDown = presentationHotkeyDown;
            bool folderHotkeyDown = AltSettingsButton.HotkeyDown(s.Shortcuts.OpenFolders);
            if (folderHotkeyDown && !folderHotkeyWasDown) OpenFolderStack();
            folderHotkeyWasDown = folderHotkeyDown;
            int profileHotkey = AltSettingsButton.HotkeyDown(s.Shortcuts.WorkProfile) ? 1 :
                AltSettingsButton.HotkeyDown(s.Shortcuts.PersonalProfile) ? 2 : 0;
            if (profileHotkey != 0 && profileHotkey != lastProfileHotkey) ApplyProfile(profileHotkey - 1);
            lastProfileHotkey = profileHotkey;
            int stackShortcutMask = 0;
            if (s.AppStacks.Enabled)
                for (int i = 0; i < Math.Min(s.AppStacks.Groups.Count, 4); i++)
                {
                    var group = s.AppStacks.Groups[i];
                    if (group.Enabled && group.ShortcutFunctionKey is >= 1 and <= 12 &&
                        AltSettingsButton.HotkeyDown(3, 0x6F + group.ShortcutFunctionKey))
                        stackShortcutMask |= 1 << i;
                }
            int newStackShortcut = stackShortcutMask & ~lastStackShortcutMask;
            if (newStackShortcut != 0 && !openHotkeyDown && !presentationHotkeyDown &&
                !folderHotkeyDown && profileHotkey == 0)
                OpenStackByShortcut(s.AppStacks.Groups[System.Numerics.BitOperations.TrailingZeroCount((uint)newStackShortcut)]);
            lastStackShortcutMask = stackShortcutMask;
            if (now >= nextProgramScan)
            {
                nextProgramScan = now + 2000;
                programHider.Refresh();
            }
        };
        timer.Start();
    }

    protected override void SetVisibleCore(bool value) => base.SetVisibleCore(!startHidden && value);

    protected override void OnHandleCreated(EventArgs e)
    {
        base.OnHandleCreated(e);
        Ui.TitleBar(Handle, Ui.Sidebar, Color.White);
        SettingsBackdrop.Apply(Handle);
    }

    protected override void OnShown(EventArgs e)
    {
        base.OnShown(e);
        if (!s.WelcomeSeen)
            BeginInvoke(() =>
            {
                if (s.WelcomeSeen || IsDisposed) return;
                using var welcome = new WelcomeForm();
                welcome.ShowDialog(this);
                s.WelcomeSeen = true;
                s.Save();
            });
    }

    protected override void WndProc(ref Message message)
    {
        if ((uint)message.Msg == Program.ExitMessage && Program.ExitMessage != 0) { ExitApp(); return; }
        if (message.Msg == 0x004A && IdentityStackProtocol.TryReadDrop(message.LParam, out var barHandle,
            out var startPoint, out var dropPoint, out var sourceId, out var targetId))
        {
            message.Result = (IntPtr)1;
            BeginInvoke(new Action(() => CreateStackFromDrag(barHandle, startPoint, dropPoint, sourceId, targetId)));
            return;
        }
        if (message.Msg == 0x004A && WindowCycle.TryRead(message.LParam, out var wheelBar,
            out var wheelAppId, out var wheelDirection))
        {
            message.Result = (IntPtr)1;
            BeginInvoke(new Action(() => WindowCycle.Activate(wheelBar, wheelAppId, wheelDirection)));
            return;
        }
        if (message.Msg == 0x8005)
        {
            int payload = message.LParam.ToInt32();
            OnStackPreviewHover(message.WParam, (payload & 0xFF) >> 1, (payload & 1) != 0,
                (payload & 0x100) != 0);
            return;
        }
        if (message.Msg == 0x007E)
        {
            nextSceneCheck = 0; // WM_DISPLAYCHANGE
            WallpaperAccent.Invalidate(); // monitor names can now belong to a different display
            pendingDisplayCheckUntil = Environment.TickCount64 + 10_000;
        }
        if ((uint)message.Msg == Program.TaskbarCreatedMessage && Program.TaskbarCreatedMessage != 0)
        {
            // Explorer restarted: new taskbar windows, no helper yet. Reapply everything as soon as it is back.
            Taskbar.ExplorerRestarted();
            MonitorAccent.Forget();
            nextVisualRefresh = nextMonitorRefresh = nextClockRefresh = 0;
        }
        if (message.Msg is 0x0320 or 0x031A or 0x001A)
        {
            Taskbar.InvalidateSystemTint();
            // Decode the wallpaper again only when it changed (SPI_SETDESKWALLPAPER) or the theme did.
            if (message.Msg != 0x001A || message.WParam == (IntPtr)0x0014) WallpaperAccent.Invalidate();
            SyncWindowsTheme();
            MonitorAccent.Forget(); // Windows may reset the accent on a theme change; set it again
            nextVisualRefresh = 0;
        }
        base.WndProc(ref message);
    }

    void CreateStackFromDrag(IntPtr barHandle, Point? startPoint, Point dropPoint, string sourceId, string targetId)
    {
        if (exiting || s.HideTaskbar || presentationMode) return;
        var bar = MonitorTaskbars.Enumerate().FirstOrDefault(candidate => candidate.Handle == barHandle);
        if (bar == null) return;
        var candidates = TaskbarAppDiscovery.List(barHandle);
        // The event owner can lag behind the pointer when Explorer handles a
        // folder click and a new drag in quick succession.
        if (startPoint is Point start)
        {
            var starts = candidates.Where(app => app.Bounds.Contains(start)).ToList();
            if (starts.Count == 1) sourceId = starts[0].AppId;
        }
        // Prefer the icon currently under the drop point. Explorer may have
        // remembered a transient XAML target while moving across the folder.
        var matches = candidates.Where(app => app.Bounds.Contains(dropPoint) &&
            !string.Equals(app.AppId, sourceId, StringComparison.OrdinalIgnoreCase)).ToList();
        if (matches.Count == 1) targetId = matches[0].AppId;
        else if (targetId.Length == 0) return;
        if (string.Equals(sourceId, targetId, StringComparison.OrdinalIgnoreCase)) return;
        var available = candidates.ToDictionary(app => app.AppId, StringComparer.OrdinalIgnoreCase);
        if (!available.TryGetValue(sourceId, out var source) || !available.TryGetValue(targetId, out var target)) return;
        var config = s.AppStacks.Copy();
        StackAppMember Member(TaskbarApp app) => new() { AppId = app.AppId, Name = app.Name, LaunchPath = app.LaunchPath };
        if (!config.TryApplyDrop(Member(source), Member(target), out var affectedGroupId)) return;
        s.AppStacks = config;
        var layout = MonitorLayouts.ForScreen(bar.Screen, s.MonitorLayouts);
        if (layout?.NativeStacksEnabled == true)
        {
            layout.VisibleStackIds ??= [];
            string id = affectedGroupId.ToString("N");
            if (!layout.VisibleStackIds.Contains(id, StringComparer.OrdinalIgnoreCase)) layout.VisibleStackIds.Add(id);
        }
        s.Save();
        nextVisualRefresh = nextMonitorRefresh = 0;
        if (IsHandleCreated) BeginInvoke(() => refreshAppearance?.Invoke());
    }

    void OnStackPreviewHover(IntPtr ownerBar, int slot, bool entered, bool clicked)
    {
        if (!entered)
        {
            // A drag needs the folder out of the pointer path immediately.
            if (clicked) { stackPreview?.Close(); return; }
            if (stackPreviewBar == ownerBar && stackPreviewSlot == slot) stackPreview?.ScheduleClose();
            return;
        }
        // Explorer can deliver a queued move after the cursor has left the
        // taskbar. Never turn that stale hover into a popup on the desktop.
        var pointer = Cursor.Position;
        var bar = Taskbar.VisibleBounds().FirstOrDefault(bounds => bounds.Contains(pointer));
        if (bar == Rectangle.Empty) return;
        var config = s.AppStacks.Copy();
        var mappedBar = ownerBar == IntPtr.Zero ? null : MonitorTaskbars.Enumerate().FirstOrDefault(bar => bar.Handle == ownerBar);
        var layout = nativeLayoutReady && mappedBar != null ? MonitorLayouts.ForScreen(mappedBar.Screen, s.MonitorLayouts) : null;
        if (layout?.NativeStacksEnabled == true)
        {
            config.Enabled = true;
            var visible = (layout.VisibleStackIds ?? []).ToHashSet(StringComparer.OrdinalIgnoreCase);
            foreach (var item in config.Groups) item.Enabled = visible.Contains(item.Id.ToString("N"));
        }
        if ((uint)slot >= (uint)config.Groups.Count || !config.Enabled || s.HideTaskbar || presentationMode ||
            !config.Groups[slot].Enabled)
        {
            stackPreview?.ScheduleClose();
            return;
        }
        var group = config.Groups[slot];
        // A click-open folder should not cover a different folder tile while
        // the pointer moves there to start a drag.
        if (stackPreview is { IsDisposed: false } &&
            (stackPreviewBar != ownerBar || stackPreviewSlot != slot)) stackPreview.Close();
        if (group.OpenOnClick && !clicked) return;
        if (stackPreview is { IsDisposed: false } && stackPreview.GroupId == group.Id &&
            stackPreviewBar == ownerBar && stackPreviewSlot == slot)
        {
            stackPreview.CancelClose();
            if (stackPreview is StackFolderPopup folder) folder.RaiseAbovePreview();
            return;
        }
        stackPreview?.Close();
        var anchor = new Rectangle(Math.Clamp(pointer.X - 24, bar.Left, Math.Max(bar.Left, bar.Right - 48)),
            bar.Top, 48, bar.Height);
        IStackPopup popup = group.Members.Count >= 2
            ? StackFolderPopup.ShowFor(group, s, anchor)
            : StackWindowPreviewPopup.ShowFor(group, anchor);
        stackPreview = popup;
        stackPreviewBar = ownerBar;
        stackPreviewSlot = slot;
        popup.FormClosed += (_, _) =>
        {
            if (!ReferenceEquals(stackPreview, popup)) return;
            stackPreview = null;
            stackPreviewBar = IntPtr.Zero;
            stackPreviewSlot = -1;
        };
    }

    void OpenStackByShortcut(AppStackGroup group)
    {
        if (s.HideTaskbar || presentationMode || group.Members.Count < 2) return;
        stackPreview?.Close();
        var bar = Taskbar.VisibleBounds().FirstOrDefault(bounds =>
            MonitorTaskbars.ScreenFor(bounds)?.Primary == true);
        var anchor = bar == Rectangle.Empty
            ? new Rectangle(Cursor.Position, new Size(1, 1))
            : new Rectangle(bar.Left + bar.Width / 2 - 24, bar.Top, 48, bar.Height);
        var popup = StackFolderPopup.ShowFor(group, s, anchor, keyboardOpened: true);
        stackPreview = popup;
        stackPreviewBar = IntPtr.Zero;
        stackPreviewSlot = -1;
        popup.FormClosed += (_, _) => { if (ReferenceEquals(stackPreview, popup)) stackPreview = null; };
    }

    protected override void OnFormClosing(FormClosingEventArgs e)
    {
        if (!exiting && e.CloseReason == CloseReason.UserClosing) { e.Cancel = true; Hide(); return; }
        base.OnFormClosing(e);
    }

    void OpenWindow() { startHidden = false; Show(); WindowState = FormWindowState.Normal; Activate(); }

    void OpenFolderStack()
    {
        var anchor = Taskbar.VisibleBounds().FirstOrDefault(bar => Screen.FromRectangle(bar).Primary);
        if (anchor == Rectangle.Empty) anchor = new Rectangle(Cursor.Position, new Size(1, 1));
        FolderStackPopup.ShowFolders(s.FolderStackPaths, anchor);
    }

    void ChooseFocusSession()
    {
        using var picker = new FocusSessionDialog();
        if (picker.ShowDialog(this) != DialogResult.OK) return;
        focusSessionEnd = DateTimeOffset.UtcNow + picker.Duration;
        nextVisualRefresh = nextMonitorRefresh = nextClockRefresh = 0;
        programHider.SetFocusLens(true, AltSettingsButton.AltDown, Taskbar.ForegroundWindow);
    }

    void ShowPowerQuickMenu()
    {
        var quickMenu = new ContextMenuStrip();
        TrayMenuStyle.Apply(quickMenu);
        quickMenu.Closed += (_, _) => quickMenu.Dispose();
        var selected = PowerMode.Current();
        foreach (var (mode, english, german) in new[]
        {
            (WindowsPowerMode.Efficiency, "Best efficiency", "Beste Energieeffizienz"),
            (WindowsPowerMode.Balanced, "Balanced", "Ausbalanciert"),
            (WindowsPowerMode.Performance, "Best performance", "Beste Leistung")
        })
        {
            var choice = new ToolStripMenuItem(Localization.T(english, german))
            {
                Checked = selected == mode,
                Enabled = selected != null
            };
            choice.Click += (_, _) =>
            {
                if (!PowerMode.Set(mode))
                    MessageBox.Show(this, Localization.T("Windows could not change the power mode on this device.",
                        "Windows konnte den Energiemodus auf diesem Gerät nicht ändern."), "winBar");
            };
            quickMenu.Items.Add(choice);
        }
        if (PowerMode.SamsungSettingsAvailable())
        {
            quickMenu.Items.Add(new ToolStripSeparator());
            quickMenu.Items.Add(Localization.T("Samsung performance mode…", "Samsung-Leistungsmodus…"), null,
                (_, _) =>
                {
                    try { Process.Start(new ProcessStartInfo("samsungsettings15:") { UseShellExecute = true }); }
                    catch (System.ComponentModel.Win32Exception) { }
                });
        }
        if (selected == null && !PowerMode.SamsungSettingsAvailable()) { quickMenu.Dispose(); return; }
        quickMenu.Show(Cursor.Position);
    }

    void ShowWorkspaceQuickMenu()
    {
        var quickMenu = new ContextMenuStrip();
        TrayMenuStyle.Apply(quickMenu);
        quickMenu.Closed += (_, _) => quickMenu.Dispose();
        foreach (var scene in s.Workspaces.Take(12))
        {
            var chosen = scene;
            var restore = new ToolStripMenuItem(scene.Name);
            restore.Click += async (_, _) =>
            {
                try { await WorkspaceController.RestoreAsync(chosen, workspaceStop.Token); }
                catch (OperationCanceledException) { }
            };
            quickMenu.Items.Add(restore);
        }
        if (quickMenu.Items.Count > 0) quickMenu.Items.Add(new ToolStripSeparator());
        quickMenu.Items.Add(Localization.T("Manage workspaces…", "Arbeitsbereiche verwalten…"), null,
            (_, _) => { using var dialog = new WorkspaceManagerDialog(s); dialog.ShowDialog(this); });
        quickMenu.Show(Cursor.Position);
    }

    void EndFocusSession()
    {
        if (focusSessionEnd == null) return;
        focusSessionEnd = null;
        nextVisualRefresh = nextMonitorRefresh = nextClockRefresh = 0;
        programHider.SetFocusLens(s.FocusLens, AltSettingsButton.AltDown, Taskbar.ForegroundWindow);
    }

    void SetPresentationMode(bool enabled)
    {
        if (presentationMode == enabled) return;
        presentationMode = enabled;
        if (presentationToggle != null && presentationToggle.Checked != enabled) presentationToggle.Checked = enabled;
        if (presentationMenu != null) presentationMenu.Checked = enabled;
        programHider.Update(CurrentHiddenPrograms);
        nextVisualRefresh = nextClockRefresh = 0;
    }

    // The staged copy starts first; this instance only exits once that launch succeeded.
    void InstallUpdate()
    {
        updateReady = false;
        if (ReleaseUpdater.LaunchStagedUpdate(Visible ? [] : ["--tray"])) ExitApp();
    }

    void ExitApp()
    {
        exiting = true;
        updater?.Stop();
        timer.Stop();
        Taskbar.StopEntranceTracking();
        altButton.Close();
        clock.Dispose();
        edgeHandle.Dispose();
        fullscreenReveal.Dispose();
        mediaRail.Dispose();
        stackPreview?.Close();
        Taskbar.SetPreviewReceiver(IntPtr.Zero);
        workspaceStop.Cancel();
        programHider.Dispose();
        if (Taskbar.NativeTapWindow != IntPtr.Zero)
            MonitorTapProtocol.Send(Taskbar.NativeTapWindow, Array.Empty<MonitorTapEntry>());
        MonitorAccent.Reset();
        Taskbar.SetHoverAnimation(0); // otherwise Explorer keeps magnifying icons after winBar exits
        Taskbar.Tap(false, 0, false, 0);
        Taskbar.Show(true);
        tray.Visible = false;
        Application.Exit();
    }

    void Apply(Tweak t, int v, Action revert)
    {
        if (reverting) return;
        try { t.Set(v); Taskbar.Notify(); }
        catch (Exception ex) when (ex is UnauthorizedAccessException or System.Security.SecurityException)
        {
            MessageBox.Show($"Windows blockiert \"{t.Label}\":\n{ex.Message}", Text, MessageBoxButtons.OK, MessageBoxIcon.Warning);
            reverting = true; revert(); reverting = false;
        }
    }

    static bool Autostart
    {
        get { using var k = Registry.CurrentUser.OpenSubKey(RunKey); return k?.GetValue("TaskbarTweaker") != null; }
        set
        {
            using var k = Registry.CurrentUser.CreateSubKey(RunKey);
            if (value) k.SetValue("TaskbarTweaker", $"\"{Environment.ProcessPath}\" --tray");
            else k.DeleteValue("TaskbarTweaker", false);
        }
    }

    async Task UnpinAll()
    {
        try { await UnpinAllCore(); }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
        { MessageBox.Show(ex.Message, Text, MessageBoxButtons.OK, MessageBoxIcon.Warning); }
    }

    async Task UnpinAllCore()
    {
        if (MessageBox.Show("Alle angehefteten Apps von der Taskleiste lösen?\nVorher wird ein Backup erstellt.", Text, MessageBoxButtons.YesNo, MessageBoxIcon.Warning) != DialogResult.Yes) return;
        var pinned = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), @"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar");
        var backup = Path.Combine(Settings.Dir, "backup-" + DateTime.Now.ToString("yyyyMMdd-HHmmss"));
        Directory.CreateDirectory(backup);
        if (Directory.Exists(pinned))
            foreach (var f in Directory.GetFiles(pinned)) File.Copy(f, Path.Combine(backup, Path.GetFileName(f)));
        using (var reg = Process.Start(new ProcessStartInfo("reg.exe", $"export \"HKCU\\{Taskband}\" \"{Path.Combine(backup, "Taskband.reg")}\" /y") { CreateNoWindow = true, UseShellExecute = false })!)
        {
            await reg.WaitForExitAsync();
            if (reg.ExitCode != 0) { MessageBox.Show("Registry-Backup fehlgeschlagen – nichts gelöscht.", Text); return; }
        }
        if (Directory.Exists(pinned))
            foreach (var f in Directory.GetFiles(pinned)) File.Delete(f);
        using (var k = Registry.CurrentUser.OpenSubKey(Taskband, true))
        {
            k?.DeleteValue("Favorites", false);
            k?.DeleteValue("FavoritesResolve", false);
        }
        await Taskbar.RestartExplorer();
        MessageBox.Show($"Erledigt. Backup: {backup}\n\nWiederherstellen: Taskband.reg doppelklicken, .lnk-Dateien zurück nach\n{pinned}\nkopieren, Explorer neu starten.", Text);
    }

    static bool NearRightArea(Rectangle bar, Point pointer)
    {
        if (!bar.Contains(pointer)) return false;
        return bar.Width > bar.Height * 3
            ? pointer.X >= bar.Right - Math.Min(260, bar.Width / 3)
            : pointer.Y >= bar.Bottom - Math.Min(260, bar.Height / 3);
    }

    async void LaunchStack(AppStackGroup group)
    {
        var result = await AppStackLauncher.LaunchAllAsync(group);
        if (result.Failed.Count > 0)
            MessageBox.Show($"{result.Failed.Count} Apps konnten nicht gestartet werden. Prüfe die Pfade im App-Stapel.", Text, MessageBoxButtons.OK, MessageBoxIcon.Warning);
    }

    // Without a caption the control spans both columns; with one, caption left and control stretched right.
    // Everything not tagged Ui.OutsideCard sits on the white section card painted by SettingsShell.
    void Add(Control c, Label? caption = null)
    {
        if (c is not ModernButton) c.BackColor = Equals(c.Tag, Ui.OutsideCard) ? Ui.Background : Ui.Card;
        if (c is Label hint && hint.ForeColor == SystemColors.GrayText) hint.ForeColor = Ui.Muted;
        if (c is ListBox list) list.BorderStyle = BorderStyle.FixedSingle;
        int inset = Equals(c.Tag, Ui.OutsideCard) ? c.Margin.Left : LogicalToDeviceUnits(20);
        if (caption == null)
        {
            c.Margin = new Padding(inset, c.Margin.Top, Math.Max(c.Margin.Right, inset), c.Margin.Bottom);
            if (c is Label label && label.MaximumSize.Width == 0) label.MaximumSize = new Size(LogicalToDeviceUnits(640), 0);
            if (c is ToggleSwitch) c.Anchor = AnchorStyles.Left | AnchorStyles.Right;
            grid.Controls.Add(c); grid.SetColumnSpan(c, 2); return;
        }
        caption.MaximumSize = new Size(LogicalToDeviceUnits(240), 0);
        caption.BackColor = Ui.Card;
        caption.ForeColor = Ui.Ink;
        caption.Margin = new Padding(inset, caption.Margin.Top, caption.Margin.Right, caption.Margin.Bottom);
        c.Margin = new Padding(c.Margin.Left, c.Margin.Top, inset, c.Margin.Bottom);
        grid.Controls.Add(caption);
        c.Anchor = AnchorStyles.Left | AnchorStyles.Right;
        grid.Controls.Add(c);
    }

    void Guide(SettingsIllustrationKind kind)
    {
        var illustration = new SettingsIllustration(kind, s)
        {
            Tag = Ui.OutsideCard,
            Margin = new Padding(3, LogicalToDeviceUnits(4), 3, LogicalToDeviceUnits(22))
        };
        illustrations.Add(illustration);
        Add(illustration);
    }

    void RefreshIllustrations()
    {
        foreach (var illustration in illustrations) illustration.Invalidate();
    }

    void Section(string english, string german) => Add(SectionLabel(Localization.T(english, german)));

    Label SectionLabel(string text) => new()
    {
        Text = text, AutoSize = true, Tag = Ui.OutsideCard,
        Font = new Font("Segoe UI Semibold", 11.5f, FontStyle.Bold), ForeColor = Ui.Ink,
        Margin = new Padding(LogicalToDeviceUnits(2), LogicalToDeviceUnits(30), 3, LogicalToDeviceUnits(18))
    };

    static Label Caption(string text) => new() { Text = text, AutoSize = true, Anchor = AnchorStyles.Left, Margin = new Padding(3, 6, 16, 6) };

    void Header(string text, bool includeSection = true)
    {
        var (key, pageEn, pageDe, descriptionEn, descriptionDe, sectionEn) = text switch
        {
            "Aussehen" => ("appearance", "Appearance", "Aussehen", "Themes, color and glass effects", "Designs, Farben und Glaseffekte", "Appearance"),
            "Verhalten" => ("taskbar", "Taskbar", "Taskleiste", "Visibility and Windows controls", "Sichtbarkeit und Windows-Elemente", "Behavior"),
            "Animationen" => ("motion", "Animations", "Animationen", "Taskbar entrance and icon hover", "Taskleisten-Einblendung und Icon-Hover", "Animations"),
            "Elemente" => ("taskbar", "Taskbar", "Taskleiste", "Visibility and Windows controls", "Sichtbarkeit und Windows-Elemente", "Windows elements"),
            "Uhr und Medien" => ("clock", "Clock and media", "Uhr und Medien", "Time, time zones and playback", "Uhrzeit, Zeitzonen und Wiedergabe", "Clock and media"),
            "Apps" => ("apps", "Apps and focus", "Apps und Fokus", "Pins, stacks, privacy and focus", "Pins, Stapel, Privatsphäre und Fokus", "Apps and focus"),
            "Rechter Bereich" => ("right", "System area", "Rechter Bereich", "Clock, Quick Settings and tray icons", "Uhr, Schnelleinstellungen und Tray-Icons", "System area"),
            "Profile" => ("layouts", "Layouts", "Layouts", "Profiles, scenes, monitors and workspaces", "Profile, Szenen, Monitore und Arbeitsbereiche", "Profiles"),
            "Szenen" => ("layouts", "Layouts", "Layouts", "Profiles, scenes, monitors and workspaces", "Profile, Szenen, Monitore und Arbeitsbereiche", "Scenes"),
            "Monitore" => ("layouts", "Layouts", "Layouts", "Profiles, scenes, monitors and workspaces", "Profile, Szenen, Monitore und Arbeitsbereiche", "Monitors"),
            "Arbeitsbereiche" => ("layouts", "Layouts", "Layouts", "Profiles, scenes, monitors and workspaces", "Profile, Szenen, Monitore und Arbeitsbereiche", "Workspaces"),
            "Aktionen" => ("system", "Help and maintenance", "Hilfe und Wartung", "Quick guide and Windows controls", "Kurzanleitung und Windows-Aktionen", "Actions"),
            "Updates" => ("updates", "Updates", "Updates", "Automatic release checks", "Automatische Release-Prüfung", "Updates"),
            _ => throw new ArgumentOutOfRangeException(nameof(text), text, "Unknown settings section")
        };
        grid = settingsShell.AddPage(key, pageEn, pageDe, descriptionEn, descriptionDe);
        if (!builtPages.Add(key) && includeSection)
            Add(SectionLabel(Localization.T(sectionEn, text)));
    }

    ComboBox Combo(string label, string[] items, int sel)
    {
        var c = new ModernCombo { Margin = new Padding(3, LogicalToDeviceUnits(5), 3, LogicalToDeviceUnits(5)) };
        c.Items.AddRange(items);
        c.SelectedIndex = Math.Clamp(sel, 0, items.Length - 1);
        Add(c, Caption(label));
        return c;
    }

    CheckBox Check(string label, bool on)
    {
        var c = new ToggleSwitch { Text = label, Checked = on, Margin = new Padding(3, 0, 3, 0) };
        Add(c);
        return c;
    }

    // Grey line right under a setting that says what it does.
    Label Hint(string english, string german, bool alignWithControl = false)
    {
        var hint = new Label { Text = Localization.T(english, german), AutoSize = true, ForeColor = SystemColors.GrayText,
            Margin = new Padding(3, 0, 3, LogicalToDeviceUnits(10)) };
        Add(hint, alignWithControl ? Caption("") : null);
        return hint;
    }

    // Hint that describes the option currently chosen in a drop-down.
    void OptionHint(ComboBox combo, params (string English, string German)[] options)
    {
        foreach (var (english, german) in options) Localization.Register(english, german);
        var hint = Hint(options[0].English, options[0].German, alignWithControl: true);
        void Show() { var (english, german) = options[Math.Clamp(combo.SelectedIndex, 0, options.Length - 1)]; hint.Text = Localization.T(english, german); }
        combo.SelectedIndexChanged += (_, _) => Show();
        Show();
    }
}
