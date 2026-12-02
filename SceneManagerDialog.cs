using System.Text.Json;

// Edits private copies. The caller persists Scenes/Rules only after OK and applies ActivatedScene explicitly.
internal sealed class SceneManagerDialog : Form
{
    readonly Settings current;
    readonly int[]? rightModes;
    readonly bool focusLens;
    readonly string? secondaryTimeZoneId;
    readonly string[] visibleStackIds;
    readonly ListBox sceneList = new();
    readonly TextBox nameBox = new();
    readonly ModernButton deleteButton = new();
    readonly ModernButton overwriteButton = new();
    readonly ModernButton activateButton = new();
    readonly TableLayoutPanel editor = new();
    readonly CheckBox automatic = new();
    readonly CheckBox monitorOnly = new();
    readonly NumericUpDown monitorCount = new();
    readonly ComboBox monitorDevice = new();
    readonly string[] monitorNames;
    readonly CheckBox timed = new();
    readonly DateTimePicker startTime = new();
    readonly DateTimePicker endTime = new();
    readonly ComboBox days = new();
    readonly ComboBox foregroundApp = new();
    readonly CheckBox fullscreenOnly = new();
    sealed record AppChoice(string Name, string? Path)
    {
        public override string ToString() => Name;
    }
    SceneSnapshot? selectedScene;
    bool loading;

    public List<SceneSnapshot> Scenes { get; }
    public List<SceneRule> Rules { get; }
    public SceneSnapshot? ActivatedScene { get; private set; }

