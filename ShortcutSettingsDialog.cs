internal sealed class ShortcutSettingsDialog : Form
{
    public ShortcutConfig Config { get; private set; }

    public ShortcutSettingsDialog(ShortcutConfig current)
    {
        Config = current.Copy();
        Text = Localization.T("winBar · Keyboard shortcuts", "winBar · Tastenkürzel");
        Font = new Font("Segoe UI", 10);
        AutoScaleDimensions = new SizeF(96, 96); // layout below is in 96-DPI pixels
        AutoScaleMode = AutoScaleMode.Dpi;
        StartPosition = FormStartPosition.CenterParent;
        ClientSize = new Size(520, 390);
        MinimumSize = new Size(480, 360);
        BackColor = Color.FromArgb(245, 248, 252);

        var title = new Label { Text = Localization.T("Keyboard shortcuts", "Tastenkürzel"),
            Font = new Font("Segoe UI Semibold", 19, FontStyle.Bold),
            ForeColor = Color.FromArgb(31, 48, 73), Location = new Point(25, 16), AutoSize = true };
        Controls.Add(title);
        var hint = new Label { Text = Localization.T("Choose a modifier and a letter, number or F key. Each shortcut must be unique.",
            "Wähle Modifikatoren und einen Buchstaben, eine Zahl oder F-Taste. Jedes Kürzel muss eindeutig sein."),
            ForeColor = Color.FromArgb(84, 101, 125), Location = new Point(27, 58), Size = new Size(460, 40) };
        Controls.Add(hint);

        var actions = new[]
        {
            (Localization.T("Open settings", "Einstellungen öffnen"), Config.OpenSettings),
            (Localization.T("Folder shelf", "Ordnerstapel"), Config.OpenFolders),
            (Localization.T("Presentation mode", "Präsentationsmodus"), Config.Presentation),
            (Localization.T("Work profile", "Arbeitsprofil"), Config.WorkProfile),
            (Localization.T("Personal profile", "Privatprofil"), Config.PersonalProfile)
        };
        var keys = Enumerable.Range(0x41, 26).Concat(Enumerable.Range(0x30, 10))
            .Concat(Enumerable.Range(0x70, 12)).ToArray();
        var modifiers = new[] { (3, "Ctrl + Alt"), (5, "Ctrl + Shift"), (6, "Alt + Shift") };
        var error = new Label { ForeColor = Color.FromArgb(177, 52, 65), Location = new Point(27, 318), Size = new Size(310, 35) };
        var save = new ModernButton { Text = Localization.T("Save", "Speichern"),
            Size = new Size(92, 35), BackColor = Color.FromArgb(50, 95, 164), ForeColor = Color.White };
        void Validate()
        {
            bool okay = Config.IsValid(out bool folderConflict);
            save.Enabled = okay;
            error.Text = okay ? "" : folderConflict
                ? Localization.T("Ctrl + Alt + F1–F12 are reserved for app folders.", "Strg + Alt + F1–F12 sind für App-Ordner reserviert.")
                : Localization.T("Two actions use the same shortcut.", "Zwei Aktionen haben dasselbe Kürzel.");
        }
        for (int i = 0; i < actions.Length; i++)
        {
            var (name, chord) = actions[i];
            int y = 110 + i * 40;
            Controls.Add(new Label { Text = name, Location = new Point(27, y + 5), Size = new Size(190, 27) });
            var mod = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList,
                Location = new Point(221, y), Size = new Size(129, 32) };
            mod.Items.AddRange(modifiers.Select(item => item.Item2).ToArray());
            mod.SelectedIndex = Math.Max(0, Array.FindIndex(modifiers, item => item.Item1 == chord.Modifiers));
            mod.SelectedIndexChanged += (_, _) => { chord.Modifiers = modifiers[mod.SelectedIndex].Item1; Validate(); };
            Controls.Add(mod);
            var key = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList,
                Location = new Point(360, y), Size = new Size(123, 32) };
            key.Items.AddRange(keys.Select(value => value >= 0x70 ? $"F{value - 0x6F}" : ((char)value).ToString()).ToArray());
            key.SelectedIndex = Math.Max(0, Array.IndexOf(keys, chord.Key));
            key.SelectedIndexChanged += (_, _) => { chord.Key = keys[key.SelectedIndex]; Validate(); };
            Controls.Add(key);
        }
        Controls.Add(error);
        save.Location = new Point(386, 319);
        save.Click += (_, _) => { if (!Config.IsValid()) return; DialogResult = DialogResult.OK; Close(); };
        Controls.Add(save);
        var cancel = new ModernButton { Text = Localization.T("Cancel", "Abbrechen"),
            Size = new Size(90, 35), Location = new Point(287, 319) };
        cancel.Click += (_, _) => { DialogResult = DialogResult.Cancel; Close(); };
        Controls.Add(cancel);
        Validate();
        AcceptButton = save;
        CancelButton = cancel;
    }
}
