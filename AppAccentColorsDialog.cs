internal sealed class AppAccentColorsDialog : Form
{
    readonly Dictionary<string, int> draft;
    readonly ListView colors = new();
    readonly ComboBox running = new();
    readonly List<string> runningPaths;

    public Dictionary<string, int> Colors => new(draft, StringComparer.OrdinalIgnoreCase);

    public AppAccentColorsDialog(IReadOnlyDictionary<string, int> current)
    {
        draft = new Dictionary<string, int>(current, StringComparer.OrdinalIgnoreCase);
        runningPaths = AppWindows.List().Select(window => window.Path)
            .Distinct(StringComparer.OrdinalIgnoreCase).OrderBy(Path.GetFileName, StringComparer.CurrentCultureIgnoreCase).ToList();
        Text = Localization.T("winBar · App accent colors", "winBar · App-Akzentfarben");
        Font = new Font("Segoe UI", 10);
        AutoScaleDimensions = new SizeF(96, 96); // layout below is in 96-DPI pixels
        AutoScaleMode = AutoScaleMode.Dpi;
        StartPosition = FormStartPosition.CenterParent;
        ClientSize = new Size(670, 470);
        MinimumSize = new Size(580, 420);
        BackColor = Color.FromArgb(245, 248, 252);

        Controls.Add(new Label { Text = Localization.T("Remember a color for each app", "Farbe pro App merken"),
            Font = new Font("Segoe UI Semibold", 19, FontStyle.Bold), ForeColor = Color.FromArgb(29, 47, 70),
            Location = new Point(24, 17), Size = new Size(610, 42) });
        Controls.Add(new Label { Text = Localization.T("Choose a running app, then set its color. Other apps keep the current taskbar tint.",
            "Wähle eine laufende App und ihre Farbe. Andere Apps behalten die aktuelle Taskleistenfarbe."),
            ForeColor = Color.FromArgb(87, 103, 128), Location = new Point(26, 63), Size = new Size(605, 41) });

        running.DropDownStyle = ComboBoxStyle.DropDownList;
        running.Location = new Point(24, 113);
        running.Size = new Size(340, 32);
        running.Anchor = AnchorStyles.Top | AnchorStyles.Left | AnchorStyles.Right;
        foreach (var path in runningPaths) running.Items.Add(Path.GetFileNameWithoutExtension(path));
        if (running.Items.Count > 0) running.SelectedIndex = 0;
        Controls.Add(running);
        var choose = Button(Localization.T("Set color…", "Farbe wählen…"), 375, 111, 118);
        choose.Click += (_, _) =>
        {
            if (running.SelectedIndex < 0) return;
            SetColor(runningPaths[running.SelectedIndex]);
        };
        var browse = Button(Localization.T("Add EXE…", "EXE hinzufügen…"), 502, 111, 140);
        browse.Click += (_, _) =>
        {
            using var picker = new OpenFileDialog { Filter = Localization.T("Programs (*.exe)|*.exe", "Programme (*.exe)|*.exe"),
                CheckFileExists = true };
            if (picker.ShowDialog(this) == DialogResult.OK) SetColor(picker.FileName);
        };

        colors.View = View.Details;
        colors.FullRowSelect = true;
        colors.Location = new Point(24, 160);
        colors.Size = new Size(618, 235);
        colors.Anchor = AnchorStyles.Top | AnchorStyles.Bottom | AnchorStyles.Left | AnchorStyles.Right;
        colors.Columns.Add(Localization.T("App", "App"), 166);
        colors.Columns.Add(Localization.T("Color", "Farbe"), 100);
        colors.Columns.Add(Localization.T("Program path", "Programmpfad"), 340);
        colors.DoubleClick += (_, _) =>
        {
            if (colors.SelectedItems.Count > 0) SetColor((string)colors.SelectedItems[0].Tag!);
        };
        Controls.Add(colors);
        var remove = Button(Localization.T("Remove", "Entfernen"), 24, 411, 103);
        remove.Anchor = AnchorStyles.Bottom | AnchorStyles.Left;
        remove.Click += (_, _) =>
        {
            if (colors.SelectedItems.Count == 0) return;
            draft.Remove((string)colors.SelectedItems[0].Tag!);
            RefreshRows();
        };
        var cancel = Button(Localization.T("Cancel", "Abbrechen"), 427, 411, 100);
        cancel.Anchor = AnchorStyles.Bottom | AnchorStyles.Right;
        cancel.Click += (_, _) => { DialogResult = DialogResult.Cancel; Close(); };
        var save = Button(Localization.T("Save", "Speichern"), 537, 411, 105);
        save.Anchor = AnchorStyles.Bottom | AnchorStyles.Right;
        save.BackColor = Color.FromArgb(50, 95, 164);
        save.ForeColor = Color.White;
        save.Click += (_, _) => { DialogResult = DialogResult.OK; Close(); };
        AcceptButton = save;
        CancelButton = cancel;
        RefreshRows();
    }

    ModernButton Button(string text, int x, int y, int width)
    {
        var button = new ModernButton { Text = text, Location = new Point(x, y), Size = new Size(width, 34) };
        Controls.Add(button);
        return button;
    }

    void SetColor(string path)
    {
        using var picker = new ColorDialog { FullOpen = true,
            Color = draft.TryGetValue(path, out int rgb) ? Color.FromArgb(255, Color.FromArgb(rgb)) : Color.FromArgb(78, 123, 194) };
        if (picker.ShowDialog(this) != DialogResult.OK) return;
        if (!draft.ContainsKey(path) && draft.Count >= 40) return;
        draft[path] = picker.Color.ToArgb() & 0xFFFFFF;
        RefreshRows();
    }

    void RefreshRows()
    {
        colors.BeginUpdate();
        try
        {
            colors.Items.Clear();
            foreach (var (path, rgb) in draft.OrderBy(item => Path.GetFileName(item.Key), StringComparer.CurrentCultureIgnoreCase))
            {
                var row = new ListViewItem(Path.GetFileNameWithoutExtension(path)) { Tag = path, UseItemStyleForSubItems = false };
                var color = Color.FromArgb(255, Color.FromArgb(rgb));
                row.SubItems.Add($"#{rgb:X6}").BackColor = color;
                row.SubItems[1].ForeColor = color.GetBrightness() < 0.53f ? Color.White : Color.FromArgb(29, 43, 62);
                row.SubItems.Add(path);
                colors.Items.Add(row);
            }
        }
        finally { colors.EndUpdate(); }
    }
}
