using System.Diagnostics;
using System.Drawing.Drawing2D;
using System.Runtime.InteropServices;

// A stack's contents live in one small window, created only while the folder
// is open. Windows keeps ownership of the actual taskbar buttons.
sealed class StackFolderPopup : Form, IStackPopup
{
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr window, IntPtr after,
        int x, int y, int width, int height, uint flags);
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point point);
    [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr window, uint flags);

    readonly Rectangle anchor;
    readonly StackFolderPalette palette;
    readonly FlowLayoutPanel items;
    readonly bool keyboardOpened;
    readonly System.Windows.Forms.Timer idleClose = new() { Interval = 180 };
    readonly ToolTip appNames = new() { InitialDelay = 650, ReshowDelay = 150, AutoPopDelay = 3000 };
    TextBox? searchBox;
    int closeGeneration;
    long outsideSince;
    long lastRaisedAt;
    bool menuOpen;
    bool draggingMember;

    public Guid GroupId { get; }

    public static StackFolderPopup ShowFor(AppStackGroup group, Settings settings, Rectangle anchor,
        bool keyboardOpened = false)
    {
        var popup = new StackFolderPopup(group, settings, StackFolderPalette.For(settings, group), anchor, keyboardOpened);
        popup.Show();
        if (keyboardOpened)
            (popup.searchBox ??
                popup.items.Controls.Cast<Control>().FirstOrDefault(control => control.TabStop))?.Focus();
        return popup;
    }

    StackFolderPopup(AppStackGroup group, Settings settings, StackFolderPalette palette, Rectangle anchor, bool keyboardOpened)
    {
        GroupId = group.Id;
        this.palette = palette;
        this.anchor = anchor;
        this.keyboardOpened = keyboardOpened;
        KeyPreview = true;
        KeyDown += (_, e) => { if (e.KeyCode == Keys.Escape) Close(); };
        if (keyboardOpened) Deactivate += (_, _) => { if (!menuOpen) Close(); };
        idleClose.Tick += (_, _) =>
        {
            if (menuOpen || draggingMember) { outsideSince = 0; return; }
            if (keyboardOpened && ContainsFocus) return;
            if (Bounds.Contains(Cursor.Position) || anchor.Contains(Cursor.Position))
            { outsideSince = 0; return; }
            if (outsideSince == 0) outsideSince = Environment.TickCount64;
            else if (Environment.TickCount64 - outsideSince > 450) Close();
        };
        Shown += (_, _) =>
        {
            idleClose.Start();
            RaiseAbovePreview();
            _ = ReassertAfterWindowsPreviewDelayAsync();
        };
        // Discover only when the folder opens. No taskbar or process scan runs in the background.
        var saved = (group.Members ?? []).Take(12).ToArray();
        var openWindows = AppWindows.List();
        // Packaged apps have no stable EXE launch path. Only these need the slower XAML/UIA lookup.
        var runningIds = saved.Any(member => string.IsNullOrWhiteSpace(member.LaunchPath))
            ? TaskbarAppDiscovery.List(knownWindows: openWindows).Where(app => app.Running)
                .Select(app => app.AppId).ToHashSet(StringComparer.OrdinalIgnoreCase)
            : new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        var runningPaths = openWindows.Select(window => window.Path)
            .ToHashSet(StringComparer.OrdinalIgnoreCase);
        bool IsRunning(StackAppMember member) => runningIds.Contains(member.AppId) ||
            (!string.IsNullOrWhiteSpace(member.LaunchPath) && runningPaths.Contains(member.LaunchPath));
        var members = Math.Clamp(group.ContentMode, 0, 2) switch
        {
            1 => saved.Where(IsRunning).ToArray(),
            2 => saved.OrderByDescending(IsRunning).ToArray(),
            _ => saved
        };
        bool compact = members.Length <= 4;
        // Give short folders enough room for full app names. The old 82 px
        // tiles truncated even common names such as Google Chrome.
        int compactTileWidth = members.Length <= 2 ? 144 : 128;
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
            ? new Size(Math.Max(260, 34 + members.Length * (compactTileWidth + 6)), 132)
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

        TextBox? search = null;
        if (!compact)
        {
            Color searchSurface = palette.Surface.GetBrightness() > 0.6f
                ? Color.FromArgb(226, 234, 245) : Color.FromArgb(45, 62, 86);
            var searchPanel = new Panel
            {
                BackColor = searchSurface, Bounds = new Rectangle(17, 47, ClientSize.Width - 34, 33)
            };
            using (var searchShape = new GraphicsPath())
            {
                searchShape.AddRoundedRectangle(new Rectangle(0, 0, searchPanel.Width, searchPanel.Height), new Size(10, 10));
                searchPanel.Region = new Region(searchShape);
            }
            searchPanel.Controls.Add(new Label
            {
                Text = "⌕", Font = new Font("Segoe UI Symbol", 14), ForeColor = palette.Muted,
                BackColor = searchSurface, TextAlign = ContentAlignment.MiddleCenter,
                Bounds = new Rectangle(7, 3, 25, 27)
            });
            search = new TextBox
            {
                PlaceholderText = Localization.T("Find an app…", "App suchen…"),
                BorderStyle = BorderStyle.None, BackColor = searchSurface, ForeColor = palette.Text,
                Font = new Font("Segoe UI", 10), Bounds = new Rectangle(38, 7, searchPanel.Width - 51, 24),
                TabStop = false
            };
            searchPanel.Controls.Add(search);
            var hint = new Label
            {
                Text = Localization.T("Find an app…", "App suchen…"), ForeColor = palette.Muted,
                BackColor = searchSurface, Font = new Font("Segoe UI", 10),
                Bounds = new Rectangle(38, 6, searchPanel.Width - 51, 24), Cursor = Cursors.IBeam
            };
            hint.Click += (_, _) => search.Focus();
            search.Enter += (_, _) => hint.Hide();
            search.Leave += (_, _) => hint.Visible = search.TextLength == 0;
            search.TextChanged += (_, _) => hint.Visible = !search.Focused && search.TextLength == 0;
            searchPanel.Controls.Add(hint);
            Controls.Add(searchPanel);
            searchBox = search;
        }

        items = new FlowLayoutPanel
        {
            Bounds = new Rectangle(12, compact ? 46 : 84, ClientSize.Width - 24,
                ClientSize.Height - (compact ? 57 : 95)),
            AutoScroll = !compact, WrapContents = !compact, FlowDirection = FlowDirection.LeftToRight,
            Margin = Padding.Empty, Padding = new Padding(3), BackColor = Color.Transparent
        };
        Controls.Add(items);
        var tileMenu = new ContextMenuStrip();
        TrayMenuStyle.Apply(tileMenu, palette);
        tileMenu.Opening += (_, _) => { menuOpen = true; outsideSince = 0; CancelClose(); };
        tileMenu.Closed += (_, _) => { menuOpen = false; outsideSince = 0; };
        var removeTile = new ToolStripMenuItem(Localization.T("Remove from folder", "Aus Ordner entfernen"));
        tileMenu.Items.Add(removeTile);
        FolderAppTile? selectedTile = null;
        removeTile.Click += (_, _) =>
        {
            if (selectedTile == null || !settings.AppStacks.RemoveMember(group.Id, selectedTile.AppId)) return;
            settings.Save();
            Close();
        };
        FormClosed += (_, _) => tileMenu.Dispose();
        if (members.Length == 0)
        {
            items.Controls.Add(new Label
            {
                Text = Localization.T("No selected apps are running yet.", "Noch keine ausgewählte App läuft."),
                ForeColor = palette.Text, TextAlign = ContentAlignment.MiddleCenter,
                Size = new Size(items.ClientSize.Width - 9, items.ClientSize.Height - 8)
            });
        }
        foreach (var member in members)
        {
            var tile = new FolderAppTile(member, palette, compact, IsRunning(member),
                string.Equals(group.LastUsedAppId, member.AppId, StringComparison.OrdinalIgnoreCase),
                group.RunningMarkStyle)
            {
                Size = compact ? new Size(compactTileWidth, 70) : new Size(182, 63),
                Margin = compact ? new Padding(1, 0, 5, 0) : new Padding(1, 0, 7, 8)
            };
            if (TextRenderer.MeasureText(member.Name, Font).Width > (compact ? compactTileWidth - 10 : 117))
                appNames.SetToolTip(tile, member.Name);
            tile.MouseUp += (_, e) =>
            {
                if (e.Button != MouseButtons.Right) return;
                selectedTile = tile;
                tileMenu.Show(tile, e.Location);
            };
            tile.Activated += (_, _) =>
            {
                bool opened = Math.Clamp(group.AppClickMode, 0, 1) == 1
                    ? StackWindowPreviewPopup.ShowForApp(member, tile.RectangleToScreen(tile.ClientRectangle)) || OpenApp(member)
                    : WindowCycle.ActivateMostRecent(member.LaunchPath) || OpenApp(member);
                if (opened) RememberLastUsed(settings, group.Id, member.AppId);
                Close();
            };
            Point? dragStart = null;
            Rectangle[] dropZones = [];
            tile.MouseDown += (_, e) => dragStart = e.Button == MouseButtons.Left ? e.Location : null;
            tile.MouseUp += (_, _) => dragStart = null;
            tile.GiveFeedback += (_, e) =>
            {
                e.UseDefaultCursors = false;
                Cursor.Current = dropZones.Any(zone => zone.Contains(Cursor.Position)) ? Cursors.Hand : Cursors.No;
            };
            tile.MouseMove += (_, e) =>
            {
                if (draggingMember || dragStart is not { } start || e.Button != MouseButtons.Left ||
                    Math.Abs(e.X - start.X) < SystemInformation.DragSize.Width / 2 &&
                    Math.Abs(e.Y - start.Y) < SystemInformation.DragSize.Height / 2) return;
                dragStart = null;
                draggingMember = true;
                tile.BeginMemberDrag();
                CancelClose();
                try
                {
                    dropZones = MonitorTaskbars.Enumerate()
                        .Select(bar => Rectangle.Intersect(bar.Bounds, bar.Screen.Bounds))
                        .Where(visible => visible.Width >= 20 && visible.Height >= 20).ToArray();
                    var data = new DataObject();
                    data.SetData("winBar.AppStackMember", member.AppId);
                    tile.DoDragDrop(data, DragDropEffects.Move);
                    if (!IsVisibleTaskbarDrop(Cursor.Position)) return;
                    // A closed, unpinned favorite has no native button to restore.
                    // Open it first so dropping still produces an ordinary button.
                    bool hasButton = TaskbarAppDiscovery.List().Any(app =>
                        string.Equals(app.AppId, member.AppId, StringComparison.OrdinalIgnoreCase));
                    if (!hasButton && !OpenApp(member)) return;
                    if (!settings.AppStacks.RemoveMember(group.Id, member.AppId)) return;
                    settings.Save();
                    Close();
                }
                finally { tile.EndMemberDrag(); draggingMember = false; outsideSince = 0; }
            };
            tile.AllowDrop = CanReceiveFile(member);
            tile.DragEnter += (sender, e) =>
            {
                e.Effect = TryGetFile(e.Data, out _) ? DragDropEffects.Copy : DragDropEffects.None;
                if (e.Effect != DragDropEffects.None) CancelClose();
            };
            tile.DragDrop += (_, e) =>
            {
                if (!TryGetFile(e.Data, out var file)) return;
                if (OpenFileWithApp(member, file))
                {
                    RememberLastUsed(settings, group.Id, member.AppId);
                    Close();
                }
            };
            items.Controls.Add(tile);
        }
        if (search != null)
        {
            search.TextChanged += (_, _) =>
            {
                foreach (var tile in items.Controls.OfType<FolderAppTile>())
                    tile.Visible = tile.AppName.Contains(search.Text, StringComparison.CurrentCultureIgnoreCase);
            };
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

    internal static bool IsVisibleTaskbarDrop(Point pointer)
    {
        foreach (var bar in MonitorTaskbars.Enumerate())
        {
            if (!IsVisibleTaskbarDrop(pointer, bar.Screen.Bounds, bar.Bounds)) continue;
            var hit = WindowFromPoint(pointer);
            if (hit == bar.Handle || GetAncestor(hit, 2) == bar.Handle) return true;
        }
        return false;
    }

    internal static bool IsVisibleTaskbarDrop(Point pointer, Rectangle screen, Rectangle bar)
    {
        var visible = Rectangle.Intersect(bar, screen);
        return visible.Width >= 20 && visible.Height >= 20 && visible.Contains(pointer);
    }

    // Explorer can create its own topmost thumbnail a moment after the folder
    // opens. Reorder this already-topmost popup without taking keyboard focus.
    public void RaiseAbovePreview()
    {
        if (IsDisposed || !IsHandleCreated || !Visible) return;
        long now = Environment.TickCount64;
        if (now - lastRaisedAt < 100) return;
        lastRaisedAt = now;
        SetWindowPos(Handle, new IntPtr(-1), 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0010);
    }

    async Task ReassertAfterWindowsPreviewDelayAsync()
    {
        await Task.Delay(380);
        RaiseAbovePreview();
        await Task.Delay(450);
        RaiseAbovePreview();
        await Task.Delay(670);
        RaiseAbovePreview();
    }

    static bool OpenApp(StackAppMember member)
    {
        try
        {
            // AppsFolder resolves packaged apps and ordinary taskbar AppIDs.
            Process.Start(new ProcessStartInfo($"shell:AppsFolder\\{member.AppId}") { UseShellExecute = true });
            return true;
        }
        catch (Exception ex) when (ex is System.ComponentModel.Win32Exception or InvalidOperationException)
        {
            if (!TaskbarAppDiscovery.IsSafeLaunchPath(member.LaunchPath) || !File.Exists(member.LaunchPath)) return false;
            try { Process.Start(new ProcessStartInfo(member.LaunchPath) { UseShellExecute = true }); return true; }
            catch (Exception fallback) when (fallback is System.ComponentModel.Win32Exception or InvalidOperationException) { return false; }
        }
    }

    static bool CanReceiveFile(StackAppMember member) => member.LaunchPath is { } path &&
        Path.IsPathFullyQualified(path) && string.Equals(Path.GetExtension(path), ".exe", StringComparison.OrdinalIgnoreCase) &&
        File.Exists(path);

    static bool TryGetFile(IDataObject? data, out string file)
    {
        file = "";
        if (data?.GetDataPresent(DataFormats.FileDrop) != true ||
            data.GetData(DataFormats.FileDrop) is not string[] paths || paths.Length != 1) return false;
        string candidate = paths[0];
        if (!Path.IsPathFullyQualified(candidate) || !File.Exists(candidate)) return false;
        file = candidate;
        return true;
    }

    static bool OpenFileWithApp(StackAppMember member, string file)
    {
        if (!CanReceiveFile(member)) return false;
        try
        {
            var start = new ProcessStartInfo(member.LaunchPath!) { UseShellExecute = true };
            start.ArgumentList.Add(file);
            Process.Start(start);
            return true;
        }
        catch (Exception ex) when (ex is System.ComponentModel.Win32Exception or InvalidOperationException)
        {
            MessageBox.Show(Localization.T("This app could not open the file.", "Diese App konnte die Datei nicht öffnen."),
                "winBar", MessageBoxButtons.OK, MessageBoxIcon.Warning);
            return false;
        }
    }

    static void RememberLastUsed(Settings settings, Guid groupId, string appId)
    {
        var saved = settings.AppStacks.Groups.FirstOrDefault(item => item.Id == groupId);
        if (saved == null || saved.LastUsedAppId == appId) return;
        saved.LastUsedAppId = appId;
        try { settings.Save(); }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { }
    }

    protected override bool ShowWithoutActivation => !keyboardOpened;

    public void CancelClose() => closeGeneration++;

    public void ScheduleClose()
    {
        if (keyboardOpened && ContainsFocus) return;
        int generation = ++closeGeneration;
        _ = CloseAfterGraceAsync(generation);
    }

    async Task CloseAfterGraceAsync(int generation)
    {
        await Task.Delay(280);
        if (generation == closeGeneration && !IsDisposed && !menuOpen && !draggingMember &&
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

    protected override void OnFormClosed(FormClosedEventArgs e)
    {
        idleClose.Stop();
        idleClose.Dispose();
        appNames.Dispose();
        base.OnFormClosed(e);
    }

    sealed class FolderAppTile : Control
    {
        readonly StackAppMember member;
        readonly StackFolderPalette palette;
        readonly bool compact;
        readonly bool running;
        readonly bool recent;
        readonly int runningMarkStyle;
        readonly Icon? icon;
        bool hovering;
        bool memberDragging;
        long suppressClickUntil;
        public string AppName => member.Name ?? "";
        public string AppId => member.AppId;
        public event EventHandler? Activated;

        public FolderAppTile(StackAppMember member, StackFolderPalette palette, bool compact, bool running, bool recent,
            int runningMarkStyle)
        {
            SetStyle(ControlStyles.SupportsTransparentBackColor, true);
            this.member = member;
            this.palette = palette;
            this.compact = compact;
            this.running = running;
            this.recent = recent;
            this.runningMarkStyle = Math.Clamp(runningMarkStyle, 0, 3);
            AccessibleName = member.Name;
            AccessibleRole = AccessibleRole.PushButton;
            AccessibleDescription = string.Join(" ", new[]
            {
                running ? Localization.T("Running", "Läuft") : null,
                CanReceiveFile(member)
                    ? Localization.T("Drop a file here to open it with this app.", "Datei hier ablegen, um sie mit dieser App zu öffnen.")
                    : null,
                Localization.T("Drag to the taskbar to take it out of this folder.",
                    "Auf die Taskleiste ziehen, um sie aus dem Ordner zu nehmen.")
            }.Where(part => part != null));
            TabStop = true;
            Cursor = Cursors.Hand;
            DoubleBuffered = true;
            BackColor = Color.Transparent;
            icon = StackAppIcon.Load(member);
        }

        protected override void OnMouseEnter(EventArgs e) { base.OnMouseEnter(e); hovering = true; Invalidate(); }
        protected override void OnMouseLeave(EventArgs e) { base.OnMouseLeave(e); hovering = false; Invalidate(); }
        public void BeginMemberDrag() { memberDragging = true; suppressClickUntil = Environment.TickCount64 + 1000; Invalidate(); }
        public void EndMemberDrag() { memberDragging = false; Invalidate(); }
        protected override void OnMouseClick(MouseEventArgs e)
        {
            base.OnMouseClick(e);
            if (e.Button == MouseButtons.Left && Environment.TickCount64 > suppressClickUntil)
                Activated?.Invoke(this, EventArgs.Empty);
        }
        protected override void OnKeyDown(KeyEventArgs e)
        {
            base.OnKeyDown(e);
            if (e.KeyCode is Keys.Enter or Keys.Space)
            { Activated?.Invoke(this, EventArgs.Empty); e.Handled = true; }
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
            var box = new Rectangle(1, 1, Width - 3, Height - 3);
            using var shape = new GraphicsPath();
            shape.AddRoundedRectangle(box, new Size(13, 13));
            using var fill = new SolidBrush(memberDragging ? Color.FromArgb(95, palette.Folder) :
                hovering ? Color.FromArgb(68, palette.Folder) : Color.FromArgb(28, palette.Folder));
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
            var markColor = palette.Surface.GetBrightness() > 0.6f
                ? Color.FromArgb((int)(palette.Folder.R * 0.55f), (int)(palette.Folder.G * 0.55f),
                    (int)(palette.Folder.B * 0.55f))
                : palette.Folder;
            if (running)
            {
                switch (runningMarkStyle)
                {
                    case 0:
                        using (var dot = new SolidBrush(markColor))
                            e.Graphics.FillEllipse(dot, compact ? Width - 13 : Width - 15,
                                compact ? 6 : (Height - 7) / 2, 7, 7);
                        break;
                    case 1:
                        using (var pill = new SolidBrush(markColor))
                        using (var path = new GraphicsPath())
                        {
                            path.AddRoundedRectangle(new Rectangle(Width - 26, compact ? 7 : (Height - 6) / 2,
                                17, 5), new Size(3, 3));
                            e.Graphics.FillPath(pill, path);
                        }
                        break;
                    case 2:
                        using (var halo = new Pen(markColor, 2))
                        using (var path = new GraphicsPath())
                        {
                            path.AddRoundedRectangle(new Rectangle(iconX - 3, iconY - 3,
                                iconSize + 6, iconSize + 6), new Size(10, 10));
                            e.Graphics.DrawPath(halo, path);
                        }
                        break;
                }
            }
            if (recent)
            {
                using var marker = new SolidBrush(markColor);
                e.Graphics.FillRectangle(marker, 10, Height - 5, Width - 20, 2);
            }
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing) icon?.Dispose();
            base.Dispose(disposing);
        }
    }
}
