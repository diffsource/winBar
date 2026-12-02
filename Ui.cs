using System.ComponentModel;
using System.Drawing.Drawing2D;
using System.Runtime.InteropServices;

// Shared look for the settings window: one palette and a few owner-drawn controls
// that replace the stock Windows checkbox, button and combo box.
internal static class Ui
{
    public static readonly Color Sidebar = Color.FromArgb(14, 22, 40);
    public static readonly Color SidebarHover = Color.FromArgb(26, 37, 61);
    public static readonly Color SidebarActive = Color.FromArgb(34, 51, 88);
    public static readonly Color SidebarText = Color.FromArgb(168, 182, 207);
    public static readonly Color SidebarAccent = Color.FromArgb(118, 160, 255);
    public static readonly Color Background = Color.FromArgb(243, 245, 250);
    public static readonly Color Card = Color.White;
    public static readonly Color CardBorder = Color.FromArgb(226, 231, 240);
    public static readonly Color Ink = Color.FromArgb(22, 32, 51);
    public static readonly Color Muted = Color.FromArgb(104, 116, 138);
    public static readonly Color Accent = Color.FromArgb(52, 104, 240);
    public static readonly Color AccentSoft = Color.FromArgb(232, 239, 254);
    public static readonly Color Control = Color.FromArgb(241, 244, 249);
    public static readonly Color ControlBorder = Color.FromArgb(214, 221, 233);
    public static readonly Color TrackOff = Color.FromArgb(203, 211, 225);
    public static readonly Color Disabled = Color.FromArgb(172, 181, 196);

    public const string OutsideCard = "winbar-outside-card";

    public static Color Blend(Color from, Color to, float amount) => Color.FromArgb(
        (int)(from.A + (to.A - from.A) * amount), (int)(from.R + (to.R - from.R) * amount),
        (int)(from.G + (to.G - from.G) * amount), (int)(from.B + (to.B - from.B) * amount));

    public static GraphicsPath Rounded(RectangleF bounds, float radius)
    {
        var path = new GraphicsPath();
        path.AddRoundedRectangle(bounds, new SizeF(radius * 2, radius * 2));
        return path;
    }

    // Segoe Fluent Icons ships with Windows 11; Windows 10 has the same code points in MDL2 Assets.
    static readonly Lazy<string> IconFamily = new(() =>
        FontFamily.Families.Any(f => f.Name == "Segoe Fluent Icons") ? "Segoe Fluent Icons" : "Segoe MDL2 Assets");
    public static Font IconFont(float size) => new(IconFamily.Value, size);

    [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(IntPtr hwnd, int attribute, ref int value, int size);

    // Windows 11 only; older builds ignore the attributes and keep the default title bar.
    public static void TitleBar(IntPtr hwnd, Color caption, Color text)
    {
        int captionRef = caption.R | caption.G << 8 | caption.B << 16, textRef = text.R | text.G << 8 | text.B << 16;
        DwmSetWindowAttribute(hwnd, 35, ref captionRef, 4); // DWMWA_CAPTION_COLOR
        DwmSetWindowAttribute(hwnd, 34, ref captionRef, 4); // DWMWA_BORDER_COLOR
        DwmSetWindowAttribute(hwnd, 36, ref textRef, 4);    // DWMWA_TEXT_COLOR
    }
}

// Eases a hover highlight in and out (ease-out cubic) instead of switching it instantly.
// Time-based like ToggleSwitch, and instant when Windows animation effects are off.
internal sealed class HoverFade : IDisposable
{
    const double DurationMs = 120;
    [DllImport("user32.dll")] static extern bool SystemParametersInfo(uint action, uint parameter, out bool value, uint flags);
    readonly Control owner;
    readonly System.Windows.Forms.Timer timer = new() { Interval = 10 };
    float from, target;
    long start;

    public HoverFade(Control owner) { this.owner = owner; timer.Tick += (_, _) => Step(); }

    // 0 = resting look, 1 = full hover look.
    public float Value { get; private set; }

