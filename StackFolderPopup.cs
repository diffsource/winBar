using System.Diagnostics;
using System.Drawing.Drawing2D;

// A stack's contents live in one small window, created only while the folder
// is open. Windows keeps ownership of the actual taskbar buttons.
sealed class StackFolderPopup : Form, IStackPopup
{
    readonly Rectangle anchor;
    readonly StackFolderPalette palette;
    readonly FlowLayoutPanel items;
    int closeGeneration;

    public Guid GroupId { get; }

    public static StackFolderPopup ShowFor(AppStackGroup group, Settings settings, Rectangle anchor)
    {
        var popup = new StackFolderPopup(group, StackFolderPalette.For(settings, group), anchor);
        popup.Show();
        return popup;
    }

    StackFolderPopup(AppStackGroup group, StackFolderPalette palette, Rectangle anchor)
    {
        GroupId = group.Id;
        this.palette = palette;
        this.anchor = anchor;
        var members = (group.Members ?? []).Take(12).ToArray();
        bool compact = members.Length <= 4;
        Font = new Font("Segoe UI", 9.5f);
        Text = $"winBar · {group.Name}";
        BackColor = palette.Surface;
        ForeColor = palette.Text;
        FormBorderStyle = FormBorderStyle.None;
        StartPosition = FormStartPosition.Manual;
        ShowInTaskbar = false;
        TopMost = true;
        DoubleBuffered = true;
        ClientSize = compact
            ? new Size(Math.Max(230, 34 + members.Length * 88), 132)
            : new Size(420, 324);

        var header = new Label
        {
            Text = group.Name, AutoEllipsis = true, Font = new Font("Segoe UI Semibold", 10.5f, FontStyle.Bold),
            ForeColor = palette.Text, BackColor = Color.Transparent,
            Bounds = new Rectangle(19, 13, ClientSize.Width - 75, 27)
        };
        Controls.Add(header);
        var count = new Label
        {
            Text = members.Length.ToString(), TextAlign = ContentAlignment.MiddleCenter,
            ForeColor = StackFolderPalette.Contrast(palette.Folder), BackColor = palette.Folder,
            Font = new Font("Segoe UI Semibold", 8.5f, FontStyle.Bold),
            Bounds = new Rectangle(ClientSize.Width - 44, 13, 25, 25)
        };
        Controls.Add(count);

        items = new FlowLayoutPanel
        {
            Bounds = new Rectangle(12, 46, ClientSize.Width - 24, ClientSize.Height - 57),
            AutoScroll = !compact, WrapContents = !compact, FlowDirection = FlowDirection.LeftToRight,
            Margin = Padding.Empty, Padding = new Padding(3), BackColor = Color.Transparent
        };
        Controls.Add(items);
        foreach (var member in members)
        {
            var tile = new FolderAppTile(member, palette, compact)
            {
                Size = compact ? new Size(82, 70) : new Size(182, 63),
                Margin = compact ? new Padding(1, 0, 5, 0) : new Padding(1, 0, 7, 8)
            };
            tile.Click += (_, _) => { OpenApp(member); Close(); };
            items.Controls.Add(tile);
        }
        using var shape = new GraphicsPath();
        shape.AddRoundedRectangle(new Rectangle(0, 0, Width, Height), new Size(compact ? 24 : 20, compact ? 24 : 20));
        Region = new Region(shape);
        PositionAt();
    }

    void PositionAt()
    {
        var area = Screen.FromRectangle(anchor).WorkingArea;
        int x = Math.Clamp(anchor.Left + (anchor.Width - Width) / 2, area.Left + 8, area.Right - Width - 8);
        int y = anchor.Top >= area.Top + area.Height / 2 ? anchor.Top - Height - 8 : anchor.Bottom + 8;
        Location = new Point(x, Math.Clamp(y, area.Top + 8, area.Bottom - Height - 8));
    }

    static void OpenApp(StackAppMember member)
    {
        try
        {
            // AppsFolder resolves packaged apps and ordinary taskbar AppIDs.
            Process.Start(new ProcessStartInfo($"shell:AppsFolder\\{member.AppId}") { UseShellExecute = true });
        }
        catch (Exception ex) when (ex is System.ComponentModel.Win32Exception or InvalidOperationException)
        {
            if (string.IsNullOrWhiteSpace(member.LaunchPath) || !File.Exists(member.LaunchPath)) return;
            try { Process.Start(new ProcessStartInfo(member.LaunchPath) { UseShellExecute = true }); }
            catch (Exception fallback) when (fallback is System.ComponentModel.Win32Exception or InvalidOperationException) { }
        }
    }

