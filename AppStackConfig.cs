using System.Text.Json.Serialization;

sealed class AppStackConfig
{
    public bool Enabled { get; set; }
    public bool AutoCompact { get; set; }
    public int CompactAtPercent { get; set; } = 75;
    public List<AppStackGroup> Groups { get; set; } = [];

    [JsonIgnore]
    public int IdentityMask
    {
        get
        {
            if (!Enabled) return 0;
            int mask = 0;
            for (int i = 0; i < Math.Min(Groups?.Count ?? 0, 4); i++)
                if (Groups![i].Enabled && Groups[i].Members is { Count: >= 2 }) mask |= 1 << i;
            return mask;
        }
    }

    [JsonIgnore]
    public bool HasGroups => PackRanges() != 0 || IdentityMask != 0;

    // Four 10-bit slots: 5-bit zero-based start, then 5-bit count.
    // Invalid or overlapping ranges fail closed and are omitted.
    [JsonIgnore]
    public ulong PackedRanges => PackRanges();

    public ulong PackRanges()
    {
        ulong packed = 0;
        var occupied = new bool[32];
        for (int slot = 0; slot < Math.Min(Groups?.Count ?? 0, 4); slot++)
        {
            var group = Groups![slot];
            if (!group.Enabled || group.Members is { Count: > 0 }) continue;
            int start = group.Start - 1;
            int count = group.Count;
            if (start < 0 || start >= 32 || count < 2 || count > 31 || start + count > 32 ||
                Enumerable.Range(start, count).Any(index => occupied[index])) continue;
            for (int index = start; index < start + count; index++) occupied[index] = true;
            packed |= ((ulong)(uint)start | ((ulong)(uint)count << 5)) << (slot * 10);
        }
        return packed;
    }

    public IReadOnlyList<AppStackGroup> ValidPackedGroups()
    {
        if (!Enabled) return [];
        var accepted = new List<AppStackGroup>(4);
        var occupied = new bool[32];
        foreach (var group in Groups ?? [])
        {
            if (accepted.Count >= 4) break;
            if (!group.Enabled || group.Members is { Count: > 0 }) continue;
            int start = group.Start - 1;
            int count = group.Count;
            if (start < 0 || start >= 32 || count < 2 || count > 31 || start + count > 32 ||
                Enumerable.Range(start, count).Any(index => occupied[index])) continue;
            for (int i = start; i < start + count; i++) occupied[i] = true;
            accepted.Add(group);
        }
        return accepted;
    }

    // settings.json may be edited by hand: drop null entries and unsafe launch paths once on load,
    // so the timer, tray menu and folder popups can read the live object without null checks.
    public void Normalize()
    {
        Groups = (Groups ?? []).Where(group => group != null).ToList();
        foreach (var group in Groups)
        {
            group.Name ??= "";
            group.ContentMode = Math.Clamp(group.ContentMode, 0, 2);
            if (group.RunningMarkStyle is < 0 or > 3) group.RunningMarkStyle = 0;
            if (group.ShortcutFunctionKey is < 0 or > 12) group.ShortcutFunctionKey = 0;
            group.LaunchPaths = (group.LaunchPaths ?? []).Where(TaskbarAppDiscovery.IsSafeLaunchPath).ToList();
            group.Members = (group.Members ?? []).Where(member => member != null && !string.IsNullOrWhiteSpace(member.AppId)).ToList();
            foreach (var member in group.Members)
            {
                member.Name ??= "";
                if (!TaskbarAppDiscovery.IsSafeLaunchPath(member.LaunchPath)) member.LaunchPath = null;
            }
        }
    }

    public AppStackConfig Copy() => new()
    {
        Enabled = Enabled,
        AutoCompact = AutoCompact,
        CompactAtPercent = CompactAtPercent,
        Groups = (Groups ?? []).Select(group => group.Copy()).ToList()
    };

    // Removing a member from a two-app folder releases both native buttons.
    // Keep this operation on the saved identity list; Windows pins stay intact.
    public bool RemoveMember(Guid groupId, string appId)
    {
        var group = Groups.FirstOrDefault(candidate => candidate.Id == groupId);
        if (group == null || group.Members == null) return false;
        int removed = group.Members.RemoveAll(member =>
            string.Equals(member.AppId, appId, StringComparison.OrdinalIgnoreCase));
        if (removed == 0) return false;
        if (group.Members.Count < 2) Groups.Remove(group);
        else if (string.Equals(group.LastUsedAppId, appId, StringComparison.OrdinalIgnoreCase))
            group.LastUsedAppId = null;
        return true;
    }

