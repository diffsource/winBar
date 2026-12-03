// XAML diagnostics TAP that TaskbarTweaker loads into explorer.exe via InitializeXamlDiagnosticsEx.
// Windows 11 draws the taskbar background in XAML. This DLL can replace its fill
// with a native AcrylicBrush or fade it out for window-level accent styles.
// It can also collapse parts of the system tray (clock, quick settings, ...).
// Control: message-only window "TaskbarTweakerTap16".
//   WM_APP:     wParam 1 = hide background, 0 = restore. Reply: number of background elements found.
//   WM_APP + 1: wParam = bit mask of kParts to hide. Reply: number of tray elements found.
//   WM_APP + 2: wParam bit 0 = hide pinned-only buttons, high bits = first N pinned buttons to keep.
//   WM_APP + 3: wParam = four 10-bit stack spans (5-bit start, 5-bit count),
//               lParam bit 0 = reveal all (Alt), bit 1 = pointer over any taskbar,
//               bit 2 = collapse stacks (clear it to show all members when there is room).
//               Positions refer to pinned buttons in their visual order; a stack's first icon is its anchor.
//   WM_APP + 4: wParam = client HWND for stack hover notifications.
//   WM_APP + 6: wParam = global accent state, lParam = ABGR tint.
//   WM_APP + 7: wParam = icon hover motion (0 off, 1 zoom, 2 lift, 3 pop).
//   WM_APP + 8: wParam = taskbar HWND, lParam low byte = entrance motion (1 rise, 2 fade,
//               3 glide and fade), high bits = duration in milliseconds (80..450).
//   WM_APP + 9: wParam = 1 to cycle an app's windows on icon wheel, 0 to disable.
//   Client receives WM_APP + 5: wParam = owning taskbar HWND (0 if unresolved),
//       lParam = (stack slot 0..3 << 1) | entered bit. Resolve slot within that taskbar's groups.
//   WM_COPYDATA dwData 'WBM6': uint32 version=2, uint32 count (0..8), then count
//       packed 40-byte entries: uint64 taskbar HWND, uint64 stack spans,
//       uint32 tray mask, uint32 flags, uint32 keep pinned, uint32 accent state,
//       uint32 ABGR tint, uint32 reserved=0.
//       Flags: 1 background, 2 pinned, 4 reveal stacks, 8 pointer on this bar,
//       16 collapse stacks. Count=0 clears all per-taskbar overrides.
// A reply of 0 means the XAML tree did not match.
#include <windows.h>
#undef GetCurrentTime // clashes with Storyboard::GetCurrentTime in C++/WinRT
#include <unknwn.h>
#include <ocidl.h>
#include <xamlOM.h>
#include <winrt/base.h>
#include <winrt/Windows.Foundation.Collections.h>
#include <winrt/Windows.Foundation.h>
#include <winrt/Windows.System.h>
#include <winrt/Windows.UI.Xaml.h>
#include <winrt/Windows.UI.Xaml.Controls.h>
#include <winrt/Windows.UI.Xaml.Shapes.h>
#include <winrt/Windows.UI.Xaml.Media.h>
#include <winrt/Windows.UI.Xaml.Input.h>
#include <winrt/Windows.UI.Input.h>
#include <winrt/Windows.UI.Xaml.Hosting.h>
#include <winrt/Windows.UI.Composition.h>
#include <winrt/Windows.UI.Xaml.Automation.Peers.h>
#include <winrt/Windows.UI.h>
#include <winrt/Windows.UI.ViewManagement.h>
#include <winrt/Windows.Foundation.Numerics.h>
#include <chrono>
#include <atomic>
#include <array>
#include <cstdint>
#include <cmath>
#include <cstring>
#include <memory>
#include <mutex>
#include <string>
#include <thread>
#include <utility>
#include <unordered_map>
#include <unordered_set>
#include <vector>

#pragma comment(linker, "/export:DllGetClassObject,PRIVATE")
#pragma comment(linker, "/export:DllCanUnloadNow,PRIVATE")

using namespace winrt;
using namespace winrt::Windows::UI::Xaml;

extern "C" IMAGE_DOS_HEADER __ImageBase;

// {3F0F7A5E-8E3B-4C1D-9B2A-6D1E5C7A9B42}, must match TaskbarTweaker's TapClsid.
static constexpr CLSID CLSID_Tap = { 0x3f0f7a5e, 0x8e3b, 0x4c1d, { 0x9b, 0x2a, 0x6d, 0x1e, 0x5c, 0x7a, 0x9b, 0x42 } };

// Tray parts, matched by XAML type and name (Windows 11 24H2+/26xxx tree). bit is the WM_APP + 1 mask bit.
struct Part { const wchar_t* type; const wchar_t* name; int bit; };
static constexpr Part kParts[] =
{
    { L"SystemTray.OmniButton", L"NotificationCenterButton", 1 },         // clock/date (+ bell)
    { L"SystemTray.OmniButton", L"ControlCenterButton", 2 },              // Wi-Fi / volume / battery
    { L"SystemTray.NotificationAreaIcons", L"NotificationAreaIcons", 4 }, // app tray icons
    { L"SystemTray.Stack", L"NotifyIconStack", 4 },                       // ^ overflow chevron
    { L"SystemTray.Stack", L"NonActivatableStack", 8 },                   // language indicator
    { L"SystemTray.SystemTrayFrame", L"", 16 },                           // whole tray
};

struct Item
{
    InstanceHandle handle;
    weak_ref<UIElement> element;
    winrt::Windows::System::DispatcherQueue queue{ nullptr };
    int bit; // 0 = taskbar background, else kParts bit
    void* rootIdentity = nullptr;
    bool backgroundFill = false;
    Media::Brush originalFill{ nullptr };
    Media::Brush appliedFill{ nullptr };
    uint32_t appliedColor = 0;
    uint32_t appliedState = 0;
    bool changingFill = false; // UI thread only
    bool trayInitialized = false;
    bool trayHidden = false;
    bool trayAnimating = false; // UI thread only
    uint64_t trayGeneration = 0;
};

struct PinnedItem
{
    InstanceHandle handle; // IconPanel visual-tree handle
    weak_ref<FrameworkElement> button;
    weak_ref<FrameworkElement> iconPanel;
    weak_ref<winrt::Windows::UI::Xaml::Controls::Border> stackBadge;
    bool folderTile = false;
    weak_ref<VisualStateGroup> runningStates;
    void* parentIdentity = nullptr; // UI-thread parent identity, used only for sibling ordering
    winrt::Windows::System::DispatcherQueue queue{ nullptr };
    bool hiddenByUs = false; // touched only on the button's UI thread
    int stackIndex = -1; // UI thread: set by ApplyPinned for PointerEntered
    void* rootIdentity = nullptr;
    std::wstring appId; // TaskListButton AutomationId, stable across reorder and open/close
    bool hovering = false; // UI thread only
    bool hoverPrepared = false;
    bool hoverUnavailable = false;
    int wheelRemainder = 0; // UI thread only; precise wheels can send fractions of a notch
    uint64_t lastWheelMs = 0;
    uint64_t lastStackMoveMs = 0;
    int appliedHoverMode = -1;
    winrt::Windows::Foundation::Numerics::float3 originalScale{ 1, 1, 1 };
    winrt::Windows::Foundation::Numerics::float3 originalCenter{ 0, 0, 0 };
};

#pragma pack(push, 1)
struct MonitorWireEntry
{
    uint64_t taskbarHwnd;
    uint64_t stackRanges;
    uint32_t trayMask;
    uint32_t flags; // background, pinned, Alt reveal, pointer, stack collapse
    uint32_t keepPinned;
    uint32_t accentState;
    uint32_t accentColor;
    uint32_t identityMask; // enabled AppId groups, bits 0..3
};
#pragma pack(pop)
static_assert(sizeof(MonitorWireEntry) == 40);

struct MonitorConfig
{
    HWND taskbar = nullptr;
    uint64_t stackRanges = 0;
    uint32_t identityMask = 0;
    int trayMask = 0;
    bool hideBackground = false;
    bool hidePinned = false;
    bool revealStacks = false;
    bool pointerOnBar = false;
    bool collapseStacks = false;
    int keepPinned = 0;
    uint32_t accentState = 0;
    uint32_t accentColor = 0;
};

static std::mutex g_lock;
static std::vector<std::shared_ptr<Item>> g_items;
static std::vector<std::shared_ptr<PinnedItem>> g_pinnedItems;
static std::unordered_map<void*, HWND> g_rootOwners;
static std::vector<MonitorConfig> g_monitorConfigs;
static bool g_hidden = false; // keep Explorer's background until winBar sends its look (no transparent flash)
static uint32_t g_accentState;
static uint32_t g_accentColor;
static int g_mask;
static bool g_pinnedHidden;
static int g_keepPinned;
static uint64_t g_stackSpans;
static uint32_t g_identityMask;
static std::array<std::vector<std::wstring>, 4> g_identityGroups;
static std::array<uint32_t, 4> g_identityColors{};
static std::array<std::array<wchar_t, 4>, 4> g_identityGlyphs{};
static std::array<uint8_t, 4> g_identityClickModes{};
static bool g_stackRevealAll;
static bool g_stackCollapseActive;
static int g_hoveredStack = -1;
static void* g_hoveredParent;
static void* g_hoveredRoot;
static HWND g_hoverReceiver;
static HWND g_wnd;
static int g_hoverMode;
static bool g_wheelCycle;
struct StackDrag
{
    std::wstring sourceId;
    HWND bar = nullptr;
    POINT start{};
    uint64_t started = 0;
    std::wstring lastTargetId;
    RECT lastTargetBounds{};
    bool active = false;
};
static StackDrag g_stackDrag;
static std::atomic<int> g_folderPresses{ 0 };
static std::atomic<int> g_folderReleases{ 0 };
static std::atomic<int> g_folderExits{ 0 };
static std::atomic<int> g_buttonPresses{ 0 };
static std::atomic<int> g_dragStarts{ 0 };
static std::atomic<int> g_dragTargets{ 0 };
static std::atomic<int> g_dragFinishes{ 0 };
static std::atomic<int> g_dragPosts{ 0 };
static std::atomic<int> g_dragThreadRuns{ 0 };
static std::atomic<int> g_dragExplicitTargets{ 0 };
static std::atomic<int> g_dragSendSucceeded{ 0 };
static std::atomic<int> g_dragReplies{ 0 };
static std::atomic<int> g_dragSendError{ 0 };
static std::atomic<int> g_dragStartX{ 0 };
static std::atomic<int> g_dragStartY{ 0 };
static std::atomic<int> g_dragStartSourceFirst{ 0 };
static std::atomic<int> g_dragFinishStartX{ 0 };
static std::atomic<int> g_dragFinishStartY{ 0 };
static std::atomic<int> g_dragFinishSourceFirst{ 0 };
static std::unordered_map<void*, uint64_t> g_entranceGeneration;
static std::atomic<int> g_entranceCalls{ 0 };
static std::atomic<int> g_entranceStarted{ 0 };
static std::atomic<int> g_entranceCompleted{ 0 };
static std::atomic<int> g_entranceErrors{ 0 };

