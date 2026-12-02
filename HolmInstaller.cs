using System.Diagnostics;
using System.Net.Http.Headers;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text.Json;
using System.Text.RegularExpressions;

// Optional companion app. Holm (https://github.com/ademerci/Holm, MIT license) is a separate project by another
// developer. On request, winBar downloads Holm's self-contained Windows build from its latest stable GitHub release,
// checks it against GitHub's SHA-256 digest and the release version, installs it per user and starts it.
// Holm keeps itself up to date after that; winBar never downloads anything for Holm on its own.
static class HolmInstaller
{
    public const string RepositoryUrl = "https://github.com/ademerci/Holm";
    const string ApiUrl = "https://api.github.com/repos/ademerci/Holm/releases/latest";
    const string DownloadPrefix = "/ademerci/Holm/releases/download/";
    const string AssetName = "Holm.exe";
    const long MaxDownloadBytes = 400L * 1024 * 1024;
    static readonly HttpClient Client = CreateClient();

    public sealed record Release(Version Version, Uri Download, byte[] Sha256, long? Size)
    {
        public string Label => $"{Version.Major}.{Version.Minor}.{Version.Build}";
    }

    public static string InstallDirectory =>
        Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Programs", "Holm");

    public static string ExePath => Path.Combine(InstallDirectory, AssetName);

    public static bool IsInstalled => File.Exists(ExePath);

