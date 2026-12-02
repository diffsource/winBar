using System.Drawing.Drawing2D;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Text;

// The small settings handle appears only while Alt is held over a visible taskbar.
sealed class AltSettingsButton : Form
{
    const int VkAlt = 0x12;
    readonly Action openSettings;
    readonly Action startFocus;
    readonly Action showPower;
    readonly Action showWorkspaces;
    readonly ToolTip tips = new();
    long nextAudioRead;
    int? volumePercent;
    bool? microphoneMuted;

    [DllImport("user32.dll")] static extern short GetAsyncKeyState(int key);
    [DllImport("user32.dll")] static extern bool GetCursorPos(out NativePoint point);
    [StructLayout(LayoutKind.Sequential)] struct NativePoint { public int X, Y; }

    public static bool HotkeyDown(HotkeyChord chord) => HotkeyDown(chord.Modifiers, chord.Key);

    public static bool HotkeyDown(int modifiers, int key)
    {
        bool ctrl = GetAsyncKeyState(0x11) < 0;
        bool alt = GetAsyncKeyState(VkAlt) < 0;
        bool shift = GetAsyncKeyState(0x10) < 0;
        return ctrl == ((modifiers & 1) != 0) && alt == ((modifiers & 2) != 0) &&
            shift == ((modifiers & 4) != 0) && GetAsyncKeyState(key) < 0;
    }
    public static bool AltDown => GetAsyncKeyState(VkAlt) < 0;

    public AltSettingsButton(Action openSettings, Action startFocus, Action showPower, Action showWorkspaces)
    {
        this.openSettings = openSettings;
        this.startFocus = startFocus;
        this.showPower = showPower;
        this.showWorkspaces = showWorkspaces;
        FormBorderStyle = FormBorderStyle.None;
        ShowInTaskbar = false;
        StartPosition = FormStartPosition.Manual;
        TopMost = true;
        Size = new Size(344, 38);
        Cursor = Cursors.Hand;
        DoubleBuffered = true;
        Font = new Font("Segoe UI", 9.5f, FontStyle.Bold);
        BackColor = Color.FromArgb(29, 36, 53);
        using var outline = new GraphicsPath();
        outline.AddRoundedRectangle(new Rectangle(0, 0, Width, Height), new Size(12, 12));
        Region = new Region(outline);
        tips.SetToolTip(this, Localization.T("Settings · Focus · Power · Sound · Microphone · Workspaces",
            "Einstellungen · Fokus · Energie · Ton · Mikrofon · Arbeitsbereiche"));
    }

    protected override bool ShowWithoutActivation => true;
    protected override CreateParams CreateParams
    {
        get { var p = base.CreateParams; p.ExStyle |= 0x80 | 0x08000000; return p; } // TOOLWINDOW | NOACTIVATE
    }

    public void Update(bool taskbarEnabled)
    {
        if (!taskbarEnabled) { Hide(); return; }
        // The quick capsule is normally dormant. Avoid scanning every taskbar
        // on each timer tick until Alt is pressed or the capsule is visible.
        if (!Visible && !AltDown) return;
        if (!GetCursorPos(out var cursor)) { Hide(); return; }
        var point = new Point(cursor.X, cursor.Y);
        var taskbar = Taskbar.VisibleBounds().FirstOrDefault(r => r.Contains(point));
        var hoverArea = Bounds;
        hoverArea.Inflate(12, 12); // bridge the small gap between taskbar and button
        if (Visible)
        {
            if (taskbar == Rectangle.Empty && !hoverArea.Contains(point)) Hide();
            else RefreshAudio();
            return; // Keep the button still while the pointer moves onto it.
        }
        if (!AltDown || taskbar == Rectangle.Empty) return;
        var screen = Screen.FromPoint(point).Bounds;
        int x = Math.Clamp(point.X - Width / 2, screen.Left + 8, screen.Right - Width - 8);
        int y = taskbar.Top >= screen.Top + screen.Height / 2 ? taskbar.Top - Height - 8 : taskbar.Bottom + 8;
        Location = new Point(x, y);
        Show();
        nextAudioRead = 0;
        RefreshAudio();
    }

