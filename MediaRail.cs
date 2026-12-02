using System.Drawing.Drawing2D;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.WindowsRuntime;
using Windows.Media.Control;

// A three-pixel media progress line. The native media session only wakes us on changes;
// the existing UI timer can call Update to advance an already visible line.
sealed class MediaRail : IDisposable
{
    readonly Control owner;
    readonly RailLine rail = new();
    readonly MediaCard card;
    GlobalSystemMediaTransportControlsSessionManager? manager;
    GlobalSystemMediaTransportControlsSession? session;
    string? selectedSourceId;
    bool requested, disposed, mediaEnabled;
    long nextConnectAttempt;
    int generation;
    string title = "", artist = "";
    bool playing;

    public MediaRail(Control owner)
    {
        this.owner = owner;
        card = new MediaCard(() => _ = ToggleAsync(), CycleSource, fraction => _ = SeekAsync(fraction));
    }

    public void Update(bool enabled, bool taskbarHidden)
    {
        if (disposed) return;
        mediaEnabled = enabled;
        if (!enabled || taskbarHidden)
        {
            if (!enabled && requested) Disconnect();
            rail.Hide();
            card.Hide();
            return;
        }
        if (!requested && Environment.TickCount64 >= nextConnectAttempt) { requested = true; _ = ConnectAsync(); }
        if (session == null) { rail.Hide(); card.Hide(); return; }

        try
        {
            var playback = session.GetPlaybackInfo();
            playing = playback.PlaybackStatus == GlobalSystemMediaTransportControlsSessionPlaybackStatus.Playing;
            var timeline = session.GetTimelineProperties();
            var duration = timeline.EndTime - timeline.StartTime;
            if (duration <= TimeSpan.Zero || duration > TimeSpan.FromDays(1)) { rail.Hide(); card.Hide(); return; }
            var position = timeline.Position - timeline.StartTime;
            if (playing) position += DateTimeOffset.Now - timeline.LastUpdatedTime;
            double progress = Math.Clamp(position.TotalSeconds / duration.TotalSeconds, 0, 1);
            var bar = Taskbar.VisibleBounds().FirstOrDefault(r =>
                MonitorTaskbars.ScreenFor(r) is { Primary: true } screen &&
                r.Width > r.Height * 3 && DesignClock.VisibleBar(r, screen.Bounds) != Rectangle.Empty &&
                !Taskbar.CoveredByFullscreenWindow(r));
            if (bar == Rectangle.Empty) { rail.Hide(); card.Hide(); return; }
            var screen = MonitorTaskbars.ScreenFor(bar)!.Bounds;
            int width = Math.Min(180, bar.Width / 4);
            int x = bar.Left + (bar.Width - width) / 2;
            int y = bar.Top >= screen.Top + screen.Height / 2 ? bar.Top + 2 : bar.Bottom - 5;
            rail.Bounds = new Rectangle(x, y, width, 3);
            rail.SetProgress(progress, playing);
            if (!rail.Visible) rail.Show();

            var pointer = Cursor.Position;
            var hoverZone = rail.Bounds;
            hoverZone.Inflate(14, 16);
            if (!hoverZone.Contains(pointer) && (!card.Visible || !card.Bounds.Contains(pointer)))
            {
                card.Hide();
                return;
            }
            card.SetTrack(title, artist, playing, progress);
            int cardX = Math.Clamp(x + (width - card.Width) / 2, screen.Left + 8, screen.Right - card.Width - 8);
            int cardY = bar.Top >= screen.Top + screen.Height / 2 ? bar.Top - card.Height - 8 : bar.Bottom + 8;
            card.Location = new Point(cardX, cardY);
            if (!card.Visible) card.Show();
        }
        catch (Exception ex) when (ex is COMException or InvalidOperationException)
        {
            rail.Hide();
            card.Hide();
        }
    }

    async Task ConnectAsync()
    {
        try
        {
            // A disconnect (rail turned off) while this request was pending bumps the generation;
            // a later reconnect starts its own request, so this stale one must not subscribe too.
            int version = generation;
            var requestedManager = await GlobalSystemMediaTransportControlsSessionManager.RequestAsync().AsTask();
            if (disposed || !mediaEnabled || version != generation) return;
            manager = requestedManager;
            manager.CurrentSessionChanged += OnCurrentSessionChanged;
            manager.SessionsChanged += OnSessionsChanged;
            ReconnectSession();
        }
        catch (Exception ex) when (ex is COMException or UnauthorizedAccessException or InvalidOperationException)
        {
            requested = false;
            nextConnectAttempt = Environment.TickCount64 + 60_000;
        }
    }

