using System.Drawing;

public sealed class AppIconTests
{
    [Theory]
    [InlineData(16), InlineData(32), InlineData(128)] // System.Drawing.Icon cannot select the 256 frame
    public void Embedded_app_icon_has_tray_and_window_sizes(int size)
    {
        using var icon = MainForm.AppIcon(new Size(size, size));
        using var bitmap = icon.ToBitmap();
        Assert.Equal(size, bitmap.Width);
    }
}

public sealed class AppStackTests
{
    static AppStackGroup Range(int start, int count, bool enabled = true) => new() { Start = start, Count = count, Enabled = enabled };
    static AppStackGroup Apps(params string[] ids) => new() { Members = [.. ids.Select(id => new StackAppMember { AppId = id, Name = id })] };

    [Fact]
    public void Ranges_pack_into_ten_bit_slots()
    {
        var config = new AppStackConfig { Enabled = true, Groups = [Range(1, 3), Range(5, 2)] };
        ulong expected = (0UL | 3UL << 5) | ((4UL | 2UL << 5) << 10);
        Assert.Equal(expected, config.PackRanges());
    }

    [Fact]
    public void Overlapping_or_invalid_ranges_are_left_out()
    {
        var config = new AppStackConfig { Enabled = true, Groups = [Range(1, 3), Range(2, 2), Range(31, 5), Range(10, 1)] };
        Assert.Equal(0UL | 3UL << 5, config.PackRanges());
        Assert.Single(config.ValidPackedGroups());
    }

    [Fact]
    public void Identity_stacks_need_two_members_and_an_enabled_config()
    {
        var config = new AppStackConfig { Enabled = true, Groups = [Apps("a", "b"), Apps("c")] };
        Assert.Equal(1, config.IdentityMask);
        config.Enabled = false;
        Assert.Equal(0, config.IdentityMask);
    }

    [Fact]
    public void Validation_catches_shared_apps_shortcuts_and_overlaps()
    {
        Assert.False(new AppStackConfig { Groups = [Apps("a", "b"), Apps("B", "c")] }.IsValid(out _));
        var first = Apps("a", "b"); first.ShortcutFunctionKey = 3;
        var second = Apps("c", "d"); second.ShortcutFunctionKey = 3;
        Assert.False(new AppStackConfig { Groups = [first, second] }.IsValid(out _));
        Assert.False(new AppStackConfig { Groups = [Range(1, 4), Range(3, 2)] }.IsValid(out _));
        Assert.False(new AppStackConfig { Groups = [Range(1, 2), Range(4, 2), Range(7, 2), Range(10, 2), Range(13, 2)] }.IsValid(out _));
        Assert.True(new AppStackConfig { Groups = [Apps("a", "b"), Range(5, 2)] }.IsValid(out var reason), reason);
    }

    [Fact]
    public void Copy_is_deep()
    {
        var config = new AppStackConfig { Enabled = true, Groups = [Apps("a", "b")] };
        config.Groups[0].AppClickMode = 1;
        config.Groups[0].RunningMarkStyle = 2;
        var copy = config.Copy();
        copy.Groups[0].Members[0].AppId = "changed";
        Assert.Equal("a", config.Groups[0].Members[0].AppId);
        Assert.Equal(1, copy.Groups[0].AppClickMode);
        Assert.Equal(2, copy.Groups[0].RunningMarkStyle);
    }

    [Fact]
    public void Invalid_running_mark_style_falls_back_to_dot()
    {
        var config = new AppStackConfig { Groups = [Apps("a", "b")] };
        config.Groups[0].RunningMarkStyle = 99;
        config.Normalize();
        Assert.Equal(0, config.Groups[0].RunningMarkStyle);
    }

    [Fact]
    public void Removing_an_app_keeps_or_dissolves_its_folder_without_changing_other_groups()
    {
        var folder = Apps("a", "b", "c");
        folder.LastUsedAppId = "B";
        var other = Apps("d", "e");
        var config = new AppStackConfig { Enabled = true, Groups = [folder, other] };

        Assert.False(config.RemoveMember(folder.Id, "missing"));
        Assert.True(config.RemoveMember(folder.Id, "b"));
        Assert.Equal(["a", "c"], folder.Members.Select(member => member.AppId));
        Assert.Null(folder.LastUsedAppId);
        Assert.Equal(3, config.IdentityMask);

        Assert.True(config.RemoveMember(folder.Id, "A"));
        Assert.Single(config.Groups);
        Assert.Same(other, config.Groups[0]);
        Assert.Equal(1, config.IdentityMask);
    }

