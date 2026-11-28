using System.Runtime.InteropServices;

// Windows 11 Desktop Acrylic is a system-drawn backdrop. Older builds keep the
// ordinary window frame; no polling or offscreen blur capture is required.
internal static class SettingsBackdrop
{
    const int BackdropType = 38;
    const int CaptionColor = 35;
    const int TextColor = 36;
    [DllImport("dwmapi.dll", PreserveSig = true)]
    static extern int DwmSetWindowAttribute(IntPtr hwnd, int attribute, ref int value, int size);

    public static void Apply(IntPtr handle)
    {
        if (!OperatingSystem.IsWindowsVersionAtLeast(10, 0, 22621)) return;
        int acrylic = 3; // DWMSBT_TRANSIENTWINDOW
        _ = DwmSetWindowAttribute(handle, BackdropType, ref acrylic, sizeof(int));
        int caption = ColorTranslator.ToWin32(Color.FromArgb(22, 35, 53));
        int text = ColorTranslator.ToWin32(Color.White);
        _ = DwmSetWindowAttribute(handle, CaptionColor, ref caption, sizeof(int));
        _ = DwmSetWindowAttribute(handle, TextColor, ref text, sizeof(int));
    }
}
