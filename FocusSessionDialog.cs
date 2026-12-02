internal sealed class FocusSessionDialog : Form
{
    public TimeSpan Duration { get; private set; }

    public FocusSessionDialog()
    {
        Text = Localization.T("winBar · Focus session", "winBar · Fokuszeit");
        Font = new Font("Segoe UI", 10);
        AutoScaleDimensions = new SizeF(96, 96); // layout below is in 96-DPI pixels
        AutoScaleMode = AutoScaleMode.Dpi;
        ClientSize = new Size(460, 315);
        MinimumSize = new Size(430, 300);
        StartPosition = FormStartPosition.CenterParent;
        BackColor = Color.FromArgb(245, 248, 252);
        Controls.Add(new Label { Text = Localization.T("Choose a focus session", "Fokuszeit wählen"),
            Font = new Font("Segoe UI Semibold", 19, FontStyle.Bold), ForeColor = Color.FromArgb(29, 47, 70),
            Location = new Point(24, 18), Size = new Size(410, 40) });
        Controls.Add(new Label { Text = Localization.T("Keep the active app in view and quiet the taskbar. Alt still reveals hidden apps.",
            "Die aktive App bleibt im Blick, die Taskleiste wird ruhig. Alt zeigt verborgene Apps weiter an."),
            ForeColor = Color.FromArgb(85, 103, 128), Location = new Point(26, 63), Size = new Size(400, 43) });
        var choices = new[]
        {
            (25, "25 min", Localization.T("A short focused block", "Ein kurzer Fokusblock")),
            (50, "50 min", Localization.T("A longer flow session", "Eine längere Arbeitsphase")),
            (90, "90 min", Localization.T("Deep work without interruptions", "Konzentriertes Arbeiten ohne Unterbrechung"))
        };
        for (int i = 0; i < choices.Length; i++)
        {
            var (minutes, label, description) = choices[i];
            int y = 116 + i * 58;
            var button = new ModernButton { Text = $"{label}    {description}", Location = new Point(26, y),
                Size = new Size(405, 46), Anchor = AnchorStyles.Top | AnchorStyles.Left | AnchorStyles.Right };
            button.Click += (_, _) => { Duration = TimeSpan.FromMinutes(minutes); DialogResult = DialogResult.OK; Close(); };
            Controls.Add(button);
        }
    }
}