static HWND const kAmbiguousOwner = reinterpret_cast<HWND>(static_cast<intptr_t>(-1));

// Caller holds g_lock. Zero means the caller must use the global stack definition.
static HWND OwnerForRoot(void* root)
{
    if (!root) return nullptr;
    auto found = g_rootOwners.find(root);
    return found == g_rootOwners.end() || found->second == kAmbiguousOwner ? nullptr : found->second;
}

static void PostStackHover(HWND receiver, HWND taskbar, int slot, bool entered, bool clicked = false)
{
    if (receiver && slot >= 0 && slot < 4)
        PostMessageW(receiver, WM_APP + 5, reinterpret_cast<WPARAM>(taskbar),
            (static_cast<LPARAM>(slot) << 1) | (entered ? 1 : 0) | (clicked ? 0x100 : 0));
}

static uint64_t SanitizeSpans(uint64_t requested)
{
    uint64_t accepted = 0;
    bool occupied[32]{};
    for (int group = 0; group < 4; group++)
    {
        auto span = static_cast<int>((requested >> (group * 10)) & 0x3ff);
        int start = span & 31;
        int count = (span >> 5) & 31;
        if (count < 2 || start + count > 32) continue;
        bool overlaps = false;
        for (int i = start; i < start + count; i++) if (occupied[i]) overlaps = true;
        if (overlaps) continue;
        for (int i = start; i < start + count; i++) occupied[i] = true;
        accepted |= static_cast<uint64_t>(span) << (group * 10);
    }
    return accepted;
}

// Caller holds g_lock. Unresolved or ambiguous elements retain the existing global behavior.
static MonitorConfig ConfigForRoot(void* root)
{
    MonitorConfig config;
    config.hideBackground = g_hidden;
    config.accentState = g_accentState;
    config.accentColor = g_accentColor;
    config.trayMask = g_mask;
    config.hidePinned = g_pinnedHidden;
    config.keepPinned = g_keepPinned;
    config.stackRanges = g_stackSpans;
    config.identityMask = g_identityMask;
    config.revealStacks = g_stackRevealAll;
    config.collapseStacks = g_stackCollapseActive;
    config.pointerOnBar = true;
    if (g_monitorConfigs.empty() || !root) return config;
    auto owner = OwnerForRoot(root);
    if (!owner) return config;
    for (auto const& override : g_monitorConfigs)
        if (override.taskbar == owner) return override;
    return config;
}

static bool IsHidden(int bit, void* root)
{
    auto config = ConfigForRoot(root);
    return bit == 0 ? config.hideBackground : (config.trayMask & bit) != 0;
} // caller holds g_lock

static void* RootIdentity(UIElement const& element)
{
    try { if (auto root = element.XamlRoot()) return get_abi(root); }
    catch (...) {}
    return nullptr;
}

// Runs only on the element's XAML UI thread. A peer can be missing on internal Windows controls.
static HWND OwnerFromElement(UIElement const& element)
{
    try
    {
        DependencyObject current = element;
        for (int depth = 0; current && depth < 8; depth++)
        {
            if (auto framework = current.try_as<FrameworkElement>())
            {
                auto peer = winrt::Windows::UI::Xaml::Automation::Peers::FrameworkElementAutomationPeer::CreatePeerForElement(framework);
                if (peer)
                {
                    auto rect = peer.GetBoundingRectangle();
                    if (std::isfinite(rect.X) && std::isfinite(rect.Y) && std::isfinite(rect.Width) && std::isfinite(rect.Height) &&
                        rect.Width > 0 && rect.Height > 0 && std::abs(rect.X) < 100000 && std::abs(rect.Y) < 100000)
                    {
                        POINT center{ static_cast<LONG>(rect.X + rect.Width / 2), static_cast<LONG>(rect.Y + rect.Height / 2) };
                        HWND found = nullptr;
                        auto check = [&](HWND bar)
                        {
                            RECT bounds{};
                            if (bar && GetWindowRect(bar, &bounds) && PtInRect(&bounds, center))
                                found = found ? kAmbiguousOwner : bar;
                        };
                        check(FindWindowW(L"Shell_TrayWnd", nullptr));
                        HWND secondary = nullptr;
                        while ((secondary = FindWindowExW(nullptr, secondary, L"Shell_SecondaryTrayWnd", nullptr)) != nullptr)
                            check(secondary);
                        if (found) return found;
                    }
                }
            }
            current = Media::VisualTreeHelper::GetParent(current);
        }
    }
    catch (...) {}
    return nullptr;
}

static bool RememberOwner(void* root, HWND owner)
{
    if (!root || !owner) return false;
    std::lock_guard lock(g_lock);
    auto [it, inserted] = g_rootOwners.emplace(root, owner);
    if (inserted) return true;
    if (it->second == owner || it->second == kAmbiguousOwner) return false;
    it->second = kAmbiguousOwner;
    return true;
}

// Keep Explorer's tray layout in place for one short compositor transition.
// This only runs when a part actually changes visibility, never on a frame loop.
static void ApplyTrayVisibility(std::shared_ptr<Item> const& item, UIElement const& element, bool hidden)
{
    if (item->trayInitialized && item->trayHidden == hidden)
    {
        // Explorer re-shows tray parts on its own (new overflow icons, theme or DPI changes).
        // The Visibility callback lands here, so collapse the part again unless our own fade is running.
        if (hidden && !item->trayAnimating && element.Visibility() == Visibility::Visible)
            element.Visibility(Visibility::Collapsed);
        return;
    }
    bool first = !item->trayInitialized;
    item->trayInitialized = true;
    item->trayHidden = hidden;
    item->trayAnimating = false;
    uint64_t generation = ++item->trayGeneration;
    auto direct = [&] { element.Visibility(hidden ? Visibility::Collapsed : Visibility::Visible); };
    if (first) { direct(); return; }
    winrt::Windows::UI::Composition::Visual visual{ nullptr };
    winrt::Windows::UI::Composition::CompositionScopedBatch batch{ nullptr };
    try
    {
        auto framework = element.try_as<FrameworkElement>();
        if (!framework || !winrt::Windows::UI::ViewManagement::UISettings().AnimationsEnabled())
        { direct(); return; }
        Hosting::ElementCompositionPreview::SetIsTranslationEnabled(framework, true);
        visual = Hosting::ElementCompositionPreview::GetElementVisual(framework);
        if (!visual) { direct(); return; }
        auto compositor = visual.Compositor();
        visual.StopAnimation(L"Opacity");
        visual.StopAnimation(L"Translation");
        if (!hidden)
        {
            element.Visibility(Visibility::Visible);
            visual.Opacity(0.0f);
            visual.Properties().InsertVector3(L"Translation", { 4.0f, 0, 0 });
        }
        auto easing = compositor.CreateCubicBezierEasingFunction({ 0.22f, 0.72f }, { 0.28f, 1.0f });
        batch = compositor.CreateScopedBatch(winrt::Windows::UI::Composition::CompositionBatchTypes::Animation);
        item->trayAnimating = true;
        std::weak_ptr<Item> weak = item;
        batch.Completed([weak, visual, element, hidden, generation](auto const&, auto const&)
        {
            auto current = weak.lock();
            if (!current || current->trayGeneration != generation) return;
            current->trayAnimating = false;
            try
            {
                visual.StopAnimation(L"Opacity");
                visual.StopAnimation(L"Translation");
                if (hidden) element.Visibility(Visibility::Collapsed);
                visual.Opacity(1.0f);
                visual.Properties().InsertVector3(L"Translation", { 0, 0, 0 });
            }
            catch (...) {}
        });
        auto fade = compositor.CreateScalarKeyFrameAnimation();
        fade.InsertKeyFrame(1.0f, hidden ? 0.0f : 1.0f, easing);
        fade.Duration(std::chrono::milliseconds(hidden ? 115 : 180));
        visual.StartAnimation(L"Opacity", fade);
        auto glide = compositor.CreateVector3KeyFrameAnimation();
        glide.InsertKeyFrame(1.0f, { hidden ? 4.0f : 0.0f, 0, 0 }, easing);
        glide.Duration(std::chrono::milliseconds(hidden ? 115 : 180));
        visual.StartAnimation(L"Translation", glide);
        batch.End();
    }
    catch (...)
    {
        // Never leave a part fully transparent or an open batch on Explorer's compositor.
        item->trayAnimating = false;
        try
        {
            if (batch && !batch.IsEnded()) batch.End();
            if (visual)
            {
                visual.StopAnimation(L"Opacity");
                visual.StopAnimation(L"Translation");
                visual.Opacity(1.0f);
                visual.Properties().InsertVector3(L"Translation", { 0, 0, 0 });
            }
        }
        catch (...) {}
        try { direct(); } catch (...) {}
    }
}

