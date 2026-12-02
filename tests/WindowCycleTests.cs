using System.Buffers.Binary;
using System.Text;

public sealed class WindowCycleTests
{
    [Theory]
    [InlineData(1, 0x20, 0x30)]
    [InlineData(-1, 0x20, 0x10)]
    [InlineData(1, 0x30, 0x10)]
    [InlineData(-1, 0x10, 0x30)]
    public void Cycles_in_stable_handle_order(int direction, int foreground, int expected)
    {
        IntPtr[] windows = [(IntPtr)0x30, (IntPtr)0x10, (IntPtr)0x20];
        Assert.Equal((IntPtr)expected, WindowCycle.Select(windows, (IntPtr)foreground, direction));
    }

    [Fact]
    public void Requires_two_distinct_windows() =>
        Assert.Equal(IntPtr.Zero, WindowCycle.Select([(IntPtr)0x10, (IntPtr)0x10], (IntPtr)0x10, 1));

    [Fact]
    public void Rejects_truncated_or_malformed_native_messages()
    {
        byte[] payload = new byte[18 + 3 * 2];
        BinaryPrimitives.WriteUInt32LittleEndian(payload.AsSpan(0, 4), 1);
        BinaryPrimitives.WriteUInt64LittleEndian(payload.AsSpan(4, 8), 42);
        BinaryPrimitives.WriteInt32LittleEndian(payload.AsSpan(12, 4), -1);
        BinaryPrimitives.WriteUInt16LittleEndian(payload.AsSpan(16, 2), 3);
        Encoding.Unicode.GetBytes("app").CopyTo(payload, 18);
        Assert.True(WindowCycle.TryReadPayload(payload, out var bar, out var appId, out var direction));
        Assert.Equal((IntPtr)42, bar);
        Assert.Equal("app", appId);
        Assert.Equal(-1, direction);
        Assert.False(WindowCycle.TryReadPayload(payload[..^1], out _, out _, out _));
        BinaryPrimitives.WriteInt32LittleEndian(payload.AsSpan(12, 4), 7);
        Assert.False(WindowCycle.TryReadPayload(payload, out _, out _, out _));
    }
}