    void RefreshAudio()
    {
        if (Environment.TickCount64 < nextAudioRead) return;
        nextAudioRead = Environment.TickCount64 + 2000;
        int? nextVolume = AudioEndpointControl.OutputVolumePercent();
        bool? nextMute = AudioEndpointControl.MicrophoneMuted();
        if (nextVolume == volumePercent && nextMute == microphoneMuted) return;
        volumePercent = nextVolume;
        microphoneMuted = nextMute;
        Invalidate();
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
        using var shape = new GraphicsPath();
        shape.AddRoundedRectangle(new Rectangle(1, 1, Width - 2, Height - 2), new Size(14, 14));
        using var fill = new SolidBrush(Color.FromArgb(31, 39, 57));
        using var border = new Pen(Color.FromArgb(99, 138, 187));
        e.Graphics.FillPath(fill, shape);
        e.Graphics.DrawPath(border, shape);
        using var separator = new Pen(Color.FromArgb(72, 94, 122));
        e.Graphics.DrawLine(separator, 94, 8, 94, Height - 8);
        e.Graphics.DrawLine(separator, 145, 8, 145, Height - 8);
        e.Graphics.DrawLine(separator, 196, 8, 196, Height - 8);
        e.Graphics.DrawLine(separator, 245, 8, 245, Height - 8);
        e.Graphics.DrawLine(separator, 294, 8, 294, Height - 8);
        var over = PointToClient(Cursor.Position);
        int segment = over.X < 95 ? 0 : over.X < 146 ? 1 : over.X < 197 ? 2 : over.X < 246 ? 3 : over.X < 295 ? 4 : 5;
        if (ClientRectangle.Contains(over))
        {
            var hover = segment switch
            {
                0 => new Rectangle(4, 4, 88, 30), 1 => new Rectangle(97, 4, 46, 30),
                2 => new Rectangle(148, 4, 46, 30), 3 => new Rectangle(199, 4, 44, 30),
                4 => new Rectangle(248, 4, 42, 30),
                _ => new Rectangle(297, 4, 43, 30)
            };
            using var hoverPath = new GraphicsPath();
            hoverPath.AddRoundedRectangle(hover, new Size(9, 9));
            using var hoverBrush = new SolidBrush(Color.FromArgb(54, 91, 131));
            e.Graphics.FillPath(hoverBrush, hoverPath);
        }
        TextRenderer.DrawText(e.Graphics, Localization.T("Settings", "Optionen"), Font,
            new Rectangle(4, 3, 88, 31), Color.White,
            TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);
        TextRenderer.DrawText(e.Graphics, "◉", Font, new Rectangle(97, 3, 46, 31), Color.White,
            TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);
        TextRenderer.DrawText(e.Graphics, "⚡", Font, new Rectangle(148, 3, 46, 31), Color.White,
            TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);
        using var small = new Font("Segoe UI", 8, FontStyle.Bold);
        TextRenderer.DrawText(e.Graphics, volumePercent is int percent ? $"{percent}%" : "VOL", small,
            new Rectangle(199, 3, 44, 31), Color.White,
            TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);
        TextRenderer.DrawText(e.Graphics, "MIC", small, new Rectangle(248, 3, 42, 31), Color.White,
            TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);
        using var workspacePen = new Pen(Color.FromArgb(224, 238, 255), 1.5f);
        using var backWindow = new GraphicsPath();
        backWindow.AddRoundedRectangle(new Rectangle(310, 10, 17, 15), new Size(4, 4));
        e.Graphics.DrawPath(workspacePen, backWindow);
        using var frontWindow = new GraphicsPath();
        frontWindow.AddRoundedRectangle(new Rectangle(304, 14, 17, 15), new Size(4, 4));
        e.Graphics.DrawPath(workspacePen, frontWindow);
        if (microphoneMuted is bool muted)
        {
            using var dot = new SolidBrush(muted ? Color.FromArgb(245, 116, 121) : Color.FromArgb(96, 220, 171));
            e.Graphics.FillEllipse(dot, Width - 11, 6, 5, 5);
        }
    }

    protected override void OnMouseMove(MouseEventArgs e)
    {
        base.OnMouseMove(e);
        string tip = e.X < 95 ? Localization.T("Open settings", "Einstellungen öffnen") :
            e.X < 146 ? Localization.T("Start a focus session", "Fokuszeit starten") :
            e.X < 197 ? Localization.T("Choose power mode", "Energiemodus wählen") :
            e.X < 246 ? Localization.T("Scroll to change volume · Click for sound settings", "Scrollen für Lautstärke · Klick für Toneinstellungen") :
            e.X >= 295 ? Localization.T("Restore or manage a workspace", "Arbeitsbereich wiederherstellen oder verwalten") :
            microphoneMuted is null ? Localization.T("No default microphone found", "Kein Standardmikrofon gefunden") :
            microphoneMuted is true ? Localization.T("Microphone muted · Click to unmute", "Mikrofon stumm · Klick zum Aktivieren") :
            Localization.T("Microphone active · Click to mute", "Mikrofon aktiv · Klick zum Stummschalten");
        tips.SetToolTip(this, tip);
        Invalidate();
    }
    protected override void OnMouseLeave(EventArgs e) { base.OnMouseLeave(e); Invalidate(); }

