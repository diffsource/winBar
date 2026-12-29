# Read-only, bounded counters for app-folder drops handled by TaskbarTweaker.exe.
# No settings, app identities, paths, or Explorer state are changed or printed.
[CmdletBinding()]
param()

$source = @'
using System;
using System.Runtime.InteropServices;
public static class StackDropDiagnosticNative {
    [DllImport("user32.dll", EntryPoint = "FindWindowW", CharSet = CharSet.Unicode)]
    public static extern IntPtr FindWindow(string className, string title);
    [DllImport("user32.dll", SetLastError = true)]
    public static extern IntPtr SendMessageTimeout(IntPtr window, uint message, UIntPtr selector,
        IntPtr lParam, uint flags, uint timeoutMs, out UIntPtr reply);
    [DllImport("user32.dll")]
    public static extern uint GetWindowThreadProcessId(IntPtr window, out uint processId);
}
'@
if (-not ('StackDropDiagnosticNative' -as [type])) {
    Add-Type -TypeDefinition $source
}

$window = [StackDropDiagnosticNative]::FindWindow('winBar.Rust', $null)
if ($window -eq [IntPtr]::Zero) {
    throw 'The winBar app message window is not present.'
}

$names = @(
    'protocol magic', 'WBD1 payload received', 'WBD1 payload decoded',
    'WM_STACK_DROP posted', 'WM_STACK_DROP dispatched', 'engine available',
    'settings allow folders', 'taskbar matched', 'last taskbar app count',
    'source and target IDs resolved', 'both app members resolved',
    'folder drop accepted', 'stacks set in memory', 'save succeeded',
    'save failed', 'current in-memory group count', 'settings rejected drop',
    'taskbar missing', 'source or target ID missing', 'app member missing',
    'folder drop rejected', 'WM_COPYDATA received'
)

$processId = [uint32]0
$null = [StackDropDiagnosticNative]::GetWindowThreadProcessId($window, [ref]$processId)
for ($selector = 0; $selector -lt $names.Count; $selector++) {
    $reply = [UIntPtr]::Zero
    $ok = [StackDropDiagnosticNative]::SendMessageTimeout($window, 0x808C,
        [UIntPtr]::new([uint64]$selector), [IntPtr]::Zero, 3, 500, [ref]$reply)
    if ($ok -eq [IntPtr]::Zero) {
        throw "winBar did not answer diagnostic selector $selector."
    }
    $value = $reply.ToUInt64()
    if ($selector -eq 0 -and $value -ne 0x57424144) {
        throw 'This winBar build does not support app-folder drop diagnostics.'
    }
    [pscustomobject]@{
        ProcessId = $processId
        Selector = $selector
        Name = $names[$selector]
        Value = $value
    }
}