    static string ShortcutPath => Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), "Holm.lnk");

    static HttpClient CreateClient()
    {
        var client = new HttpClient { Timeout = TimeSpan.FromMinutes(10) };
        client.DefaultRequestHeaders.UserAgent.ParseAdd("winBar/1.0 (+https://github.com/diffsource/winBar)");
        client.DefaultRequestHeaders.Accept.Add(new MediaTypeWithQualityHeaderValue("application/vnd.github+json"));
        return client;
    }

    public static async Task<Release> GetLatestAsync(CancellationToken stop)
    {
        using var response = await Client.GetAsync(ApiUrl, HttpCompletionOption.ResponseHeadersRead, stop).ConfigureAwait(false);
        response.EnsureSuccessStatusCode();
        await using var body = await response.Content.ReadAsStreamAsync(stop).ConfigureAwait(false);
        using var release = await JsonDocument.ParseAsync(body, cancellationToken: stop).ConfigureAwait(false);
        var root = release.RootElement;
        var tag = root.GetProperty("tag_name").GetString();
        if (tag == null || !Regex.IsMatch(tag, @"^v?\d+\.\d+\.\d+$") || !Version.TryParse(tag.TrimStart('v'), out var version))
            throw new InvalidDataException(Localization.T("Holm's latest release has no valid version.", "Das neueste Holm-Release hat keine gültige Version."));
        if (root.GetProperty("draft").GetBoolean() || root.GetProperty("prerelease").GetBoolean())
            throw new InvalidDataException(Localization.T("Holm's latest release is not a stable release.", "Das neueste Holm-Release ist kein stabiles Release."));

        var asset = root.GetProperty("assets").EnumerateArray()
            .FirstOrDefault(a => a.GetProperty("name").GetString() == AssetName);
        if (asset.ValueKind == JsonValueKind.Undefined)
            throw new InvalidDataException(Localization.T("Holm's release has no Windows download.", "Das Holm-Release enthält keinen Windows-Download."));
        var url = asset.GetProperty("browser_download_url").GetString();
        var digest = asset.TryGetProperty("digest", out var d) ? d.GetString() : null;
        long? size = asset.TryGetProperty("size", out var sz) && sz.TryGetInt64(out var bytes) ? bytes : null;
        if (!Uri.TryCreate(url, UriKind.Absolute, out var uri) || uri.Scheme != Uri.UriSchemeHttps || uri.Host != "github.com" ||
            !uri.AbsolutePath.StartsWith(DownloadPrefix, StringComparison.OrdinalIgnoreCase) ||
            digest == null || !Regex.IsMatch(digest, "^sha256:[0-9a-fA-F]{64}$"))
            throw new InvalidDataException(Localization.T("Holm's download cannot be verified.", "Der Holm-Download lässt sich nicht prüfen."));
        if (size > MaxDownloadBytes)
            throw new InvalidDataException(Localization.T("Holm's download is unexpectedly large.", "Der Holm-Download ist unerwartet groß."));
        return new Release(version, uri, Convert.FromHexString(digest[7..]), size);
    }

    // progress receives 0-100, or -1 while the size is unknown.
    public static async Task InstallAsync(Release release, IProgress<int> progress, CancellationToken stop)
    {
        Directory.CreateDirectory(InstallDirectory);
        var temp = Path.Combine(InstallDirectory, $"Holm.{Guid.NewGuid():N}.download");
        try
        {
            using (var download = await Client.GetAsync(release.Download, HttpCompletionOption.ResponseHeadersRead, stop).ConfigureAwait(false))
            {
                download.EnsureSuccessStatusCode();
                long? expected = download.Content.Headers.ContentLength ?? release.Size;
                if (expected > MaxDownloadBytes)
                    throw new InvalidDataException(Localization.T("Holm's download is unexpectedly large.", "Der Holm-Download ist unerwartet groß."));
                await using var source = await download.Content.ReadAsStreamAsync(stop).ConfigureAwait(false);
                await using var target = new FileStream(temp, FileMode.CreateNew, FileAccess.Write, FileShare.None);
                var buffer = new byte[128 * 1024];
                long total = 0;
                int lastPercent = -2, count;
                while ((count = await source.ReadAsync(buffer, stop).ConfigureAwait(false)) != 0)
                {
                    total += count;
                    if (total > MaxDownloadBytes)
                        throw new InvalidDataException(Localization.T("Holm's download is unexpectedly large.", "Der Holm-Download ist unerwartet groß."));
                    await target.WriteAsync(buffer.AsMemory(0, count), stop).ConfigureAwait(false);
                    int percent = expected > 0 ? (int)Math.Min(100, total * 100 / expected.Value) : -1;
                    if (percent != lastPercent) { lastPercent = percent; progress.Report(percent); }
                }
            }

            await using (var file = File.OpenRead(temp))
            {
                var hash = await SHA256.HashDataAsync(file, stop).ConfigureAwait(false);
                if (!CryptographicOperations.FixedTimeEquals(hash, release.Sha256))
                    throw new InvalidDataException(Localization.T("The download does not match GitHub's checksum.", "Der Download passt nicht zur Prüfsumme von GitHub."));
            }
            // Holm's release workflow stamps every exe with ProductName "Holm" and FileVersion x.y.z.0.
            var info = FileVersionInfo.GetVersionInfo(temp);
            var v = release.Version;
            if (info.ProductName != "Holm" || !Version.TryParse(info.FileVersion, out var fileVersion) ||
                fileVersion != new Version(v.Major, v.Minor, v.Build, 0))
                throw new InvalidDataException(Localization.T("The downloaded file is not the expected Holm version.", "Die geladene Datei ist nicht die erwartete Holm-Version."));

            try { File.Move(temp, ExePath, true); }
            catch (Exception ex) when ((ex is IOException or UnauthorizedAccessException) && IsRunning()) // a running exe is locked with access denied
            {
                throw new IOException(Localization.T("Holm is running. Quit Holm and try again.", "Holm läuft gerade. Beende Holm und versuche es erneut."));
            }
            MarkAsDownloaded(release.Download);
        }
        finally
        {
            try { if (File.Exists(temp)) File.Delete(temp); }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { }
        }

        try
        {
            Directory.CreateDirectory(Path.GetDirectoryName(ShortcutPath)!);
            ShellShortcut.Save(ShortcutPath, ExePath, "", "Holm", ExePath + ",0");
        }
        catch (Exception ex) when (ex is COMException or InvalidOperationException or IOException or UnauthorizedAccessException) { }
    }

    // Mark of the Web, as a browser would set it, so Windows SmartScreen and policies still judge the third-party exe.
    static void MarkAsDownloaded(Uri source)
    {
        try
        {
            File.WriteAllText(ExePath + ":Zone.Identifier",
                $"[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl={RepositoryUrl}\r\nHostUrl={source.AbsoluteUri}\r\n");
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or NotSupportedException) { }
    }

    // True for any Holm process, including a Microsoft Store or manually extracted copy.
    public static bool AnyRunning()
    {
        var processes = Process.GetProcessesByName("Holm");
        foreach (var process in processes) process.Dispose();
        return processes.Length > 0;
    }

    public static bool IsRunning()
    {
        foreach (var process in Process.GetProcessesByName("Holm"))
        {
            using (process)
            {
                try
                {
                    if (string.Equals(process.MainModule?.FileName, ExePath, StringComparison.OrdinalIgnoreCase)) return true;
                }
                catch (Exception ex) when (ex is System.ComponentModel.Win32Exception or InvalidOperationException) { }
            }
        }
        return false;
    }

    public static void Launch() =>
        Process.Start(new ProcessStartInfo(ExePath) { UseShellExecute = true, WorkingDirectory = InstallDirectory });

    public static void OpenRepository() =>
        Process.Start(new ProcessStartInfo(RepositoryUrl) { UseShellExecute = true });
}