    protected override void OnMouseWheel(MouseEventArgs e)
    {
        base.OnMouseWheel(e);
        if (e.X is < 197 or >= 246) return;
        volumePercent = AudioEndpointControl.AdjustOutput(e.Delta > 0 ? 5 : -5);
        nextAudioRead = Environment.TickCount64 + 2000;
        Invalidate();
    }

    protected override void OnMouseClick(MouseEventArgs e)
    {
        if (e.Button != MouseButtons.Left) return;
        if (e.X >= 295) { Hide(); showWorkspaces(); return; }
        if (e.X >= 246)
        {
            microphoneMuted = AudioEndpointControl.ToggleMicrophone();
            nextAudioRead = Environment.TickCount64 + 2000;
            Invalidate();
            return;
        }
        Hide();
        if (e.X < 95) openSettings();
        else if (e.X < 146) startFocus();
        else if (e.X < 197) showPower();
        else
        {
            try { System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo("ms-settings:sound") { UseShellExecute = true }); }
            catch (System.ComponentModel.Win32Exception) { }
        }
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing) tips.Dispose();
        base.Dispose(disposing);
    }
}

// Paints over the existing clock, preserving its taskbar space and Windows click behavior.
sealed class DesignClock : IDisposable
{
    [StructLayout(LayoutKind.Sequential)] struct MonitorPoint { public int X, Y; }
    [DllImport("user32.dll")] static extern IntPtr MonitorFromPoint(MonitorPoint point, uint flags);
    [DllImport("shcore.dll")] static extern int GetDpiForMonitor(IntPtr monitor, int dpiType, out uint x, out uint y);

    readonly List<ClockPill> pills = [];
    readonly Dictionary<string, TimeZoneInfo?> zones = new(StringComparer.OrdinalIgnoreCase);
    List<TimeZoneInfo> worldZones = [];
    string[] worldZoneIds = [];

    public void SetWorldZones(IEnumerable<string> ids)
    {
        var selected = ids.Where(id => !string.IsNullOrWhiteSpace(id))
            .Distinct(StringComparer.OrdinalIgnoreCase).Take(2).ToArray();
        if (selected.SequenceEqual(worldZoneIds, StringComparer.OrdinalIgnoreCase)) return;
        worldZoneIds = selected;
        worldZones = selected.Select(FindZone).OfType<TimeZoneInfo>().ToList();
    }

    public void Update(int layout, bool primaryOnly, string? secondTimeZoneId = null, string? secondTimeZoneLabel = null)
    {
        Update((screen, _) => new MonitorClock(primaryOnly && !screen.Primary ? 0 : layout,
            secondTimeZoneId, secondTimeZoneLabel));
    }

    public void Update(Func<Screen, MonitorClock> selectClock) => Update((screen, _) => selectClock(screen));

    public void Update(Func<Screen, Rectangle, MonitorClock> selectClock)
    {
        var bars = Taskbar.VisibleBounds()
            .Where(r => r.Width > r.Height * 3 && !Taskbar.CoveredByFullscreenWindow(r))
            .Select(r => (Raw: r, Screen: MonitorTaskbars.ScreenFor(r)))
            .Where(item => item.Screen != null)
            .Select(item => (Bounds: VisibleBar(item.Raw, item.Screen!.Bounds), Clock: selectClock(item.Screen!, item.Raw)))
            .Where(item => item.Bounds != Rectangle.Empty)
            .Where(item => item.Clock.Layout is 1 or 2).ToArray();
        for (int i = bars.Length; i < pills.Count; i++) pills[i].HideOverlay();
        for (int i = 0; i < bars.Length; i++)
        {
            if (i == pills.Count) pills.Add(new ClockPill());
            var pill = pills[i];
            var bar = bars[i].Bounds;
            var config = bars[i].Clock;
            var screen = Screen.FromRectangle(bar).Bounds;
            var bounds = ClockBounds(bar, screen, EffectiveDpi(bar), config.Layout);
            pill.Configure(config.Layout, bounds);
            pill.SetSecondZone(FindZone(config.SecondaryTimeZoneId), config.SecondaryTimeZoneLabel);
            pill.SetWorldZones(worldZones);
            pill.RefreshTime();
            if (!pill.Visible) pill.Show();
            pill.UpdateHover(bar);
        }
    }

    public void HideAll()
    {
        foreach (var pill in pills) pill.HideOverlay();
    }

    internal static Rectangle VisibleBar(Rectangle bar, Rectangle screen)
    {
        var visible = Rectangle.Intersect(bar, screen);
        // An auto-hidden taskbar still has a visible HWND, but almost all of its rectangle is offscreen.
        if (visible.Width < bar.Width * 0.9 || visible.Height < 26 ||
            visible.Height < bar.Height - Math.Max(4, bar.Height / 8)) return Rectangle.Empty;
        return visible;
    }

