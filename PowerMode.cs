using System.Runtime.InteropServices;
using Microsoft.Win32;

internal enum WindowsPowerMode { Efficiency, Balanced, Performance }

// Windows 11's power-mode vote is separate from the active power plan and any OEM thermal mode.
internal static class PowerMode
{
    static readonly Guid Efficiency = new("961cc777-2547-4f9d-8174-7d86181b8a7a");
    static readonly Guid Balanced = Guid.Empty;
    static readonly Guid Performance = new("ded574b5-45a0-4f42-8737-46345c09c238");

    [DllImport("powrprof.dll", ExactSpelling = true)]
    static extern uint PowerGetUserConfiguredACPowerMode(out Guid value);
    [DllImport("powrprof.dll", ExactSpelling = true)]
    static extern uint PowerGetUserConfiguredDCPowerMode(out Guid value);
    [DllImport("powrprof.dll", ExactSpelling = true)]
    static extern uint PowerSetUserConfiguredACPowerMode(ref Guid value);
    [DllImport("powrprof.dll", ExactSpelling = true)]
    static extern uint PowerSetUserConfiguredDCPowerMode(ref Guid value);

    static bool OnBattery => SystemInformation.PowerStatus.PowerLineStatus == PowerLineStatus.Offline;

    public static WindowsPowerMode? Current()
    {
        try
        {
            uint result = OnBattery ? PowerGetUserConfiguredDCPowerMode(out var modeDc)
                : PowerGetUserConfiguredACPowerMode(out modeDc);
            if (result != 0) return null;
            return modeDc == Efficiency ? WindowsPowerMode.Efficiency : modeDc == Performance
                ? WindowsPowerMode.Performance : modeDc == Balanced ? WindowsPowerMode.Balanced : null;
        }
        catch (Exception ex) when (ex is DllNotFoundException or EntryPointNotFoundException) { return null; }
    }

    public static bool Set(WindowsPowerMode mode)
    {
        Guid value = mode switch
        {
            WindowsPowerMode.Efficiency => Efficiency,
            WindowsPowerMode.Performance => Performance,
            _ => Balanced
        };
        try { return (OnBattery ? PowerSetUserConfiguredDCPowerMode(ref value)
            : PowerSetUserConfiguredACPowerMode(ref value)) == 0; }
        catch (Exception ex) when (ex is DllNotFoundException or EntryPointNotFoundException) { return false; }
    }

    public static bool SamsungSettingsAvailable()
    {
        using var bios = Registry.LocalMachine.OpenSubKey(@"HARDWARE\DESCRIPTION\System\BIOS");
        var vendor = bios?.GetValue("SystemManufacturer") as string;
        using var protocol = Registry.ClassesRoot.OpenSubKey("samsungsettings15");
        return vendor?.Contains("SAMSUNG", StringComparison.OrdinalIgnoreCase) == true && protocol != null;
    }
}