// Runs on the element's XAML UI thread. A single system brush uses the existing
// background rectangle, with no extra window, timer or image surface.
static void ApplyItem(std::shared_ptr<Item> const& item)
{
    try
    {
        auto element = item->element.get();
        if (!element) return;
        MonitorConfig config;
        { std::lock_guard lock(g_lock); config = ConfigForRoot(item->rootIdentity); }
        if (item->bit != 0)
        {
            ApplyTrayVisibility(item, element, (config.trayMask & item->bit) != 0);
            return;
        }
        bool customFill = config.hideBackground && item->backgroundFill &&
            (config.accentState == 2 || config.accentState == 3 || config.accentState == 4);
        if (item->backgroundFill)
        {
            if (auto rectangle = element.try_as<Shapes::Rectangle>())
            {
                auto current = rectangle.Fill();
                bool ours = item->appliedFill && current == item->appliedFill;
                if (customFill)
                {
                    if (!ours) item->originalFill = current;
                    uint32_t color = config.accentColor;
                    winrt::Windows::UI::Color tint{
                        255, static_cast<uint8_t>(color),
                        static_cast<uint8_t>(color >> 8), static_cast<uint8_t>(color >> 16) };
                    double opacity = static_cast<uint8_t>(color >> 24) / 255.0;
                    if (config.accentState == 3 || config.accentState == 4)
                    {
                        auto brush = item->appliedFill.try_as<Media::AcrylicBrush>();
                        bool created = !brush;
                        if (created)
                        {
                            brush = Media::AcrylicBrush();
                            brush.BackgroundSource(Media::AcrylicBackgroundSource::Backdrop);
                            item->appliedFill = brush;
                        }
                        if (created || item->appliedColor != color || item->appliedState != config.accentState || !ours)
                        {
                            auto fallback = tint;
                            if (config.accentState == 3)
                            {
                                // Keep Blur visibly softer when Windows replaces acrylic
                                // with its fallback color (battery saver or compositor policy).
                                fallback.R = static_cast<uint8_t>((tint.R * 55 + 170 * 45) / 100);
                                fallback.G = static_cast<uint8_t>((tint.G * 55 + 188 * 45) / 100);
                                fallback.B = static_cast<uint8_t>((tint.B * 55 + 208 * 45) / 100);
                            }
                            brush.TintColor(tint);
                            brush.FallbackColor(fallback);
                            brush.TintOpacity(config.accentState == 3 ? 0.12 : 0.65);
                            brush.Opacity(opacity);
                        }
                    }
                    else
                    {
                        auto brush = item->appliedFill.try_as<Media::SolidColorBrush>();
                        bool created = !brush;
                        if (created)
                        {
                            brush = Media::SolidColorBrush();
                            item->appliedFill = brush;
                        }
                        if (created || item->appliedColor != color || !ours)
                        {
                            brush.Color(tint);
                            brush.Opacity(opacity);
                        }
                    }
                    item->appliedColor = color;
                    item->appliedState = config.accentState;
                    if (current != item->appliedFill)
                    {
                        item->changingFill = true;
                        rectangle.Fill(item->appliedFill);
                        item->changingFill = false;
                    }
                }
                else if (ours)
                {
                    item->changingFill = true;
                    rectangle.Fill(item->originalFill);
                    item->changingFill = false;
                    item->appliedFill = nullptr;
                }
            }
        }
        double opacity = customFill ? 1.0 : config.hideBackground ? 0.0 : 1.0;
        if (element.Opacity() != opacity) element.Opacity(opacity);
    }
    catch (...) { item->changingFill = false; }
}

// Animate the icon panel after XAML layout. Explorer still owns its button
// position and running-state transitions.
static void ApplyHoverEffect(std::shared_ptr<PinnedItem> const& item, bool hovering)
{
    item->hovering = hovering;
    if (item->hoverUnavailable) return;
    auto panel = item->iconPanel.get();
    if (!panel) return;
    int mode;
    { std::lock_guard lock(g_lock); mode = g_hoverMode; }
    if (mode != 0 && !hovering && !item->hoverPrepared) return;
    try
    {
        if (mode != 0 && !winrt::Windows::UI::ViewManagement::UISettings().AnimationsEnabled()) mode = 0;
        if (mode != 0) Hosting::ElementCompositionPreview::SetIsTranslationEnabled(panel, true);
        auto visual = Hosting::ElementCompositionPreview::GetElementVisual(panel);
        if (!visual) return;
        if (mode == 0)
        {
            if (!item->hoverPrepared) return;
            try { visual.StopAnimation(L"Scale"); } catch (...) {}
            if (item->appliedHoverMode != 0)
            {
                try { visual.StopAnimation(L"Translation"); } catch (...) {}
            }
            visual.Scale(item->originalScale);
            visual.CenterPoint(item->originalCenter);
            item->hoverPrepared = false;
            item->appliedHoverMode = 0;
            return;
        }
        if (!item->hoverPrepared)
        {
            item->originalScale = visual.Scale();
            item->originalCenter = visual.CenterPoint();
            item->hoverPrepared = true;
        }
        float width = static_cast<float>(panel.ActualWidth());
        float height = static_cast<float>(panel.ActualHeight());
        visual.CenterPoint({ width / 2, height / 2, 0 });
        float scale = !hovering ? 1.0f : mode == 1 ? 1.24f : mode == 2 ? 1.11f : 1.18f;
        auto target = winrt::Windows::Foundation::Numerics::float3{
            item->originalScale.x * scale, item->originalScale.y * scale, item->originalScale.z };
        // Springs start from the current value and velocity, so moving quickly across
        // icons retargets smoothly instead of restarting a fixed-length curve.
        // Quick pop gets its bounce from low damping; leaving never overshoots.
        auto compositor = visual.Compositor();
        float damping = !hovering ? 1.0f : mode == 3 ? 0.45f : mode == 2 ? 0.7f : 0.78f;
        auto period = std::chrono::milliseconds(hovering ? 55 : 45);
        auto spring = [&](winrt::Windows::Foundation::Numerics::float3 value)
        {
            auto animation = compositor.CreateSpringVector3Animation();
            animation.FinalValue(value);
            animation.DampingRatio(damping);
            animation.Period(period);
            return animation;
        };
        visual.StartAnimation(L"Scale", spring(target));
        if (mode != 0 || item->appliedHoverMode != 0)
        {
            float rise = !hovering ? 0.0f : mode == 1 ? -4.0f : mode == 2 ? -9.0f : -4.0f;
            visual.StartAnimation(L"Translation", spring({ 0, rise, 0 }));
        }
        item->appliedHoverMode = mode;
    }
    catch (...)
    {
        item->hoverUnavailable = true; // An unfamiliar Explorer template keeps its native behavior.
    }
}

// Explorer/XAML owns the root's Offset for layout and native taskbar motion.
// Translation is a separate post-layout channel, so releasing our animation
// cannot snap the shell's Offset back after the reveal.
static void AnimateEntrance(std::shared_ptr<Item> const& item, int mode, int durationMs, uint64_t generation)
{
    ++g_entranceCalls;
    winrt::Windows::UI::Composition::Visual visual{ nullptr };
    winrt::Windows::UI::Composition::CompositionScopedBatch batch{ nullptr };
    bool moveStarted = false, fadeStarted = false;
    try
    {
        if (!winrt::Windows::UI::ViewManagement::UISettings().AnimationsEnabled()) return;
        auto element = item->element.get();
        if (!element) return;
        auto xamlRoot = element.XamlRoot();
        if (!xamlRoot) return;
        auto content = xamlRoot.Content();
        if (!content) return;
        bool move = mode == 1 || mode == 3;
        if (move) Hosting::ElementCompositionPreview::SetIsTranslationEnabled(content, true);
        visual = Hosting::ElementCompositionPreview::GetElementVisual(content);
        if (!visual) return;
        auto compositor = visual.Compositor();
        float baseOpacity = visual.Opacity();
        auto easing = compositor.CreateCubicBezierEasingFunction({ 0.18f, 0.72f }, { 0.24f, 1.0f });
        batch = compositor.CreateScopedBatch(winrt::Windows::UI::Composition::CompositionBatchTypes::Animation);
        bool fade = mode >= 1;
        batch.Completed([visual, key = item.get(), generation, move, fade](auto const&, auto const&)
        {
            ++g_entranceCompleted;
            bool current;
            {
                std::lock_guard lock(g_lock);
                auto found = g_entranceGeneration.find(key);
                current = found != g_entranceGeneration.end() && found->second == generation;
            }
            if (!current) return;
            try
            {
                if (move) visual.StopAnimation(L"Translation");
                if (fade) visual.StopAnimation(L"Opacity");
            }
            catch (...) {}
        });
        if (move)
        {
            auto motion = compositor.CreateVector3KeyFrameAnimation();
            motion.InsertKeyFrame(0.0f, { 0, mode == 3 ? 30.0f : 24.0f, 0 });
            motion.InsertKeyFrame(1.0f, { 0, 0, 0 }, easing);
            motion.Duration(std::chrono::milliseconds(durationMs));
            visual.StartAnimation(L"Translation", motion);
            moveStarted = true;
        }
        if (fade)
        {
            auto opacity = compositor.CreateScalarKeyFrameAnimation();
            opacity.InsertKeyFrame(0.0f, baseOpacity * (mode == 1 ? 0.45f : mode == 3 ? 0.20f : 0.0f));
            opacity.InsertKeyFrame(1.0f, baseOpacity, easing);
            opacity.Duration(std::chrono::milliseconds(durationMs));
            visual.StartAnimation(L"Opacity", opacity);
            fadeStarted = true;
        }
        batch.End();
        ++g_entranceStarted;
    }
    catch (...)
    {
        ++g_entranceErrors;
        // Never leave a half-started effect on Explorer's root visual.
        try { if (batch && !batch.IsEnded()) batch.End(); } catch (...) {}
        try
        {
            if (visual && moveStarted) visual.StopAnimation(L"Translation");
            if (visual && fadeStarted) visual.StopAnimation(L"Opacity");
        }
        catch (...) {} // An unfamiliar Explorer template keeps its native reveal.
    }
}

// The taskbar's RunningIndicatorStates group reports NoRunningIndicator for pinned apps with no
// running window. Unknown states stay visible so a Windows update cannot hide running apps by default.
static int StackForPosition(int position, uint64_t spans, int* anchor = nullptr, int* size = nullptr)
{
    for (int group = 0; group < 4; group++)
    {
        auto span = static_cast<int>((spans >> (group * 10)) & 0x3ff);
        int start = span & 31;
        int count = (span >> 5) & 31;
        if (count >= 2 && position >= start && position < start + count)
        {
            if (anchor) *anchor = start;
            if (size) *size = count;
            return group;
        }
    }
    return -1;
}

// GetAsyncKeyState reports physical buttons; with swapped mouse buttons the primary one is VK_RBUTTON.
static bool PrimaryButtonDown()
{
    return (GetAsyncKeyState(GetSystemMetrics(SM_SWAPBUTTON) ? VK_RBUTTON : VK_LBUTTON) & 0x8000) != 0;
}

static bool BeginStackDrag(std::shared_ptr<PinnedItem> const& current);
static void RememberStackTarget(std::shared_ptr<PinnedItem> const& current);
static bool FinishStackDrag(std::shared_ptr<PinnedItem> const& released);
static void ApplyPinnedCore(std::shared_ptr<PinnedItem> const& item);

// Runs from XAML state callbacks and dispatcher lambdas inside explorer.exe:
// a WinRT exception escaping here would surface as a failed HRESULT in Explorer.
static void ApplyPinned(std::shared_ptr<PinnedItem> const& item)
{
    try { ApplyPinnedCore(item); }
    catch (...) {}
}

