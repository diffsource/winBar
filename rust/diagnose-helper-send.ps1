# Read-only WBD1 delivery counters from the optional diagnostic TaskbarTap.dll in Explorer.
# This does not change taskbar settings, app folders, or Explorer.
[CmdletBinding()]
param()

$source = @'
using System;
using System.Runtime.InteropServices;
public static class HelperSendDiagnosticNative {
    [DllImport("user32.dll", EntryPoint = "FindWindowExW", CharSet = CharSet.Unicode)]
    public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string className, string title);
    [DllImport("user32.dll", EntryPoint = "SendMessageTimeoutW", SetLastError = true)]
    public static extern IntPtr SendMessageTimeout(IntPtr window, uint message, UIntPtr selector,
        IntPtr lParam, uint flags, uint timeoutMs, out UIntPtr reply);
}
'@
if (-not ('HelperSendDiagnosticNative' -as [type])) {
    Add-Type -TypeDefinition $source
}

$window = [HelperSendDiagnosticNative]::FindWindowEx([IntPtr](-3), [IntPtr]::Zero,
    'TaskbarTweakerTapR1', $null)
if ($window -eq [IntPtr]::Zero) {
    throw 'TaskbarTap control window is not present in Explorer.'
}

$names = @(
    'protocol magic', 'drop send thread spawned', 'drop send thread spawn failed',
    'drop send worker started', 'drop send receiver valid', 'drop send receiver invalid',
    'drop SendMessageTimeout completed', 'drop SendMessageTimeout failed',
    'drop app accepted WBD1', 'drop app rejected WBD1', 'last failed drop send OS error'
)
for ($selector = 0; $selector -lt $names.Count; $selector++) {
    $reply = [UIntPtr]::Zero
    $ok = [HelperSendDiagnosticNative]::SendMessageTimeout($window, 0x800A,
        [UIntPtr]::new([uint64]$selector), [IntPtr]::Zero, 3, 500, [ref]$reply)
    if ($ok -eq [IntPtr]::Zero) {
        throw "TaskbarTap did not answer diagnostic selector $selector."
    }
    $value = $reply.ToUInt64()
    if ($selector -eq 0 -and $value -ne 0x57424844) {
        throw 'This TaskbarTap build does not support helper-send diagnostics.'
    }
    [pscustomobject]@{ Selector = $selector; Name = $names[$selector]; Value = $value }
}