    void OnCurrentSessionChanged(GlobalSystemMediaTransportControlsSessionManager sender, CurrentSessionChangedEventArgs args) => Post(ReconnectSession);
    void OnSessionsChanged(GlobalSystemMediaTransportControlsSessionManager sender, SessionsChangedEventArgs args) => Post(ReconnectSession);
    void OnMediaChanged(GlobalSystemMediaTransportControlsSession sender, MediaPropertiesChangedEventArgs args) => Post(() => _ = ReadMetadataAsync());
    void OnPlaybackChanged(GlobalSystemMediaTransportControlsSession sender, PlaybackInfoChangedEventArgs args) => Post(() => card.SetTrack(title, artist, playing, rail.CurrentProgress()));
    void OnTimelineChanged(GlobalSystemMediaTransportControlsSession sender, TimelinePropertiesChangedEventArgs args) => Post(() => rail.Invalidate());

    void Post(Action action)
    {
        if (disposed || owner.IsDisposed || !owner.IsHandleCreated) return;
        try { owner.BeginInvoke(action); }
        catch (InvalidOperationException) { }
    }

    void ReconnectSession()
    {
        if (disposed || manager == null) return;
        GlobalSystemMediaTransportControlsSession? next;
        try
        {
            next = selectedSourceId == null ? null : manager.GetSessions().FirstOrDefault(candidate =>
                candidate.SourceAppUserModelId == selectedSourceId);
            next ??= manager.GetCurrentSession();
        }
        catch (COMException) { next = null; }
        if (ReferenceEquals(next, session)) { UpdateSourceLabel(); return; }
        if (session != null)
        {
            session.MediaPropertiesChanged -= OnMediaChanged;
            session.PlaybackInfoChanged -= OnPlaybackChanged;
            session.TimelinePropertiesChanged -= OnTimelineChanged;
        }
        session = next;
        generation++;
        title = artist = "";
        card.SetCover(null);
        if (session == null) { rail.Hide(); card.Hide(); return; }
        UpdateSourceLabel();
        session.MediaPropertiesChanged += OnMediaChanged;
        session.PlaybackInfoChanged += OnPlaybackChanged;
        session.TimelinePropertiesChanged += OnTimelineChanged;
        _ = ReadMetadataAsync();
    }

    async Task ReadMetadataAsync()
    {
        var current = session;
        int version = generation;
        if (current == null) return;
        try
        {
            var properties = await current.TryGetMediaPropertiesAsync().AsTask();
            if (disposed || version != generation) return;
            title = properties?.Title ?? "";
            artist = properties?.Artist ?? "";
            Bitmap? cover = null;
            if (properties?.Thumbnail != null)
            {
                try
                {
                    using var stream = await properties.Thumbnail.OpenReadAsync().AsTask();
                    if (stream.Size is > 0 and <= 2_000_000)
                    {
                        using var data = stream.AsStreamForRead();
                        using var image = Image.FromStream(data);
                        cover = new Bitmap(image, new Size(64, 64));
                    }
                }
                catch (Exception ex) when (ex is ExternalException or IOException or ArgumentException or InvalidOperationException) { } // GDI+ throws ExternalException
            }
            if (disposed || version != generation) { cover?.Dispose(); return; }
            card.SetCover(cover);
            card.SetTrack(title, artist, playing, rail.CurrentProgress());
        }
        catch (Exception ex) when (ex is COMException or InvalidOperationException) { }
    }

    async Task ToggleAsync()
    {
        var current = session;
        if (current == null) return;
        try { await current.TryTogglePlayPauseAsync().AsTask(); }
        catch (Exception ex) when (ex is COMException or InvalidOperationException) { }
    }

    void CycleSource()
    {
        if (manager == null) return;
        try
        {
            var sessions = manager.GetSessions().Where(item => !string.IsNullOrWhiteSpace(item.SourceAppUserModelId))
                .GroupBy(item => item.SourceAppUserModelId, StringComparer.OrdinalIgnoreCase)
                .Select(group => group.First()).ToArray();
            if (sessions.Length < 2) return;
            int current = Array.FindIndex(sessions, item => item.SourceAppUserModelId == session?.SourceAppUserModelId);
            selectedSourceId = sessions[(current + 1) % sessions.Length].SourceAppUserModelId;
            ReconnectSession();
        }
        catch (COMException) { }
    }

    void UpdateSourceLabel()
    {
        if (session == null || manager == null) return;
        string source = session.SourceAppUserModelId ?? "";
        string display = source.Contains('!') ? source.Split('!')[0].Split('_')[0] :
            Path.GetFileNameWithoutExtension(source);
        int count;
        try { count = manager.GetSessions().Count; }
        catch (COMException) { count = 1; }
        card.SetSource(string.IsNullOrWhiteSpace(display) ? source : display, count);
    }