    static int EffectiveDpi(Rectangle bar)
    {
        var center = new MonitorPoint { X = bar.Left + bar.Width / 2, Y = bar.Top + bar.Height / 2 };
        var monitor = MonitorFromPoint(center, 2); // MONITOR_DEFAULTTONEAREST
        return monitor != IntPtr.Zero && GetDpiForMonitor(monitor, 0, out var x, out _) == 0
            ? Math.Clamp((int)x, 96, 384) : 96;
    }

    internal static Rectangle ClockBounds(Rectangle bar, Rectangle screen, int dpi, int layout)
    {
        int baseWidth = layout == 1 ? 82 : 108;
        int baseHeight = layout == 1 ? 36 : 40;
        double scale = Math.Min(Math.Clamp(dpi, 96, 384) / 96.0, Math.Max(0.4, (bar.Height - 4.0) / baseHeight));
        int width = Math.Max(1, (int)Math.Round(baseWidth * scale));
        int height = Math.Max(1, (int)Math.Round(baseHeight * scale));
        int margin = Math.Max(3, (int)Math.Round(9 * scale));
        int x = Math.Clamp(bar.Right - width - margin, screen.Left, screen.Right - width);
        int y = Math.Clamp(bar.Top + (bar.Height - height) / 2, bar.Top, bar.Bottom - height);
        return new Rectangle(x, y, width, height);
    }

    TimeZoneInfo? FindZone(string? id)
    {
        if (string.IsNullOrWhiteSpace(id)) return null;
        if (zones.TryGetValue(id, out var zone)) return zone;
        try { zone = TimeZoneInfo.FindSystemTimeZoneById(id); }
        catch (TimeZoneNotFoundException) { zone = null; }
        catch (InvalidTimeZoneException) { zone = null; }
        zones[id] = zone;
        return zone;
    }

    public void Dispose() { foreach (var pill in pills) pill.Close(); pills.Clear(); }

    sealed class ClockPill : Form
    {
        static readonly CultureInfo German = CultureInfo.GetCultureInfo("de-DE");
        static readonly CultureInfo English = CultureInfo.GetCultureInfo("en-US");
        string? lastMinute;
        int layout = 2;
        TimeZoneInfo? secondZone;
        string? secondZoneLabel;
        IReadOnlyList<TimeZoneInfo> worldZones = [];
        ClockHoverCard? hoverCard;

        public ClockPill()
        {
            AutoScaleMode = AutoScaleMode.None;
            FormBorderStyle = FormBorderStyle.None;
            StartPosition = FormStartPosition.Manual;
            ShowInTaskbar = false;
            TopMost = true;
            Size = new Size(108, 40);
            DoubleBuffered = true;
            BackColor = Color.FromArgb(26, 34, 51);
            Opacity = 0.99;
            UpdateRegion();
        }

        public void Configure(int value, Rectangle bounds)
        {
            if (layout == value && Bounds == bounds) return;
            layout = value;
            Bounds = bounds;
            UpdateRegion();
            lastMinute = null;
            Invalidate();
        }

        void UpdateRegion()
        {
            float scale = Width / (float)(layout == 1 ? 82 : 108);
            int radius = Math.Max(3, (int)Math.Round(12 * scale));
            using var outline = new GraphicsPath();
            outline.AddRoundedRectangle(new Rectangle(0, 0, Width, Height), new Size(radius, radius));
            var old = Region;
            Region = new Region(outline);
            old?.Dispose();
        }

        protected override bool ShowWithoutActivation => true;
        protected override CreateParams CreateParams
        {
            get { var p = base.CreateParams; p.ExStyle |= 0x80 | 0x08000000 | 0x00080000 | 0x20; return p; }
        }

        public void RefreshTime()
        {
            var minute = DateTime.Now.ToString("yyyyMMddHHmm", CultureInfo.InvariantCulture);
            if (minute == lastMinute) return;
            lastMinute = minute;
            Invalidate();
            hoverCard?.Invalidate();
        }

        public void SetSecondZone(TimeZoneInfo? zone, string? label)
        {
            if (secondZone == zone && secondZoneLabel == label) return;
            secondZone = zone;
            secondZoneLabel = label;
            hoverCard?.Invalidate();
        }

        public void SetWorldZones(IReadOnlyList<TimeZoneInfo> zones) => worldZones = zones;

