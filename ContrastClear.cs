using System.Runtime.InteropServices;

// Reads five pixels just above the taskbar every two seconds. The taskbar itself
// is never sampled, so its tint cannot feed back into the next decision.
internal static class ContrastClear
{
    [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr window);
    [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr window, IntPtr dc);
    [DllImport("gdi32.dll")] static extern uint GetPixel(IntPtr dc, int x, int y);

    static readonly Dictionary<string, (bool Bright, long NextRead)> cache = new(StringComparer.OrdinalIgnoreCase);

    public static int TintFor(Screen screen)
    {
        long now = Environment.TickCount64;
        cache.TryGetValue(screen.DeviceName, out var previous);
        if (now < previous.NextRead) return ColorFor(previous.Bright);

        int? luminance = ReadLuminance(screen.Bounds);
        bool bright = luminance is int value ? IsBright(value, previous.Bright) : previous.Bright;
        cache[screen.DeviceName] = (bright, now + 2000);
        return ColorFor(bright);
    }

    internal static bool IsBright(int luminance, bool wasBright) =>
        luminance >= (wasBright ? 145 : 170);

    static int ColorFor(bool bright) => (bright ? unchecked((int)0xB8000000) : 0x24000000) | 0x001C3047;

    static int? ReadLuminance(Rectangle bounds)
    {
        if (bounds.Width < 30 || bounds.Height < 120) return null;
        var dc = GetDC(IntPtr.Zero);
        if (dc == IntPtr.Zero) return null;
        try
        {
            int y = bounds.Bottom - Math.Min(120, bounds.Height / 5);
            int sum = 0, count = 0;
            for (int i = 1; i <= 5; i++)
            {
                int x = bounds.Left + bounds.Width * i / 6;
                uint pixel = GetPixel(dc, x, y);
                if (pixel == 0xFFFFFFFF) continue;
                int red = (int)(pixel & 0xFF), green = (int)((pixel >> 8) & 0xFF), blue = (int)((pixel >> 16) & 0xFF);
                sum += (red * 299 + green * 587 + blue * 114) / 1000;
                count++;
            }
            return count == 0 ? null : sum / count;
        }
        finally { ReleaseDC(IntPtr.Zero, dc); }
    }
}
