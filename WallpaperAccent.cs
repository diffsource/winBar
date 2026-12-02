using System.Runtime.InteropServices;

// Reads each display's wallpaper only when the setting changes or Windows reports a desktop change.
// A 12x12 reduction bounds the color work, and the decoded bitmap is disposed immediately.
internal static class WallpaperAccent
{
    [ComImport, Guid("C2CF3110-460E-4FC1-B9D0-8A1C0C9CC4BD")]
    sealed class DesktopWallpaperClass { }

    [ComImport, Guid("B92B56A9-8B55-4E14-9A89-0199BBB6F93B"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IDesktopWallpaper
    {
        void SetWallpaper([MarshalAs(UnmanagedType.LPWStr)] string? monitorId, [MarshalAs(UnmanagedType.LPWStr)] string path);
        void GetWallpaper([MarshalAs(UnmanagedType.LPWStr)] string? monitorId,
            [MarshalAs(UnmanagedType.LPWStr)] out string path);
        void GetMonitorDevicePathAt(uint monitorIndex, [MarshalAs(UnmanagedType.LPWStr)] out string monitorId);
        void GetMonitorDevicePathCount(out uint count);
        void GetMonitorRect([MarshalAs(UnmanagedType.LPWStr)] string monitorId, out NativeRect bounds);
    }

    [StructLayout(LayoutKind.Sequential)] struct NativeRect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll", CharSet = CharSet.Unicode, EntryPoint = "EnumDisplaySettingsW")]
    static extern bool EnumDisplaySettings(string deviceName, int mode, IntPtr devMode);
    static readonly Dictionary<string, int?> colors = new(StringComparer.OrdinalIgnoreCase);

    public static void Invalidate() => colors.Clear();

    public static int TintFor(Screen screen, int manualColor)
    {
        if (!colors.TryGetValue(screen.DeviceName, out int? tint))
        {
            tint = ReadFor(screen);
            colors[screen.DeviceName] = tint;
        }
        return tint is int rgb ? (manualColor & unchecked((int)0xFF000000)) | rgb : manualColor;
    }

    static int? ReadFor(Screen screen)
    {
        IDesktopWallpaper? desktop = null;
        try
        {
            var physical = PhysicalBounds(screen);
            desktop = (IDesktopWallpaper)(object)new DesktopWallpaperClass();
            desktop.GetMonitorDevicePathCount(out uint count);
            for (uint index = 0; index < Math.Min(count, 16); index++)
            {
                desktop.GetMonitorDevicePathAt(index, out string monitorId);
                desktop.GetMonitorRect(monitorId, out var rect);
                if (physical != null && (rect.Left != physical.Value.Left || rect.Top != physical.Value.Top ||
                    rect.Right != physical.Value.Right || rect.Bottom != physical.Value.Bottom)) continue;
                if (physical == null && count != 1) continue;
                desktop.GetWallpaper(monitorId, out string path);
                return Sample(path);
            }
        }
        catch (Exception ex) when (ex is COMException or InvalidCastException or ExternalException or IOException or
            UnauthorizedAccessException or ArgumentException) { }
        finally { if (desktop != null) Marshal.FinalReleaseComObject(desktop); }
        return null;
    }

    static Rectangle? PhysicalBounds(Screen screen)
    {
        // DEVMODEW's documented display fields use physical pixels even in a DPI-virtualized process.
        const int size = 220;
        var buffer = Marshal.AllocHGlobal(size);
        try
        {
            for (int offset = 0; offset < size; offset += 4) Marshal.WriteInt32(buffer, offset, 0);
            Marshal.WriteInt16(buffer, 68, size); // dmSize
            if (!EnumDisplaySettings(screen.DeviceName, -1, buffer)) return null; // ENUM_CURRENT_SETTINGS
            int x = Marshal.ReadInt32(buffer, 76), y = Marshal.ReadInt32(buffer, 80);
            int width = Marshal.ReadInt32(buffer, 172), height = Marshal.ReadInt32(buffer, 176);
            return width > 0 && height > 0 ? new Rectangle(x, y, width, height) : null;
        }
        finally { Marshal.FreeHGlobal(buffer); }
    }

    internal static int? Sample(string? path)
    {
        if (string.IsNullOrWhiteSpace(path) || !File.Exists(path)) return null;
        try
        {
            using var source = Image.FromFile(path);
            using var reduced = new Bitmap(12, 12);
            using (var graphics = Graphics.FromImage(reduced))
            {
                graphics.InterpolationMode = System.Drawing.Drawing2D.InterpolationMode.HighQualityBilinear;
                graphics.DrawImage(source, new Rectangle(0, 0, 12, 12));
            }
            long red = 0, green = 0, blue = 0;
            for (int y = 0; y < 12; y++)
                for (int x = 0; x < 12; x++)
                {
                    var pixel = reduced.GetPixel(x, y);
                    red += pixel.R; green += pixel.G; blue += pixel.B;
                }
            int r = (int)(red / 144), g = (int)(green / 144), b = (int)(blue / 144);
            // Pull extreme wallpapers toward a calm slate tint for taskbar legibility.
            int Blend(int channel, int slate) => (channel * 55 + slate * 45) / 100;
            return (Blend(r, 48) << 16) | (Blend(g, 65) << 8) | Blend(b, 86);
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or ArgumentException or OutOfMemoryException)
        { return null; }
    }
}
