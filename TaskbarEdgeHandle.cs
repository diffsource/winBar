using System.Drawing.Drawing2D;

// Optional, click-through cue for a hidden auto-hide taskbar. It shares the
// existing clock tick and creates no hook, scan loop, or compositor animation.
sealed class TaskbarEdgeHandle : IDisposable
{
    readonly Dictionary<IntPtr, EdgePill> pills = [];

    public void Update(bool enabled, bool taskbarHidden, Settings settings)
    {
        if (!enabled || taskbarHidden || !Taskbar.AutoHide)
        {
            foreach (var pill in pills.Values) pill.Hide();
            return;
        }
        var bars = MonitorTaskbars.Enumerate();
        var current = new HashSet<IntPtr>();
        var accent = ThemeCatalog.Match(settings)?.PreviewAccent ?? Color.FromArgb(139, 184, 232);
        foreach (var bar in bars)
        {
            current.Add(bar.Handle);
            if (bar.Bounds.Width <= bar.Bounds.Height * 3)
            {
                if (pills.TryGetValue(bar.Handle, out var sideways)) sideways.Hide();
                continue;
            }
            // Wait until Windows has finished its slide; showing during the
            // transition would make the handle flash over the moving bar.
            bool hidden = Rectangle.Intersect(bar.Bounds, bar.Screen.Bounds).Height <= 3;
            if (!hidden || Taskbar.CoveredByFullscreenWindow(bar.Bounds))
            {
                if (pills.TryGetValue(bar.Handle, out var existing)) existing.Hide();
                continue;
            }
            if (!pills.TryGetValue(bar.Handle, out var pill)) pills[bar.Handle] = pill = new EdgePill();
            var screen = bar.Screen.Bounds;
            bool bottom = Math.Abs(bar.Bounds.Top - screen.Bottom) < Math.Abs(bar.Bounds.Bottom - screen.Top);
            int width = Math.Clamp(screen.Width / 24, 54, 80);
            int height = 4;
            pill.Bounds = new Rectangle(screen.Left + (screen.Width - width) / 2,
                bottom ? screen.Bottom - height - 2 : screen.Top + 2, width, height);
            pill.Tint(accent);
            if (!pill.Visible) pill.Show();
        }
        foreach (var stale in pills.Keys.Except(current).ToArray())
        {
            pills[stale].Dispose();
            pills.Remove(stale);
        }
    }

    public void Dispose()
    {
        foreach (var pill in pills.Values) pill.Dispose();
        pills.Clear();
    }

    sealed class EdgePill : Form
    {
        int shapeWidth;

        public EdgePill()
        {
            AutoScaleMode = AutoScaleMode.None;
            FormBorderStyle = FormBorderStyle.None;
            StartPosition = FormStartPosition.Manual;
            ShowInTaskbar = false;
            TopMost = true;
            Opacity = 0.78;
            BackColor = Color.FromArgb(139, 184, 232);
        }

        protected override bool ShowWithoutActivation => true;

        protected override void WndProc(ref Message message)
        {
            if (message.Msg == 0x0084) { message.Result = (IntPtr)(-1); return; } // HTTRANSPARENT
            base.WndProc(ref message);
        }

        protected override CreateParams CreateParams
        {
            get
            {
                var parameters = base.CreateParams;
                parameters.ExStyle |= 0x20 | 0x80 | 0x08000000; // TRANSPARENT | TOOLWINDOW | NOACTIVATE
                return parameters;
            }
        }

        public void Tint(Color accent)
        {
            if (BackColor != accent) BackColor = accent;
            if (shapeWidth != Width)
            {
                shapeWidth = Width;
                using var path = new GraphicsPath();
                path.AddRoundedRectangle(new Rectangle(0, 0, Width, Height), new Size(4, 4));
                var old = Region;
                Region = new Region(path);
                old?.Dispose();
            }
        }
    }
}
