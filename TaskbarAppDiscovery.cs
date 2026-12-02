using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;
using System.Windows.Automation;

internal sealed record TaskbarApp(string AppId, string Name, string? LaunchPath, bool Running,
    IntPtr Taskbar, System.Drawing.Rectangle Bounds);

// Read the taskbar's public UI Automation IDs only when the stack editor opens
// or a completed drag needs names. There is no background UIA scan.
internal static class TaskbarAppDiscovery
{
    delegate bool EnumChildWindowsCallback(IntPtr child, IntPtr data);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string className, string? name);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string className, string? name);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder name, int capacity);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, EnumChildWindowsCallback callback, IntPtr data);

    static readonly Regex RunningSuffix = new(@"\s+-\s+\d+\s+(?:running windows?(?:\s+pinned)?|ausgeführte(?:s|n)?\s+Fenster(?:\s+angeheftet)?)$",
        RegexOptions.IgnoreCase | RegexOptions.CultureInvariant, TimeSpan.FromMilliseconds(50));
    static readonly HashSet<string> ExcludedHosts = new(StringComparer.OrdinalIgnoreCase)
    {
        "ApplicationFrameHost.exe", "RuntimeBroker.exe", "ShellExperienceHost.exe",
        "StartMenuExperienceHost.exe", "SearchHost.exe", "dllhost.exe"
    };

    public static List<TaskbarApp> List(IntPtr taskbarFilter = default, IReadOnlyList<AppWindow>? knownWindows = null)
    {
        var result = new Dictionary<string, TaskbarApp>(StringComparer.OrdinalIgnoreCase);
        var windows = knownWindows ?? AppWindows.List();
        var bars = new List<IntPtr>();
        var primary = FindWindow("Shell_TrayWnd", null);
        if (primary != IntPtr.Zero) bars.Add(primary);
        IntPtr secondary = IntPtr.Zero;
        while ((secondary = FindWindowEx(IntPtr.Zero, secondary, "Shell_SecondaryTrayWnd", null)) != IntPtr.Zero)
            bars.Add(secondary);
        foreach (var bar in bars)
        {
            if (taskbarFilter != IntPtr.Zero && taskbarFilter != bar) continue;
            IntPtr bridge = IntPtr.Zero;
            IntPtr inputSite = IntPtr.Zero;
            EnumChildWindows(bar, (child, _) =>
            {
                var name = new StringBuilder(100);
                if (GetClassName(child, name, name.Capacity) > 0)
                {
                    if (name.ToString() == "Windows.UI.Composition.DesktopWindowContentBridge") bridge = child;
                    else if (name.ToString() == "Windows.UI.Input.InputSite.WindowClass") inputSite = child;
                }
                return true;
            }, IntPtr.Zero);
            foreach (var host in new[] { bridge, inputSite }.Where(handle => handle != IntPtr.Zero).Distinct())
            {
                try
                {
                    var root = AutomationElement.FromHandle(host);
                    var descendants = root.FindAll(TreeScope.Descendants, Condition.TrueCondition);
                    foreach (AutomationElement element in descendants)
                    {
                        try
                        {
                            var state = element.Current;
                            if (state.ClassName != "Taskbar.TaskListButtonAutomationPeer" ||
                                !state.AutomationId.StartsWith("Appid: ", StringComparison.OrdinalIgnoreCase)) continue;
                            string id = state.AutomationId[7..].Trim();
                            if (id.Length == 0 || result.ContainsKey(id)) continue;
                            string fullName = state.Name.Trim();
                            string name = RunningSuffix.Replace(fullName, "");
                            if (name.Length == 0) name = id;
                            bool running = !string.Equals(name, fullName, StringComparison.Ordinal);
                            // Packaged apps can be hosted by ApplicationFrameHost; that
                            // executable is never a valid launch target for the app.
                            var box = state.BoundingRectangle;
                            var bounds = System.Drawing.Rectangle.FromLTRB((int)Math.Floor(box.Left), (int)Math.Floor(box.Top),
                                (int)Math.Ceiling(box.Right), (int)Math.Ceiling(box.Bottom));
                            result.Add(id, new TaskbarApp(id, name, id.Contains('!') ? null : MatchPath(name, windows),
                                running, bar, bounds));
                        }
                        catch (Exception ex) when (ex is ElementNotAvailableException or COMException or InvalidOperationException or System.Text.RegularExpressions.RegexMatchTimeoutException)
                        {
                            // One disappearing button must not discard the other apps.
                        }
                    }
                }
                catch (Exception ex) when (ex is ElementNotAvailableException or COMException or InvalidOperationException or System.Text.RegularExpressions.RegexMatchTimeoutException)
                {
                    // Explorer can rebuild its XAML tree while the editor opens.
                }
            }
        }
        return result.Values.OrderBy(app => app.Name, StringComparer.CurrentCultureIgnoreCase).ToList();
    }

    static string? MatchPath(string name, IReadOnlyList<AppWindow> windows)
    {
        var match = windows.FirstOrDefault(window => IsLaunchablePath(window.Path) &&
            (string.Equals(window.Title, name, StringComparison.OrdinalIgnoreCase) ||
             window.Title.EndsWith(" - " + name, StringComparison.OrdinalIgnoreCase)));
        if (match != null) return match.Path;
        match = windows.FirstOrDefault(window => IsLaunchablePath(window.Path) &&
            (string.Equals(RunningAppPickerDialog.DisplayName(window.Path), name, StringComparison.OrdinalIgnoreCase) ||
             string.Equals(Path.GetFileNameWithoutExtension(window.Path), name, StringComparison.OrdinalIgnoreCase)));
        return match?.Path;
    }

    static bool IsLaunchablePath(string path) => !ExcludedHosts.Contains(Path.GetFileName(path));

    // Launch paths come from settings.json too, so never trust them blindly: only fully
    // qualified .exe/.lnk files, and never a shared host process such as ApplicationFrameHost.exe.
    public static bool IsSafeLaunchPath(string? path)
    {
        if (string.IsNullOrWhiteSpace(path) || path.IndexOfAny(Path.GetInvalidPathChars()) >= 0 ||
            !Path.IsPathFullyQualified(path)) return false;
        var extension = Path.GetExtension(path);
        return (extension.Equals(".exe", StringComparison.OrdinalIgnoreCase) ||
                extension.Equals(".lnk", StringComparison.OrdinalIgnoreCase)) && IsLaunchablePath(path);
    }
}