static void ApplyPinnedCore(std::shared_ptr<PinnedItem> const& item)
{
    auto button = item->button.get();
    auto group = item->runningStates.get();
    if (!button || !group) return;
    auto state = group.CurrentState();
    if (!state) return;
    bool enabled;
    int keep;
    uint64_t spans;
    uint32_t identityMask;
    std::array<std::vector<std::wstring>, 4> identityGroups;
    std::array<uint32_t, 4> identityColors{};
    std::array<std::array<wchar_t, 4>, 4> identityGlyphs{};
    bool revealAll;
    bool collapseActive;
    bool pointerOnBar;
    int hoveredStack;
    void* hoveredParent;
    std::vector<std::shared_ptr<PinnedItem>> siblings;
    {
        std::lock_guard lock(g_lock);
        auto config = ConfigForRoot(item->rootIdentity);
        enabled = config.hidePinned;
        keep = config.keepPinned;
        spans = config.stackRanges;
        identityMask = config.identityMask;
        if (identityMask)
        {
            identityGroups = g_identityGroups;
            identityColors = g_identityColors;
            identityGlyphs = g_identityGlyphs;
        }
        revealAll = config.revealStacks;
        collapseActive = config.collapseStacks;
        pointerOnBar = config.pointerOnBar;
        hoveredStack = g_hoveredStack;
        hoveredParent = g_hoveredParent;
        if ((enabled && keep > 0) || spans || identityMask)
            for (auto const& other : g_pinnedItems)
                if (other->parentIdentity == item->parentIdentity) siblings.push_back(other);
    }
    bool pinnedOnly = state.Name() == L"NoRunningIndicator";
    int pinnedBefore = 0;
    int position = 0;
    bool positionFound = false;
    if (siblings.size())
    {
        if (auto parent = Media::VisualTreeHelper::GetParent(button))
        {
            int count = Media::VisualTreeHelper::GetChildrenCount(parent);
            for (int i = 0; i < count; i++)
            {
                auto child = Media::VisualTreeHelper::GetChild(parent, i).try_as<FrameworkElement>();
                if (!child) continue;
                if (child == button) { positionFound = true; break; }
                for (auto const& other : siblings)
                {
                    auto otherButton = other->button.get();
                    auto otherGroup = other->runningStates.get();
                    if (otherButton == child)
                    {
                        position++;
                        if (otherGroup && otherGroup.CurrentState() &&
                            otherGroup.CurrentState().Name() == L"NoRunningIndicator") pinnedBefore++;
                        break;
                    }
                }
            }
        }
    }
    int anchor = -1;
    int stackSize = 0;
    int stack = collapseActive && positionFound ? StackForPosition(position, spans, &anchor, &stackSize) : -1;
    bool identityStack = false;
    bool identityAnchor = false;
    if (collapseActive && identityMask && !item->appId.empty())
    {
        for (int slot = 0; slot < 4; slot++)
        {
            if ((identityMask & (1u << slot)) == 0) continue;
            auto const& members = identityGroups[slot];
            bool containsItem = false;
            for (auto const& id : members) if (_wcsicmp(id.c_str(), item->appId.c_str()) == 0) containsItem = true;
            if (!containsItem) continue;
            std::wstring firstPresent;
            int present = 0;
            bool ambiguous = false;
            for (auto const& id : members)
            {
                int matches = 0;
                for (auto const& sibling : siblings)
                    if (sibling->button.get() && _wcsicmp(sibling->appId.c_str(), id.c_str()) == 0) matches++;
                if (matches > 1) { ambiguous = true; break; }
                if (matches == 1)
                {
                    if (firstPresent.empty()) firstPresent = id;
                    present++;
                }
            }
            if (!ambiguous && present >= 2)
            {
                stack = slot;
                stackSize = present;
                identityStack = true;
                identityAnchor = _wcsicmp(firstPresent.c_str(), item->appId.c_str()) == 0;
            }
            break;
        }
    }
    item->stackIndex = stack;
    // Identity stacks open their compact folder popup on hover. Alt still
    // reveals native buttons for keyboard users and as a safe fallback.
    bool stackExpanded = revealAll || (!identityStack && pointerOnBar && stack >= 0 &&
        stack == hoveredStack && item->parentIdentity == hoveredParent);
    bool stackAnchor = stack >= 0 && (identityStack ? identityAnchor : position == anchor);
    // A stack anchor stays visible even when the on-demand pinned-app setting is enabled.
    bool hideOnDemand = enabled && pinnedOnly && pinnedBefore >= keep && !stackAnchor && !stackExpanded;
    bool hideInStack = stack >= 0 && !stackAnchor && (identityStack || pinnedOnly) && !stackExpanded;
    bool shouldHide = hideOnDemand || hideInStack;
    // The badge is part of the native icon panel, so it needs no separate window or timer.
    auto badge = item->stackBadge.get();
    if (badge && stackAnchor && item->folderTile != identityStack)
    {
        if (auto panel = item->iconPanel.get().try_as<winrt::Windows::UI::Xaml::Controls::Grid>())
        {
            uint32_t index = 0;
            if (panel.Children().IndexOf(badge, index)) panel.Children().RemoveAt(index);
        }
        badge = nullptr;
    }
    if (!badge && stackAnchor)
    {
        auto iconPanel = item->iconPanel.get();
        if (iconPanel)
        {
            if (auto grid = iconPanel.try_as<winrt::Windows::UI::Xaml::Controls::Grid>())
            {
                using namespace winrt::Windows::UI::Xaml::Controls;
                using namespace winrt::Windows::UI::Xaml::Media;
                badge = Border{};
                badge.Width(identityStack ? 34 : 15);
                badge.Height(identityStack ? 34 : 15);
                badge.CornerRadius(identityStack ? CornerRadius{ 9, 9, 9, 9 } : CornerRadius{ 8, 8, 8, 8 });
                badge.Background(SolidColorBrush{ winrt::Windows::UI::Color{ 220, 38, 55, 79 } });
                badge.BorderBrush(SolidColorBrush{ winrt::Windows::UI::Color{ 180, 196, 219, 249 } });
                badge.BorderThickness(Thickness{ 1, 1, 1, 1 });
                badge.HorizontalAlignment(identityStack ? HorizontalAlignment::Center : HorizontalAlignment::Right);
                badge.VerticalAlignment(identityStack ? VerticalAlignment::Center : VerticalAlignment::Top);
                badge.IsHitTestVisible(identityStack);
                if (identityStack)
                {
                    // The folder tile owns a click, so Explorer does not open
                    // the anchor app behind it. Right-click stays native.
                    std::weak_ptr<PinnedItem> weak = item;
                    badge.PointerEntered([weak](winrt::Windows::Foundation::IInspectable const&, Input::PointerRoutedEventArgs const& args)
                    {
                        // Keep Explorer's anchor-app thumbnail from covering the folder.
                        args.Handled(true);
                        auto current = weak.lock();
                        if (!current || current->stackIndex < 0) return;
                        if (PrimaryButtonDown())
                        {
                            RememberStackTarget(current);
                            std::lock_guard lock(g_lock);
                            if (g_stackDrag.active) return;
                        }
                        HWND receiver = nullptr, bar = nullptr;
                        {
                            std::lock_guard lock(g_lock);
                            receiver = g_hoverReceiver;
                            bar = OwnerForRoot(current->rootIdentity);
                        }
                        PostStackHover(receiver, bar, current->stackIndex, true);
                    });
                    badge.PointerMoved([weak](winrt::Windows::Foundation::IInspectable const&, Input::PointerRoutedEventArgs const& args)
                    {
                        // Win11 sometimes routes the first enter to the underlying task button.
                        // A move over the visible folder surface still opens its folder.
                        args.Handled(true);
                        auto current = weak.lock();
                        if (!current || current->stackIndex < 0) return;
                        if (PrimaryButtonDown())
                        {
                            bool dragging = false;
                            {
                                std::lock_guard lock(g_lock);
                                dragging = g_stackDrag.active;
                            }
                            if (!dragging) BeginStackDrag(current);
                            std::lock_guard lock(g_lock);
                            if (g_stackDrag.active) return;
                        }
                        HWND receiver = nullptr, bar = nullptr;
                        {
                            std::lock_guard lock(g_lock);
                            receiver = g_hoverReceiver;
                            bar = OwnerForRoot(current->rootIdentity);
                        }
                        PostStackHover(receiver, bar, current->stackIndex, true);
                    });
                    badge.PointerExited([weak](winrt::Windows::Foundation::IInspectable const&, Input::PointerRoutedEventArgs const& args)
                    {
                        ++g_folderExits;
                        args.Handled(true);
                        auto current = weak.lock();
                        if (!current || current->stackIndex < 0) return;
                        if (PrimaryButtonDown())
                        {
                            bool dragging = false;
                            {
                                std::lock_guard lock(g_lock);
                                dragging = g_stackDrag.active;
                            }
                            if (!dragging) BeginStackDrag(current);
                        }
                        HWND receiver = nullptr, bar = nullptr;
                        {
                            std::lock_guard lock(g_lock);
                            receiver = g_hoverReceiver;
                            bar = OwnerForRoot(current->rootIdentity);
                        }
                        PostStackHover(receiver, bar, current->stackIndex, false);
                    });
                    badge.PointerPressed([weak](winrt::Windows::Foundation::IInspectable const&, Input::PointerRoutedEventArgs const& args)
                    {
                        if (!PrimaryButtonDown()) return;
                        ++g_folderPresses;
                        args.Handled(true);
                        auto current = weak.lock();
                        if (!current || current->stackIndex < 0) return;
                        BeginStackDrag(current);
                        HWND receiver = nullptr, bar = nullptr;
                        {
                            std::lock_guard lock(g_lock);
                            receiver = g_hoverReceiver;
                            bar = OwnerForRoot(current->rootIdentity);
                        }
                        PostStackHover(receiver, bar, current->stackIndex, false);
                    });
                    badge.PointerReleased([weak](winrt::Windows::Foundation::IInspectable const&, Input::PointerRoutedEventArgs const& args)
                    {
                        ++g_folderReleases;
                        args.Handled(true);
                        auto current = weak.lock();
                        if (!current) return;
                        if (FinishStackDrag(current) || current->stackIndex < 0) return;
                        HWND receiver = nullptr, bar = nullptr;
                        {
                            std::lock_guard lock(g_lock);
                            receiver = g_hoverReceiver;
                            bar = OwnerForRoot(current->rootIdentity);
                        }
                        PostStackHover(receiver, bar, current->stackIndex, true, true);
                    });
                    auto canvas = Canvas{};
                    for (int glyph = 0; glyph < 4; glyph++)
                    {
                        auto cell = Border{};
                        cell.Width(12); cell.Height(12);
                        cell.CornerRadius(CornerRadius{ 3, 3, 3, 3 });
                        cell.Background(SolidColorBrush{ winrt::Windows::UI::Color{ 82, 255, 255, 255 } });
                        auto letter = TextBlock{};
                        letter.FontSize(8);
                        letter.HorizontalAlignment(HorizontalAlignment::Center);
                        letter.VerticalAlignment(VerticalAlignment::Center);
                        cell.Child(letter);
                        Canvas::SetLeft(cell, glyph % 2 ? 18 : 4);
                        Canvas::SetTop(cell, glyph / 2 ? 18 : 4);
                        canvas.Children().Append(cell);
                    }
                    badge.Child(canvas);
                }
                else
                {
                    auto count = TextBlock{};
                    count.FontSize(9);
                    count.Foreground(SolidColorBrush{ winrt::Windows::UI::Color{ 255, 255, 255, 255 } });
                    count.HorizontalAlignment(HorizontalAlignment::Center);
                    count.VerticalAlignment(VerticalAlignment::Center);
                    badge.Child(count);
                }
                grid.Children().Append(badge);
                item->stackBadge = make_weak(badge);
                item->folderTile = identityStack;
            }
        }
    }
    if (badge)
    {
        badge.Visibility(stackAnchor && (identityStack || !stackExpanded) ? Visibility::Visible : Visibility::Collapsed);
        if (stackAnchor && identityStack)
        {
            uint32_t color = identityColors[stack];
            winrt::Windows::UI::Color tint{ 255, static_cast<uint8_t>(color >> 16),
                static_cast<uint8_t>(color >> 8), static_cast<uint8_t>(color) };
            badge.Background(winrt::Windows::UI::Xaml::Media::SolidColorBrush{ tint });
            bool light = tint.R * 0.2126 + tint.G * 0.7152 + tint.B * 0.0722 > 143;
            auto foreground = winrt::Windows::UI::Xaml::Media::SolidColorBrush{ light
                ? winrt::Windows::UI::Color{ 255, 25, 39, 57 } : winrt::Windows::UI::Color{ 255, 255, 255, 255 } };
            auto canvas = badge.Child().as<winrt::Windows::UI::Xaml::Controls::Canvas>();
            for (int glyph = 0; glyph < 4; glyph++)
            {
                auto cell = canvas.Children().GetAt(glyph).as<winrt::Windows::UI::Xaml::Controls::Border>();
                auto letter = cell.Child().as<winrt::Windows::UI::Xaml::Controls::TextBlock>();
                wchar_t glyphText[2]{ identityGlyphs[stack][glyph], 0 };
                letter.Text(winrt::hstring(glyphText));
                letter.Foreground(foreground);
                cell.Visibility(glyph < stackSize ? Visibility::Visible : Visibility::Collapsed);
            }
        }
        else if (stackAnchor)
            badge.Child().as<winrt::Windows::UI::Xaml::Controls::TextBlock>().Text(winrt::to_hstring(stackSize));
    }
    if (shouldHide && button.Visibility() == Visibility::Visible)
    {
        ApplyHoverEffect(item, false);
        item->hiddenByUs = true;
        button.Visibility(Visibility::Collapsed);
    }
    else if (!shouldHide && item->hiddenByUs)
    {
        item->hiddenByUs = false;
        button.Visibility(Visibility::Visible);
    }
}