    [Fact]
    public void Dropping_one_folder_onto_another_merges_into_the_target_and_keeps_its_color()
    {
        var source = Apps("a", "b");
        var target = Apps("c", "d");
        target.FolderColor = unchecked((int)0xFF31577E);
        var config = new AppStackConfig { Enabled = true, Groups = [source, target] };

        Assert.True(config.TryApplyDrop(source.Members[0], target.Members[0], out var affected));
        Assert.Equal(target.Id, affected);
        Assert.Single(config.Groups);
        Assert.Equal(["c", "d", "a", "b"], config.Groups[0].Members.Select(member => member.AppId));
        Assert.Equal(target.FolderColor, config.Groups[0].FolderColor);
    }

    [Fact]
    public void Oversized_folder_merge_does_not_change_the_saved_folders()
    {
        var source = Apps("a", "b", "c", "d", "e", "f", "g");
        var target = Apps("h", "i", "j", "k", "l", "m");
        var config = new AppStackConfig { Enabled = true, Groups = [source, target] };

        Assert.False(config.TryApplyDrop(source.Members[0], target.Members[0], out _));
        Assert.Equal(2, config.Groups.Count);
        Assert.Equal(7, config.Groups[0].Members.Count);
        Assert.Equal(6, config.Groups[1].Members.Count);
    }

    [Fact]
    public void Taskbar_drop_creates_a_folder_or_adds_an_app_without_duplicate_members()
    {
        var config = new AppStackConfig();
        StackAppMember Member(string id) => new() { AppId = id, Name = id };

        Assert.True(config.TryApplyDrop(Member("a"), Member("b"), out var created));
        Assert.True(config.Enabled);
        Assert.Equal(["b", "a"], config.Groups[0].Members.Select(member => member.AppId));
        Assert.True(config.TryApplyDrop(Member("c"), Member("b"), out var added));
        Assert.Equal(created, added);
        Assert.Equal(["b", "a", "c"], config.Groups[0].Members.Select(member => member.AppId));
        Assert.False(config.TryApplyDrop(Member("a"), Member("b"), out _));
        Assert.Equal(3, config.Groups[0].Members.Count);
    }
}

public sealed class ThemeTests
{
    [Fact]
    public void Built_in_themes_have_unique_ids_and_valid_styles()
    {
        Assert.Equal(ThemeCatalog.All.Count, ThemeCatalog.All.Select(theme => theme.Id).Distinct().Count());
        Assert.All(ThemeCatalog.All, theme => Assert.InRange(theme.Style, 0, 5));
    }

    [Fact]
    public void Applying_a_theme_makes_it_the_matched_theme()
    {
        foreach (var theme in ThemeCatalog.All.Where(theme => !theme.Id.StartsWith("shared-")))
        {
            var settings = new Settings { AppAccent = true, WallpaperAccent = true };
            ThemeCatalog.ApplyTo(settings, theme);
            Assert.Equal(theme.Id, ThemeCatalog.Match(settings)?.Id);
        }
    }

    [Fact]
    public void Shared_theme_survives_export_and_import()
    {
        var glass = ThemeCatalog.Find("glass")!;
        var imported = ThemePackage.Import(ThemePackage.Export(glass));
        Assert.StartsWith("shared-", imported.Id);
        Assert.Equal((glass.Style, glass.Color, glass.ContextStyle), (imported.Style, imported.Color, imported.ContextStyle));
        Assert.Equal(imported.Id, ThemePackage.Import(ThemePackage.Export(glass)).Id);
    }

    [Theory]
    [InlineData("""{"Version":1,"Name":"X","Description":"Y","Style":9,"Color":0,"AutoContrast":false,"ContextStyle":false,"MaximizedStyle":0}""")]
    [InlineData("""{"Version":2,"Name":"X","Description":"Y","Style":1,"Color":0,"AutoContrast":false,"ContextStyle":false,"MaximizedStyle":0}""")]
    [InlineData("""{"Version":1,"Name":"","Description":"Y","Style":1,"Color":0,"AutoContrast":false,"ContextStyle":false,"MaximizedStyle":0}""")]
    [InlineData("""{"Version":1,"Name":"X","Description":"Y","Style":1,"Color":0,"AutoContrast":false,"ContextStyle":false,"MaximizedStyle":0,"LaunchPath":"cmd.exe"}""")]
    [InlineData("not json")]
    public void Unsafe_or_broken_theme_files_are_rejected(string json) =>
        Assert.Throws<InvalidDataException>(() => ThemePackage.Import(json));