    protected override bool ShowWithoutActivation => true;

    public void CancelClose() => closeGeneration++;

    public void ScheduleClose()
    {
        int generation = ++closeGeneration;
        _ = CloseAfterGraceAsync(generation);
    }

    async Task CloseAfterGraceAsync(int generation)
    {
        await Task.Delay(280);
        if (generation == closeGeneration && !IsDisposed &&
            !Bounds.Contains(Cursor.Position) && !anchor.Contains(Cursor.Position)) Close();
    }

    protected override void OnMouseEnter(EventArgs e) { base.OnMouseEnter(e); CancelClose(); }
    protected override void OnMouseLeave(EventArgs e) { base.OnMouseLeave(e); ScheduleClose(); }

    protected override void OnPaint(PaintEventArgs e)
    {
        base.OnPaint(e);
        e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
        using var outline = new GraphicsPath();
        outline.AddRoundedRectangle(new Rectangle(1, 1, Width - 3, Height - 3), new Size(20, 20));
        using var border = new Pen(palette.Edge);
        e.Graphics.DrawPath(border, outline);
    }

    sealed class FolderAppTile : Control
    {
        readonly StackAppMember member;
        readonly StackFolderPalette palette;
        readonly bool compact;
        readonly Icon? icon;
        bool hovering;

        public FolderAppTile(StackAppMember member, StackFolderPalette palette, bool compact)
        {
            this.member = member;
            this.palette = palette;
            this.compact = compact;
            AccessibleName = member.Name;
            TabStop = true;
            Cursor = Cursors.Hand;
            DoubleBuffered = true;
            BackColor = Color.Transparent;
            icon = StackAppIcon.Load(member);
        }

        protected override void OnMouseEnter(EventArgs e) { base.OnMouseEnter(e); hovering = true; Invalidate(); }
        protected override void OnMouseLeave(EventArgs e) { base.OnMouseLeave(e); hovering = false; Invalidate(); }
        protected override void OnKeyDown(KeyEventArgs e)
        {
            base.OnKeyDown(e);
            if (e.KeyCode is Keys.Enter or Keys.Space) { OnClick(EventArgs.Empty); e.Handled = true; }
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
            var box = new Rectangle(1, 1, Width - 3, Height - 3);
            using var shape = new GraphicsPath();
            shape.AddRoundedRectangle(box, new Size(13, 13));
            using var fill = new SolidBrush(hovering ? Color.FromArgb(68, palette.Folder) : Color.FromArgb(28, palette.Folder));
            e.Graphics.FillPath(fill, shape);
            if (Focused) { using var focus = new Pen(palette.Folder, 2); e.Graphics.DrawPath(focus, shape); }
            int iconSize = compact ? 31 : 34;
            int iconX = compact ? (Width - iconSize) / 2 : 13;
            int iconY = compact ? 7 : (Height - iconSize) / 2;
            if (icon != null) e.Graphics.DrawIcon(icon, new Rectangle(iconX, iconY, iconSize, iconSize));
            else
            {
                using var iconBox = new SolidBrush(palette.Folder);
                using var iconShape = new GraphicsPath();
                iconShape.AddRoundedRectangle(new Rectangle(iconX, iconY, iconSize, iconSize), new Size(9, 9));
                e.Graphics.FillPath(iconBox, iconShape);
                using var initialFont = new Font("Segoe UI Semibold", 13, FontStyle.Bold);
                string displayName = member.Name ?? "";
                TextRenderer.DrawText(e.Graphics, displayName.Length > 0 ? displayName[..1].ToUpperInvariant() : "•", initialFont,
                    new Rectangle(iconX, iconY, iconSize, iconSize), StackFolderPalette.Contrast(palette.Folder),
                    TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPadding);
            }
            var text = compact ? new Rectangle(5, 44, Width - 10, 21) : new Rectangle(57, 8, Width - 65, Height - 16);
            TextRenderer.DrawText(e.Graphics, member.Name ?? "", Font, text, palette.Text,
                TextFormatFlags.EndEllipsis | TextFormatFlags.VerticalCenter | (compact ? TextFormatFlags.HorizontalCenter : TextFormatFlags.Left));
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing) icon?.Dispose();
            base.Dispose(disposing);
        }
    }
}