static void RefreshTracked(void* root = nullptr)
{
    std::vector<std::shared_ptr<Item>> items;
    std::vector<std::shared_ptr<PinnedItem>> pinned;
    {
        std::lock_guard lock(g_lock);
        for (auto const& item : g_items)
            if (!root || item->rootIdentity == root) items.push_back(item);
        for (auto const& item : g_pinnedItems)
            if (!root || item->rootIdentity == root) pinned.push_back(item);
    }
    for (auto const& item : items)
        item->queue.TryEnqueue([item] { ApplyItem(item); });
    for (auto const& item : pinned)
        item->queue.TryEnqueue([item] { ApplyPinned(item); });
}

static bool BeginStackDrag(std::shared_ptr<PinnedItem> const& current)
{
    if (!current || current->appId.empty() || !PrimaryButtonDown()) return false;
    POINT point{};
    if (!GetCursorPos(&point)) return false;
    HWND bar = nullptr;
    {
        std::lock_guard lock(g_lock);
        bar = OwnerForRoot(current->rootIdentity);
    }
    if (!bar) bar = OwnerFromElement(current->button.get());
    if (!bar)
    {
        auto match = [&](HWND candidate)
        {
            RECT bounds{};
            if (candidate && GetWindowRect(candidate, &bounds) && PtInRect(&bounds, point))
                bar = bar ? kAmbiguousOwner : candidate;
        };
        match(FindWindowW(L"Shell_TrayWnd", nullptr));
        HWND secondary = nullptr;
        while ((secondary = FindWindowExW(nullptr, secondary, L"Shell_SecondaryTrayWnd", nullptr)) != nullptr)
            match(secondary);
    }
    if (!bar || bar == kAmbiguousOwner) return false;
    {
        std::lock_guard lock(g_lock);
        g_stackDrag = StackDrag{ current->appId, bar, point, GetTickCount64(), L"", RECT{}, true };
        ++g_dragStarts;
        g_dragStartX = point.x;
        g_dragStartY = point.y;
        g_dragStartSourceFirst = static_cast<int>(current->appId[0]);
    }
    return true;
}

static void RememberStackTarget(std::shared_ptr<PinnedItem> const& current)
{
    if (!current || current->appId.empty() || !PrimaryButtonDown()) return;
    try
    {
        auto peer = winrt::Windows::UI::Xaml::Automation::Peers::FrameworkElementAutomationPeer::CreatePeerForElement(current->button.get());
        if (!peer) return;
        auto box = peer.GetBoundingRectangle();
        RECT targetBounds{ static_cast<LONG>(box.X), static_cast<LONG>(box.Y),
            static_cast<LONG>(box.X + box.Width), static_cast<LONG>(box.Y + box.Height) };
        POINT center{ (targetBounds.left + targetBounds.right) / 2,
            (targetBounds.top + targetBounds.bottom) / 2 };
        std::lock_guard lock(g_lock);
        if (g_stackDrag.active && _wcsicmp(g_stackDrag.sourceId.c_str(), current->appId.c_str()) != 0 &&
            IsWindow(g_stackDrag.bar) && MonitorFromPoint(center, MONITOR_DEFAULTTONULL) ==
            MonitorFromWindow(g_stackDrag.bar, MONITOR_DEFAULTTONEAREST))
        {
            g_stackDrag.lastTargetId = current->appId;
            g_stackDrag.lastTargetBounds = targetBounds;
            ++g_dragTargets;
        }
    }
    catch (...) {} // Explorer can rebuild a button while dragging.
}

// Observe Explorer's existing drag gesture without capturing the pointer or
// marking its XAML events handled. The drop is accepted only on another button
// in the same taskbar; no global mouse hook or idle timer is installed.
static bool FinishStackDrag(std::shared_ptr<PinnedItem> const& released)
{
    POINT point{};
    if (!GetCursorPos(&point)) return false;
    StackDrag drag;
    HWND receiver = nullptr;
    {
        std::lock_guard lock(g_lock);
        if (!g_stackDrag.active) return false;
        drag = g_stackDrag;
        g_stackDrag.active = false;
        receiver = g_hoverReceiver;
    }
    g_dragFinishStartX = drag.start.x;
    g_dragFinishStartY = drag.start.y;
    g_dragFinishSourceFirst = drag.sourceId.empty() ? 0 : static_cast<int>(drag.sourceId[0]);
    // Explorer's auto-hide HWND can remain offscreen while its XAML icon is
    // visually on the display. Compare monitors, then require a real icon hit.
    int dx = point.x - drag.start.x, dy = point.y - drag.start.y;
    bool moved = dx * dx + dy * dy >= 24 * 24;
    ++g_dragFinishes;
    if (!moved) return false;
    if (!IsWindow(drag.bar) || MonitorFromPoint(point, MONITOR_DEFAULTTONULL) !=
        MonitorFromWindow(drag.bar, MONITOR_DEFAULTTONEAREST) ||
        !receiver || !IsWindow(receiver) || GetTickCount64() - drag.started > 5000)
        return true;
    std::wstring target;
    if (!released->appId.empty() && _wcsicmp(released->appId.c_str(), drag.sourceId.c_str()) != 0)
    {
        try
        {
            auto button = released->button.get();
            if (button && button.Visibility() == Visibility::Visible)
            {
                auto peer = winrt::Windows::UI::Xaml::Automation::Peers::FrameworkElementAutomationPeer::CreatePeerForElement(button);
                if (peer)
                {
                    auto box = peer.GetBoundingRectangle();
                    if (box.Width > 0 && box.Height > 0 && point.x >= box.X && point.y >= box.Y &&
                        point.x < box.X + box.Width && point.y < box.Y + box.Height) target = released->appId;
                }
            }
        }
        catch (...) {} // Explorer can rebuild a button while dragging.
    }
    if (target.empty() && !drag.lastTargetId.empty())
    {
        auto const& box = drag.lastTargetBounds;
        if (box.right > box.left && box.bottom > box.top && point.x >= box.left - 80 && point.x < box.right + 80 &&
            point.y >= box.top - 30 && point.y < box.bottom + 30) target = drag.lastTargetId;
    }
    // The managed receiver gets one last bounded UIA hit test if needed.
    std::thread([receiver, bar = drag.bar, start = drag.start, point,
        source = std::move(drag.sourceId), target = std::move(target)]
    {
        ++g_dragThreadRuns;
        if (!IsWindow(receiver)) return;
        if (source.size() > 256 || target.size() > 256) return;
        if (!target.empty()) ++g_dragExplicitTargets;
        std::vector<uint8_t> payload(4 + 8 + 8 + 8 + 2 + source.size() * sizeof(wchar_t) + 2 + target.size() * sizeof(wchar_t));
        auto cursor = payload.data();
        uint32_t version = 3;
        uint64_t barValue = reinterpret_cast<uint64_t>(bar);
        int32_t startX = start.x, startY = start.y;
        int32_t x = point.x, y = point.y;
        uint16_t sourceLength = static_cast<uint16_t>(source.size());
        uint16_t targetLength = static_cast<uint16_t>(target.size());
        std::memcpy(cursor, &version, 4); cursor += 4;
        std::memcpy(cursor, &barValue, 8); cursor += 8;
        std::memcpy(cursor, &startX, 4); cursor += 4;
        std::memcpy(cursor, &startY, 4); cursor += 4;
        std::memcpy(cursor, &x, 4); cursor += 4;
        std::memcpy(cursor, &y, 4); cursor += 4;
        std::memcpy(cursor, &sourceLength, 2); cursor += 2;
        std::memcpy(cursor, source.data(), source.size() * sizeof(wchar_t)); cursor += source.size() * sizeof(wchar_t);
        std::memcpy(cursor, &targetLength, 2); cursor += 2;
        std::memcpy(cursor, target.data(), target.size() * sizeof(wchar_t));
        COPYDATASTRUCT data{ 0x57424431, static_cast<DWORD>(payload.size()), payload.data() }; // WBD1
        DWORD_PTR reply = 0;
        auto sent = SendMessageTimeoutW(receiver, WM_COPYDATA, 0, reinterpret_cast<LPARAM>(&data),
            SMTO_ABORTIFHUNG | SMTO_BLOCK, 300, &reply);
        if (sent) ++g_dragSendSucceeded;
        else g_dragSendError = static_cast<int>(GetLastError());
        if (reply) ++g_dragReplies;
    }).detach();
    ++g_dragPosts;
    return true;
}

