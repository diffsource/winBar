using System.Drawing;

internal readonly record struct StackFolderPalette(Color Surface, Color Folder, Color Text, Color Muted, Color Edge)
{
    public static StackFolderPalette For(Settings settings, AppStackGroup group)
    {
        var theme = ThemeCatalog.Match(settings);
        Color tint = Color.FromArgb(255, Color.FromArgb(settings.Color));
        Color surface = theme?.PreviewBase ?? (settings.Style switch
        {
            2 => Blend(Color.FromArgb(26, 38, 55), tint, 0.72),
            3 or 4 => Blend(Color.FromArgb(30, 43, 62), tint, 0.50),
            5 => Color.FromArgb(225, 233, 244),
            _ => Color.FromArgb(30, 43, 62)
        });
        Color folder = group.FolderColor is int selected
            ? Color.FromArgb(255, Color.FromArgb(selected))
            : theme?.Id == "clarity" ? theme.PreviewTint
            : theme?.PreviewAccent ?? (settings.Style is 2 or 3 or 4
                ? Blend(tint, Color.White, 0.38) : Color.FromArgb(127, 175, 226));
        bool light = Luminance(surface) > 0.55;
        return new(surface, folder,
            light ? Color.FromArgb(24, 39, 61) : Color.White,
            light ? Color.FromArgb(91, 108, 132) : Color.FromArgb(184, 205, 231),
            light ? Color.FromArgb(163, 183, 207) : Color.FromArgb(105, 132, 169));
    }

    public static Color Contrast(Color background) => Luminance(background) > 0.56
        ? Color.FromArgb(25, 39, 57) : Color.White;

    static double Luminance(Color color) => (0.2126 * color.R + 0.7152 * color.G + 0.0722 * color.B) / 255.0;

    static Color Blend(Color from, Color to, double amount) => Color.FromArgb(
        (int)Math.Round(from.R * (1 - amount) + to.R * amount),
        (int)Math.Round(from.G * (1 - amount) + to.G * amount),
        (int)Math.Round(from.B * (1 - amount) + to.B * amount));
}
