public sealed class SettingsTests
{
    [Fact]
    public void Empty_file_gives_safe_defaults()
    {
        var s = Settings.Parse("{}");
        Assert.Equal(4, s.RightModes!.Length);
        Assert.NotNull(s.AppStacks);
        Assert.Equal(2, s.Profiles.Count);
        Assert.True(s.Shortcuts.IsValid());
        Assert.Equal(Localization.English, s.Language);
    }

    [Fact]
    public void Out_of_range_values_are_clamped()
    {
        var s = Settings.Parse("""
            { "ClockLayout": 9, "HoverAnimation": -3, "EntranceAnimation": 7, "EntranceDurationMs": 5000,
              "MaximizedStyle": 42, "KeepPinnedCount": 99, "RightModes": [9, -1, 2, 3] }
            """);
        Assert.Equal(2, s.ClockLayout);
        Assert.Equal(0, s.HoverAnimation);
        Assert.Equal(3, s.EntranceAnimation);
        Assert.Equal(450, s.EntranceDurationMs);
        Assert.Equal(5, s.MaximizedStyle);
        Assert.Equal(5, s.KeepPinnedCount);
        Assert.Equal([3, 0, 2, 3], s.RightModes!);
    }

    [Fact]
    public void Broken_lists_and_shortcuts_are_repaired()
    {
        var s = Settings.Parse("""
            { "Profiles": [null, null, null, null], "WorldTimeZoneIds": ["A", null, "C"],
              "Shortcuts": { "OpenSettings": { "Modifiers": 3, "Key": 83 }, "OpenFolders": { "Modifiers": 3, "Key": 83 } },
              "AppAccentColors": { "relative.exe": 1, "C:\\Apps\\a.exe": 16777215 } }
            """);
        Assert.Equal(2, s.Profiles.Count);
        Assert.Equal(["A", ""], s.WorldTimeZoneIds);
        Assert.True(s.Shortcuts.IsValid());
        Assert.Equal(["C:\\Apps\\a.exe"], s.AppAccentColors.Keys);
    }

    [Fact]
    public void Old_design_clock_flag_still_shows_time_and_date() =>
        Assert.Equal(2, Settings.Parse("""{ "ShowDesignClock": true, "ClockLayout": 0 }""").ClockLayout);

    [Fact]
    public void Invalid_json_throws_so_Load_can_fall_back() =>
        Assert.ThrowsAny<System.Text.Json.JsonException>(() => Settings.Parse("{ not json"));
}

public sealed class RightAreaModesTests
{
    [Fact]
    public void Ui_order_round_trips()
    {
        for (int index = 0; index < 4; index++)
            Assert.Equal(index, RightAreaModes.ToUiIndex(RightAreaModes.FromUiIndex(index)));
    }

    [Fact]
    public void All_parts_off_also_collapses_the_tray_frame() =>
        Assert.Equal(31, RightAreaModes.HiddenMask([2, 2, 2, 2], false, false));

    [Theory]
    [InlineData(false, false, 1)]
    [InlineData(true, false, 0)]
    [InlineData(false, true, 0)]
    public void Peek_hides_until_Alt_or_pointer(bool alt, bool pointer, int expected) =>
        Assert.Equal(expected, RightAreaModes.HiddenMask([RightAreaModes.Peek, 0, 0, 0], alt, pointer));

    [Fact]
    public void Alt_only_ignores_the_pointer()
    {
        Assert.Equal(2, RightAreaModes.HiddenMask([0, RightAreaModes.AltOnly, 0, 0], false, true));
        Assert.Equal(0, RightAreaModes.HiddenMask([0, RightAreaModes.AltOnly, 0, 0], true, false));
    }

    [Fact]
    public void Legacy_tray_settings_are_migrated()
    {
        Assert.Equal([2, 2, 2, 2], RightAreaModes.Normalize(null, legacyHidden: 16));
        Assert.Equal([0, 2, 1, 1], RightAreaModes.Normalize(null, legacyHidden: 2 | 4 | 8, legacyOnDemand: true));
    }
}

public sealed class ShortcutTests
{
    [Fact]
    public void Defaults_are_valid_and_unique() => Assert.True(new ShortcutConfig().IsValid());

    [Fact]
    public void Two_actions_on_one_chord_are_rejected()
    {
        var config = new ShortcutConfig();
        config.OpenFolders = config.OpenSettings.Copy();
        Assert.False(config.IsValid());
    }

    [Theory]
    [InlineData(1, 0x53)]   // Ctrl alone collides with app shortcuts
    [InlineData(3, 0x20)]   // Space is not an allowed key
    public void Unsupported_chords_are_rejected(int modifiers, int key)
    {
        var config = new ShortcutConfig();
        config.OpenSettings = new HotkeyChord { Modifiers = modifiers, Key = key };
        Assert.False(config.IsValid());
    }

    [Fact]
    public void Copy_is_independent()
    {
        var config = new ShortcutConfig();
        var copy = config.Copy();
        copy.OpenSettings.Key = 0x41;
        Assert.Equal(0x53, config.OpenSettings.Key);
    }
}

public sealed class ColorTests
{
    [Fact]
    public void Argb_is_converted_to_abgr_for_Windows() =>
        Assert.Equal(unchecked((int)0x80332211), Taskbar.ToAbgr(unchecked((int)0x80112233)));
}
