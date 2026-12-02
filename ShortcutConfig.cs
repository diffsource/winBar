using System.Text.Json.Serialization;

internal sealed class HotkeyChord
{
    // Bits: Ctrl=1, Alt=2, Shift=4. Win is deliberately left to Windows.
    public int Modifiers { get; set; } = 3;
    public int Key { get; set; }
    public HotkeyChord Copy() => new() { Modifiers = Modifiers, Key = Key };
}

internal sealed class ShortcutConfig
{
    public HotkeyChord OpenSettings { get; set; } = new() { Key = 0x53 };
    public HotkeyChord OpenFolders { get; set; } = new() { Key = 0x4F };
    public HotkeyChord Presentation { get; set; } = new() { Key = 0x50 };
    public HotkeyChord WorkProfile { get; set; } = new() { Key = 0x31 };
    public HotkeyChord PersonalProfile { get; set; } = new() { Key = 0x32 };

    [JsonIgnore]
    public HotkeyChord[] All => [OpenSettings, OpenFolders, Presentation, WorkProfile, PersonalProfile];

    public ShortcutConfig Copy() => new()
    {
        OpenSettings = OpenSettings.Copy(), OpenFolders = OpenFolders.Copy(),
        Presentation = Presentation.Copy(), WorkProfile = WorkProfile.Copy(),
        PersonalProfile = PersonalProfile.Copy()
    };

    // Ctrl+Alt+F1–F12 belong to the app folders (AppStackGroup.ShortcutFunctionKey).
    public static bool IsFolderReserved(HotkeyChord chord) => chord.Modifiers == 3 && chord.Key is >= 0x70 and <= 0x7B;

    public bool IsValid() => IsValid(out _);

    public bool IsValid(out bool folderConflict)
    {
        var all = All;
        folderConflict = all.Any(chord => chord != null && IsFolderReserved(chord));
        return !folderConflict && all.All(chord => chord != null && chord.Modifiers is 3 or 5 or 6 &&
            (chord.Key is >= 0x41 and <= 0x5A or >= 0x30 and <= 0x39 or >= 0x70 and <= 0x7B)) &&
            all.Select(chord => (chord.Modifiers, chord.Key)).Distinct().Count() == all.Length;
    }
}