    // Apply a taskbar icon drop as one transaction. When both icons anchor folders,
    // the dropped folder joins the target folder; an invalid 12-app overflow leaves
    // the saved groups untouched.
    public bool TryApplyDrop(StackAppMember source, StackAppMember target, out Guid affectedGroupId)
    {
        affectedGroupId = Guid.Empty;
        if (string.IsNullOrWhiteSpace(source.AppId) || string.IsNullOrWhiteSpace(target.AppId) ||
            string.Equals(source.AppId, target.AppId, StringComparison.OrdinalIgnoreCase)) return false;
        var next = Copy();
        var sourceGroup = next.Groups.FirstOrDefault(group => group.Members.Any(member =>
            string.Equals(member.AppId, source.AppId, StringComparison.OrdinalIgnoreCase)));
        var targetGroup = next.Groups.FirstOrDefault(group => group.Members.Any(member =>
            string.Equals(member.AppId, target.AppId, StringComparison.OrdinalIgnoreCase)));
        if (sourceGroup != null && ReferenceEquals(sourceGroup, targetGroup)) return false;

        AppStackGroup changed;
        if (targetGroup != null)
        {
            changed = targetGroup;
            if (sourceGroup != null)
            {
                foreach (var member in sourceGroup.Members)
                    if (!targetGroup.Members.Any(existing => string.Equals(existing.AppId, member.AppId, StringComparison.OrdinalIgnoreCase)))
                        targetGroup.Members.Add(member.Copy());
                next.Groups.Remove(sourceGroup);
            }
            else targetGroup.Members.Add(source.Copy());
        }
        else if (sourceGroup != null)
        {
            changed = sourceGroup;
            sourceGroup.Members.Add(target.Copy());
        }
        else
        {
            if (next.Groups.Count >= 4) return false;
            changed = new AppStackGroup
            {
                Name = $"{target.Name} + {source.Name}",
                ContentMode = 2,
                Members = [target.Copy(), source.Copy()]
            };
            next.Groups.Add(changed);
        }
        changed.Enabled = true;
        next.Enabled = true;
        foreach (var group in next.Groups)
            if (group.Members.Count >= 2)
                group.LaunchPaths = group.Members.Select(member => member.LaunchPath).OfType<string>()
                    .Distinct(StringComparer.OrdinalIgnoreCase).ToList();
        if (!next.IsValid(out _)) return false;
        Groups = next.Groups;
        Enabled = true;
        affectedGroupId = changed.Id;
        return true;
    }

    public bool IsValid(out string reason)
    {
        if (Groups == null || Groups.Count > 4)
        {
            reason = Localization.T("You can create up to four stacks.", "Du kannst höchstens vier Stapel anlegen.");
            return false;
        }
        var occupied = new bool[32];
        var appIds = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        var shortcutKeys = new HashSet<int>();
        foreach (var group in Groups)
        {
            if (!group.Enabled) continue;
            if (group.ShortcutFunctionKey is < 0 or > 12 ||
                (group.ShortcutFunctionKey != 0 && !shortcutKeys.Add(group.ShortcutFunctionKey)))
            {
                reason = Localization.T("Choose a different Ctrl+Alt+F key for each folder.",
                    "Wähle für jeden Ordner eine andere Strg+Alt+F-Taste.");
                return false;
            }
            if (group.Members is { Count: > 0 })
            {
                if (group.Members.Count is < 2 or > 12 || group.Members.Any(member =>
                    string.IsNullOrWhiteSpace(member.AppId) || member.AppId.Length > 256))
                {
                    reason = Localization.T($"{group.Name}: choose 2–12 taskbar apps.",
                        $"{group.Name}: Wähle 2–12 Taskbar-Apps.");
                    return false;
                }
                foreach (var member in group.Members)
                {
                    if (appIds.Add(member.AppId)) continue;
                    reason = Localization.T($"{group.Name}: an app is already in another stack.",
                        $"{group.Name}: Eine App ist bereits in einem anderen Stapel.");
                    return false;
                }
                continue;
            }
            int start = group.Start - 1;
            int count = group.Count;
            if (start < 0 || start >= 32 || count < 2 || count > 31 || start + count > 32)
            {
                reason = Localization.T($"{group.Name}: position or count exceeds the first 32 apps.",
                    $"{group.Name}: Position oder Anzahl liegt außerhalb der ersten 32 Apps.");
                return false;
            }
            if (Enumerable.Range(start, count).Any(index => occupied[index]))
            {
                reason = Localization.T($"{group.Name}: range overlaps another stack.",
                    $"{group.Name}: Der Bereich überschneidet sich mit einem anderen Stapel.");
                return false;
            }
            for (int i = start; i < start + count; i++) occupied[i] = true;
        }
        reason = "";
        return true;
    }
}

sealed class AppStackGroup
{
    public Guid Id { get; set; } = Guid.NewGuid();
    public bool Enabled { get; set; } = true;
    public string Name { get; set; } = Localization.T("Stack", "Stapel");
    // Null follows the selected taskbar theme. Custom colors are opaque RGB.
    public int? FolderColor { get; set; }
    // 0: saved favorites; 1: selected apps only while running; 2: running first, then favorites.
    public int ContentMode { get; set; }
    // 0: switch to the most recent running window; 1: show its window overview.
    public int AppClickMode { get; set; }
    // 0: dot, 1: short pill, 2: icon halo, 3: no mark. Painted only while the folder is open.
    public int RunningMarkStyle { get; set; }
    // Hover is the default; click mode avoids opening a folder while merely passing over it.
    public bool OpenOnClick { get; set; }
    // 0 disables the optional Ctrl+Alt+F-key shortcut for this folder.
    public int ShortcutFunctionKey { get; set; }
    public string? LastUsedAppId { get; set; }
    public int Start { get; set; } = 1; // 1-based position in Windows pin order
    public int Count { get; set; } = 2;
    public List<string> LaunchPaths { get; set; } = [];
    public List<StackAppMember> Members { get; set; } = [];

    public AppStackGroup Copy() => new()
    {
        Id = Id,
        Enabled = Enabled,
        Name = Name,
        FolderColor = FolderColor,
        ContentMode = ContentMode,
        AppClickMode = AppClickMode,
        RunningMarkStyle = RunningMarkStyle,
        OpenOnClick = OpenOnClick,
        ShortcutFunctionKey = ShortcutFunctionKey,
        LastUsedAppId = LastUsedAppId,
        Start = Start,
        Count = Count,
        LaunchPaths = [.. (LaunchPaths ?? [])],
        Members = (Members ?? []).Select(member => member.Copy()).ToList()
    };
}

sealed class StackAppMember
{
    public string AppId { get; set; } = "";
    public string Name { get; set; } = "";
    public string? LaunchPath { get; set; }

    public StackAppMember Copy() => new() { AppId = AppId, Name = Name, LaunchPath = LaunchPath };
}
