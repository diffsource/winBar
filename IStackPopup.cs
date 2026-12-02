internal interface IStackPopup
{
    Guid GroupId { get; }
    bool IsDisposed { get; }
    event FormClosedEventHandler? FormClosed;
    void CancelClose();
    void ScheduleClose();
    void Close();
}