        public void UpdateHover(Rectangle bar)
        {
            var cursor = Cursor.Position;
            if (!Bounds.Contains(cursor) && (hoverCard == null || !hoverCard.Visible || !hoverCard.Bounds.Contains(cursor)))
            {
                hoverCard?.Hide();
                return;
            }
            var battery = SystemInformation.PowerStatus;
            bool hasBattery = (battery.BatteryChargeStatus & BatteryChargeStatus.NoSystemBattery) == 0;
            var remotes = new List<(TimeZoneInfo Zone, string? Label)>();
            if (secondZone != null) remotes.Add((secondZone, secondZoneLabel));
            foreach (var zone in worldZones)
                if (!remotes.Any(item => item.Zone.Id == zone.Id)) remotes.Add((zone, null));
            if (remotes.Count == 0 && !hasBattery) { hoverCard?.Hide(); return; }
            hoverCard ??= new ClockHoverCard();
            hoverCard.SetRows(remotes, hasBattery);
            var screen = Screen.FromRectangle(bar).Bounds;
            hoverCard.Configure(EffectiveDpi(bar), screen);
            int x = Math.Clamp(Right - hoverCard.Width, screen.Left + 8, screen.Right - hoverCard.Width - 8);
            int y = bar.Top > screen.Top + screen.Height / 2 ? bar.Top - hoverCard.Height - 8 : bar.Bottom + 8;
            hoverCard.Location = new Point(x, Math.Clamp(y, screen.Top + 8, screen.Bottom - hoverCard.Height - 8));
            if (!hoverCard.Visible) hoverCard.Show();
        }

        public void HideOverlay()
        {
            Hide();
            hoverCard?.Hide();
        }

        protected override void OnFormClosed(FormClosedEventArgs e)
        {
            hoverCard?.Close();
            base.OnFormClosed(e);
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            float scale = Width / (float)(layout == 1 ? 82 : 108);
            Rectangle Rect(float x, float y, float width, float height) => new(
                (int)Math.Round(x * scale), (int)Math.Round(y * scale),
                (int)Math.Round(width * scale), (int)Math.Round(height * scale));
            e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
            using var shape = new GraphicsPath();
            shape.AddRoundedRectangle(new Rectangle(1, 1, Width - 2, Height - 2), new Size(Math.Max(3, (int)(12 * scale)), Math.Max(3, (int)(12 * scale))));
            using var fill = new SolidBrush(Color.FromArgb(26, 34, 51));
            using var border = new Pen(Color.FromArgb(75, 106, 153));
            e.Graphics.FillPath(fill, shape);
            e.Graphics.DrawPath(border, shape);
            using var timeFont = new Font("Segoe UI Semibold", 17.3f * scale, FontStyle.Bold, GraphicsUnit.Pixel);
            using var dateFont = new Font("Segoe UI", 10f * scale, FontStyle.Regular, GraphicsUnit.Pixel);
            var now = DateTime.Now;
            TextRenderer.DrawText(e.Graphics, now.ToString("HH:mm", German), timeFont,
                layout == 1 ? Rect(4, 7, 74, 23) : Rect(4, 2, 100, 23),
                Color.White, TextFormatFlags.HorizontalCenter | TextFormatFlags.NoPadding | TextFormatFlags.VerticalCenter);
            if (layout == 2)
                TextRenderer.DrawText(e.Graphics, Localization.IsGerman ? now.ToString("ddd, dd.MM.", German) : now.ToString("ddd M/d", English), dateFont, Rect(4, 24, 100, 13),
                    Color.FromArgb(165, 198, 245), TextFormatFlags.HorizontalCenter | TextFormatFlags.NoPadding | TextFormatFlags.VerticalCenter);
        }
    }

    sealed class ClockHoverCard : Form
    {
        static readonly CultureInfo German = CultureInfo.GetCultureInfo("de-DE");
        IReadOnlyList<(TimeZoneInfo Zone, string? Label)> remoteZones = [];
        bool showBattery;
        int baseHeight = 95;

        public ClockHoverCard()
        {
            AutoScaleMode = AutoScaleMode.None;
            FormBorderStyle = FormBorderStyle.None;
            StartPosition = FormStartPosition.Manual;
            ShowInTaskbar = false;
            TopMost = true;
            Size = new Size(250, baseHeight);
            BackColor = Color.FromArgb(27, 37, 54);
            DoubleBuffered = true;
            Opacity = 0.98;
            UpdateRegion();
        }

        public void Configure(int dpi, Rectangle screen)
        {
            double scale = Math.Min(Math.Clamp(dpi, 96, 384) / 96.0,
                Math.Min((screen.Width - 16.0) / 250, (screen.Height - 16.0) / baseHeight));
            var size = new Size((int)Math.Round(250 * scale), (int)Math.Round(baseHeight * scale));
            if (Size == size) return;
            Size = size;
            UpdateRegion();
            Invalidate();
        }

