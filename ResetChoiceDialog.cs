// Asks which groups of settings "Reset everything…" puts back to their defaults.
internal sealed class ResetChoiceDialog : Form
{
    public const int Appearance = 0, WindowsTaskbar = 1, Clock = 2, Apps = 3, Layouts = 4, Shortcuts = 5;

    readonly ToggleSwitch[] choices;

    public bool Selected(int group) => choices[group].Checked;

    int S(int value) => LogicalToDeviceUnits(value);

    public ResetChoiceDialog()
    {
        Text = Localization.T("winBar · Reset", "winBar · Zurücksetzen");
        Font = new Font("Segoe UI", 10);
        AutoScaleMode = AutoScaleMode.None; // scaled by hand: S() turns 96-DPI pixels into device pixels
        FormBorderStyle = FormBorderStyle.FixedDialog;
        MaximizeBox = MinimizeBox = false;
        ShowInTaskbar = false;
        StartPosition = FormStartPosition.CenterParent;
        BackColor = Ui.Background;
        Controls.Add(new Label { Text = Localization.T("Choose what to reset", "Auswählen, was zurückgesetzt wird"),
            Font = new Font("Segoe UI Semibold", 16, FontStyle.Bold), ForeColor = Ui.Ink,
            Location = new Point(S(24), S(18)), Size = new Size(S(452), S(36)) });
        Controls.Add(new Label { Text = Localization.T(
            "Switched-on groups go back to the Windows defaults. A backup is saved as settings.json.bak. Pinned apps and autostart stay unchanged.",
            "Eingeschaltete Gruppen gehen auf Windows-Standard zurück. Ein Backup wird als settings.json.bak gespeichert. Angeheftete Apps und Autostart bleiben unverändert."),
            ForeColor = Ui.Muted, Location = new Point(S(26), S(58)), Size = new Size(S(450), S(62)) });
        string[] labels =
        [
            Localization.T("Appearance and animations", "Aussehen und Animationen"),
            Localization.T("Windows taskbar options and system area (restarts Explorer)", "Windows-Taskleistenoptionen und rechter Bereich (startet Explorer neu)"),
            Localization.T("Clock and media line", "Uhr und Medienleiste"),
            Localization.T("App folders, hidden apps and folder shelf", "App-Ordner, ausgeblendete Apps und Ordnerstapel"),
            Localization.T("Profiles, scenes, monitor layouts and workspaces", "Profile, Szenen, Monitor-Layouts und Arbeitsbereiche"),
            Localization.T("Keyboard shortcuts", "Tastenkürzel"),
        ];
        var ok = new ModernButton { Text = Localization.T("Reset", "Zurücksetzen"), Primary = true,
            Location = new Point(S(246), S(126 + labels.Length * 40 + 14)), Size = new Size(S(120), S(38)) };
        var cancel = new ModernButton { Text = Localization.T("Cancel", "Abbrechen"),
            Location = new Point(S(376), ok.Top), Size = new Size(S(100), S(38)), DialogResult = DialogResult.Cancel };
        choices = labels.Select((label, i) => new ToggleSwitch
        {
            Text = label, Checked = true, BackColor = Ui.Background,
            Location = new Point(S(26), S(126 + i * 40)), Size = new Size(S(450), S(34))
        }).ToArray();
        foreach (var choice in choices)
        {
            choice.CheckedChanged += (_, _) => ok.Enabled = choices.Any(item => item.Checked);
            Controls.Add(choice);
        }
        ok.Click += (_, _) => { DialogResult = DialogResult.OK; Close(); };
        Controls.Add(ok);
        Controls.Add(cancel);
        AcceptButton = ok;
        CancelButton = cancel;
        ClientSize = new Size(S(500), ok.Bottom + S(22));
    }
}
