# Builds the Rust release and packages it the way both updaters expect: a ZIP with exactly
# TaskbarTweaker.exe and TaskbarTap.dll at the top, exe FileVersion x.y.z.0 from Cargo.toml.
# Publishes nothing. Without -Final the asset is the preview name, which no updater installs.
param([switch]$Final)
Set-Location $PSScriptRoot

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(\d+\.\d+\.\d+)"').Matches[0].Groups[1].Value
cargo build --release --workspace
if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
# Only now: cargo reports progress on stderr, which Stop would treat as a failure.
$ErrorActionPreference = 'Stop'

$out = 'target\x86_64-pc-windows-msvc\release'
$files = "$out\TaskbarTweaker.exe", "$out\TaskbarTap.dll"
$fileVersion = (Get-Item $files[0]).VersionInfo.FileVersion
if ($fileVersion -ne "$version.0") { throw "FileVersion $fileVersion does not match Cargo.toml $version" }

$name = if ($Final) { 'TaskbarTweaker.zip' } else { 'winBar-rust-preview.zip' }
$dir = New-Item -ItemType Directory -Force 'target\release-asset'
$zip = Join-Path $dir $name
Remove-Item $zip -ErrorAction SilentlyContinue
Compress-Archive -Path $files -DestinationPath $zip
$archive = [System.IO.Compression.ZipFile]::OpenRead((Resolve-Path -LiteralPath $zip).Path)
try {
    $entries = @($archive.Entries)
    $names = @($entries | ForEach-Object FullName | Sort-Object)
    if ($names.Count -ne 2 -or $names[0] -ne 'TaskbarTap.dll' -or $names[1] -ne 'TaskbarTweaker.exe' -or
        @($entries | Where-Object Length -LE 0).Count -ne 0) {
        throw 'Release ZIP must contain only nonempty TaskbarTweaker.exe and TaskbarTap.dll at its top level'
    }
} finally {
    $archive.Dispose()
}
$hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant()
"$zip"
"version v$version  sha256:$hash"