        void UpdateRegion()
        {
            int radius = Math.Max(4, (int)Math.Round(16 * Width / 250f));
            using var shape = new GraphicsPath();
            shape.AddRoundedRectangle(new Rectangle(0, 0, Width, Height), new Size(radius, radius));
            var old = Region;
            Region = new Region(shape);
            old?.Dispose();
        }

        public void SetRows(IReadOnlyList<(TimeZoneInfo Zone, string? Label)> zones, bool battery)
        {
            if (showBattery == battery && remoteZones.SequenceEqual(zones)) return;
            remoteZones = zones;
            showBattery = battery;
            int height = 50 + (1 + zones.Count + (battery ? 1 : 0)) * 43;
            if (baseHeight != height) { baseHeight = height; Height = height; UpdateRegion(); }
            Invalidate();
        }

        protected override bool ShowWithoutActivation => true;
        protected override CreateParams CreateParams
        {
            get { var p = base.CreateParams; p.ExStyle |= 0x80 | 0x08000000 | 0x20; return p; }
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            float scale = Width / 250f;
            Rectangle Rect(float x, float y, float width, float height) => new(
                (int)Math.Round(x * scale), (int)Math.Round(y * scale),
                (int)Math.Round(width * scale), (int)Math.Round(height * scale));
            e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
            using var shape = new GraphicsPath();
            shape.AddRoundedRectangle(new Rectangle(1, 1, Width - 2, Height - 2), new Size(Math.Max(4, (int)(16 * scale)), Math.Max(4, (int)(16 * scale))));
            using var fill = new SolidBrush(Color.FromArgb(27, 37, 54));
            using var border = new Pen(Color.FromArgb(94, 119, 154));
            e.Graphics.FillPath(fill, shape);
            e.Graphics.DrawPath(border, shape);
            using var line = new Pen(Color.FromArgb(62, 82, 111));
            using var nameFont = new Font("Segoe UI", 12f * scale, FontStyle.Regular, GraphicsUnit.Pixel);
            using var timeFont = new Font("Segoe UI Semibold", 17.3f * scale, FontStyle.Bold, GraphicsUnit.Pixel);
            using var headingFont = new Font("Segoe UI Semibold", 10f * scale, FontStyle.Bold, GraphicsUnit.Pixel);
            var flags = TextFormatFlags.NoPrefix | TextFormatFlags.EndEllipsis | TextFormatFlags.VerticalCenter;
            TextRenderer.DrawText(e.Graphics, Localization.T("WORLD TIME", "WELTZEIT"), headingFont,
                Rect(17, 12, 216, 18), Color.FromArgb(125, 162, 211), flags);
            void DrawRow(int row, string label, string value)
            {
                int y = 39 + row * 43;
                if (row > 0) e.Graphics.DrawLine(line, 17 * scale, (y - 4) * scale, Width - 17 * scale, (y - 4) * scale);
                TextRenderer.DrawText(e.Graphics, label, nameFont, Rect(17, y, 150, 30), Color.FromArgb(177, 201, 231), flags);
                TextRenderer.DrawText(e.Graphics, value, timeFont, Rect(172, y, 60, 30), Color.White,
                    TextFormatFlags.Right | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPadding);
            }
            DrawRow(0, Localization.T("Here", "Hier"), DateTime.Now.ToString("HH:mm", German));
            for (int i = 0; i < remoteZones.Count; i++)
            {
                var (zone, label) = remoteZones[i];
                var remote = TimeZoneInfo.ConvertTime(DateTimeOffset.UtcNow, zone);
                DrawRow(i + 1, string.IsNullOrWhiteSpace(label) ? zone.StandardName : label,
                    remote.ToString("HH:mm", German));
            }
            if (showBattery)
            {
                var battery = SystemInformation.PowerStatus;
                int percent = (int)Math.Round(Math.Clamp(battery.BatteryLifePercent, 0, 1) * 100);
                string detail = battery.PowerLineStatus == PowerLineStatus.Online
                    ? Localization.T("Charging", "Lädt")
                    : battery.BatteryLifeRemaining > 0
                        ? $"{battery.BatteryLifeRemaining / 3600}h {(battery.BatteryLifeRemaining / 60) % 60}m"
                        : Localization.T("Battery", "Akku");
                DrawRow(remoteZones.Count + 1, detail, $"{percent}%");
            }
        }
    }
}

sealed record AppWindow(IntPtr Handle, string Path, string Title)
{
    public string Name => System.IO.Path.GetFileName(Path);
}

