using System.Runtime.InteropServices;

// Core Audio access is scoped to an explicit menu/capsule action. COM objects are released after each call.
internal static class AudioEndpointControl
{
    [ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")]
    sealed class MMDeviceEnumeratorClass { }

    [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMMDeviceEnumerator
    {
        void EnumAudioEndpoints(int flow, uint mask, out IntPtr devices);
        void GetDefaultAudioEndpoint(int flow, int role, out IMMDevice device);
    }

    [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMMDevice
    {
        void Activate(ref Guid iid, uint clsctx, IntPtr activationParameters,
            [MarshalAs(UnmanagedType.IUnknown)] out object interfaceObject);
        void OpenPropertyStore(uint access, out IntPtr store);
        void GetId([MarshalAs(UnmanagedType.LPWStr)] out string id);
        void GetState(out uint state);
    }

    [ComImport, Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAudioEndpointVolume
    {
        void RegisterControlChangeNotify(IntPtr callback);
        void UnregisterControlChangeNotify(IntPtr callback);
        void GetChannelCount(out uint count);
        void SetMasterVolumeLevel(float level, IntPtr eventContext);
        void SetMasterVolumeLevelScalar(float level, IntPtr eventContext);
        void GetMasterVolumeLevel(out float level);
        void GetMasterVolumeLevelScalar(out float level);
        void SetChannelVolumeLevel(uint channel, float level, IntPtr eventContext);
        void SetChannelVolumeLevelScalar(uint channel, float level, IntPtr eventContext);
        void GetChannelVolumeLevel(uint channel, out float level);
        void GetChannelVolumeLevelScalar(uint channel, out float level);
        void SetMute([MarshalAs(UnmanagedType.Bool)] bool mute, IntPtr eventContext);
        void GetMute([MarshalAs(UnmanagedType.Bool)] out bool mute);
    }

    static T? WithEndpoint<T>(int flow, Func<IAudioEndpointVolume, T> action)
    {
        IMMDeviceEnumerator? enumerator = null;
        IMMDevice? device = null;
        IAudioEndpointVolume? volume = null;
        try
        {
            enumerator = (IMMDeviceEnumerator)(object)new MMDeviceEnumeratorClass();
            enumerator.GetDefaultAudioEndpoint(flow, 0, out device); // eConsole default
            var iid = typeof(IAudioEndpointVolume).GUID;
            device.Activate(ref iid, 0x17, IntPtr.Zero, out object api); // CLSCTX_ALL
            volume = (IAudioEndpointVolume)api;
            return action(volume);
        }
        catch (Exception ex) when (ex is COMException or InvalidCastException or ExternalException or UnauthorizedAccessException) // E_ACCESSDENIED, e.g. microphone privacy
        { return default; }
        finally
        {
            if (volume != null) Marshal.ReleaseComObject(volume);
            if (device != null) Marshal.ReleaseComObject(device);
            if (enumerator != null) Marshal.ReleaseComObject(enumerator);
        }
    }

    public static int? OutputVolumePercent() => WithEndpoint<int?>(0, volume =>
    {
        volume.GetMasterVolumeLevelScalar(out float level);
        return Math.Clamp((int)Math.Round(level * 100), 0, 100);
    });

    public static int? AdjustOutput(int deltaPercent) => WithEndpoint<int?>(0, volume =>
    {
        volume.GetMasterVolumeLevelScalar(out float level);
        int next = Math.Clamp((int)Math.Round(level * 100) + deltaPercent, 0, 100);
        volume.SetMasterVolumeLevelScalar(next / 100f, IntPtr.Zero);
        return next;
    });

    public static bool? MicrophoneMuted() => WithEndpoint<bool?>(1, volume =>
    {
        volume.GetMute(out bool mute);
        return mute;
    });

    public static bool? ToggleMicrophone() => WithEndpoint<bool?>(1, volume =>
    {
        volume.GetMute(out bool mute);
        volume.SetMute(!mute, IntPtr.Zero);
        return !mute;
    });
}
