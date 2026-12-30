# Read-only timing snapshot of the latest app-folder tile click.
# No settings, app identities, paths, or Explorer state are changed or printed.
[CmdletBinding()]
param()

$source = @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class FolderClickDiagnosticNative {
    private delegate bool EnumWindowsProc(IntPtr window, IntPtr context);
    [DllImport("user32.dll", EntryPoint = "EnumWindows")]
    private static extern bool EnumWindows(EnumWindowsProc callback, IntPtr context);
    [DllImport("user32.dll", EntryPoint = "GetClassNameW", CharSet = CharSet.Unicode)]
    private static extern int GetClassName(IntPtr window, StringBuilder className, int length);
    [DllImport("user32.dll", EntryPoint = "FindWindowExW", CharSet = CharSet.Unicode)]
    public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string className, string title);
    [DllImport("user32.dll", EntryPoint = "SendMessageTimeoutW", SetLastError = true)]
    public static extern IntPtr SendMessageTimeout(IntPtr window, uint message, UIntPtr selector,
        IntPtr lParam, uint flags, uint timeoutMs, out UIntPtr reply);
    public static IntPtr FindAppWindow() {
        IntPtr found = IntPtr.Zero;
        EnumWindows((window, context) => {
            var name = new StringBuilder(128);
            GetClassName(window, name, name.Capacity);
            if (!String.Equals(name.ToString(), "winBar.Rust", StringComparison.Ordinal)) return true;
            found = window;
            return false;
        }, IntPtr.Zero);
        return found;
    }
}
'@
if (-not ('FolderClickDiagnosticNative' -as [type])) {
    Add-Type -TypeDefinition $source
}

function Read-Marker([IntPtr]$window, [uint32]$message, [int]$selector) {
    $reply = [UIntPtr]::Zero
    $ok = [FolderClickDiagnosticNative]::SendMessageTimeout($window, $message,
        [UIntPtr]::new([uint64]$selector), [IntPtr]::Zero, 3, 500, [ref]$reply)
    if ($ok -eq [IntPtr]::Zero) {
        throw "The diagnostic window did not answer selector $selector."
    }
    return $reply.ToUInt64()
}

$helper = [FolderClickDiagnosticNative]::FindWindowEx([IntPtr](-3), [IntPtr]::Zero,
    'TaskbarTweakerTapR1', $null)
$app = [FolderClickDiagnosticNative]::FindAppWindow()
if ($helper -eq [IntPtr]::Zero -or $app -eq [IntPtr]::Zero) {
    throw 'The paired TaskbarTap and winBar diagnostic windows are not both present.'
}
if ((Read-Marker $helper 0x800D 0) -ne 0x57424354 -or
    (Read-Marker $app 0x808D 0) -ne 0x57424354) {
    throw 'The running EXE and DLL do not both support folder-click timing diagnostics.'
}

$tap = @(0..7 | ForEach-Object { Read-Marker $helper 0x800D $_ })
$core = @(0..15 | ForEach-Object { Read-Marker $app 0x808D $_ })

[pscustomobject]@{
    TilePresses = $tap[1]
    TileReleases = $tap[2]
    NoticesPosted = $tap[3]
    NoticePostFailures = $tap[4]
    ClickMessagesReceived = $core[1]
    PopupOpenRequests = $core[2]
    PopupsShown = $core[3]
    PopupOpenFailures = $core[4]
    IconsLookedUp = $core[14]
    SlowestIconLookupMs = $core[15]
}

# Windows' uptime clock is shared by Explorer and winBar. Only show ordered,
# recent intervals so a stale stage from another click cannot masquerade as latency.
function Show-Interval([string]$name, [uint64]$start, [uint64]$end) {
    if ($start -eq 0 -or $end -eq 0 -or $end -lt $start -or $end - $start -gt 60000) {
        return
    }
    [pscustomobject]@{ Stage = $name; Milliseconds = $end - $start }
}

Show-Interval 'press to release (includes hold)' $tap[5] $tap[6]
Show-Interval 'release to helper post' $tap[6] $tap[7]
Show-Interval 'helper post to app receive' $tap[7] $core[5]
Show-Interval 'app receive to popup preparation' $core[5] $core[6]
Show-Interval 'scan running windows' $core[6] $core[7]
Show-Interval 'resolve member running states' $core[7] $core[8]
Show-Interval 'resolve app icons and tiles' $core[8] $core[9]
Show-Interval 'prepare popup view' $core[9] $core[10]
Show-Interval 'create popup surface and place it' $core[10] $core[11]
Show-Interval 'first draw to visible' $core[11] $core[12]
Show-Interval 'release to visible popup' $tap[6] $core[12]
Show-Interval 'popup visible to handler return' $core[12] $core[13]