    public void To(bool hovering)
    {
        float goal = hovering ? 1 : 0;
        if (goal == target) return;
        target = goal;
        bool animate = owner.IsHandleCreated && owner.Visible &&
            (!SystemParametersInfo(0x1042, 0, out bool effects, 0) || effects); // SPI_GETCLIENTAREAANIMATION
        if (!animate) { timer.Stop(); Value = goal; owner.Invalidate(); return; }
        from = Value;
        start = System.Diagnostics.Stopwatch.GetTimestamp();
        timer.Start();
    }

    void Step()
    {
        double t = Math.Min(1, System.Diagnostics.Stopwatch.GetElapsedTime(start).TotalMilliseconds / DurationMs);
        Value = from + (target - from) * (float)(1 - Math.Pow(1 - t, 3));
        if (t >= 1) { Value = target; timer.Stop(); }
        owner.Invalidate();
    }

    public void Dispose() => timer.Dispose();
}

// The mouse wheel over a closed drop-down scrolls the page instead of changing the choice.
// An open list still scrolls normally: its wheel messages go to the list window, not the combo box.
internal sealed class ComboWheelFilter : IMessageFilter
{
    const int WM_MOUSEWHEEL = 0x020A;
    [DllImport("user32.dll")] static extern IntPtr SendMessage(IntPtr hwnd, int msg, IntPtr wParam, IntPtr lParam);

    public bool PreFilterMessage(ref Message m)
    {
        if (m.Msg != WM_MOUSEWHEEL || Control.FromHandle(m.HWnd) is not ComboBox { DroppedDown: false } combo ||
            combo.Parent is not { IsHandleCreated: true } parent) return false;
        SendMessage(parent.Handle, WM_MOUSEWHEEL, m.WParam, m.LParam); // Windows passes it on up to the scrolling page
        return true;
    }
}

// Full-width settings row: wrapped text on the left, animated switch on the right.
internal sealed class ToggleSwitch : CheckBox
{
    const double AnimationMs = 150;
    [DllImport("user32.dll")] static extern bool SystemParametersInfo(uint action, uint parameter, out bool value, uint flags);

    // Time-based, so a late timer tick never slows the knob down or makes it jump unevenly.
    readonly System.Windows.Forms.Timer animation = new() { Interval = 10 };
    float knob, knobFrom;
    long animationStart;
    bool hover;

    public ToggleSwitch()
    {
        SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
            ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
        AutoSize = false;
        Cursor = Cursors.Hand;
        animation.Tick += (_, _) =>
        {
            float target = Checked ? 1 : 0;
            double t = Math.Min(1, System.Diagnostics.Stopwatch.GetElapsedTime(animationStart).TotalMilliseconds / AnimationMs);
            double eased = 1 - Math.Pow(1 - t, 3); // ease-out cubic
            knob = knobFrom + (target - knobFrom) * (float)eased;
            if (t >= 1) { knob = target; animation.Stop(); }
            Invalidate();
        };
    }

    int SwitchWidth => LogicalToDeviceUnits(44);
    int SwitchHeight => LogicalToDeviceUnits(22);

    int NeededHeight(int width) => Math.Max(LogicalToDeviceUnits(38), TextRenderer.MeasureText(Text, Font,
        new Size(Math.Max(40, width - SwitchWidth - LogicalToDeviceUnits(20)), 0), TextFormatFlags.WordBreak).Height + LogicalToDeviceUnits(14));

    public override Size GetPreferredSize(Size proposedSize)
    {
        int width = proposedSize.Width is > 0 and < int.MaxValue ? proposedSize.Width : LogicalToDeviceUnits(420);
        return new Size(width, NeededHeight(width));
    }

