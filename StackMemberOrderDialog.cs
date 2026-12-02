internal sealed class StackMemberOrderDialog : Form
{
    readonly ListBox apps = new();
    int dragIndex = -1;
    public List<StackAppMember> OrderedMembers { get; private set; }

    public StackMemberOrderDialog(IEnumerable<StackAppMember> members)
    {
        OrderedMembers = members.Select(member => member.Copy()).ToList();
        Text = Localization.T("winBar · Arrange folder apps", "winBar · Ordner-Apps anordnen");
        Font = new Font("Segoe UI", 10);
        AutoScaleDimensions = new SizeF(96, 96); // layout below is in 96-DPI pixels
        AutoScaleMode = AutoScaleMode.Dpi;
        StartPosition = FormStartPosition.CenterParent;
        ClientSize = new Size(460, 420);
        MinimumSize = new Size(460, 360);
        BackColor = Color.FromArgb(245, 248, 252);
        Controls.Add(new Label { Text = Localization.T("Arrange folder apps", "Ordner-Apps anordnen"),
            Font = new Font("Segoe UI Semibold", 18, FontStyle.Bold), ForeColor = Color.FromArgb(30, 47, 70),
            Location = new Point(22, 16), Size = new Size(410, 40) });
        Controls.Add(new Label { Text = Localization.T("Drag apps to rearrange them. The first app anchors the folder on the taskbar.",
            "Ziehe Apps in die gewünschte Reihenfolge. Die erste App verankert den Ordner in der Taskleiste."),
            ForeColor = Color.FromArgb(85, 103, 128), Location = new Point(24, 58), Size = new Size(405, 42) });

        apps.Location = new Point(22, 110);
        apps.Size = new Size(315, 244);
        apps.Anchor = AnchorStyles.Top | AnchorStyles.Bottom | AnchorStyles.Left | AnchorStyles.Right;
        apps.DisplayMember = nameof(StackAppMember.Name);
        apps.AllowDrop = true;
        foreach (var member in OrderedMembers) apps.Items.Add(member);
        if (apps.Items.Count > 0) apps.SelectedIndex = 0;
        apps.MouseDown += (_, e) => dragIndex = apps.IndexFromPoint(e.Location);
        apps.MouseMove += (_, e) =>
        {
            if (e.Button != MouseButtons.Left || dragIndex < 0 || dragIndex >= apps.Items.Count) return;
            if (Math.Abs(e.Y - apps.GetItemRectangle(dragIndex).Top) < 10) return;
            apps.DoDragDrop(apps.Items[dragIndex], DragDropEffects.Move);
            dragIndex = -1;
        };
        apps.DragOver += (_, e) => e.Effect = e.Data?.GetDataPresent(typeof(StackAppMember)) == true
            ? DragDropEffects.Move : DragDropEffects.None;
        apps.DragDrop += (_, e) =>
        {
            if (e.Data?.GetData(typeof(StackAppMember)) is not StackAppMember member) return;
            int from = apps.Items.IndexOf(member);
            int to = apps.IndexFromPoint(apps.PointToClient(new Point(e.X, e.Y)));
            if (from < 0 || to < 0 || from == to) return;
            apps.Items.RemoveAt(from);
            apps.Items.Insert(to, member);
            apps.SelectedIndex = to;
        };
        Controls.Add(apps);

        var up = Button("↑", 350, 130, 76);
        up.Anchor = AnchorStyles.Top | AnchorStyles.Right;
        up.AccessibleName = Localization.T("Move app up", "App nach oben bewegen");
        up.Click += (_, _) => MoveMember(-1);
        var down = Button("↓", 350, 176, 76);
        down.Anchor = AnchorStyles.Top | AnchorStyles.Right;
        down.AccessibleName = Localization.T("Move app down", "App nach unten bewegen");
        down.Click += (_, _) => MoveMember(1);
        var cancel = Button(Localization.T("Cancel", "Abbrechen"), 229, 369, 97);
        cancel.Anchor = AnchorStyles.Bottom | AnchorStyles.Right;
        cancel.Click += (_, _) => { DialogResult = DialogResult.Cancel; Close(); };
        var save = Button(Localization.T("Save", "Speichern"), 336, 369, 101);
        save.Anchor = AnchorStyles.Bottom | AnchorStyles.Right;
        save.BackColor = Color.FromArgb(50, 95, 164);
        save.ForeColor = Color.White;
        save.Click += (_, _) =>
        {
            OrderedMembers = apps.Items.Cast<StackAppMember>().Select(member => member.Copy()).ToList();
            DialogResult = DialogResult.OK;
            Close();
        };
        AcceptButton = save;
        CancelButton = cancel;
    }

    ModernButton Button(string text, int x, int y, int width)
    {
        var button = new ModernButton { Text = text, Location = new Point(x, y), Size = new Size(width, 34) };
        Controls.Add(button);
        return button;
    }

    void MoveMember(int direction)
    {
        int from = apps.SelectedIndex, to = from + direction;
        if (from < 0 || to < 0 || to >= apps.Items.Count) return;
        var member = apps.Items[from];
        apps.Items.RemoveAt(from);
        apps.Items.Insert(to, member);
        apps.SelectedIndex = to;
    }
}