// Copy the short AppId before leaving Explorer's XAML thread. The receiver
// enumerates windows only after a real wheel notch, never in the idle path.
static void PostWindowCycle(HWND receiver, HWND bar, std::wstring appId, int direction)
{
    if (!receiver || !bar || appId.empty() || appId.size() > 256 || !direction) return;
    std::thread([receiver, bar, appId = std::move(appId), direction]
    {
        if (!IsWindow(receiver) || !IsWindow(bar)) return;
        std::vector<uint8_t> payload(18 + appId.size() * sizeof(wchar_t));
        auto cursor = payload.data();
        uint32_t version = 1;
        uint64_t barValue = reinterpret_cast<uint64_t>(bar);
        int32_t step = direction > 0 ? 1 : -1;
        uint16_t length = static_cast<uint16_t>(appId.size());
        std::memcpy(cursor, &version, 4); cursor += 4;
        std::memcpy(cursor, &barValue, 8); cursor += 8;
        std::memcpy(cursor, &step, 4); cursor += 4;
        std::memcpy(cursor, &length, 2); cursor += 2;
        std::memcpy(cursor, appId.data(), appId.size() * sizeof(wchar_t));
        COPYDATASTRUCT data{ 0x57424331, static_cast<DWORD>(payload.size()), payload.data() }; // WBC1
        DWORD_PTR reply = 0;
        SendMessageTimeoutW(receiver, WM_COPYDATA, 0, reinterpret_cast<LPARAM>(&data),
            SMTO_ABORTIFHUNG | SMTO_BLOCK, 300, &reply);
    }).detach();
}

static LRESULT CALLBACK WndProc(HWND h, UINT msg, WPARAM w, LPARAM l)
{
    if (msg == WM_COPYDATA)
    {
        auto copy = reinterpret_cast<COPYDATASTRUCT const*>(l);
        if (!copy || !copy->lpData || copy->cbData < 8) return FALSE;
        if (copy->dwData == 0x57425331) // WBS1: four length-prefixed AppUserModel ID groups
        {
            if (copy->cbData > 16384) return FALSE;
            auto cursor = static_cast<uint8_t const*>(copy->lpData);
            auto end = cursor + copy->cbData;
            uint32_t version = 0, count = 0;
            std::memcpy(&version, cursor, 4); cursor += 4;
            std::memcpy(&count, cursor, 4); cursor += 4;
            if (version != 3 || count != 4) return FALSE;
            std::array<std::vector<std::wstring>, 4> parsed;
            std::array<uint32_t, 4> parsedColors{};
            std::array<std::array<wchar_t, 4>, 4> parsedGlyphs{};
            std::array<uint8_t, 4> parsedClickModes{};
            std::vector<std::wstring> seen;
            for (int slot = 0; slot < 4; slot++)
            {
                auto& group = parsed[slot];
                if (end - cursor < 15) return FALSE;
                uint16_t members = 0;
                std::memcpy(&members, cursor, 2); cursor += 2;
                if (members != 0 && (members < 2 || members > 12)) return FALSE;
                std::memcpy(&parsedColors[slot], cursor, 4); cursor += 4;
                std::memcpy(parsedGlyphs[slot].data(), cursor, 8); cursor += 8;
                parsedClickModes[slot] = *cursor++;
                if (parsedClickModes[slot] > 1) return FALSE;
                for (uint16_t i = 0; i < members; i++)
                {
                    if (end - cursor < 2) return FALSE;
                    uint16_t length = 0;
                    std::memcpy(&length, cursor, 2); cursor += 2;
                    if (length == 0 || length > 256 || end - cursor < length * sizeof(wchar_t)) return FALSE;
                    std::wstring id(length, L'\0');
                    std::memcpy(id.data(), cursor, length * sizeof(wchar_t));
                    cursor += length * sizeof(wchar_t);
                    if (id.find(L'\0') != std::wstring::npos) return FALSE;
                    for (auto const& existing : seen)
                        if (_wcsicmp(existing.c_str(), id.c_str()) == 0) return FALSE;
                    seen.push_back(id);
                    group.push_back(std::move(id));
                }
            }
            if (cursor != end) return FALSE;
            HWND receiver = nullptr, bar = nullptr;
            int leave = -1;
            {
                std::lock_guard lock(g_lock);
                g_identityGroups.swap(parsed);
                g_identityColors = parsedColors;
                g_identityGlyphs = parsedGlyphs;
                g_identityClickModes = parsedClickModes;
                if (g_hoveredStack >= 0)
                {
                    receiver = g_hoverReceiver;
                    bar = OwnerForRoot(g_hoveredRoot);
                    leave = g_hoveredStack;
                    g_hoveredStack = -1;
                    g_hoveredParent = nullptr;
                    g_hoveredRoot = nullptr;
                }
            }
            PostStackHover(receiver, bar, leave, false);
            RefreshTracked();
            return TRUE;
        }
        if (copy->dwData != 0x57424D36) return FALSE;
        auto bytes = static_cast<uint8_t const*>(copy->lpData);
        uint32_t version = 0, count = 0;
        std::memcpy(&version, bytes, 4);
        std::memcpy(&count, bytes + 4, 4);
        if (version != 2 || count > 8 || copy->cbData != 8 + count * sizeof(MonitorWireEntry)) return FALSE;
        std::vector<MonitorConfig> parsed;
        parsed.reserve(count);
        for (uint32_t i = 0; i < count; i++)
        {
            MonitorWireEntry entry{};
            std::memcpy(&entry, bytes + 8 + i * sizeof(entry), sizeof(entry));
            auto bar = reinterpret_cast<HWND>(static_cast<uintptr_t>(entry.taskbarHwnd));
            wchar_t name[64]{};
            if (!IsWindow(bar) || !GetClassNameW(bar, name, 64) ||
                (wcscmp(name, L"Shell_TrayWnd") && wcscmp(name, L"Shell_SecondaryTrayWnd")) ||
                (entry.identityMask & ~15u) != 0 || entry.accentState > 4 ||
                (entry.flags & ~31u) != 0 || (entry.trayMask & ~31u) != 0 ||
                entry.keepPinned > 10) return FALSE;
            for (auto const& existing : parsed) if (existing.taskbar == bar) return FALSE;
            MonitorConfig config;
            config.taskbar = bar;
            config.stackRanges = SanitizeSpans(entry.stackRanges);
            config.identityMask = entry.identityMask;
            config.trayMask = static_cast<int>(entry.trayMask);
            config.hideBackground = (entry.flags & 1) != 0;
            config.hidePinned = (entry.flags & 2) != 0;
            config.revealStacks = (entry.flags & 4) != 0;
            config.pointerOnBar = (entry.flags & 8) != 0;
            config.collapseStacks = (entry.flags & 16) != 0;
            config.keepPinned = static_cast<int>(entry.keepPinned);
            config.accentState = entry.accentState;
            config.accentColor = entry.accentColor;
            parsed.push_back(config);
        }
        HWND leaveReceiver = nullptr;
        HWND leaveTaskbar = nullptr;
        int leaveStack = -1;
        {
            std::lock_guard lock(g_lock);
            auto previous = ConfigForRoot(g_hoveredRoot);
            g_monitorConfigs.swap(parsed);
            if (g_hoveredStack >= 0)
            {
                auto effective = ConfigForRoot(g_hoveredRoot);
                if (count == 0 || !effective.pointerOnBar || !effective.collapseStacks ||
                    (!effective.stackRanges && !effective.identityMask) ||
                    effective.stackRanges != previous.stackRanges ||
                    effective.identityMask != previous.identityMask)
                {
                    leaveReceiver = g_hoverReceiver;
                    leaveTaskbar = OwnerForRoot(g_hoveredRoot);
                    leaveStack = g_hoveredStack;
                    g_hoveredStack = -1;
                    g_hoveredParent = nullptr;
                    g_hoveredRoot = nullptr;
                }
            }
        }
        PostStackHover(leaveReceiver, leaveTaskbar, leaveStack, false);
        RefreshTracked();
        return TRUE;
    }
    if (msg == WM_APP + 4)
    {
        auto receiver = reinterpret_cast<HWND>(w);
        receiver = IsWindow(receiver) ? receiver : nullptr;
        bool hadHover = false;
        {
            std::lock_guard lock(g_lock);
            if (g_hoverReceiver != receiver)
            {
                // Explorer outlives winBar during updates. A new receiver must
                // never inherit the previous process's hovered folder.
                hadHover = g_hoveredStack >= 0;
                g_hoveredStack = -1;
                g_hoveredParent = nullptr;
                g_hoveredRoot = nullptr;
            }
            g_hoverReceiver = receiver;
        }
        if (hadHover) RefreshTracked();
        return receiver ? 1 : 0;
    }
    if (msg == WM_APP + 6)
    {
        if (w > 4) return 0;
        {
            std::lock_guard lock(g_lock);
            g_accentState = static_cast<uint32_t>(w);
            g_accentColor = static_cast<uint32_t>(l);
        }
        RefreshTracked();
        return 1;
    }
    if (msg == WM_APP + 7)
    {
        if (w > 3) return 0;
        std::vector<std::shared_ptr<PinnedItem>> items;
        {
            std::lock_guard lock(g_lock);
            g_hoverMode = static_cast<int>(w);
            items = g_pinnedItems;
        }
        for (auto const& item : items)
            item->queue.TryEnqueue([item] { ApplyHoverEffect(item, item->hovering); });
        return 1;
    }
    if (msg == WM_APP + 8)
    {
        auto taskbar = reinterpret_cast<HWND>(w);
        int mode = static_cast<int>(l & 0xFF);
        int durationMs = static_cast<int>(l >> 8);
        if (mode < 1 || mode > 3 || durationMs < 80 || durationMs > 450 || !IsWindow(taskbar)) return 0;
        std::vector<std::pair<std::shared_ptr<Item>, uint64_t>> targets;
        std::unordered_set<void*> seen;
        bool singleTaskbar = !FindWindowExW(nullptr, nullptr, L"Shell_SecondaryTrayWnd", nullptr);
        {
            std::lock_guard lock(g_lock);
            for (auto const& item : g_items)
            {
                if (!item->backgroundFill) continue;
                auto knownOwner = OwnerForRoot(item->rootIdentity);
                if (knownOwner && knownOwner != taskbar) continue;
                void* identity = item->rootIdentity ? item->rootIdentity : item.get();
                if (!seen.insert(identity).second) continue;
                targets.emplace_back(item, ++g_entranceGeneration[item.get()]);
            }
        }
        for (auto const& [item, generation] : targets)
            item->queue.TryEnqueue([item, taskbar, singleTaskbar, mode, durationMs, generation]
            {
                auto element = item->element.get();
                if (!element) return;
                auto owner = OwnerFromElement(element);
                if (owner && owner != taskbar) return;
                if (!owner && !singleTaskbar) return;
                AnimateEntrance(item, mode, durationMs, generation);
            });
        return static_cast<LRESULT>(targets.size());
    }
    if (msg == WM_APP + 9)
    {
        std::lock_guard lock(g_lock);
        g_wheelCycle = w != 0;
        return 1;
    }
    if (msg == WM_APP + 10)
    {
        switch (w)
        {
        case 0: return g_entranceCalls.load();
        case 1: return g_entranceStarted.load();
        case 2: return g_entranceCompleted.load();
        case 3: return g_entranceErrors.load();
        default: return -1;
        }
    }
    if (msg == WM_APP + 11)
    {
        switch (w)
        {
        case 0: return g_folderPresses.load();
        case 1: return g_folderReleases.load();
        case 2: return g_dragStarts.load();
        case 3: return g_dragTargets.load();
        case 4: return g_dragFinishes.load();
        case 5: return g_dragPosts.load();
        case 6: return g_folderExits.load();
        case 7: return g_buttonPresses.load();
        case 8: return g_dragThreadRuns.load();
        case 9: return g_dragExplicitTargets.load();
        case 10: return g_dragSendSucceeded.load();
        case 11: return g_dragReplies.load();
        case 12: return g_dragSendError.load();
        case 13: return g_dragStartX.load();
        case 14: return g_dragStartY.load();
        case 15: return g_dragStartSourceFirst.load();
        case 16: return g_dragFinishStartX.load();
        case 17: return g_dragFinishStartY.load();
        case 18: return g_dragFinishSourceFirst.load();
        default: return -1;
        }
    }
    if (msg == WM_APP + 2 || msg == WM_APP + 3)
    {
        std::vector<std::shared_ptr<PinnedItem>> items;
        HWND leaveReceiver = nullptr;
        HWND leaveTaskbar = nullptr;
        int leaveStack = -1;
        {
            std::lock_guard lock(g_lock);
            if (msg == WM_APP + 2)
            {
                g_pinnedHidden = (w & 1) != 0;
                g_keepPinned = static_cast<int>(w >> 1);
                if (g_keepPinned > 10) g_keepPinned = 10;
            }
            else
            {
                auto previous = ConfigForRoot(g_hoveredRoot);
                uint64_t requested = static_cast<uint64_t>(w);
                uint64_t accepted = 0;
                bool occupied[32]{};
                for (int group = 0; group < 4; group++)
                {
                    auto span = static_cast<int>((requested >> (group * 10)) & 0x3ff);
                    int start = span & 31;
                    int count = (span >> 5) & 31;
                    if (count < 2 || start + count > 32) continue;
                    bool overlaps = false;
                    for (int i = start; i < start + count; i++) if (occupied[i]) overlaps = true;
                    if (overlaps) continue;
                    for (int i = start; i < start + count; i++) occupied[i] = true;
                    accepted |= static_cast<uint64_t>(span) << (group * 10);
                }
                bool collapseActive = (l & 4) != 0;
                g_stackSpans = accepted;
                g_identityMask = (static_cast<uint32_t>(l) >> 3) & 15u;
                g_stackRevealAll = (l & 1) != 0;
                g_stackCollapseActive = collapseActive;
                auto effective = ConfigForRoot(g_hoveredRoot);
                bool usesGlobal = true;
                auto owner = OwnerForRoot(g_hoveredRoot);
                for (auto const& config : g_monitorConfigs)
                    if (config.taskbar == owner) { usesGlobal = false; break; }
                if (g_hoveredStack >= 0 &&
                    (effective.stackRanges != previous.stackRanges ||
                     effective.identityMask != previous.identityMask ||
                     effective.collapseStacks != previous.collapseStacks ||
                     (usesGlobal && (l & 2) == 0)))
                {
                    leaveReceiver = g_hoverReceiver;
                    leaveTaskbar = OwnerForRoot(g_hoveredRoot);
                    leaveStack = g_hoveredStack;
                    g_hoveredStack = -1;
                    g_hoveredParent = nullptr;
                    g_hoveredRoot = nullptr;
                }
            }
            items = g_pinnedItems;
        }
        PostStackHover(leaveReceiver, leaveTaskbar, leaveStack, false);
        for (auto const& item : items)
            item->queue.TryEnqueue([item] { ApplyPinned(item); });
        return items.size();
    }
    if (msg != WM_APP && msg != WM_APP + 1) return DefWindowProcW(h, msg, w, l);
    std::vector<std::shared_ptr<Item>> items;
    {
        std::lock_guard lock(g_lock);
        if (msg == WM_APP) g_hidden = w != 0;
        else g_mask = static_cast<int>(w);
        for (auto const& item : g_items)
            if ((item->bit == 0) == (msg == WM_APP)) items.push_back(item);
    }
    for (auto const& item : items)
        item->queue.TryEnqueue([item] { ApplyItem(item); });
    return items.size();
}