    public SceneManagerDialog(Settings current, IEnumerable<SceneSnapshot>? scenes, IEnumerable<SceneRule>? rules,
        int[]? rightModes, bool focusLens, string? secondaryTimeZoneId = null,
        IEnumerable<string>? visibleStackIds = null)
    {
        RegisterCopy();
        this.current = current;
        this.rightModes = SceneSnapshot.NormalizeModes(rightModes);
        this.focusLens = focusLens;
        this.secondaryTimeZoneId = secondaryTimeZoneId;
        this.visibleStackIds = [.. (visibleStackIds ?? [])];
        Scenes = JsonSerializer.Deserialize<List<SceneSnapshot>>(JsonSerializer.Serialize(scenes ?? [])) ?? [];
        Rules = JsonSerializer.Deserialize<List<SceneRule>>(JsonSerializer.Serialize(rules ?? [])) ?? [];
        monitorNames = Screen.AllScreens.Select(screen => screen.DeviceName)
            .Concat(Rules.Select(rule => rule.MonitorDeviceName).OfType<string>())
            .Distinct(StringComparer.OrdinalIgnoreCase).ToArray();

        Text = "winBar · Szenen";
        ClientSize = new Size(700, 560);
        MinimumSize = new Size(620, 510);
        StartPosition = FormStartPosition.CenterParent;
        ShowInTaskbar = false;
        Font = new Font("Segoe UI", 9.5f);
        BackColor = Color.FromArgb(246, 248, 252);
        AutoScaleDimensions = new SizeF(96, 96);
        AutoScaleMode = AutoScaleMode.Dpi;

        var shell = new TableLayoutPanel { Dock = DockStyle.Fill, ColumnCount = 1, RowCount = 3, Margin = Padding.Empty, Padding = Padding.Empty };
        shell.RowStyles.Add(new RowStyle(SizeType.Absolute, 88));
        shell.RowStyles.Add(new RowStyle(SizeType.Percent, 100));
        shell.RowStyles.Add(new RowStyle(SizeType.Absolute, 64));
        Controls.Add(shell);

        var header = new Panel { Dock = DockStyle.Fill, BackColor = Color.FromArgb(27, 41, 61) };
        header.Paint += (_, e) => { using var brush = new SolidBrush(Color.FromArgb(102, 154, 219)); e.Graphics.FillRectangle(brush, 0, header.Height - 3, header.Width, 3); };
        header.Controls.Add(new Label
        {
            Text = "Szenen", Font = new Font("Segoe UI Semibold", 19, FontStyle.Bold), ForeColor = Color.White,
            AutoSize = true, Location = new Point(22, 12)
        });
        header.Controls.Add(new Label
        {
            Text = "Eine Taskleiste für jeden Moment.", ForeColor = Color.FromArgb(180, 202, 230),
            AutoSize = true, Location = new Point(25, 53)
        });
        shell.Controls.Add(header, 0, 0);

        var body = new TableLayoutPanel { Dock = DockStyle.Fill, ColumnCount = 2, Padding = new Padding(18, 16, 18, 8) };
        body.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 42));
        body.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 58));
        shell.Controls.Add(body, 0, 1);
        BuildSceneList(body);
        BuildEditor(body);

        var footer = new TableLayoutPanel { Dock = DockStyle.Fill, ColumnCount = 2, Padding = new Padding(20, 12, 18, 12) };
        footer.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 100));
        footer.ColumnStyles.Add(new ColumnStyle(SizeType.AutoSize));
        footer.Controls.Add(new Label
        {
            Text = "Automatische Regeln prüfen nur bei Monitor- oder Zeitwechsel.", AutoSize = true,
            ForeColor = Color.FromArgb(93, 110, 133), Anchor = AnchorStyles.Left
        }, 0, 0);
        var actions = new FlowLayoutPanel { AutoSize = true, FlowDirection = FlowDirection.RightToLeft, WrapContents = false, Margin = Padding.Empty };
        var cancel = new ModernButton { Text = "Abbrechen", AutoSize = true, MinimumSize = new Size(92, 32) };
        cancel.Click += (_, _) => { DialogResult = DialogResult.Cancel; Close(); };
        var save = new ModernButton { Text = "Speichern", AutoSize = true, MinimumSize = new Size(92, 32) };
        save.Click += (_, _) => Complete(false);
        activateButton.Text = "Aktivieren";
        activateButton.AutoSize = true;
        activateButton.MinimumSize = new Size(92, 32);
        activateButton.FlatStyle = FlatStyle.Flat;
        activateButton.FlatAppearance.BorderSize = 0;
        activateButton.BackColor = Color.FromArgb(62, 107, 174);
        activateButton.ForeColor = Color.White;
        activateButton.Click += (_, _) => Complete(true);
        actions.Controls.AddRange([cancel, save, activateButton]);
        footer.Controls.Add(actions, 1, 0);
        shell.Controls.Add(footer, 0, 2);
        CancelButton = cancel;
        AcceptButton = activateButton;

        foreach (var scene in Scenes) sceneList.Items.Add(scene);
        sceneList.DisplayMember = nameof(SceneSnapshot.Name);
        if (sceneList.Items.Count > 0) sceneList.SelectedIndex = 0;
        else UpdateSelection();
        loading = true;
        try { Localization.Apply(this); }
        finally { loading = false; }
    }

    static void RegisterCopy()
    {
        Localization.Register("winBar · Scenes", "winBar · Szenen");
        Localization.Register("Scenes", "Szenen");
        Localization.Register("A taskbar for every moment.", "Eine Taskleiste für jeden Moment.");
        Localization.Register("Automatic rules are checked only when monitors or time changes.", "Automatische Regeln prüfen nur bei Monitor- oder Zeitwechsel.");
        Localization.Register("Cancel", "Abbrechen");
        Localization.Register("Save", "Speichern");
        Localization.Register("Activate", "Aktivieren");
        Localization.Register("Your scenes", "Deine Szenen");
        Localization.Register("New from current layout", "Neu aus aktueller Ansicht");
        Localization.Register("Delete", "Löschen");
        Localization.Register("Use current layout", "Aktuelle Ansicht übernehmen");
        Localization.Register("Activate automatically", "Automatisch aktivieren");
        Localization.Register("Use a rule for this scene", "Regel für diese Szene verwenden");
        Localization.Register("When at least this many monitors are connected", "Ab einer bestimmten Monitorzahl");
        Localization.Register("At least", "Mindestens");
        Localization.Register("Any monitor", "Beliebiger Monitor");
        Localization.Register("Specific monitor", "Bestimmter Monitor");
        Localization.Register("Only at certain times", "Nur zu bestimmten Zeiten");
        Localization.Register("From", "Von");
        Localization.Register("Until", "Bis");
        Localization.Register("Every day", "Jeden Tag");
        Localization.Register("Mon–Fri", "Mo–Fr");
        Localization.Register("Sat–Sun", "Sa–So");
        Localization.Register("Days", "Tage");
        Localization.Register("Without a rule, switch scenes manually. Time ranges may cross midnight.",
            "Ohne Regel wechselst du Szenen manuell. Zeitfenster dürfen über Mitternacht gehen.");
        Localization.Register("App and display", "App und Anzeige");
        Localization.Register("Active app", "Aktive App");
        Localization.Register("Only while the active app is fullscreen", "Nur wenn die aktive App im Vollbild ist");
    }

    void BuildSceneList(TableLayoutPanel body)
    {
        var left = new TableLayoutPanel { Dock = DockStyle.Fill, RowCount = 3, ColumnCount = 1, Margin = new Padding(0, 0, 14, 0) };
        left.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        left.RowStyles.Add(new RowStyle(SizeType.Percent, 100));
        left.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        left.Controls.Add(new Label
        {
            Text = "Deine Szenen", AutoSize = true, Font = new Font("Segoe UI Semibold", 11, FontStyle.Bold),
            ForeColor = Color.FromArgb(30, 45, 67), Margin = new Padding(2, 0, 0, 9)
        }, 0, 0);
        sceneList.Dock = DockStyle.Fill;
        sceneList.IntegralHeight = false;
        sceneList.BorderStyle = BorderStyle.FixedSingle;
        sceneList.SelectedIndexChanged += (_, _) => UpdateSelection();
        left.Controls.Add(sceneList, 0, 1);
        var listActions = new FlowLayoutPanel { AutoSize = true, WrapContents = true, Margin = new Padding(0, 10, 0, 0) };
        var add = new ModernButton { Text = "Neu aus aktueller Ansicht", AutoSize = true };
        add.Click += (_, _) => AddScene();
        deleteButton.Text = "Löschen";
        deleteButton.AutoSize = true;
        deleteButton.Click += (_, _) => DeleteScene();
        listActions.Controls.AddRange([add, deleteButton]);
        left.Controls.Add(listActions, 0, 2);
        body.Controls.Add(left, 0, 0);
    }

    void BuildEditor(TableLayoutPanel body)
    {
        editor.Dock = DockStyle.Fill;
        editor.ColumnCount = 2;
        editor.AutoScroll = true;
        editor.Padding = new Padding(8, 0, 0, 0);
        editor.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 55));
        editor.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 45));
        body.Controls.Add(editor, 1, 0);
        int row = 0;
        AddFull(Title("Name"), row++);
        nameBox.MaxLength = 32;
        nameBox.Dock = DockStyle.Top;
        nameBox.TextChanged += (_, _) =>
        {
            if (loading || selectedScene == null || string.IsNullOrWhiteSpace(nameBox.Text)) return;
            selectedScene.Name = nameBox.Text.Trim();
            sceneList.Refresh();
        };
        AddFull(nameBox, row++);
        overwriteButton.Text = "Aktuelle Ansicht übernehmen";
        overwriteButton.AutoSize = true;
        overwriteButton.Click += (_, _) => OverwriteScene();
        AddFull(overwriteButton, row++);
        AddFull(Title("Automatisch aktivieren"), row++);
        automatic.Text = "Regel für diese Szene verwenden";
        automatic.AutoSize = true;
        automatic.CheckedChanged += (_, _) => RuleChanged();
        AddFull(automatic, row++);
        monitorOnly.Text = "Ab einer bestimmten Monitorzahl";
        monitorOnly.AutoSize = true;
        monitorOnly.CheckedChanged += (_, _) => RuleChanged();
        AddFull(monitorOnly, row++);
        Add(Label("Mindestens"), 0, row);
        monitorCount.Minimum = 2;
        monitorCount.Maximum = 8;
        monitorCount.Value = 2;
        monitorCount.Width = 64;
        monitorCount.ValueChanged += (_, _) => RuleChanged();
        Add(monitorCount, 1, row++);
        monitorDevice.DropDownStyle = ComboBoxStyle.DropDownList;
        monitorDevice.Items.Add("Beliebiger Monitor");
        foreach (var device in monitorNames) monitorDevice.Items.Add(device);
        monitorDevice.SelectedIndex = 0;
        monitorDevice.Width = 170;
        monitorDevice.SelectedIndexChanged += (_, _) => RuleChanged();
        Add(Label("Bestimmter Monitor"), 0, row);
        Add(monitorDevice, 1, row++);
        timed.Text = "Nur zu bestimmten Zeiten";
        timed.AutoSize = true;
        timed.CheckedChanged += (_, _) => RuleChanged();
        AddFull(timed, row++);
        startTime.Format = DateTimePickerFormat.Custom;
        startTime.CustomFormat = "HH:mm";
        startTime.ShowUpDown = true;
        startTime.Width = 85;
        startTime.Value = DateTime.Today.AddHours(9);
        startTime.ValueChanged += (_, _) => RuleChanged();
        Add(Label("Von"), 0, row);
        Add(startTime, 1, row++);
        endTime.Format = DateTimePickerFormat.Custom;
        endTime.CustomFormat = "HH:mm";
        endTime.ShowUpDown = true;
        endTime.Width = 85;
        endTime.Value = DateTime.Today.AddHours(17);
        endTime.ValueChanged += (_, _) => RuleChanged();
        Add(Label("Bis"), 0, row);
        Add(endTime, 1, row++);
        days.DropDownStyle = ComboBoxStyle.DropDownList;
        days.Items.AddRange(["Jeden Tag", "Mo–Fr", "Sa–So"]);
        days.SelectedIndex = 0;
        days.Width = 115;
        days.SelectedIndexChanged += (_, _) => RuleChanged();
        Add(Label("Tage"), 0, row);
        Add(days, 1, row++);
        AddFull(Title("App and display"), row++);
        foregroundApp.DropDownStyle = ComboBoxStyle.DropDownList;
        foregroundApp.Width = 205;
        foregroundApp.Items.Add(new AppChoice(Localization.T("Any app", "Beliebige App"), null));
        foreach (var path in AppWindows.List().Select(window => window.Path)
            .Concat(Rules.Select(rule => rule.ForegroundAppPath).OfType<string>())
            .Distinct(StringComparer.OrdinalIgnoreCase).OrderBy(Path.GetFileName, StringComparer.CurrentCultureIgnoreCase))
            foregroundApp.Items.Add(new AppChoice(Path.GetFileNameWithoutExtension(path), path));
        foregroundApp.SelectedIndex = 0;
        foregroundApp.SelectedIndexChanged += (_, _) => RuleChanged();
        Add(Label("Active app"), 0, row);
        Add(foregroundApp, 1, row++);
        fullscreenOnly.Text = "Only while the active app is fullscreen";
        fullscreenOnly.AutoSize = true;
        fullscreenOnly.CheckedChanged += (_, _) => RuleChanged();
        AddFull(fullscreenOnly, row++);
        AddFull(new Label
        {
            Text = "Ohne Regel wechselst du Szenen manuell. Zeitfenster dürfen über Mitternacht gehen.",
            AutoSize = true, MaximumSize = new Size(330, 0), ForeColor = Color.FromArgb(94, 109, 128),
            Margin = new Padding(3, 14, 3, 0)
        }, row);

        void AddFull(Control control, int atRow)
        {
            editor.Controls.Add(control, 0, atRow);
            editor.SetColumnSpan(control, 2);
        }
        void Add(Control control, int column, int atRow) => editor.Controls.Add(control, column, atRow);
    }

    static Label Title(string text) => new()
    {
        Text = text, AutoSize = true, Font = new Font("Segoe UI Semibold", 11, FontStyle.Bold),
        ForeColor = Color.FromArgb(30, 45, 67), Margin = new Padding(3, 0, 3, 8)
    };
    static Label Label(string text) => new()
    {
        Text = text, AutoSize = true, Anchor = AnchorStyles.Left, ForeColor = Color.FromArgb(66, 82, 103),
        Margin = new Padding(3, 6, 3, 6)
    };

    void AddScene()
    {
        var name = $"{Localization.T("Scene", "Szene")} {Scenes.Count + 1}";
        var scene = SceneSnapshot.Capture(name, current, rightModes, focusLens, secondaryTimeZoneId, visibleStackIds,
            current.MonitorLayouts);
        Scenes.Add(scene);
        sceneList.Items.Add(scene);
        sceneList.SelectedItem = scene;
        nameBox.SelectAll();
        nameBox.Focus();
    }

    void DeleteScene()
    {
        if (selectedScene == null) return;
        int index = sceneList.SelectedIndex;
        Rules.RemoveAll(rule => rule.SceneId == selectedScene.Id);
        Scenes.Remove(selectedScene);
        selectedScene = null;
        sceneList.Items.RemoveAt(index);
        if (sceneList.Items.Count > 0) sceneList.SelectedIndex = Math.Min(index, sceneList.Items.Count - 1);
        else UpdateSelection();
    }

    void OverwriteScene()
    {
        if (selectedScene == null) return;
        var original = selectedScene;
        int index = sceneList.SelectedIndex;
        var replacement = SceneSnapshot.Capture(original.Name, current, rightModes, focusLens, secondaryTimeZoneId, visibleStackIds,
            current.MonitorLayouts);
        replacement.Id = original.Id;
        Scenes[index] = replacement;
        loading = true;
        sceneList.Items[index] = replacement;
        sceneList.SelectedIndex = index;
        selectedScene = replacement;
        loading = false;
        UpdateSelection();
    }

    void UpdateSelection()
    {
        if (loading) return;
        selectedScene = sceneList.SelectedItem as SceneSnapshot;
        bool hasScene = selectedScene != null;
        editor.Enabled = hasScene;
        activateButton.Enabled = deleteButton.Enabled = overwriteButton.Enabled = hasScene;
        loading = true;
        try
        {
            nameBox.Text = selectedScene?.Name ?? "";
            var rule = selectedScene == null ? null : Rules.FirstOrDefault(item => item.SceneId == selectedScene.Id);
            automatic.Checked = rule?.Enabled == true;
            monitorOnly.Checked = rule != null && rule.MinMonitorCount > 1;
            monitorCount.Value = Math.Clamp(rule?.MinMonitorCount ?? 2, 2, 8);
            monitorDevice.SelectedIndex = Math.Max(0, Array.FindIndex(monitorNames,
                device => string.Equals(device, rule?.MonitorDeviceName, StringComparison.OrdinalIgnoreCase)) + 1);
            timed.Checked = rule?.StartLocalTime != null && rule.EndLocalTime != null;
            startTime.Value = DateTime.Today.Add((rule?.StartLocalTime ?? new TimeOnly(9, 0)).ToTimeSpan());
            endTime.Value = DateTime.Today.Add((rule?.EndLocalTime ?? new TimeOnly(17, 0)).ToTimeSpan());
            days.SelectedIndex = rule?.DaysOfWeek switch
            {
                [1, 2, 3, 4, 5] => 1,
                [0, 6] => 2,
                _ => 0
            };
            foregroundApp.SelectedIndex = Math.Max(0, foregroundApp.Items.Cast<AppChoice>().ToList().FindIndex(choice =>
                string.Equals(choice.Path, rule?.ForegroundAppPath, StringComparison.OrdinalIgnoreCase)));
            fullscreenOnly.Checked = rule?.FullscreenOnly == true;
        }
        finally { loading = false; }
        EnableRuleFields();
    }

    void EnableRuleFields()
    {
        monitorOnly.Enabled = timed.Enabled = foregroundApp.Enabled = fullscreenOnly.Enabled = automatic.Checked;
        monitorCount.Enabled = automatic.Checked && monitorOnly.Checked;
        monitorDevice.Enabled = automatic.Checked;
        startTime.Enabled = endTime.Enabled = days.Enabled = automatic.Checked && timed.Checked;
    }

    void RuleChanged()
    {
        if (loading || selectedScene == null) return;
        EnableRuleFields();
        var rule = Rules.FirstOrDefault(item => item.SceneId == selectedScene.Id);
        if (!automatic.Checked)
        {
            Rules.RemoveAll(item => item.SceneId == selectedScene.Id);
            return;
        }
        if (rule == null)
        {
            rule = new SceneRule { SceneId = selectedScene.Id, Priority = Rules.Count == 0 ? 1 : Rules.Max(item => item.Priority) + 1 };
            Rules.Add(rule);
        }
        Rules.RemoveAll(item => item.SceneId == selectedScene.Id && !ReferenceEquals(item, rule));
        rule.Enabled = true;
        rule.MinMonitorCount = monitorOnly.Checked ? (int)monitorCount.Value : 1;
        rule.MaxMonitorCount = null;
        rule.MonitorDeviceName = monitorDevice.SelectedIndex > 0 ? monitorNames[monitorDevice.SelectedIndex - 1] : null;
        rule.StartLocalTime = timed.Checked ? TimeOnly.FromDateTime(startTime.Value) : null;
        rule.EndLocalTime = timed.Checked ? TimeOnly.FromDateTime(endTime.Value) : null;
        rule.DaysOfWeek = !timed.Checked || days.SelectedIndex == 0 ? null : days.SelectedIndex == 1 ? [1, 2, 3, 4, 5] : [0, 6];
        rule.ForegroundAppPath = (foregroundApp.SelectedItem as AppChoice)?.Path;
        rule.FullscreenOnly = fullscreenOnly.Checked;
    }

    void Complete(bool activate)
    {
        if (selectedScene != null) selectedScene.Name = SceneSnapshot.NormalizeName(nameBox.Text);
        if (activate) ActivatedScene = selectedScene;
        DialogResult = DialogResult.OK;
        Close();
    }
}