    async Task SeekAsync(double fraction)
    {
        var current = session;
        if (current == null) return;
        try
        {
            var timeline = current.GetTimelineProperties();
            var duration = timeline.EndTime - timeline.StartTime;
            if (duration <= TimeSpan.Zero || duration > TimeSpan.FromDays(1)) return;
            long ticks = timeline.StartTime.Ticks + (long)(duration.Ticks * Math.Clamp(fraction, 0, 1));
            await current.TryChangePlaybackPositionAsync(ticks).AsTask();
        }
        catch (Exception ex) when (ex is COMException or InvalidOperationException) { }
    }

    public void Dispose()
    {
        if (disposed) return;
        disposed = true;
        Disconnect();
        rail.Close();
        card.Close();
    }

    void Disconnect()
    {
        generation++;
        if (manager != null)
        {
            manager.CurrentSessionChanged -= OnCurrentSessionChanged;
            manager.SessionsChanged -= OnSessionsChanged;
        }
        if (session != null)
        {
            session.MediaPropertiesChanged -= OnMediaChanged;
            session.PlaybackInfoChanged -= OnPlaybackChanged;
            session.TimelinePropertiesChanged -= OnTimelineChanged;
        }
        manager = null;
        session = null;
        selectedSourceId = null;
        requested = false;
    }

    sealed class RailLine : Form
    {
        double progress;
        bool playing;
        public double CurrentProgress() => progress;

        public RailLine()
        {
            FormBorderStyle = FormBorderStyle.None;
            StartPosition = FormStartPosition.Manual;
            ShowInTaskbar = false;
            TopMost = true;
            BackColor = Color.FromArgb(28, 39, 57);
            DoubleBuffered = true;
        }

        public void SetProgress(double value, bool isPlaying)
        {
            if (Math.Abs(progress - value) < 0.004 && playing == isPlaying) return;
            progress = value;
            playing = isPlaying;
            Invalidate();
        }

        protected override bool ShowWithoutActivation => true;
        protected override CreateParams CreateParams
        {
            get { var p = base.CreateParams; p.ExStyle |= 0x80 | 0x08000000 | 0x20; return p; }
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            e.Graphics.Clear(Color.FromArgb(53, 69, 93));
            using var brush = new SolidBrush(playing ? Color.FromArgb(148, 195, 255) : Color.FromArgb(124, 142, 169));
            e.Graphics.FillRectangle(brush, 0, 0, (int)Math.Round(Width * progress), Height);
        }
    }

    sealed class MediaCard : Form
    {
        readonly Action toggle;
        readonly Action cycleSource;
        readonly Action<double> seek;
        string title = "", artist = "";
        string source = "";
        int sourceCount;
        Bitmap? cover;
        bool playing;
        bool seeking;
        double progress;
        readonly Rectangle playArea = new(283, 27, 40, 40);
        readonly Rectangle sourceArea = new(91, 77, 188, 23);
        readonly Rectangle seekArea = new(16, 108, 308, 18);

        public MediaCard(Action toggle, Action cycleSource, Action<double> seek)
        {
            this.toggle = toggle;
            this.cycleSource = cycleSource;
            this.seek = seek;
            FormBorderStyle = FormBorderStyle.None;
            StartPosition = FormStartPosition.Manual;
            ShowInTaskbar = false;
            TopMost = true;
            Size = new Size(340, 130);
            BackColor = Color.FromArgb(27, 37, 54);
            DoubleBuffered = true;
            Opacity = 0.98;
            using var shape = new GraphicsPath();
            shape.AddRoundedRectangle(new Rectangle(0, 0, Width, Height), new Size(16, 16));
            Region = new Region(shape);
        }

        public void SetTrack(string name, string by, bool active, double value)
        {
            if (seeking) value = progress;
            if (title == name && artist == by && playing == active && Math.Abs(progress - value) < 0.004) return;
            title = name;
            artist = by;
            playing = active;
            progress = value;
            Invalidate();
        }

        public void SetSource(string value, int count)
        {
            if (source == value && sourceCount == count) return;
            source = value;
            sourceCount = count;
            Invalidate();
        }

        public void SetCover(Bitmap? value)
        {
            var old = cover;
            cover = value;
            old?.Dispose();
            Invalidate();
        }

        protected override bool ShowWithoutActivation => true;
        protected override CreateParams CreateParams
        {
            get { var p = base.CreateParams; p.ExStyle |= 0x80 | 0x08000000; return p; }
        }

