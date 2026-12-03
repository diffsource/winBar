using System.Drawing;
using System.Runtime.InteropServices;
using System.Text;

public sealed class IdentityStackProtocolTests
{
    [StructLayout(LayoutKind.Sequential)]
    struct CopyData
    {
        public IntPtr DwData;
        public int CbData;
        public IntPtr LpData;
    }

    static void WithDrop(uint version, Point? start, Point drop, string source, string target, Action<IntPtr> verify)
    {
        using var buffer = new MemoryStream();
        using (var writer = new BinaryWriter(buffer, Encoding.Unicode, leaveOpen: true))
        {
            writer.Write(version);
            writer.Write((ulong)1234);
            if (start is Point origin) { writer.Write(origin.X); writer.Write(origin.Y); }
            writer.Write(drop.X);
            writer.Write(drop.Y);
            foreach (var id in new[] { source, target })
            {
                writer.Write((ushort)id.Length);
                writer.Write(Encoding.Unicode.GetBytes(id));
            }
        }
        byte[] bytes = buffer.ToArray();
        IntPtr payload = Marshal.AllocHGlobal(bytes.Length);
        IntPtr message = Marshal.AllocHGlobal(Marshal.SizeOf<CopyData>());
        try
        {
            Marshal.Copy(bytes, 0, payload, bytes.Length);
            Marshal.StructureToPtr(new CopyData { DwData = (IntPtr)0x57424431, CbData = bytes.Length, LpData = payload },
                message, false);
            verify(message);
        }
        finally { Marshal.FreeHGlobal(message); Marshal.FreeHGlobal(payload); }
    }

    [Fact]
    public void Reads_legacy_folder_drop_without_a_start_point()
    {
        WithDrop(2, null, new Point(1129, 1044), "Chrome", "Eclipse", message =>
        {
            Assert.True(IdentityStackProtocol.TryReadDrop(message, out var bar, out var start, out var drop,
                out var source, out var target));
            Assert.Equal((IntPtr)1234, bar);
            Assert.Null(start);
            Assert.Equal(new Point(1129, 1044), drop);
            Assert.Equal("Chrome", source);
            Assert.Equal("Eclipse", target);
        });
    }

    [Fact]
    public void Reads_new_drop_start_even_when_explorer_reports_a_stale_source()
    {
        WithDrop(3, new Point(1066, 1044), new Point(1129, 1044), "Eclipse", "", message =>
        {
            Assert.True(IdentityStackProtocol.TryReadDrop(message, out var bar, out var start, out var drop,
                out var source, out var target));
            Assert.Equal((IntPtr)1234, bar);
            Assert.Equal(new Point(1066, 1044), start);
            Assert.Equal(new Point(1129, 1044), drop);
            Assert.Equal("Eclipse", source);
            Assert.Empty(target);
        });
    }

    [Fact]
    public void Rejects_truncated_new_drop()
    {
        WithDrop(3, null, new Point(1129, 1044), "", "", message =>
            Assert.False(IdentityStackProtocol.TryReadDrop(message, out _, out _, out _, out _, out _)));
    }
}
