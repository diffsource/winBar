using System.Diagnostics;

// Shows taskbar apps with their stable AppUserModel IDs. Launch paths, where
// known, stay internal and are never requested from the user.
sealed class RunningAppPickerDialog : Form
{
    readonly ListView apps = new();
    readonly ImageList icons = new() { ColorDepth = ColorDepth.Depth32Bit, ImageSize = new Size(32, 32) };

    public List<StackAppMember> SelectedMembers { get; private set; } = [];

    public RunningAppPickerDialog(IEnumerable<StackAppMember> selected)
    {
        SelectedMembers = selected.Where(member => !string.IsNullOrWhiteSpace(member.AppId))
            .GroupBy(member => member.AppId, StringComparer.OrdinalIgnoreCase)
            .Select(group => group.First().Copy()).ToList();
        Text = Localization.T("Choose taskbar apps", "Taskbar-Apps auswählen");
        Font = new Font("Segoe UI", 10);
        AutoScaleMode = AutoScaleMode.Dpi;
        ClientSize = new Size(610, 490);
        MinimumSize = new Size(490, 380);
        StartPosition = FormStartPosition.CenterParent;
        BackColor = Color.FromArgb(242, 246, 251);

        var heading = new Label
        {
            Text = Localization.T("Choose apps for this stack", "Apps für diesen Stapel auswählen"),
            Font = new Font("Segoe UI Semibold", 17, FontStyle.Bold),
            ForeColor = Color.FromArgb(27, 44, 68),
            Location = new Point(24, 19), AutoSize = true
        };
        Controls.Add(heading);
        var guidance = new Label
        {
            Text = Localization.T("Choose two or more taskbar apps. Open apps and saved members appear here.",
                "Wähle mindestens zwei Taskbar-Apps. Offene Apps und gespeicherte Mitglieder erscheinen hier."),
            ForeColor = Color.FromArgb(83, 102, 130),
            Location = new Point(25, 59), Size = new Size(560, 46), Anchor = AnchorStyles.Top | AnchorStyles.Left | AnchorStyles.Right
        };
        Controls.Add(guidance);

        apps.Location = new Point(24, 111);
        apps.Size = new Size(562, 312);
        apps.Anchor = AnchorStyles.Top | AnchorStyles.Bottom | AnchorStyles.Left | AnchorStyles.Right;
        apps.View = View.Details;
        apps.CheckBoxes = true;
        apps.FullRowSelect = true;
        apps.HideSelection = false;
        apps.MultiSelect = false;
        apps.BorderStyle = BorderStyle.FixedSingle;
        apps.SmallImageList = icons;
        apps.Columns.Add(Localization.T("App", "App"), 216);
        apps.Columns.Add(Localization.T("Status", "Status"), 330);
        apps.Resize += (_, _) => apps.Columns[1].Width = Math.Max(130, apps.ClientSize.Width - apps.Columns[0].Width - 8);
        Controls.Add(apps);

        var saved = SelectedMembers.ToDictionary(member => member.AppId, StringComparer.OrdinalIgnoreCase);
        var discovered = TaskbarAppDiscovery.List();
        var entries = discovered.Select(app => new StackAppMember
        {
            AppId = app.AppId, Name = app.Name,
            LaunchPath = app.LaunchPath ?? (saved.TryGetValue(app.AppId, out var previous) ? previous.LaunchPath : null)
        }).Concat(saved.Values.Where(member => discovered.All(app =>
            !string.Equals(app.AppId, member.AppId, StringComparison.OrdinalIgnoreCase))))
            .OrderBy(member => member.Name, StringComparer.CurrentCultureIgnoreCase);
        foreach (var member in entries)
        {
            bool onTaskbar = discovered.Any(app => string.Equals(app.AppId, member.AppId, StringComparison.OrdinalIgnoreCase));
            bool running = discovered.Any(app => string.Equals(app.AppId, member.AppId, StringComparison.OrdinalIgnoreCase) && app.Running);
            int iconIndex = AddIcon(member.LaunchPath);
            var item = new ListViewItem(member.Name, iconIndex)
            {
                Tag = member,
                Checked = saved.ContainsKey(member.AppId)
            };
            item.SubItems.Add(running ? Localization.T("Running", "Läuft") : onTaskbar
                ? Localization.T("Pinned", "Angeheftet") : Localization.T("Saved · not open", "Gespeichert · nicht geöffnet"));
            apps.Items.Add(item);
        }
        if (apps.Items.Count == 0)
        {
            guidance.Text = Localization.T("Open an app or pin it to the taskbar, then return here.",
                "Öffne eine App oder hefte sie an die Taskbar und kehre dann hierher zurück.");
        }

        var cancel = new ModernButton { Text = Localization.T("Cancel", "Abbrechen"), Size = new Size(100, 36), Anchor = AnchorStyles.Right | AnchorStyles.Bottom };
        cancel.Click += (_, _) => { DialogResult = DialogResult.Cancel; Close(); };
        Controls.Add(cancel);
        var save = new ModernButton
        {
            Text = Localization.T("Use selected", "Auswahl übernehmen"), Size = new Size(150, 36),
            Anchor = AnchorStyles.Right | AnchorStyles.Bottom, BackColor = Color.FromArgb(50, 95, 164), ForeColor = Color.White,
            Enabled = SelectedMembers.Count is >= 2 and <= 12
        };
        apps.ItemChecked += (_, _) => save.Enabled = apps.CheckedItems.Count is >= 2 and <= 12;
        save.Click += (_, _) =>
        {
            SelectedMembers = apps.Items.Cast<ListViewItem>().Where(item => item.Checked)
                .Select(item => ((StackAppMember)item.Tag!).Copy()).ToList();
            DialogResult = DialogResult.OK;
            Close();
        };
        Controls.Add(save);
        void ArrangeButtons()
        {
            save.Location = new Point(ClientSize.Width - save.Width - 24, ClientSize.Height - save.Height - 19);
            cancel.Location = new Point(save.Left - cancel.Width - 9, save.Top);
        }
        Resize += (_, _) => ArrangeButtons();
        ArrangeButtons();
        AcceptButton = save;
        CancelButton = cancel;
    }

    int AddIcon(string? path)
    {
        if (string.IsNullOrWhiteSpace(path)) return -1;
        try
        {
            using var icon = Icon.ExtractAssociatedIcon(path);
            if (icon != null)
            {
                icons.Images.Add(icon);
                return icons.Images.Count - 1;
            }
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or ArgumentException) { }
        return -1;
    }

    public static string DisplayName(string path)
    {
        try
        {
            var description = FileVersionInfo.GetVersionInfo(path).FileDescription?.Trim();
            if (!string.IsNullOrWhiteSpace(description)) return description;
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or ArgumentException) { }
        return Path.GetFileNameWithoutExtension(path);
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing) icons.Dispose();
        base.Dispose(disposing);
    }
}
