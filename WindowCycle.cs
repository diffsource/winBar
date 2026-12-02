using System.Buffers.Binary;
using System.Runtime.InteropServices;
using System.Text;

// Explorer sends one bounded wheel event; all window discovery happens here on
// demand. No hook, process scan or timer is installed for this optional action.
internal static class WindowCycle
{
    const int Magic = 0x57424331; // WBC1
    static readonly Dictionary<string, string> pathByAppId = new(StringComparer.OrdinalIgnoreCase);

    [StructLayout(LayoutKind.Sequential)]
    struct CopyData { public IntPtr DwData; public int CbData; public IntPtr LpData; }

    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern bool ShowWindowAsync(IntPtr window, int command);
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr window);
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr window);

    // SW_RESTORE would also un-maximize a maximized window, so only minimized windows are restored.
    static void Bring(IntPtr window)
    {
        if (IsIconic(window)) ShowWindowAsync(window, 9); // SW_RESTORE
        SetForegroundWindow(window);
    }

    public static bool TryRead(IntPtr message, out IntPtr bar, out string appId, out int direction)
    {
        bar = IntPtr.Zero;
        appId = "";
        direction = 0;
        if (message == IntPtr.Zero) return false;
        var data = Marshal.PtrToStructure<CopyData>(message);
        if (data.DwData != (IntPtr)Magic || data.CbData is < 20 or > 530 || data.LpData == IntPtr.Zero) return false;
        var bytes = new byte[data.CbData];
        Marshal.Copy(data.LpData, bytes, 0, bytes.Length);
        return TryReadPayload(bytes, out bar, out appId, out direction);
    }

    internal static bool TryReadPayload(ReadOnlySpan<byte> bytes, out IntPtr bar, out string appId, out int direction)
    {
        bar = IntPtr.Zero;
        appId = "";
        direction = 0;
        if (bytes.Length < 20 || BinaryPrimitives.ReadUInt32LittleEndian(bytes[..4]) != 1) return false;
        ulong rawBar = BinaryPrimitives.ReadUInt64LittleEndian(bytes.Slice(4, 8));
        int step = BinaryPrimitives.ReadInt32LittleEndian(bytes.Slice(12, 4));
        int chars = BinaryPrimitives.ReadUInt16LittleEndian(bytes.Slice(16, 2));
        if (rawBar == 0 || step is not (1 or -1) || chars is < 1 or > 256 || bytes.Length != 18 + chars * 2) return false;
        string id = Encoding.Unicode.GetString(bytes[18..]);
        if (id.Contains('\0')) return false;
        bar = (IntPtr)unchecked((long)rawBar);
        appId = id;
        direction = step;
        return true;
    }

    internal static IntPtr Select(IReadOnlyList<IntPtr> windows, IntPtr foreground, int direction)
    {
        if (windows.Count < 2 || direction is not (1 or -1)) return IntPtr.Zero;
        var ordered = windows.Distinct().OrderBy(window => window.ToInt64()).ToArray();
        if (ordered.Length < 2) return IntPtr.Zero;
        int index = Array.IndexOf(ordered, foreground);
        if (index < 0) return direction > 0 ? ordered[0] : ordered[^1];
        return ordered[(index + direction + ordered.Length) % ordered.Length];
    }

    public static void Activate(IntPtr bar, string appId, int direction)
    {
        if (bar == IntPtr.Zero || string.IsNullOrWhiteSpace(appId)) return;
        var windows = AppWindows.List();
        if (windows.Count < 2) return;
        if (!pathByAppId.TryGetValue(appId, out var path) ||
            !windows.Any(window => string.Equals(window.Path, path, StringComparison.OrdinalIgnoreCase)))
        {
            var app = TaskbarAppDiscovery.List(bar, windows).FirstOrDefault(candidate =>
                string.Equals(candidate.AppId, appId, StringComparison.OrdinalIgnoreCase));
            if (app?.LaunchPath is not { } resolved) return;
            path = resolved;
            if (pathByAppId.Count >= 100) pathByAppId.Clear();
            pathByAppId[appId] = path;
        }
        var matching = windows.Where(window => string.Equals(window.Path, path, StringComparison.OrdinalIgnoreCase))
            .Select(window => window.Handle).ToArray();
        var target = Select(matching, GetForegroundWindow(), direction);
        if (target == IntPtr.Zero) return;
        Bring(target);
    }

    public static bool ActivateMostRecent(string? path)
    {
        if (string.IsNullOrWhiteSpace(path)) return false;
        var target = AppWindows.List().FirstOrDefault(window =>
            string.Equals(window.Path, path, StringComparison.OrdinalIgnoreCase));
        if (target == null) return false;
        Bring(target.Handle);
        return true;
    }
}
