using System.Runtime.InteropServices;

// Creates a temporary two-window layout on demand. No watcher or background scan.
sealed class WindowPairDialog : Form
{
    [StructLayout(LayoutKind.Sequential)] struct NativeRect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] static extern bool IsWindow(IntPtr window);
    [StructLayout(LayoutKind.Sequential)] struct NativePoint { public int X, Y; }
    [StructLayout(LayoutKind.Sequential)]
    struct WindowPlacement
    {
        public int Length, Flags, ShowCommand;
        public NativePoint MinPosition, MaxPosition;
        public NativeRect NormalPosition;
    }
    [DllImport("user32.dll")] static extern bool GetWindowPlacement(IntPtr window, ref WindowPlacement placement);
    [DllImport("user32.dll")] static extern bool SetWindowPlacement(IntPtr window, ref WindowPlacement placement);
    // Async variants: a hung target window must not freeze winBar's UI thread.
    [DllImport("user32.dll")] static extern bool ShowWindowAsync(IntPtr window, int command);
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr window, IntPtr after,
        int x, int y, int width, int height, uint flags);

    readonly ComboBox first = new() { DropDownStyle = ComboBoxStyle.DropDownList };
    readonly ComboBox second = new() { DropDownStyle = ComboBoxStyle.DropDownList };
    readonly ComboBox display = new() { DropDownStyle = ComboBoxStyle.DropDownList };
    readonly Label status = new();
    List<AppWindow> windows = [];
    // Placement (not GetWindowRect) also restores minimized and maximized windows correctly.
    readonly Dictionary<IntPtr, WindowPlacement> previous = [];

    public WindowPairDialog()
    {
        Text = Localization.T("winBar · Pair windows", "winBar · Fensterpaar");
        ClientSize = new Size(480, 365);
        MinimumSize = new Size(480, 365);
        MaximumSize = new Size(700, 430);
        StartPosition = FormStartPosition.CenterParent;
        Font = new Font("Segoe UI", 10);
        AutoScaleDimensions = new SizeF(96, 96); // layout below is in 96-DPI pixels
        AutoScaleMode = AutoScaleMode.Dpi;
        BackColor = Color.FromArgb(245, 248, 252);
        var title = new Label
        {
            Text = Localization.T("Pair two windows", "Zwei Fenster nebeneinander"),
            Font = new Font("Segoe UI Semibold", 18, FontStyle.Bold),
            ForeColor = Color.FromArgb(27, 43, 67), Bounds = new Rectangle(22, 16, 435, 40)
        };
        Controls.Add(title);
        Controls.Add(new Label
        {
            Text = Localization.T("Choose two open windows. They will share the selected screen with a small gap.",
                "Wähle zwei offene Fenster. Sie teilen sich den gewählten Bildschirm mit einem kleinen Abstand."),
            ForeColor = Color.FromArgb(91, 107, 130), Bounds = new Rectangle(24, 58, 430, 42)
        });
        AddRow(Localization.T("Left window", "Linkes Fenster"), first, 103);
        AddRow(Localization.T("Right window", "Rechtes Fenster"), second, 163);
        AddRow(Localization.T("Display", "Bildschirm"), display, 223);
        status.ForeColor = Color.FromArgb(77, 102, 137);
        status.Bounds = new Rectangle(22, 328, 440, 26);
        Controls.Add(status);
        var refresh = Button(Localization.T("Refresh", "Aktualisieren"), 22, 291, 91);
        refresh.Click += (_, _) => RefreshWindows();
        var undo = Button(Localization.T("Undo", "Rückgängig"), 121, 291, 92);
        undo.Click += (_, _) => Undo();
        var pair = Button(Localization.T("Pair windows", "Fenster anordnen"), 325, 291, 133);
        pair.BackColor = Color.FromArgb(55, 103, 172);
        pair.ForeColor = Color.White;
        pair.Click += (_, _) => Pair();
        foreach (var screen in Screen.AllScreens) display.Items.Add(screen);
        display.DisplayMember = nameof(Screen.DeviceName);
        if (display.Items.Count > 0)
        {
            var current = Screen.FromPoint(Cursor.Position);
            display.SelectedIndex = Math.Max(0, display.Items.Cast<Screen>().ToList().FindIndex(screen =>
                string.Equals(screen.DeviceName, current.DeviceName, StringComparison.OrdinalIgnoreCase)));
        }
        RefreshWindows();
    }

    void AddRow(string caption, ComboBox box, int y)
    {
        Controls.Add(new Label { Text = caption, ForeColor = Color.FromArgb(67, 83, 106),
            Bounds = new Rectangle(23, y, 430, 21) });
        box.Bounds = new Rectangle(22, y + 22, 435, 30);
        box.Anchor = AnchorStyles.Left | AnchorStyles.Right | AnchorStyles.Top;
        Controls.Add(box);
    }

    Button Button(string caption, int x, int y, int width)
    {
        var button = new ModernButton { Text = caption, Bounds = new Rectangle(x, y, width, 29), FlatStyle = FlatStyle.Flat };
        Controls.Add(button);
        return button;
    }

    void RefreshWindows()
    {
        windows = AppWindows.List().Where(window => IsWindow(window.Handle)).Take(100).ToList();
        void Fill(ComboBox box, int initial)
        {
            var selected = box.SelectedIndex >= 0 && box.SelectedIndex < box.Items.Count
                ? (box.Items[box.SelectedIndex] as WindowChoice)?.Window.Handle : null;
            box.BeginUpdate();
            box.Items.Clear();
            foreach (var window in windows) box.Items.Add(new WindowChoice(window));
            if (windows.Count > 0)
            {
                box.SelectedIndex = Math.Max(0, windows.FindIndex(window => window.Handle == selected));
                if (selected == null && windows.Count > initial) box.SelectedIndex = initial;
            }
            box.EndUpdate();
        }
        Fill(first, 0);
        Fill(second, 1);
        status.Text = Localization.T($"{windows.Count} open windows", $"{windows.Count} offene Fenster");
    }

    void Pair()
    {
        if (first.SelectedItem is not WindowChoice left || second.SelectedItem is not WindowChoice right ||
            display.SelectedItem is not Screen screen || left.Window.Handle == right.Window.Handle)
        {
            status.Text = Localization.T("Choose two different windows and a display.", "Wähle zwei verschiedene Fenster und einen Bildschirm.");
            return;
        }
        var work = screen.WorkingArea;
        int gap = Math.Clamp((int)(screen.Bounds.Width / 160), 8, 24);
        int width = (work.Width - gap * 3) / 2;
        int height = work.Height - gap * 2;
        if (width < 180 || height < 120) { status.Text = Localization.T("Display is too small.", "Bildschirm ist zu klein."); return; }
        var leftBounds = new Rectangle(work.Left + gap, work.Top + gap, width, height);
        var rightBounds = new Rectangle(leftBounds.Right + gap, work.Top + gap, width, height);
        if (!RememberAndMove(left.Window.Handle, leftBounds) || !RememberAndMove(right.Window.Handle, rightBounds))
        {
            Undo();
            status.Text = Localization.T("A window could not be moved.", "Ein Fenster konnte nicht verschoben werden.");
            return;
        }
        status.Text = Localization.T("Windows paired. Undo restores their previous positions.",
            "Fenster angeordnet. Rückgängig stellt die vorherigen Positionen wieder her.");
    }

    bool RememberAndMove(IntPtr window, Rectangle bounds)
    {
        var placement = new WindowPlacement { Length = Marshal.SizeOf<WindowPlacement>() };
        if (!IsWindow(window) || !GetWindowPlacement(window, ref placement)) return false;
        previous.TryAdd(window, placement); // pairing again keeps the original layout for Undo
        ShowWindowAsync(window, 9); // SW_RESTORE
        return SetWindowPos(window, IntPtr.Zero, bounds.X, bounds.Y, bounds.Width, bounds.Height,
            0x0004 | 0x0010 | 0x4000); // NOZORDER | NOACTIVATE | ASYNCWINDOWPOS
    }

    void Undo()
    {
        foreach (var (window, state) in previous)
        {
            if (!IsWindow(window)) continue;
            var placement = state;
            placement.Length = Marshal.SizeOf<WindowPlacement>();
            SetWindowPlacement(window, ref placement);
        }
        previous.Clear();
        status.Text = Localization.T("Previous positions restored.", "Vorherige Positionen wiederhergestellt.");
    }

    sealed record WindowChoice(AppWindow Window)
    {
        public override string ToString() => $"{Window.Title} · {Window.Name}";
    }
}
