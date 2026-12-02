using System.Text.RegularExpressions;

// Localization is global state, so no test in this assembly runs in parallel with another.
[assembly: CollectionBehavior(DisableTestParallelization = true)]

public sealed class LocalizationTests : IDisposable
{
    public LocalizationTests() => MainSettingsTranslations.Register();
    public void Dispose() => Localization.Configure(Localization.English);

    [Theory]
    [InlineData("English", "Remove", false, false)]
    [InlineData("Deutsch", "Entfernen", true, false)]
    [InlineData("Schwiizerdütsch", "Entferne", true, true)]
    public void T_returns_text_for_the_chosen_language(string language, string expected, bool german, bool swiss)
    {
        Localization.Configure(language);
        Assert.Equal(expected, Localization.T("Remove", "Entfernen"));
        Assert.Equal(german, Localization.IsGerman);
        Assert.Equal(swiss, Localization.IsSwissGerman);
    }

    [Fact]
    public void Unknown_language_falls_back_to_English()
    {
        Localization.Configure("Klingon");
        Assert.Equal(Localization.English, Localization.Preference);
        Assert.False(Localization.IsGerman);
    }

    [Fact]
    public void Switching_languages_on_live_controls_round_trips()
    {
        Localization.Configure(Localization.English);
        using var label = new Label { Text = Localization.T("Open folder stack", "Ordnerstapel öffnen") };
        using var combo = new ComboBox();
        combo.Items.AddRange([Localization.T("Off", "Aus"), Localization.T("Always", "Immer")]);
        combo.SelectedIndex = 1;
        using var panel = new Panel();
        panel.Controls.AddRange([label, combo]);

        Localization.Configure(Localization.SwissGerman);
        Localization.Apply(panel);
        Assert.Equal("Ordnerstapel öffne", label.Text);
        Assert.Equal("Uus", combo.Items[0]);
        Assert.Equal(1, combo.SelectedIndex);

        Localization.Configure(Localization.German);
        Localization.Apply(panel);
        Assert.Equal("Ordnerstapel öffnen", label.Text);
        Assert.Equal("Aus", combo.Items[0]);

        Localization.Configure(Localization.English);
        Localization.Apply(panel);
        Assert.Equal("Open folder stack", label.Text);
        Assert.Equal("Off", combo.Items[0]);
    }

    [Fact]
    public void Text_typed_by_the_user_is_never_translated()
    {
        Localization.Configure(Localization.German);
        using var box = new TextBox { Text = "Remove" };
        Localization.Apply(box);
        Assert.Equal("Remove", box.Text);
    }
}

public sealed class SwissGermanTests
{
    [Fact]
    public void Placeholder_texts_keep_their_runtime_values()
    {
        Assert.Equal("Mail · 3 Fänschter (erschti 2)", SwissGermanTranslations.Of("Mail · 3 Fenster (erste 2)"));
        Assert.Equal("Mail · 3 Fenster (erste 2)", SwissGermanTranslations.ToGerman("Mail · 3 Fänschter (erschti 2)"));
        Assert.Equal("Ordner Projekte öffne", SwissGermanTranslations.Of("Ordner Projekte öffnen"));
    }

    [Fact]
    public void Unknown_text_stays_as_it_is()
    {
        Assert.Equal("Etwas Neues", SwissGermanTranslations.Of("Etwas Neues"));
        Assert.Equal("Profil", SwissGermanTranslations.ToGerman("Profil"));
    }

    [Fact]
    public void Dialect_never_uses_sharp_s()
    {
        foreach (var german in SourceTexts.GermanUiTexts())
            Assert.DoesNotContain("ß", SwissGermanTranslations.Of(german));
    }

    // Guards future versions: new German UI text needs a Swiss German line in SwissGermanTranslations.cs.
    [Fact]
    public void Every_German_UI_text_has_a_Swiss_German_translation()
    {
        var missing = SourceTexts.GermanUiTexts().Where(text => !SwissGermanTranslations.Has(text)).ToList();
        Assert.True(missing.Count == 0, "Add these to SwissGermanTranslations.cs:\n" + string.Join("\n", missing));
    }
}

// Reads the German half of every translation pair from the app's source files.
static class SourceTexts
{
    const string Literal = "\\$?\"((?:[^\"\\\\\\n]|\\\\.)*)\"";
    static readonly Regex Call = new(@"\b(?:T|Register|Hint|Section|Lang)\(\s*" + Literal + @"\s*,\s*" + Literal);
    static readonly Regex Pair = new(@"\(\s*" + Literal + @"\s*,\s*" + Literal + @"\s*\)");
    // String pairs that are not English/German copy (shortcut arguments and descriptions).
    static readonly string[] NotUiText = ["\"{Environment.ProcessPath}\" --tray", "--workspace {scene.Id:N}", "Open winBar workspace: {scene.Name}"];

    public static string RepoRoot()
    {
        var dir = new DirectoryInfo(AppContext.BaseDirectory);
        while (dir != null && !File.Exists(Path.Combine(dir.FullName, "TaskbarTweaker.csproj"))) dir = dir.Parent;
        return dir?.FullName ?? throw new DirectoryNotFoundException("TaskbarTweaker.csproj not found above the test output.");
    }

    public static IReadOnlyList<string> GermanUiTexts()
    {
        var texts = new List<string>();
        foreach (var file in Directory.GetFiles(RepoRoot(), "*.cs"))
        {
            if (Path.GetFileName(file) == "SwissGermanTranslations.cs") continue;
            var source = File.ReadAllText(file);
            foreach (var match in Call.Matches(source).Concat(Pair.Matches(source)))
            {
                string english = Regex.Unescape(match.Groups[1].Value), german = Regex.Unescape(match.Groups[2].Value);
                if (english != german && german.Any(char.IsLetter) && !NotUiText.Contains(german) && !texts.Contains(german))
                    texts.Add(german);
            }
        }
        Assert.True(texts.Count > 300, $"Only {texts.Count} translated texts found; the scanner is probably broken.");
        return texts;
    }
}