    void FitHeight() { int needed = NeededHeight(Width); if (Height != needed) Height = needed; }
    protected override void OnSizeChanged(EventArgs e) { base.OnSizeChanged(e); FitHeight(); }
    protected override void OnTextChanged(EventArgs e) { base.OnTextChanged(e); FitHeight(); Invalidate(); }
    protected override void OnFontChanged(EventArgs e) { base.OnFontChanged(e); FitHeight(); }
    protected override void OnHandleCreated(EventArgs e) { base.OnHandleCreated(e); knob = Checked ? 1 : 0; }
    protected override void OnCheckedChanged(EventArgs e)
    {
        base.OnCheckedChanged(e);
        // Respect "Animation effects" off in Windows settings, like the entrance preview does.
        bool animate = IsHandleCreated && Visible &&
            (!SystemParametersInfo(0x1042, 0, out bool effects, 0) || effects); // SPI_GETCLIENTAREAANIMATION
        if (!animate) { animation.Stop(); knob = Checked ? 1 : 0; Invalidate(); return; }
        knobFrom = knob;
        animationStart = System.Diagnostics.Stopwatch.GetTimestamp();
        animation.Start();
    }
    protected override void OnMouseEnter(EventArgs e) { hover = true; Invalidate(); base.OnMouseEnter(e); }
    protected override void OnMouseLeave(EventArgs e) { hover = false; Invalidate(); base.OnMouseLeave(e); }

    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        g.Clear(BackColor);
        g.SmoothingMode = SmoothingMode.AntiAlias;
        var track = new Rectangle(Width - SwitchWidth - 2, (Height - SwitchHeight) / 2, SwitchWidth, SwitchHeight);
        TextRenderer.DrawText(g, Text, Font, new Rectangle(0, 0, track.Left - LogicalToDeviceUnits(16), Height),
            Enabled ? Ui.Ink : Ui.Disabled, TextFormatFlags.WordBreak | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);

        var on = Enabled ? (hover ? Ui.Blend(Ui.Accent, Color.Black, 0.1f) : Ui.Accent) : Ui.Disabled;
        var off = Enabled ? (hover ? Ui.Blend(Ui.TrackOff, Color.Black, 0.08f) : Ui.TrackOff) : Ui.Control;
        using (var shape = Ui.Rounded(track, SwitchHeight / 2f))
        using (var fill = new SolidBrush(Ui.Blend(off, on, knob)))
            g.FillPath(fill, shape);
        float inset = LogicalToDeviceUnits(3), size = SwitchHeight - inset * 2;
        float x = track.Left + inset + (track.Width - size - inset * 2) * knob;
        using (var shadow = new SolidBrush(Color.FromArgb(40, 0, 0, 0)))
            g.FillEllipse(shadow, x, track.Top + inset + 1, size, size);
        g.FillEllipse(Brushes.White, x, track.Top + inset, size, size);
        if (Focused && ShowFocusCues)
        {
            using var ring = new Pen(Ui.Accent, LogicalToDeviceUnits(2));
            using var focus = Ui.Rounded(RectangleF.Inflate(track, 3, 3), SwitchHeight / 2f + 3);
            g.DrawPath(ring, focus);
        }
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing) animation.Dispose();
        base.Dispose(disposing);
    }
}

// Rounded button. BackColor set by the caller (color swatches, dialog accents) is used as the fill.
internal class ModernButton : Button
{
    Color? fill;
    bool down;
    readonly HoverFade hover;

    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    public bool Primary { get; set; }

    public override Color BackColor
    {
        get => fill ?? base.BackColor;
        set { fill = value; base.BackColor = value; }
    }

    public ModernButton()
    {
        SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
        FlatStyle = FlatStyle.Flat;
        FlatAppearance.BorderSize = 0;
        Cursor = Cursors.Hand;
        Margin = new Padding(3, 4, 6, 4);
        hover = new HoverFade(this);
    }

    public override Size GetPreferredSize(Size proposedSize)
    {
        var text = TextRenderer.MeasureText(Text, Font, Size.Empty, TextFormatFlags.NoPrefix);
        return new Size(text.Width + LogicalToDeviceUnits(32), Math.Max(text.Height + LogicalToDeviceUnits(14), LogicalToDeviceUnits(34)));
    }