        protected override void OnMouseMove(MouseEventArgs e)
        {
            Cursor = playArea.Contains(e.Location) || seekArea.Contains(e.Location) ||
                (sourceCount > 1 && sourceArea.Contains(e.Location)) ? Cursors.Hand : Cursors.Default;
            if (seeking) { progress = SeekFraction(e.X); Invalidate(); }
        }
        protected override void OnMouseDown(MouseEventArgs e)
        {
            if (e.Button == MouseButtons.Left && seekArea.Contains(e.Location))
            { seeking = true; Capture = true; progress = SeekFraction(e.X); Invalidate(); }
            base.OnMouseDown(e);
        }
        protected override void OnMouseUp(MouseEventArgs e)
        {
            if (seeking)
            {
                seeking = false;
                Capture = false;
                seek(SeekFraction(e.X));
            }
            base.OnMouseUp(e);
        }
        protected override void OnMouseClick(MouseEventArgs e)
        {
            if (e.Button != MouseButtons.Left) return;
            if (playArea.Contains(e.Location)) toggle();
            else if (sourceCount > 1 && sourceArea.Contains(e.Location)) cycleSource();
        }
        double SeekFraction(int x) => Math.Clamp((x - seekArea.Left) / (double)seekArea.Width, 0, 1);

        protected override void OnPaint(PaintEventArgs e)
        {
            e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
            using var shape = new GraphicsPath();
            shape.AddRoundedRectangle(new Rectangle(1, 1, Width - 2, Height - 2), new Size(16, 16));
            using var fill = new SolidBrush(Color.FromArgb(27, 37, 54));
            using var border = new Pen(Color.FromArgb(94, 119, 154));
            e.Graphics.FillPath(fill, shape);
            e.Graphics.DrawPath(border, shape);
            using var titleFont = new Font("Segoe UI Semibold", 10, FontStyle.Bold);
            using var artistFont = new Font("Segoe UI", 8.5f);
            var flags = TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.VerticalCenter;
            var coverBounds = new Rectangle(16, 19, 62, 62);
            using (var coverShape = new GraphicsPath())
            {
                coverShape.AddRoundedRectangle(coverBounds, new Size(10, 10));
                using var coverFill = new SolidBrush(Color.FromArgb(49, 68, 96));
                e.Graphics.FillPath(coverFill, coverShape);
                if (cover != null)
                {
                    var state = e.Graphics.Save();
                    e.Graphics.SetClip(coverShape);
                    e.Graphics.DrawImage(cover, coverBounds);
                    e.Graphics.Restore(state);
                }
                else
                {
                    using var symbolFont = new Font("Segoe UI Symbol", 27);
                    TextRenderer.DrawText(e.Graphics, "♫", symbolFont, coverBounds,
                        Color.FromArgb(177, 205, 241), TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter);
                }
            }
            TextRenderer.DrawText(e.Graphics, string.IsNullOrWhiteSpace(title) ? Localization.T("Now playing", "Wiedergabe") : title, titleFont,
                new Rectangle(91, 17, 183, 26), Color.White, flags);
            TextRenderer.DrawText(e.Graphics, artist, artistFont, new Rectangle(91, 43, 183, 21), Color.FromArgb(171, 193, 225), flags);
            using var sourceFill = new SolidBrush(Color.FromArgb(43, 64, 90));
            using var sourceShape = new GraphicsPath();
            sourceShape.AddRoundedRectangle(sourceArea, new Size(10, 10));
            e.Graphics.FillPath(sourceFill, sourceShape);
            TextRenderer.DrawText(e.Graphics, sourceCount > 1 ? $"{source}  ▾" : source, artistFont,
                new Rectangle(sourceArea.X + 9, sourceArea.Y + 1, sourceArea.Width - 17, sourceArea.Height - 2),
                Color.FromArgb(189, 213, 244), flags);
            using var controlFill = new SolidBrush(Color.FromArgb(57, 83, 119));
            e.Graphics.FillEllipse(controlFill, playArea);
            using var icon = new SolidBrush(Color.White);
            if (playing)
            {
                e.Graphics.FillRectangle(icon, playArea.X + 13, playArea.Y + 11, 5, 18);
                e.Graphics.FillRectangle(icon, playArea.X + 22, playArea.Y + 11, 5, 18);
            }
            else
            {
                var points = new[] { new Point(playArea.X + 15, playArea.Y + 10), new Point(playArea.X + 15, playArea.Y + 30), new Point(playArea.X + 28, playArea.Y + 20) };
                e.Graphics.FillPolygon(icon, points);
            }
            using var track = new SolidBrush(Color.FromArgb(64, 82, 109));
            using var elapsed = new SolidBrush(Color.FromArgb(148, 195, 255));
            e.Graphics.FillRectangle(track, seekArea.Left, 115, seekArea.Width, 4);
            e.Graphics.FillRectangle(elapsed, seekArea.Left, 115, (int)(seekArea.Width * progress), 4);
            e.Graphics.FillEllipse(elapsed, seekArea.Left + (int)(seekArea.Width * progress) - 3, 113, 8, 8);
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing) { cover?.Dispose(); cover = null; }
            base.Dispose(disposing);
        }
    }
}
