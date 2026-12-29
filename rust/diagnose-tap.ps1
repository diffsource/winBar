# Read-only snapshot of the TaskbarTap.dll counters in the current Explorer session.
# No XAML state, taskbar setting, or Windows process is changed.
[CmdletBinding()]
param()

$source = @'
using System;
using System.Runtime.InteropServices;
public static class TapDiagnosticNative {
    [DllImport("user32.dll", EntryPoint = "FindWindowExW", CharSet = CharSet.Unicode)]
    public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string className, string title);
    [DllImport("user32.dll", SetLastError = true)]
    public static extern IntPtr SendMessageTimeout(IntPtr window, uint message, UIntPtr selector,
        IntPtr lParam, uint flags, uint timeoutMs, out UIntPtr reply);
}
'@
if (-not ('TapDiagnosticNative' -as [type])) {
    Add-Type -TypeDefinition $source
}

$window = [TapDiagnosticNative]::FindWindowEx([IntPtr](-3), [IntPtr]::Zero, 'TaskbarTweakerTapR1', $null)
if ($window -eq [IntPtr]::Zero) {
    throw 'TaskbarTap control window is not present in Explorer.'
}

$names = @(
    'protocol magic', 'dormant', 'visual tree advised', 'visual additions', 'IconPanel seen',
    'button candidates', 'running state groups', 'tracked buttons', 'tracked buttons with AppId',
    'pointer enters', 'pointer presses', 'pointer handlers attached', 'hover attempts',
    'animations disabled or unavailable', 'hover failures', 'hover already unavailable',
    'stack drops queued', 'visual tree advise HRESULT', 'hover mode', 'active app folders',
    'drop receiver configured', 'pointer event getter failures', 'pointer handler boxing failures',
    'AddHandler failures', 'first AddHandler HRESULT', 'last AddHandler HRESULT',
    'last pointer event HRESULT', 'last pointer handler boxing HRESULT',
    'drag begin accepted', 'drag begin missing AppId', 'drag begin primary key up',
    'drag begin no cursor', 'drag begin no taskbar', 'drag motion with source',
    'drag snapshot started', 'drag snapshot nonempty', 'drag candidate seen',
    'drag release called', 'drag release primary key down', 'drag release no cursor',
    'drag release no source', 'drag release moved 24px', 'drag release environment ok',
    'drag release wrong XAML root', 'drag release no app intent', 'drag release app intent',
    'app folder creation enabled', 'press snapshot max milliseconds'
)
for ($selector = 0; $selector -lt $names.Count; $selector++) {
    $reply = [UIntPtr]::Zero
    $ok = [TapDiagnosticNative]::SendMessageTimeout($window, 0x800A, [UIntPtr]::new([uint64]$selector),
        [IntPtr]::Zero, 3, 500, [ref]$reply)
    if ($ok -eq [IntPtr]::Zero) {
        throw "TaskbarTap did not answer diagnostic selector $selector."
    }
    $value = [BitConverter]::ToInt64([BitConverter]::GetBytes($reply.ToUInt64()), 0)
    if ($selector -eq 0 -and $value -ne 0x57424447) {
        throw 'TaskbarTap does not support read-only diagnostics (older DLL loaded).'
    }
    [pscustomobject]@{ Selector = $selector; Name = $names[$selector]; Value = $value }
}
