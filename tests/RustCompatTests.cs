using System.Runtime.CompilerServices;
using System.Text.Json;

// The Rust core (rust/crates/app/src/settings.rs) edits the same settings.json. Its test reads
// fixtures/csharp-settings.json, applies the Glass theme and must produce fixtures/rust-saved.json.
// Regenerate both with WINBAR_BLESS_FIXTURES=1: dotnet test first, then cargo test.
public sealed class RustCompatTests
{
    static string Fixture(string name, [CallerFilePath] string here = "") =>
        Path.Combine(Path.GetDirectoryName(here)!, "fixtures", name);

    [Fact]
    public void Settings_saved_by_the_Rust_core_load_with_only_the_theme_changed()
    {
        if (Environment.GetEnvironmentVariable("WINBAR_BLESS_FIXTURES") == "1")
            File.WriteAllText(Fixture("csharp-settings.json"), JsonSerializer.Serialize(Settings.Parse("{}")));

        var expected = Settings.Parse(File.ReadAllText(Fixture("csharp-settings.json")));
        expected.Style = 4;
        expected.Color = unchecked((int)0xA02A405A);
        expected.AutoContrast = false;
        expected.AppAccent = false;
        expected.WallpaperAccent = false;
        expected.ContextStyle = true;
        expected.MaximizedStyle = 2;
        var saved = Settings.Parse(File.ReadAllText(Fixture("rust-saved.json")));
        Assert.Equal(JsonSerializer.Serialize(expected), JsonSerializer.Serialize(saved));
    }
}