static class AppWindows
{
    delegate bool EnumWindowsCallback(IntPtr hwnd, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumWindowsCallback callback, IntPtr data);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] static extern IntPtr GetWindow(IntPtr hwnd, uint command);
    [DllImport("user32.dll", EntryPoint = "GetWindowLongPtrW")] static extern IntPtr GetWindowLongPtr(IntPtr hwnd, int index);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint processId);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr hwnd, [Out] char[] text, int maxCount);
    [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr hwnd, int attribute, out int value, int size);
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint access, bool inherit, uint processId);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] static extern bool QueryFullProcessImageNameW(IntPtr process, uint flags, [Out] char[] path, ref uint size);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);

    public static List<AppWindow> List()
    {
        var windows = new List<AppWindow>();
        var paths = new Dictionary<uint, string?>();
        var title = new char[512];
        EnumWindows((hwnd, _) =>
        {
            if (!IsWindowVisible(hwnd)) return true;
            var exStyle = GetWindowLongPtr(hwnd, -20).ToInt64();
            if ((exStyle & 0x80) != 0 && (exStyle & 0x40000) == 0) return true; // tool window
            if (GetWindow(hwnd, 4) != IntPtr.Zero && (exStyle & 0x40000) == 0) return true; // owned
            if (DwmGetWindowAttribute(hwnd, 14, out int cloaked, sizeof(int)) == 0 && cloaked != 0) return true;
            GetWindowThreadProcessId(hwnd, out uint pid);
            if (pid == 0 || pid == (uint)Environment.ProcessId) return true;
            if (!paths.TryGetValue(pid, out var path)) paths[pid] = path = ProcessPath(pid);
            if (path == null || System.IO.Path.GetFileName(path).Equals("explorer.exe", StringComparison.OrdinalIgnoreCase)) return true;
            int length = GetWindowTextW(hwnd, title, title.Length);
            if (length <= 0) return true;
            windows.Add(new AppWindow(hwnd, path, new string(title, 0, Math.Min(length, title.Length))));
            return true;
        }, IntPtr.Zero);
        return windows;
    }

    // Works for elevated processes too and needs no module walk. Short paths fit the
    // small buffer; only an unusually long path pays for the 32K-character retry.
    internal static string? ProcessPath(uint pid)
    {
        var process = OpenProcess(0x1000, false, pid); // PROCESS_QUERY_LIMITED_INFORMATION
        if (process == IntPtr.Zero) return null;
        try
        {
            foreach (int capacity in new[] { 520, 32768 })
            {
                var buffer = new char[capacity];
                uint size = (uint)capacity;
                if (QueryFullProcessImageNameW(process, 0, buffer, ref size)) return new string(buffer, 0, (int)size);
                if (Marshal.GetLastPInvokeError() != 122) return null; // ERROR_INSUFFICIENT_BUFFER
            }
            return null;
        }
        finally { CloseHandle(process); }
    }

    public static string? ForegroundPath(IntPtr hwnd)
    {
        if (hwnd == IntPtr.Zero) return null;
        GetWindowThreadProcessId(hwnd, out uint pid);
        return pid == 0 ? null : ProcessPath(pid);
    }
}

[ComImport, Guid("56FDF344-FD6D-11D0-958A-006097C9A090")]
class TaskbarListClass { }

