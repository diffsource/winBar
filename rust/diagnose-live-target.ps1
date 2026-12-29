# Read-only counters from the live-target diagnostic TaskbarTap.dll in Explorer.
# This script does not change taskbar settings, app folders, or Explorer.
[CmdletBinding()]
param()

$source = @'
using System;
using System.Runtime.InteropServices;
public static class LiveTargetDiagnosticNative {
    [DllImport("user32.dll", EntryPoint = "FindWindowExW", CharSet = CharSet.Unicode)]
    public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string className, string title);
    [DllImport("user32.dll", SetLastError = true)]
    public static extern IntPtr SendMessageTimeout(IntPtr window, uint message, UIntPtr selector,
        IntPtr lParam, uint flags, uint timeoutMs, out UIntPtr reply);
}
'@
if (-not ('LiveTargetDiagnosticNative' -as [type])) {
    Add-Type -TypeDefinition $source
}

$window = [LiveTargetDiagnosticNative]::FindWindowEx([IntPtr](-3), [IntPtr]::Zero,
    'TaskbarTweakerTapR1', $null)
if ($window -eq [IntPtr]::Zero) {
    throw 'TaskbarTap control window is not present in Explorer.'
}

$names = @(
    'protocol magic', 'dormant', 'drag begin accepted', 'drag begin rejected',
    'press snapshot attempted', 'press snapshot nonempty', 'drag motion sampled',
    'live target missing', 'live target ambiguous', 'live target unique',
    'candidate set', 'candidate cleared', 'dwell ready', 'release called',
    'release without drag', 'release moved 24px', 'release environment ok',
    'release no app intent', 'release app intent', 'drop queued',
    'app folder gesture enabled', 'max live query ms', 'max press snapshot ms',
    'release primary key still down', 'release without cursor',
    'release wrong XAML root', 'release environment failed',
    'live x center but y outside', 'candidate switched',
    'button press handlers registered', 'button press handlers failed',
    'button press callbacks raw', 'button press callbacks resolved',
    'press without app id', 'press without primary button down',
    'press without receiver', 'tracked taskbar buttons', 'receiver present',
    'press source cursor dx', 'press source cursor dy',
    'press source width', 'press source height',
    'last motion nearest original dx', 'last motion nearest original dy',
    'last motion nearest original width', 'last motion nearest original height',
    'release nearest original dx', 'release nearest original dy',
    'release nearest original width', 'release nearest original height',
    'motion samples in unique original center', 'release in unique original center',
    'live near prefilter nonempty', 'last live peer count',
    'press cursor y', 'press source rect top', 'press source rect bottom',
    'release cursor y', 'release nearest rect top', 'release nearest rect bottom',
    'peer calibration attempted', 'peer calibration accepted',
    'peer calibration rejected', 'last peer offset x', 'last peer offset y',
    'translated source contains press',
    'drop send thread spawned', 'drop send thread spawn failed',
    'drop send worker started', 'drop send receiver valid',
    'drop send receiver invalid', 'drop SendMessageTimeout completed',
    'drop SendMessageTimeout failed', 'drop app accepted WBD1',
    'drop app rejected WBD1', 'last failed drop send OS error'
)
for ($selector = 0; $selector -lt $names.Count; $selector++) {
    $reply = [UIntPtr]::Zero
    $ok = [LiveTargetDiagnosticNative]::SendMessageTimeout($window, 0x800A,
        [UIntPtr]::new([uint64]$selector), [IntPtr]::Zero, 3, 500, [ref]$reply)
    if ($ok -eq [IntPtr]::Zero) {
        throw "TaskbarTap did not answer diagnostic selector $selector."
    }
    $value = [BitConverter]::ToInt64([BitConverter]::GetBytes($reply.ToUInt64()), 0)
    if ($selector -eq 0 -and $value -ne 0x57424C54) {
        throw 'TaskbarTap does not support live-target diagnostics (another DLL is loaded).'
    }
    [pscustomobject]@{ Selector = $selector; Name = $names[$selector]; Value = $value }
}
