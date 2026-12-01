using System.Diagnostics;
using System.Drawing.Drawing2D;
using System.Runtime.InteropServices;

// A small preview that draws only while the user opens this settings page or
// presses Preview. Its timer runs for at most one entrance animation.
internal sealed class EntranceMotionPreview : Control
{
    [DllImport("user32.dll", SetLastError = true)]
    static extern bool SystemParametersInfo(uint action, uint parameter, out bool value, uint flags);

    readonly System.Windows.Forms.Timer timer = new() { Interval = 16 };
    long startedAt;
    int mode;
    int durationMs = 200;

    public EntranceMotionPreview()
    {
        Height = 108;
        MinimumSize = new Size(280, 108);
        Anchor = AnchorStyles.Left | AnchorStyles.Right;
        Margin = new Padding(3, 6, 3, 10);
        AccessibleRole = AccessibleRole.Graphic;
        AccessibleName = Localization.T("Taskbar entrance preview", "Vorschau der Taskleisten-Einblendung");
        SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
            ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
        timer.Tick += (_, _) =>
        {
            if (Stopwatch.GetElapsedTime(startedAt).TotalMilliseconds >= Duration) timer.Stop();
            Invalidate();
        };
    }

    int Duration => durationMs;

    public void Play(int selectedMode, int selectedDurationMs)
    {
        mode = Math.Clamp(selectedMode, 0, 3);
        durationMs = Math.Clamp(selectedDurationMs, 80, 450);
        if (SystemParametersInfo(0x1042, 0, out bool animationsEnabled, 0) && !animationsEnabled)
            mode = 0;
        timer.Stop();
        if (mode != 0)
        {
            startedAt = Stopwatch.GetTimestamp();
            timer.Start();
        }
        Invalidate();
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing) timer.Dispose();
        base.Dispose(disposing);
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        base.OnPaint(e);
        if (Width < 220) return;
        var g = e.Graphics;
        g.SmoothingMode = SmoothingMode.AntiAlias;
        using (var frame = Ui.Rounded(new Rectangle(1, 1, Width - 3, Height - 3), 12))
        using (var wallpaper = new LinearGradientBrush(new Rectangle(1, 1, Width - 3, Height - 3),
            Color.FromArgb(38, 58, 88), Color.FromArgb(85, 114, 134), 0f))
            g.FillPath(wallpaper, frame);

        double progress = timer.Enabled ? Math.Clamp(Stopwatch.GetElapsedTime(startedAt).TotalMilliseconds / Duration, 0, 1) : 1;
        float eased = 1f - MathF.Pow(1f - (float)progress, 3f);
        float rise = mode == 1 ? 24 : mode == 3 ? 30 : 0;
        float offset = rise * (1f - eased);
        float opacity = mode == 1 ? 0.45f + eased * 0.55f : mode == 2 ? eased : mode == 3 ? 0.20f + eased * 0.80f : 1f;
        int alpha = (int)(opacity * 255);
        float width = Math.Min(330, Width - 42);
        var bar = new RectangleF((Width - width) / 2f, Height - 45 + offset, width, 34);
        using (var shape = Ui.Rounded(bar, 14))
        using (var fill = new SolidBrush(Color.FromArgb(alpha * 210 / 255, 229, 238, 250)))
        using (var border = new Pen(Color.FromArgb(alpha * 180 / 255, 255, 255, 255)))
        {
            g.FillPath(fill, shape);
            g.DrawPath(border, shape);
        }
        Color[] icons = [Color.FromArgb(78, 123, 242), Color.FromArgb(81, 184, 184),
            Color.FromArgb(143, 111, 224), Color.FromArgb(231, 145, 100)];
        float iconX = bar.X + 17;
        foreach (var color in icons)
        {
            using var icon = new SolidBrush(Color.FromArgb(alpha, color));
            g.FillEllipse(icon, iconX, bar.Y + 8, 18, 18);
            iconX += 29;
        }
        using var clock = new SolidBrush(Color.FromArgb(alpha * 180 / 255, 55, 73, 99));
        g.FillRectangle(clock, bar.Right - 53, bar.Y + 11, 33, 4);
        g.FillRectangle(clock, bar.Right - 43, bar.Y + 18, 23, 3);
    }
}
