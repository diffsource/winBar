using System.Drawing;

internal readonly record struct StackFolderPalette(Color Surface, Color Folder, Color Text, Color Muted, Color Edge)
{
    public static StackFolderPalette For(Settings settings, AppStackGroup group)
    {
        var theme = ThemeCatalog.Match(settings);
        Color surface = theme?.PreviewBase ?? (settings.Style == 5
            ? Color.FromArgb(225, 233, 244) : Color.FromArgb(30, 43, 62));
        Color folder = group.FolderColor is int selected
            ? Color.FromArgb(255, Color.FromArgb(selected))
            : theme?.Id == "clarity" ? theme.PreviewTint
            : theme?.PreviewAccent ?? Color.FromArgb(127, 175, 226);
        bool light = Luminance(surface) > 0.55;
        return new(surface, folder,
            light ? Color.FromArgb(24, 39, 61) : Color.White,
            light ? Color.FromArgb(91, 108, 132) : Color.FromArgb(184, 205, 231),
            light ? Color.FromArgb(163, 183, 207) : Color.FromArgb(105, 132, 169));
    }

    public static Color Contrast(Color background) => Luminance(background) > 0.56
        ? Color.FromArgb(25, 39, 57) : Color.White;

    static double Luminance(Color color) => (0.2126 * color.R + 0.7152 * color.G + 0.0722 * color.B) / 255.0;
}