[ComImport, Guid("56FDF342-FD6D-11D0-958A-006097C9A090"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface ITaskbarList
{
    void HrInit();
    void AddTab(IntPtr hwnd);
    void DeleteTab(IntPtr hwnd);
    void ActivateTab(IntPtr hwnd);
    void SetActiveAlt(IntPtr hwnd);
}

sealed class ProgramHider : IDisposable
{
    readonly ITaskbarList? taskbar;
    readonly Dictionary<IntPtr, string> hidden = [];
    HashSet<string> selected = new(StringComparer.OrdinalIgnoreCase);
    bool focusLens, revealFocus;
    IntPtr focusedWindow;

    public ProgramHider()
    {
        try { taskbar = (ITaskbarList)new TaskbarListClass(); taskbar.HrInit(); }
        catch (COMException) { taskbar = null; }
    }

    public void Update(IEnumerable<string> paths)
    {
        selected = new HashSet<string>(paths.Where(p => !string.IsNullOrWhiteSpace(p) && System.IO.Path.IsPathFullyQualified(p)), StringComparer.OrdinalIgnoreCase);
        Refresh();
    }

    public void SetFocusLens(bool enabled, bool reveal, IntPtr foreground)
    {
        if (!enabled && !focusLens) return;
        if (focusLens == enabled && revealFocus == reveal && focusedWindow == foreground) return;
        focusLens = enabled;
        revealFocus = reveal;
        focusedWindow = foreground;
        Refresh();
    }

    public void Refresh()
    {
        if (taskbar == null || (selected.Count == 0 && hidden.Count == 0 && !focusLens)) return;
        var windows = AppWindows.List();
        var current = windows.ToDictionary(w => w.Handle);
        bool lensActive = focusLens && !revealFocus && current.ContainsKey(focusedWindow);
        bool ShouldHide(AppWindow window) => selected.Contains(window.Path) || (lensActive && window.Handle != focusedWindow);
        foreach (var (hwnd, path) in hidden.ToArray())
        {
            if (!current.TryGetValue(hwnd, out var window) || !window.Path.Equals(path, StringComparison.OrdinalIgnoreCase))
            { hidden.Remove(hwnd); continue; }
            if (ShouldHide(window)) continue;
            try { taskbar.AddTab(hwnd); } catch (COMException) { }
            hidden.Remove(hwnd);
        }
        foreach (var window in windows.Where(w => ShouldHide(w) && !hidden.ContainsKey(w.Handle)))
        {
            try { taskbar.DeleteTab(window.Handle); hidden[window.Handle] = window.Path; }
            catch (COMException) { }
        }
    }

    public void Dispose()
    {
        if (taskbar == null) return;
        var windows = AppWindows.List().ToDictionary(w => w.Handle);
        foreach (var (hwnd, path) in hidden)
            if (windows.TryGetValue(hwnd, out var window) && window.Path.Equals(path, StringComparison.OrdinalIgnoreCase))
                try { taskbar.AddTab(hwnd); } catch (COMException) { }
        hidden.Clear();
        Marshal.FinalReleaseComObject(taskbar);
    }
}

sealed class HiddenProgramsDialog : Form
{
    readonly ListView list = new() { View = View.Details, CheckBoxes = true, FullRowSelect = true, Dock = DockStyle.Fill };
    public List<string> SelectedPaths => list.Items.Cast<ListViewItem>().Where(i => i.Checked).Select(i => (string)i.Tag!).ToList();

    public HiddenProgramsDialog(IEnumerable<string> selectedPaths)
    {
        Text = Localization.T("Hide programs from the taskbar", "Programme auf der Taskleiste ausblenden");
        StartPosition = FormStartPosition.CenterParent;
        ClientSize = new Size(680, 460);
        MinimumSize = new Size(500, 320);
        list.Columns.Add(Localization.T("Program", "Programm"), 180);
        list.Columns.Add(Localization.T("Path", "Pfad"), 460);
        var selected = new HashSet<string>(selectedPaths, StringComparer.OrdinalIgnoreCase);
        var paths = AppWindows.List().Select(w => w.Path).Concat(selected).Distinct(StringComparer.OrdinalIgnoreCase).OrderBy(System.IO.Path.GetFileName);
        foreach (var path in paths) AddPath(path, selected.Contains(path));
        var info = new Label { Text = Localization.T("Check an item to hide its button. Running programs appear here; you can also add more EXE files.",
            "Häkchen = Schaltfläche ausblenden. Laufende Programme stehen in der Liste; weitere EXE-Dateien kannst du hinzufügen."), AutoSize = true, Dock = DockStyle.Top, Padding = new Padding(12, 10, 12, 10) };
        var buttons = new FlowLayoutPanel { Dock = DockStyle.Bottom, FlowDirection = FlowDirection.RightToLeft, Height = 48, Padding = new Padding(8) };
        var ok = new ModernButton { Text = Localization.T("Save", "Speichern"), DialogResult = DialogResult.OK, AutoSize = true };
        var cancel = new ModernButton { Text = Localization.T("Cancel", "Abbrechen"), DialogResult = DialogResult.Cancel, AutoSize = true };
        var browse = new ModernButton { Text = Localization.T("Add EXE…", "EXE hinzufügen…"), AutoSize = true };
        browse.Click += (_, _) =>
        {
            using var pick = new OpenFileDialog { Filter = Localization.T("Programs (*.exe)|*.exe", "Programme (*.exe)|*.exe"),
                CheckFileExists = true, Title = Localization.T("Choose program", "Programm auswählen") };
            if (pick.ShowDialog(this) == DialogResult.OK) AddPath(pick.FileName, true);
        };
        buttons.Controls.AddRange([ok, cancel, browse]);
        Controls.Add(list);
        Controls.Add(info);
        Controls.Add(buttons);
        AcceptButton = ok;
        CancelButton = cancel;
    }

    void AddPath(string path, bool selected)
    {
        foreach (ListViewItem item in list.Items)
            if (string.Equals((string)item.Tag!, path, StringComparison.OrdinalIgnoreCase)) { item.Checked = selected; return; }
        var row = new ListViewItem(System.IO.Path.GetFileName(path)) { Tag = path, Checked = selected };
        row.SubItems.Add(path);
        list.Items.Add(row);
    }
}
