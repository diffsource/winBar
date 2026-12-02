using System.Runtime.InteropServices;

// Samples the foreground app icon only when its process changes, then caches the result.
// Runs on the UI timer, so it avoids Process.MainModule (a module walk that throws for elevated apps)
// and also caches failures instead of retrying them on every app switch.
static class AppAccent
{
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint processId);

    // Sampled icon colors by EXE path, so a reused PID never inherits another program's tint.
    static readonly Dictionary<string, int?> icons = new(StringComparer.OrdinalIgnoreCase);
    static uint lastProcess;
    static string? lastPath;

    public static void Invalidate()
    {
        icons.Clear();
        lastProcess = 0;
        lastPath = null;
    }

    // The path is resolved once per foreground process change. Overrides and the sampling switch
    // are read on every call, so changing them (theme, per-monitor layout, color dialog) applies at once.
    public static int? ForegroundColor(IntPtr window, bool sampleIcon,
        IReadOnlyDictionary<string, int>? overrides = null)
    {
        if (window == IntPtr.Zero) return null;
        GetWindowThreadProcessId(window, out uint pid);
        if (pid != lastProcess)
        {
            lastProcess = pid;
            lastPath = pid == 0 || pid == (uint)Environment.ProcessId ? null : AppWindows.ProcessPath(pid);
        }
        if (lastPath == null) return null;
        if (overrides != null && overrides.TryGetValue(lastPath, out int remembered)) return remembered & 0xFFFFFF;
        if (!sampleIcon) return null;
        if (!icons.TryGetValue(lastPath, out var color))
        {
            if (icons.Count > 48) icons.Clear();
            icons[lastPath] = color = Sample(lastPath);
        }
        return color;
    }

    static int? Sample(string? file)
    {
        if (file == null) return null;
        try
        {
            using var icon = Icon.ExtractAssociatedIcon(file);
            if (icon == null) return null;
            using var bitmap = icon.ToBitmap();
            long red = 0, green = 0, blue = 0, weightSum = 0;
            for (int y = 0; y < bitmap.Height; y += Math.Max(1, bitmap.Height / 16))
                for (int x = 0; x < bitmap.Width; x += Math.Max(1, bitmap.Width / 16))
                {
                    var pixel = bitmap.GetPixel(x, y);
                    if (pixel.A < 90) continue;
                    int saturation = Math.Max(pixel.R, Math.Max(pixel.G, pixel.B)) - Math.Min(pixel.R, Math.Min(pixel.G, pixel.B));
                    int weight = pixel.A * Math.Max(15, saturation);
                    red += pixel.R * (long)weight;
                    green += pixel.G * (long)weight;
                    blue += pixel.B * (long)weight;
                    weightSum += weight;
                }
            if (weightSum == 0) return null;
            int r = (int)(red / weightSum), g = (int)(green / weightSum), b = (int)(blue / weightSum);
            static int Blend(int channel, int baseChannel) => (channel * 38 + baseChannel * 62) / 100;
            return (Blend(r, 28) << 16) | (Blend(g, 39) << 8) | Blend(b, 57);
        }
        catch (Exception ex) when (ex is ArgumentException or IOException or UnauthorizedAccessException or ExternalException)
        {
            return null;
        }
    }
}