static void CreateControlWindow()
{
    if (g_wnd) return;
    auto inst = reinterpret_cast<HINSTANCE>(&__ImageBase);
    WNDCLASSW wc{};
    wc.lpfnWndProc = WndProc;
    wc.hInstance = inst;
    wc.lpszClassName = L"TaskbarTweakerTap16";
    RegisterClassW(&wc);
    g_wnd = CreateWindowExW(0, wc.lpszClassName, nullptr, 0, 0, 0, 0, 0, HWND_MESSAGE, nullptr, inst, nullptr);
}

// Matches Taskbar.TaskbarBackground > Grid > Rectangle#BackgroundFill / #BackgroundStroke.
static bool InTaskbarBackground(DependencyObject e)
{
    for (int i = 0; i < 4 && e; i++)
    {
        e = Media::VisualTreeHelper::GetParent(e);
        if (e && get_class_name(e) == L"Taskbar.TaskbarBackground") return true;
    }
    return false;
}

struct Tap : implements<Tap, IObjectWithSite, IVisualTreeServiceCallback2, non_agile>
{
    com_ptr<IUnknown> site;
    com_ptr<IXamlDiagnostics> diag;

    void TrackPinned(VisualElement const& el)
    {
        com_ptr<::IInspectable> obj;
        if (FAILED(diag->GetIInspectableFromHandle(el.Handle, obj.put()))) return;
        FrameworkElement panel{ nullptr };
        if (FAILED(obj->QueryInterface(guid_of<FrameworkElement>(), put_abi(panel)))) return;
        FrameworkElement button{ nullptr };
        DependencyObject ancestor = panel;
        for (int i = 0; i < 6 && ancestor; i++)
        {
            ancestor = Media::VisualTreeHelper::GetParent(ancestor);
            if (ancestor && (get_class_name(ancestor) == L"Taskbar.TaskListButton" ||
                             get_class_name(ancestor) == L"Taskbar.TaskListLabeledButton"))
            {
                button = ancestor.try_as<FrameworkElement>();
                break;
            }
        }
        if (!button) return;
        for (auto const& group : VisualStateManager::GetVisualStateGroups(panel))
        {
            if (group.Name() != L"RunningIndicatorStates") continue;
            auto item = std::make_shared<PinnedItem>();
            item->handle = el.Handle;
            item->button = make_weak(button);
            item->iconPanel = make_weak(panel);
            item->runningStates = make_weak(group);
            item->parentIdentity = get_abi(Media::VisualTreeHelper::GetParent(button));
            item->queue = winrt::Windows::System::DispatcherQueue::GetForCurrentThread();
            item->rootIdentity = RootIdentity(button);
            try
            {
                auto peer = winrt::Windows::UI::Xaml::Automation::Peers::FrameworkElementAutomationPeer::CreatePeerForElement(button);
                if (peer)
                {
                    auto automationId = peer.GetAutomationId();
                    if (automationId.size() > 7 && wcsncmp(automationId.c_str(), L"Appid: ", 7) == 0)
                        item->appId.assign(automationId.c_str() + 7, automationId.size() - 7);
                }
            }
            catch (...) {} // Unknown Explorer templates remain ungrouped.
            auto owner = OwnerFromElement(button);
            {
                std::lock_guard lock(g_lock);
                for (auto const& existing : g_pinnedItems) if (existing->handle == item->handle) return;
                g_pinnedItems.push_back(item);
            }
            if (RememberOwner(item->rootIdentity, owner)) RefreshTracked(item->rootIdentity);
            std::weak_ptr<PinnedItem> weak = item;
            group.CurrentStateChanged([weak](IInspectable const&, VisualStateChangedEventArgs const&)
            {
                if (auto current = weak.lock()) ApplyPinned(current);
            });
            // Explorer may handle this routed event before ordinary subscribers.
            // Keep the drag origin even when a folder badge owns the press.
            button.AddHandler(UIElement::PointerPressedEvent(), winrt::box_value(Input::PointerEventHandler(
                [weak](IInspectable const&, Input::PointerRoutedEventArgs const&)
            {
                ++g_buttonPresses;
                BeginStackDrag(weak.lock());
            })), true);
            button.PointerReleased([weak](IInspectable const&, Input::PointerRoutedEventArgs const&)
            {
                if (auto current = weak.lock()) FinishStackDrag(current);
            });
            // TaskListButton may class-handle wheel input before ordinary event
            // subscriptions. AddHandler observes that routed event as well.
            button.AddHandler(UIElement::PointerWheelChangedEvent(), winrt::box_value(Input::PointerEventHandler(
                [weak](IInspectable const&, Input::PointerRoutedEventArgs const& args)
            {
                auto current = weak.lock();
                if (!current || current->appId.empty() || current->stackIndex >= 0) return;
                HWND receiver = nullptr, bar = nullptr;
                {
                    std::lock_guard lock(g_lock);
                    if (!g_wheelCycle) return;
                    receiver = g_hoverReceiver;
                    bar = OwnerForRoot(current->rootIdentity);
                }
                if (!receiver || !bar) return;
                int delta = 0;
                try
                {
                    auto properties = args.GetCurrentPoint(current->button.get()).Properties();
                    if (properties.IsHorizontalMouseWheel()) return;
                    delta = properties.MouseWheelDelta();
                }
                catch (...) { return; }
                if (!delta) return;
                current->wheelRemainder += delta;
                if (std::abs(current->wheelRemainder) < WHEEL_DELTA) return;
                int direction = current->wheelRemainder > 0 ? -1 : 1;
                current->wheelRemainder = 0;
                auto now = GetTickCount64();
                if (now - current->lastWheelMs < 120) return;
                current->lastWheelMs = now;
                args.Handled(true);
                PostWindowCycle(receiver, bar, current->appId, direction);
            })), true);
            button.PointerEntered([weak](IInspectable const&, Input::PointerRoutedEventArgs const&)
            {
                auto current = weak.lock();
                if (!current) return;
                RememberStackTarget(current);
                ApplyHoverEffect(current, true);
                if (PrimaryButtonDown())
                {
                    std::lock_guard lock(g_lock);
                    if (g_stackDrag.active) return;
                }
                if (current->stackIndex < 0) return;
                std::vector<std::shared_ptr<PinnedItem>> items;
                HWND receiver = nullptr;
                HWND previousReceiver = nullptr;
                HWND previousTaskbar = nullptr;
                HWND taskbar = nullptr;
                int previousStack = -1;
                {
                    std::lock_guard lock(g_lock);
                    if (g_hoveredStack == current->stackIndex && g_hoveredParent == current->parentIdentity) return;
                    if (g_hoveredStack >= 0)
                    {
                        previousStack = g_hoveredStack;
                        previousReceiver = g_hoverReceiver;
                        previousTaskbar = OwnerForRoot(g_hoveredRoot);
                    }
                    g_hoveredStack = current->stackIndex;
                    g_hoveredParent = current->parentIdentity;
                    g_hoveredRoot = current->rootIdentity;
                    receiver = g_hoverReceiver;
                    taskbar = OwnerForRoot(current->rootIdentity);
                    items = g_pinnedItems;
                }
                PostStackHover(previousReceiver, previousTaskbar, previousStack, false);
                PostStackHover(receiver, taskbar, current->stackIndex, true);
                for (auto const& other : items)
                    other->queue.TryEnqueue([other] { ApplyPinned(other); });
            });
            // Explorer may keep the pointer inside the same button while
            // winBar restarts, so no new PointerEntered event is generated.
            // Observe handled move events as a bounded fallback, only over a
            // configured folder icon and without suppressing Explorer's drag.
            button.AddHandler(UIElement::PointerMovedEvent(), winrt::box_value(Input::PointerEventHandler(
                [weak](IInspectable const&, Input::PointerRoutedEventArgs const&)
            {
                auto current = weak.lock();
                if (!current || current->stackIndex < 0) return;
                if (PrimaryButtonDown())
                {
                    std::lock_guard lock(g_lock);
                    if (g_stackDrag.active) return;
                }
                auto now = GetTickCount64();
                if (now - current->lastStackMoveMs < 80) return;
                current->lastStackMoveMs = now;
                HWND receiver = nullptr, bar = nullptr;
                {
                    std::lock_guard lock(g_lock);
                    receiver = g_hoverReceiver;
                    bar = OwnerForRoot(current->rootIdentity);
                }
                PostStackHover(receiver, bar, current->stackIndex, true);
            })), true);
            button.PointerExited([weak](IInspectable const&, Input::PointerRoutedEventArgs const&)
            {
                auto current = weak.lock();
                if (!current) return;
                ApplyHoverEffect(current, false);
                if (current->stackIndex < 0) return;
                HWND receiver = nullptr;
                HWND taskbar = nullptr;
                {
                    std::lock_guard lock(g_lock);
                    if (g_hoveredStack == current->stackIndex && g_hoveredParent == current->parentIdentity)
                    {
                        receiver = g_hoverReceiver;
                        taskbar = OwnerForRoot(current->rootIdentity);
                    }
                }
                PostStackHover(receiver, taskbar, current->stackIndex, false);
            });
            ApplyPinned(item);
            return;
        }
    }