    [Fact]
    public void Oversized_theme_file_is_rejected() =>
        Assert.Throws<InvalidDataException>(() => ThemePackage.Import(new string(' ', 17 * 1024)));
}

public sealed class FullscreenWindowTests
{
    static readonly Rectangle Screen = new(0, 0, 1280, 720);

    [Fact]
    public void Maximized_desktop_window_does_not_count_as_fullscreen()
    {
        Assert.False(Taskbar.LooksFullscreen(Rectangle.FromLTRB(-7, -7, 1288, 728), Screen,
            maximized: true, style: 0x17cf0000));
    }

    [Fact]
    public void Borderless_fullscreen_and_smaller_windows_are_distinguished()
    {
        Assert.True(Taskbar.LooksFullscreen(Screen, Screen, maximized: false, style: unchecked((int)0x90000000)));
        Assert.True(Taskbar.LooksFullscreen(Screen, Screen, maximized: true, style: unchecked((int)0x90000000)));
        Assert.False(Taskbar.LooksFullscreen(new Rectangle(0, 0, 1200, 700), Screen,
            maximized: false, style: unchecked((int)0x90000000)));
    }

    [Fact]
    public void Fullscreen_reveal_requires_a_hidden_taskbar_edge()
    {
        var hiddenBottom = Rectangle.FromLTRB(0, 719, 1280, 767);
        Assert.True(FullscreenTaskbarReveal.AtHiddenEdge(new Point(640, 719), Screen, hiddenBottom));
        Assert.False(FullscreenTaskbarReveal.AtHiddenEdge(new Point(640, 716), Screen, hiddenBottom));
        Assert.False(FullscreenTaskbarReveal.AtHiddenEdge(new Point(640, 719), Screen,
            Rectangle.FromLTRB(0, 672, 1280, 720)));
        Assert.True(FullscreenTaskbarReveal.AtHiddenEdge(new Point(640, 0), Screen,
            Rectangle.FromLTRB(0, -47, 1280, 1)));
    }

    [Fact]
    public void Folder_drag_accepts_only_the_visible_taskbar()
    {
        var visible = Rectangle.FromLTRB(0, 672, 1280, 720);
        Assert.True(StackFolderPopup.IsVisibleTaskbarDrop(new Point(640, 700), Screen, visible));
        Assert.False(StackFolderPopup.IsVisibleTaskbarDrop(new Point(640, 600), Screen, visible));
        Assert.False(StackFolderPopup.IsVisibleTaskbarDrop(new Point(640, 719), Screen,
            Rectangle.FromLTRB(0, 719, 1280, 767)));
    }
}

public sealed class SceneRuleTests
{
    static readonly DateTime MondayNoon = new(2026, 11, 30, 12, 0, 0);

    [Fact]
    public void Overnight_window_spans_midnight()
    {
        var rule = new SceneRule { SceneId = "night", StartLocalTime = new(22, 0), EndLocalTime = new(6, 0) };
        Assert.True(rule.Matches(MondayNoon.Date.AddHours(23), 1));
        Assert.True(rule.Matches(MondayNoon.Date.AddHours(3), 1));
        Assert.False(rule.Matches(MondayNoon, 1));
    }

    [Fact]
    public void Weekday_filter_and_monitor_count_apply()
    {
        var rule = new SceneRule { SceneId = "work", DaysOfWeek = [1, 2, 3, 4, 5], MinMonitorCount = 2 };
        Assert.True(rule.Matches(MondayNoon, 2));
        Assert.False(rule.Matches(MondayNoon, 1));
        Assert.False(rule.Matches(MondayNoon.AddDays(5), 2)); // Saturday
    }

    [Fact]
    public void Highest_priority_matching_rule_wins()
    {
        SceneRule low = new() { SceneId = "low", Priority = 1 }, high = new() { SceneId = "high", Priority = 5 };
        Assert.Equal("high", SceneRuleEvaluator.Select([low, high], MondayNoon, 1)?.SceneId);
        high.Enabled = false;
        Assert.Equal("low", SceneRuleEvaluator.Select([low, high], MondayNoon, 1)?.SceneId);
    }

    [Fact]
    public void Next_boundary_is_the_next_start_or_end()
    {
        var rule = new SceneRule { SceneId = "x", StartLocalTime = new(13, 0), EndLocalTime = new(14, 0) };
        Assert.Equal(MondayNoon.AddHours(1), SceneRuleEvaluator.NextTimeBoundary([rule], MondayNoon));
    }
}