    protected override void OnMouseEnter(EventArgs e) { hover.To(true); base.OnMouseEnter(e); }
    protected override void OnMouseLeave(EventArgs e) { down = false; hover.To(false); Invalidate(); base.OnMouseLeave(e); }
    protected override void Dispose(bool disposing) { if (disposing) hover.Dispose(); base.Dispose(disposing); }
    protected override void OnMouseDown(MouseEventArgs e) { down = e.Button == MouseButtons.Left; Invalidate(); base.OnMouseDown(e); }
    protected override void OnMouseUp(MouseEventArgs e) { down = false; Invalidate(); base.OnMouseUp(e); }

    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        ButtonRenderer.DrawParentBackground(g, ClientRectangle, this); // includes the section card painted by the parent
        g.SmoothingMode = SmoothingMode.AntiAlias;
        var surface = fill ?? (Primary ? Ui.Accent : Ui.Control);
        if (!Enabled) surface = Ui.Blend(surface, Ui.Card, 0.55f);
        else if (down) surface = Ui.Blend(surface, Color.Black, 0.14f);
        else surface = Ui.Blend(surface, Color.Black, 0.06f * hover.Value);
        var bounds = new RectangleF(0.5f, 0.5f, Width - 1.5f, Height - 1.5f);
        float radius = LogicalToDeviceUnits(8);
        using (var shape = Ui.Rounded(bounds, radius))
        {
            using var brush = new SolidBrush(surface);
            g.FillPath(brush, shape);
            if (fill == null && !Primary)
            {
                using var border = new Pen(Enabled ? Ui.Blend(Ui.ControlBorder, Ui.Accent, 0.4f * hover.Value) : Ui.ControlBorder);
                g.DrawPath(border, shape);
            }
        }
        var text = !Enabled ? Ui.Disabled : Primary && fill == null ? Color.White : ForeColor;
        TextRenderer.DrawText(g, Text, Font, ClientRectangle, text,
            TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
        if (Focused && ShowFocusCues)
        {
            using var ring = new Pen(Ui.Accent, LogicalToDeviceUnits(2));
            using var focus = Ui.Rounded(RectangleF.Inflate(bounds, -2, -2), radius - 2);
            g.DrawPath(ring, focus);
        }
    }
}

// Drop-down list drawn as a rounded field with a chevron; the list itself uses owner-drawn rows.
internal sealed class ModernCombo : ComboBox
{
    readonly HoverFade hover;

    public ModernCombo()
    {
        SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
        DropDownStyle = ComboBoxStyle.DropDownList;
        DrawMode = DrawMode.OwnerDrawFixed;
        FlatStyle = FlatStyle.Flat;
        ItemHeight = LogicalToDeviceUnits(28);
        ForeColor = Ui.Ink;
        Cursor = Cursors.Hand;
        hover = new HoverFade(this);
    }

    // The field is painted on the parent's color; the list keeps the field color.
    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    public Color FieldColor { get; set; } = Ui.Control;

    protected override void OnMouseEnter(EventArgs e) { hover.To(true); base.OnMouseEnter(e); }
    protected override void OnMouseLeave(EventArgs e) { hover.To(false); base.OnMouseLeave(e); }
    protected override void Dispose(bool disposing) { if (disposing) hover.Dispose(); base.Dispose(disposing); }
    protected override void OnDropDownClosed(EventArgs e) { Invalidate(); base.OnDropDownClosed(e); }
    protected override void OnSelectedIndexChanged(EventArgs e) { Invalidate(); base.OnSelectedIndexChanged(e); }
    protected override void OnGotFocus(EventArgs e) { Invalidate(); base.OnGotFocus(e); }
    protected override void OnLostFocus(EventArgs e) { Invalidate(); base.OnLostFocus(e); }

    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        ButtonRenderer.DrawParentBackground(g, ClientRectangle, this); // includes the section card painted by the parent
        g.SmoothingMode = SmoothingMode.AntiAlias;
        var bounds = new RectangleF(0.5f, 0.5f, Width - 1.5f, Height - 1.5f);
        var surface = Enabled ? Ui.Blend(FieldColor, Color.Black, 0.04f * (DroppedDown ? 1 : hover.Value)) : FieldColor;
        bool dark = FieldColor.GetBrightness() < 0.4f;
        using (var shape = Ui.Rounded(bounds, LogicalToDeviceUnits(8)))
        using (var brush = new SolidBrush(surface))
        using (var border = new Pen(Focused || DroppedDown ? Ui.Accent : dark ? Ui.Blend(FieldColor, Color.White, 0.15f) : Ui.ControlBorder))
        {
            g.FillPath(brush, shape);
            g.DrawPath(border, shape);
        }
        int chevron = LogicalToDeviceUnits(34);
        var text = !Enabled ? Ui.Disabled : ForeColor;
        TextRenderer.DrawText(g, GetItemText(SelectedItem), Font,
            new Rectangle(LogicalToDeviceUnits(12), 0, Width - chevron - LogicalToDeviceUnits(12), Height), text,
            TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
        using var icon = Ui.IconFont(8);
        TextRenderer.DrawText(g, "", icon, new Rectangle(Width - chevron, 0, chevron - LogicalToDeviceUnits(6), Height),
            Enabled ? (dark ? ForeColor : Ui.Muted) : Ui.Disabled, TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter);
    }