    HRESULT __stdcall SetSite(IUnknown* s) noexcept override
    {
        site = nullptr;
        diag = nullptr;
        if (!s) return S_OK;
        site.copy_from(s);
        diag = site.try_as<IXamlDiagnostics>();
        auto tree = site.try_as<IVisualTreeService3>();
        if (!diag || !tree) return E_NOINTERFACE;
        CreateControlWindow();
        // AdviseVisualTreeChange walks the tree on the UI thread and waits for it; calling it here would deadlock.
        std::thread([tree, self = get_strong()] { tree->AdviseVisualTreeChange(self.get()); }).detach();
        return S_OK;
    }

    HRESULT __stdcall GetSite(REFIID iid, void** out) noexcept override
    {
        *out = nullptr;
        return site ? site->QueryInterface(iid, out) : E_FAIL;
    }

    HRESULT __stdcall OnVisualTreeChange(ParentChildRelation, VisualElement el, VisualMutationType type) noexcept override
    {
        try
        {
            if (type == Remove)
            {
                std::vector<std::shared_ptr<PinnedItem>> removed;
                std::vector<void*> affectedRoots;
                HWND leaveReceiver = nullptr;
                HWND leaveTaskbar = nullptr;
                int leaveStack = -1;
                {
                    std::lock_guard lock(g_lock);
                    std::erase_if(g_items, [&](std::shared_ptr<Item> const& it)
                    {
                        if (it->handle != el.Handle) return false;
                        affectedRoots.push_back(it->rootIdentity);
                        g_entranceGeneration.erase(it.get());
                        return true;
                    });
                    std::erase_if(g_pinnedItems, [&](auto const& it)
                    {
                        if (it->handle != el.Handle) return false;
                        removed.push_back(it);
                        affectedRoots.push_back(it->rootIdentity);
                        if (g_hoveredStack == it->stackIndex && g_hoveredParent == it->parentIdentity)
                        {
                            leaveReceiver = g_hoverReceiver;
                            leaveTaskbar = OwnerForRoot(g_hoveredRoot);
                            leaveStack = g_hoveredStack;
                            g_hoveredStack = -1;
                            g_hoveredParent = nullptr;
                            g_hoveredRoot = nullptr;
                        }
                        return true;
                    });
                    for (auto root : affectedRoots)
                    {
                        if (!root) continue;
                        bool stillTracked = false;
                        for (auto const& item : g_items)
                            if (item->rootIdentity == root) { stillTracked = true; break; }
                        if (!stillTracked)
                            for (auto const& item : g_pinnedItems)
                                if (item->rootIdentity == root) { stillTracked = true; break; }
                        if (!stillTracked)
                        {
                            g_rootOwners.erase(root);
                        }
                    }
                }
                PostStackHover(leaveReceiver, leaveTaskbar, leaveStack, false);
                for (auto const& item : removed)
                    if (item->hiddenByUs) if (auto button = item->button.get()) button.Visibility(Visibility::Visible);
                for (auto root : affectedRoots) RefreshTracked(root);
                return S_OK;
            }
            const wchar_t* name = el.Name ? el.Name : L"";
            const wchar_t* type = el.Type ? el.Type : L"";
            if (!wcscmp(name, L"IconPanel")) TrackPinned(el);
            int bit = -1;
            if (!wcscmp(name, L"BackgroundFill") || !wcscmp(name, L"BackgroundStroke")) bit = 0;
            else for (auto& p : kParts) if (!wcscmp(type, p.type) && !wcscmp(name, p.name)) bit = p.bit;
            if (bit < 0) return S_OK;

            com_ptr<::IInspectable> obj;
            if (FAILED(diag->GetIInspectableFromHandle(el.Handle, obj.put()))) return S_OK;
            UIElement e{ nullptr };
            if (FAILED(obj->QueryInterface(guid_of<UIElement>(), put_abi(e))) || (bit == 0 && !InTaskbarBackground(e))) return S_OK;

            void* root = RootIdentity(e);
            auto owner = OwnerFromElement(e);
            auto item = std::make_shared<Item>();
            item->handle = el.Handle;
            item->element = make_weak(e);
            item->queue = winrt::Windows::System::DispatcherQueue::GetForCurrentThread();
            item->bit = bit;
            item->rootIdentity = root;
            item->backgroundFill = bit == 0 && !wcscmp(name, L"BackgroundFill");
            if (item->backgroundFill)
            {
                if (auto rectangle = e.try_as<Shapes::Rectangle>())
                {
                    item->originalFill = rectangle.Fill();
                    rectangle.RegisterPropertyChangedCallback(Shapes::Shape::FillProperty(),
                        [item](DependencyObject const&, DependencyProperty const&)
                    {
                        if (!item->changingFill) ApplyItem(item);
                    });
                }
                else item->backgroundFill = false;
            }

            // Explorer resets opacity/visibility on theme or state changes; force it back while hidden.
            e.RegisterPropertyChangedCallback(bit == 0 ? UIElement::OpacityProperty() : UIElement::VisibilityProperty(),
                [item](DependencyObject const&, DependencyProperty const&)
            {
                bool hidden;
                { std::lock_guard lock(g_lock); hidden = IsHidden(item->bit, item->rootIdentity); }
                if (hidden) ApplyItem(item);
            });

            bool hidden;
            {
                std::lock_guard lock(g_lock);
                g_items.push_back(item);
            }
            if (RememberOwner(root, owner)) RefreshTracked(root);
            { std::lock_guard lock(g_lock); hidden = IsHidden(bit, root); }
            // Tray parts are only touched when hidden, so explorer's own visibility stays as is otherwise.
            if (bit == 0 || hidden) ApplyItem(item);
        }
        catch (...) {}
        return S_OK;
    }

    HRESULT __stdcall OnElementStateChanged(InstanceHandle, VisualElementState, LPCWSTR) noexcept override { return S_OK; }
};

struct Factory : implements<Factory, IClassFactory>
{
    HRESULT __stdcall CreateInstance(IUnknown* outer, REFIID iid, void** out) noexcept override
    {
        *out = nullptr;
        if (outer) return CLASS_E_NOAGGREGATION;
        try { return make_self<Tap>()->QueryInterface(iid, out); }
        catch (...) { return to_hresult(); }
    }

    HRESULT __stdcall LockServer(BOOL) noexcept override { return S_OK; }
};

STDAPI DllGetClassObject(REFCLSID clsid, REFIID iid, LPVOID* out)
{
    *out = nullptr;
    if (clsid != CLSID_Tap) return CLASS_E_CLASSNOTAVAILABLE;
    try { return make_self<Factory>()->QueryInterface(iid, out); }
    catch (...) { return to_hresult(); }
}

// Stay loaded: XAML holds callbacks into this DLL until explorer exits.
STDAPI DllCanUnloadNow() { return S_FALSE; }