    protected override void OnDrawItem(DrawItemEventArgs e)
    {
        if (e.Index < 0) return;
        bool selected = (e.State & DrawItemState.Selected) != 0;
        bool dark = FieldColor.GetBrightness() < 0.4f;
        var back = selected ? (dark ? Ui.SidebarActive : Ui.AccentSoft) : FieldColor;
        using (var brush = new SolidBrush(back)) e.Graphics.FillRectangle(brush, e.Bounds);
        var bounds = e.Bounds;
        bounds.X += LogicalToDeviceUnits(10);
        bounds.Width -= LogicalToDeviceUnits(10);
        TextRenderer.DrawText(e.Graphics, GetItemText(Items[e.Index]), Font, bounds,
            selected && !dark ? Ui.Accent : ForeColor, TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
    }
}

// Sidebar entry: icon glyph, label and a pill with an accent bar when active.
internal sealed class NavButton : Button
{
    readonly string glyph;
    readonly HoverFade hover;
    bool active;

    public NavButton(string glyph)
    {
        this.glyph = glyph;
        hover = new HoverFade(this);
        SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
        FlatStyle = FlatStyle.Flat;
        FlatAppearance.BorderSize = 0;
        Cursor = Cursors.Hand;
    }

    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    public bool Active
    {
        get => active;
        set { active = value; AccessibleDescription = value ? Localization.T("Current page", "Aktuelle Seite") : null; Invalidate(); }
    }

    protected override void OnMouseEnter(EventArgs e) { hover.To(true); base.OnMouseEnter(e); }
    protected override void OnMouseLeave(EventArgs e) { hover.To(false); base.OnMouseLeave(e); }
    protected override void Dispose(bool disposing) { if (disposing) hover.Dispose(); base.Dispose(disposing); }

    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        g.Clear(Ui.Sidebar);
        g.SmoothingMode = SmoothingMode.AntiAlias;
        if (active || hover.Value > 0)
        {
            using var shape = Ui.Rounded(new RectangleF(0, 0, Width - 1, Height - 1), Px(8));
            using var brush = new SolidBrush(active ? Ui.SidebarActive : Ui.Blend(Ui.Sidebar, Ui.SidebarHover, hover.Value));
            g.FillPath(brush, shape);
        }
        if (active)
        {
            int bar = Px(16);
            using var shape = Ui.Rounded(new RectangleF(0, (Height - bar) / 2f, Px(3), bar), Px(1.5f));
            using var brush = new SolidBrush(Ui.SidebarAccent);
            g.FillPath(brush, shape);
        }
        var color = active ? Color.White : Ui.Blend(Ui.SidebarText, Color.FromArgb(225, 232, 245), hover.Value);
        int iconWidth = Px(46);
        using (var icon = Ui.IconFont(11.5f))
            TextRenderer.DrawText(g, glyph, icon, new Rectangle(Px(4), 0, iconWidth, Height),
                active ? Ui.SidebarAccent : color, TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter);
        using var font = new Font(Font, active ? FontStyle.Bold : FontStyle.Regular);
        TextRenderer.DrawText(g, Text, active ? font : Font, new Rectangle(iconWidth + Px(4), 0, Width - iconWidth, Height),
            color, TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
        if (Focused && ShowFocusCues)
        {
            using var ring = new Pen(Ui.SidebarAccent, Px(1.5f));
            using var focus = Ui.Rounded(new RectangleF(1, 1, Width - 3, Height - 3), Px(8));
            g.DrawPath(ring, focus);
        }
    }

    int Px(float value) => (int)Math.Round(value * DeviceDpi / 96f);
}
