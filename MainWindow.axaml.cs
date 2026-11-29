using System.Text.Json;
using System.Text.Json.Nodes;
using Avalonia;
using Avalonia.Animation;
using Avalonia.Animation.Easings;
using Avalonia.Controls;
using Avalonia.Input;
using Avalonia.Interactivity;
using Avalonia.Layout;
using Avalonia.Media;
using Avalonia.Media.Imaging;
using Avalonia.Media.Transformation;
using Avalonia.Platform.Storage;
using Avalonia.Styling;
using Avalonia.Threading;
using FluentAvalonia.UI.Windowing;
using Wch.Services;

namespace Wch;

public sealed partial class MainWindow : AppWindow
{
    // Shared Emil Kowalski / better-motion curves (zero ease-in anywhere!)
    private static readonly SplineEasing EaseOutStrong = new(0.23, 1.0, 0.32, 1.0);
    private static readonly SplineEasing EaseInOutStrong = new(0.77, 0.0, 0.175, 1.0);

    private readonly bool _osAnimEnabled = Win32Cursor.IsOsAnimationEnabled();
    private bool _animPaused;
    private bool _suppress = true;

    private CursorState _state = new();
    private List<CursorScheme> _schemes = [];
    private string[] _slotPaths = new string[17];
    private readonly List<SkinCatalogItem> _catalog = SkinsHub.BuildCatalog();

    private string? _labPath;
    private CursorInspection? _labInfo;

    private readonly ChrdEngine _chrd;
    private readonly ChrdSelfTestReport _initChrdReport;
    private readonly GeminiAgentService _gemini = new();
    private bool _isGeminiBusy;
    private bool _isExplorerRestarting;

    private readonly WriteableBitmap _wbArrow = Win32Cursor.CreateBitmap(76);
    private readonly WriteableBitmap _wbBusy = Win32Cursor.CreateBitmap(76);
    private readonly WriteableBitmap _wbSlot = Win32Cursor.CreateBitmap(118);
    private readonly WriteableBitmap _wbLab = Win32Cursor.CreateBitmap(132);
    private readonly WriteableBitmap _wbChrd = Win32Cursor.CreateBitmap(148);

    private readonly DispatcherTimer _animTimer;
    private int _tick;
    private int _toastTicks;
    private int _activePage;
    private bool _isDownloading;
    private int _backdropMode; // 0 = Mica, 1 = Acrylic
    private int _themeMode;    // 0 = System, 1 = Dark, 2 = Light

    private readonly Button[] _navBtns;
    private readonly Control[] _pages;
    private static readonly int[] ChrdSizes = [0, 32, 48, 64, 96, 128];

    public MainWindow()
    {
        InitializeComponent();

        // Native FluentAvalonia WinUI 3 TitleBar integration (Windows 11 Snap Layouts + DWM Mica)
        TitleBar.ExtendsContentIntoTitleBar = true;
        TitleBar.TitleBarHitTestType = TitleBarHitTestType.Complex;
        TitleBar.Height = 46;

        _navBtns = [Nav0, Nav1, Nav2, Nav3, Nav4, Nav5, Nav6];
        _pages = [Page0, Page1, Page2, Page3, Page4, Page5, Page6];

        ImgLiveArrow.Source = _wbArrow;
        ImgLiveBusy.Source = _wbBusy;
        ImgSlotPreview.Source = _wbSlot;
        ImgLabPreview.Source = _wbLab;
        ImgChrdPreview.Source = _wbChrd;

        // Initial Toast hidden state (never scale(0) — enters from scale(0.96) + 12px translateY!)
        ToastBanner.RenderTransform = TransformOperations.Parse("translateY(12px) scale(0.96)");

        _initChrdReport = ChrdEngine.RunSelfTest(new ChrdConfig(0, ChrdSpeedTier.NativeVSync, 0, false));
        _chrd = new ChrdEngine(_initChrdReport.MonitorHz);

        _themeMode = Program.InitialTheme switch { "dark" => 1, "light" => 2, _ => 0 };
        SyncThemeButtonVisual();

        PopulateRoles();
        RefreshFromSystem();
        PopulateChrdInit();
        RebuildSkinCards();
        LoadInitialLabFile();
        InitGeminiAgent();
        ApplyLanguage();

        int initPage = Program.InitialPage switch
        {
            "effects" or "1" => 1,
            "schemes" or "2" => 2,
            "skins" or "cross" or "3" => 3,
            "lab" or "4" => 4,
            "chrd" or "5" => 5,
            "gemini" or "agent" or "ai" or "6" => 6,
            _ => 0
        };
        // better-motion: skip state animations on first render!
        SwitchPage(initPage, isInitial: true);

        // Attach interruptible NavPill travel transition AFTER initial placement
        if (_osAnimEnabled)
        {
            NavPill.Transitions = new Transitions
            {
                new TransformOperationsTransition
                {
                    Property = RenderTransformProperty,
                    Duration = TimeSpan.FromMilliseconds(240),
                    Easing = EaseInOutStrong
                }
            };
        }

        _animTimer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(45) };
        _animTimer.Tick += OnAnimTick;
        _animTimer.Start();

        if (Program.AutoCloseMs is int ms)
        {
            var closeTimer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(ms) };
            closeTimer.Tick += (_, _) => { closeTimer.Stop(); Close(); };
            closeTimer.Start();
        }

        Closing += (_, _) =>
        {
            _animTimer.Stop();
            _chrd.Dispose();
        };
    }

    private void SyncThemeButtonVisual()
    {
        TxtTheme.Text = _themeMode switch { 1 => "Dark", 2 => "Light", _ => "System" };
        IconTheme.Glyph = _themeMode switch { 1 => "\uE708", 2 => "\uE706", _ => "\uE793" };
    }

    private void PopulateRoles()
    {
        CmbSlotRole.Items.Clear();
        foreach (var r in Win32Cursor.Roles)
            CmbSlotRole.Items.Add($"{r.Index + 1:D2}. {r.DisplayName} ({r.RegName})");
        CmbSlotRole.SelectedIndex = 0;
    }

    private void PopulateChrdInit()
    {
        TxtChrdBadge.Text = $"Idle · {_initChrdReport.MonitorHz:F0} Hz";
        TxtChrdHead.Text = $"DWM VSync: {_initChrdReport.MonitorHz:F1} Hz ({1000.0 / Math.Max(1.0, _initChrdReport.MonitorHz):F2} ms) · {_initChrdReport.CursorSize}px";
        TxtChrdDetails.Text = _initChrdReport.FormatSummary();
    }

    private void LoadInitialLabFile()
    {
        var raw = _slotPaths.Length > 3 ? _slotPaths[3] : "";
        var path = string.IsNullOrWhiteSpace(raw)
            ? @"C:\Windows\Cursors\aero_busy.ani"
            : Environment.ExpandEnvironmentVariables(raw);
        if (File.Exists(path)) LoadLabFile(path);
    }

    private void RefreshFromSystem()
    {
        _suppress = true;
        _state = Win32Cursor.ReadState();
        _schemes = Win32Cursor.ListSchemes();
        _slotPaths = Win32Cursor.GetSlotPaths();

        TitleSchemeText.Text = _state.ActiveScheme;
        double mult = Win32Cursor.MouseSpeedMultiplier(_state.MouseSpeed);
        TxtLiveSummary.Text = $"{_state.CursorBaseSize}px · {_state.MouseSpeed}/20 ({mult:F2}×)";

        SlSize.Value = _state.CursorBaseSize;
        ValSize.Text = $"{_state.CursorBaseSize} px";
        SlSpeed.Value = _state.MouseSpeed;
        ValSpeed.Text = $"{_state.MouseSpeed}/20 · {mult:F2}×";
        ChkAccel.IsChecked = _state.EnhancePrecision;
        CmbCurve.SelectedIndex = (int)_state.CurvePreset;
        CurveGraph.Preset = _state.CurvePreset;
        CurveGraph.EnhanceOn = _state.EnhancePrecision;

        SlHoverMs.Value = _state.HoverTimeMs;
        ValHoverMs.Text = $"{_state.HoverTimeMs} ms";
        SlHoverBox.Value = _state.HoverWidth;
        ValHoverBox.Text = $"{_state.HoverWidth} × {_state.HoverHeight} px";

        SlDblMs.Value = _state.DoubleClickMs;
        ValDblMs.Text = $"{_state.DoubleClickMs} ms";
        SlDblBox.Value = _state.DoubleClickWidth;
        ValDblBox.Text = $"{_state.DoubleClickWidth} × {_state.DoubleClickHeight} px";

        ChkShadow.IsChecked = _state.CursorShadow;
        ChkSonar.IsChecked = _state.MouseSonar;
        ChkVanish.IsChecked = _state.MouseVanish;
        ChkSnap.IsChecked = _state.SnapToDefault;
        ChkContact.IsChecked = _state.ContactViz;
        ChkGesture.IsChecked = _state.GestureViz;
        SlTrails.Value = _state.MouseTrails;
        ValTrails.Text = _state.MouseTrails < 2 ? "Off" : $"{_state.MouseTrails} trails";

        ChkXTrack.IsChecked = _state.XMouseTracking;
        ChkXRaise.IsChecked = _state.XMouseAutoRaise;
        SlXDelay.Value = _state.XMouseDelayMs;
        ValXDelay.Text = $"{_state.XMouseDelayMs} ms";

        ChkClickLock.IsChecked = _state.ClickLock;
        SlClickLock.Value = _state.ClickLockMs;
        ValClickLock.Text = $"{_state.ClickLockMs} ms";

        SlScrollV.Value = _state.WheelScrollLines;
        ValScrollV.Text = $"{_state.WheelScrollLines} lines";
        SlScrollH.Value = _state.WheelScrollChars;
        ValScrollH.Text = $"{_state.WheelScrollChars} chars";

        CmbSchemes.Items.Clear();
        int selIdx = 0;
        for (int i = 0; i < _schemes.Count; i++)
        {
            var sc = _schemes[i];
            CmbSchemes.Items.Add(sc.IsUser ? $"{sc.Name} [User]" : sc.Name);
            if (sc.Name.Equals(_state.ActiveScheme, StringComparison.OrdinalIgnoreCase)) selIdx = i;
        }
        if (_schemes.Count > 0) CmbSchemes.SelectedIndex = selIdx;

        UpdateSlotReadout();
        _suppress = false;
    }

    private void UpdateSlotReadout()
    {
        int idx = Math.Clamp(CmbSlotRole.SelectedIndex, 0, 16);
        var path = _slotPaths[idx];
        TxtSlotPath.Text = string.IsNullOrWhiteSpace(path) ? "(Windows Default)" : path;
        TxtSlotName.Text = Win32Cursor.Roles[idx].DisplayName;
    }

    /// Interruptible asymmetric toast (enter: 240ms ease-out from scale(0.96) + 12px; exit: 150ms to scale(0.98) + 8px).
    private void ShowToast(string msg)
    {
        TxtToast.Text = msg;
        if (_osAnimEnabled)
        {
            ToastBanner.Transitions = new Transitions
            {
                new DoubleTransition { Property = OpacityProperty, Duration = TimeSpan.FromMilliseconds(220), Easing = EaseOutStrong },
                new TransformOperationsTransition { Property = RenderTransformProperty, Duration = TimeSpan.FromMilliseconds(240), Easing = EaseOutStrong }
            };
            ToastBanner.RenderTransform = TransformOperations.Parse("translateY(0px) scale(1)");
        }
        else
        {
            ToastBanner.Transitions = new Transitions
            {
                new DoubleTransition { Property = OpacityProperty, Duration = TimeSpan.FromMilliseconds(140), Easing = EaseOutStrong }
            };
            ToastBanner.RenderTransform = TransformOperations.Parse("translateY(0px) scale(1)");
        }
        ToastBanner.Opacity = 1;
        _toastTicks = 50;
    }

    private void HideToast()
    {
        if (_osAnimEnabled)
        {
            ToastBanner.Transitions = new Transitions
            {
                new DoubleTransition { Property = OpacityProperty, Duration = TimeSpan.FromMilliseconds(150), Easing = EaseOutStrong },
                new TransformOperationsTransition { Property = RenderTransformProperty, Duration = TimeSpan.FromMilliseconds(150), Easing = EaseOutStrong }
            };
            ToastBanner.RenderTransform = TransformOperations.Parse("translateY(8px) scale(0.98)");
        }
        ToastBanner.Opacity = 0;
    }

    private void SwitchPage(int idx, bool isInitial = false)
    {
        _activePage = Math.Clamp(idx, 0, _pages.Length - 1);
        NavPill.RenderTransform = TransformOperations.Parse($"translateY({_activePage * 42}px)");

        for (int i = 0; i < _pages.Length; i++)
        {
            bool show = i == _activePage;
            _pages[i].IsVisible = show;
            _navBtns[i].Classes.Set("active", show);

            if (show && !isInitial)
            {
                // better-motion: fast <=160ms subtle 8px ease-out entrance for frequent tab switches
                var page = _pages[i];
                page.Transitions = null;
                page.Opacity = 0;
                page.RenderTransform = _osAnimEnabled
                    ? TransformOperations.Parse("translateY(8px)")
                    : TransformOperations.Parse("translateY(0px)");

                Dispatcher.UIThread.Post(() =>
                {
                    page.Transitions = new Transitions
                    {
                        new DoubleTransition { Property = OpacityProperty, Duration = TimeSpan.FromMilliseconds(150), Easing = EaseOutStrong },
                        new TransformOperationsTransition { Property = RenderTransformProperty, Duration = TimeSpan.FromMilliseconds(160), Easing = EaseOutStrong }
                    };
                    page.Opacity = 1;
                    page.RenderTransform = TransformOperations.Parse("translateY(0px)");
                }, DispatcherPriority.Render);
            }
            else if (show)
            {
                _pages[i].Opacity = 1;
                _pages[i].RenderTransform = TransformOperations.Parse("translateY(0px)");
            }
        }
    }

    private void OnAnimTick(object? sender, EventArgs e)
    {
        _tick++;
        if (_toastTicks > 0 && --_toastTicks == 0) HideToast();

        bool runMotion = !_animPaused && _osAnimEnabled;
        if (_tick == 1 || (_tick % 24 == 0 && runMotion))
        {
            Win32Cursor.RenderCursorPreviewToBitmap(_wbArrow, _slotPaths[0], 32512, 0);
            ImgLiveArrow.InvalidateVisual();
        }
        if (_tick == 1 || runMotion)
        {
            uint step = runMotion ? (uint)(_tick % 48) : 6u;
            Win32Cursor.RenderCursorPreviewToBitmap(_wbBusy, _slotPaths[3], 32514, step);
            ImgLiveBusy.InvalidateVisual();
        }

        if (_activePage == 0 && (_tick == 1 || runMotion))
        {
            CurveGraph.Phase = runMotion ? (_tick % 80) / 80.0 : 0.25;
            CurveGraph.InvalidateVisual();
        }
        else if (_activePage == 2 && (_tick == 1 || runMotion))
        {
            int idx = Math.Clamp(CmbSlotRole.SelectedIndex, 0, 16);
            Win32Cursor.RenderCursorPreviewToBitmap(_wbSlot, _slotPaths[idx], Win32Cursor.Roles[idx].OcrId, runMotion ? (uint)(_tick % 48) : 0u);
            ImgSlotPreview.InvalidateVisual();
        }
        else if (_activePage == 4 && _labPath is not null && (_tick == 1 || runMotion))
        {
            uint fc = Math.Max(1u, _labInfo?.FrameCount ?? 1u);
            Win32Cursor.RenderCursorPreviewToBitmap(_wbLab, _labPath, 32514, runMotion ? (uint)(_tick % (int)fc) : 0u);
            ImgLabPreview.InvalidateVisual();
        }
        else if (_activePage == 5)
        {
            if (_tick == 1 || runMotion)
            {
                var role = CmbChrdMode.SelectedIndex switch
                {
                    1 => ChrdRole.Working,
                    3 => ChrdRole.Link,
                    4 => ChrdRole.Help,
                    _ => ChrdRole.Busy
                };
                ChrdEngine.RenderPreviewToBitmap(_wbChrd, role, runMotion ? (_tick % 32) / 32.0 : 0.22, ChkChrdOutline.IsChecked == true);
                ImgChrdPreview.InvalidateVisual();
            }

            if (_chrd.IsRunning && _tick % 12 == 0)
            {
                var snap = _chrd.GetSnapshot();
                TxtChrdBadge.Text = $"Active · {snap.EffectiveHz:F0} Hz";
                TxtChrdHead.Text = $"Active: {snap.EffectiveHz:F1} Hz · {snap.TotalHandles} handles · {snap.FramesPushed} frames";
            }
        }
    }

    // ---------------- TitleBar & Nav ----------------
    private void OnNavClick(object? sender, RoutedEventArgs e)
    {
        if (sender is Button b && int.TryParse(b.Tag?.ToString(), out int idx)) SwitchPage(idx);
    }

    private void OnTogglePauseAnim(object? sender, RoutedEventArgs e)
    {
        _animPaused = !_animPaused;
        IconPauseAnim.Glyph = _animPaused ? "\uE768" : "\uE769";
        LiveDot.Opacity = _animPaused ? 0.35 : 1.0;
    }

    private void OnCycleBackdrop(object? sender, RoutedEventArgs e)
    {
        _backdropMode = (_backdropMode + 1) % 2;
        TransparencyLevelHint = _backdropMode == 0
            ? [WindowTransparencyLevel.Mica, WindowTransparencyLevel.AcrylicBlur, WindowTransparencyLevel.None]
            : [WindowTransparencyLevel.AcrylicBlur, WindowTransparencyLevel.Mica, WindowTransparencyLevel.None];
        TxtBackdrop.Text = _backdropMode == 0 ? "Mica" : "Acrylic";
        ShowToast($"Backdrop → {TxtBackdrop.Text}");
    }

    /// better-motion: suppress color transitions across the tree during theme swap so surfaces snap cleanly without smearing!
    private void OnCycleTheme(object? sender, RoutedEventArgs e)
    {
        _themeMode = (_themeMode + 1) % 3;
        Classes.Add("no-transitions");
        if (Application.Current is not null)
        {
            Application.Current.RequestedThemeVariant = _themeMode switch
            {
                1 => ThemeVariant.Dark,
                2 => ThemeVariant.Light,
                _ => ThemeVariant.Default
            };
        }
        SyncThemeButtonVisual();
        Dispatcher.UIThread.Post(() => Classes.Remove("no-transitions"), DispatcherPriority.Background);
        ShowToast($"Theme → {TxtTheme.Text}");
    }

    private void OnToggleLanguage(object? sender, RoutedEventArgs e)
    {
        AppStrings.ToggleLang();
        ApplyLanguage();
        if (!_gemini.HasConversation && GeminiChatFeed.Children.Count <= 1)
            ResetGeminiFeedWithWelcome();
        ShowToast(AppStrings.T("Language → English", "Ngôn ngữ → Tiếng Việt"));
    }

    private void ApplyLanguage()
    {
        TxtLang.Text = AppStrings.IsVi ? "VI" : "EN";

        TxtNav0.Text = AppStrings.T("Pointer", "Con trỏ");
        TxtNav1.Text = AppStrings.T("Effects", "Hiệu ứng");
        TxtNav2.Text = AppStrings.T("Schemes", "Bộ con trỏ");
        TxtNav3.Text = AppStrings.T("Skins", "Kho Skin");
        TxtNav4.Text = AppStrings.T("Lab", "Soi .cur/.ani");
        TxtNav5.Text = "CHRD 144Hz+";
        TxtNav6.Text = "Gemini Agent";

        TxtQuickReload.Text = AppStrings.T("Reload", "Tải lại");
        BtnQuickReset.Content = AppStrings.T("Reset", "Mặc định");
        TxtQuickExplorer.Text = AppStrings.T("Restart Explorer", "Khởi động lại Explorer");

        TxtApplyTitle.Text = AppStrings.T("Apply Changes & System", "Áp dụng thay đổi & Hệ thống");
        TxtApplyDesc.Text = AppStrings.T(
            "Restart Explorer for instant shell refresh, or reboot Windows for full kernel/DWM apply.",
            "Khởi động lại Explorer để làm mới thanh tác vụ/shell tức thì, hoặc khởi động lại máy để áp dụng toàn hệ thống.");
        TxtRestartExplorerBtn.Text = AppStrings.T("Restart Explorer", "Khởi động lại Explorer");
        TxtRestartPcBtn.Text = AppStrings.T("Restart PC...", "Khởi động lại máy...");
        BtnCancelReboot.Content = AppStrings.T("Cancel Reboot", "Huỷ hẹn giờ");
        TxtWinSettingsTitle.Text = AppStrings.T("Windows Settings", "Cài đặt Windows");

        BtnGeminiNewChat.Content = AppStrings.T("New Chat", "Đoạn chat mới");
        TxtGeminiKeyTitle.Text = AppStrings.T(
            "Gemini API Key (Encrypted via Windows DPAPI)",
            "Gemini API Key (Mã hoá an toàn bằng Windows DPAPI)");
        TxtGeminiApiKey.Watermark = AppStrings.T(
            "AIza... (or set GEMINI_API_KEY env var)",
            "AIza... (hoặc đặt biến môi trường GEMINI_API_KEY)");
        BtnGeminiSaveKey.Content = AppStrings.T("Save Key", "Lưu khóa");
        BtnGeminiClearKey.Content = AppStrings.T("Clear", "Xoá");

        BtnQuickPrompt1.Content = AppStrings.T("48px + Raw 1:1", "Cỡ 48px + Raw 1:1");
        BtnQuickPrompt1.Tag = AppStrings.T(
            "Set cursor size to 48px and apply Raw 1:1 mouse settings.",
            "Đặt cỡ con trỏ 48px và áp dụng Raw 1:1 cho mình.");
        BtnQuickPrompt2.Content = AppStrings.T("Install Proximity Square", "Cài Proximity Square");
        BtnQuickPrompt2.Tag = AppStrings.T(
            "Install and apply Proximity Dot Square White.",
            "Cài và áp dụng bộ Proximity Dot Square White cho mình.");
        BtnQuickPrompt3.Content = AppStrings.T("Start CHRD 144Hz+", "Bật CHRD 144Hz+");
        BtnQuickPrompt3.Tag = AppStrings.T(
            "Run CHRD self-test and start CHRD 144Hz+ VSync.",
            "Chạy self-test rồi bật CHRD 144Hz+ giúp mình.");
        BtnQuickPrompt4.Content = AppStrings.T("Restart Explorer", "Restart Explorer");
        BtnQuickPrompt4.Tag = AppStrings.T(
            "Restart Windows Explorer to apply cursor changes immediately.",
            "Restart Windows Explorer để apply thay đổi con trỏ ngay.");

        TxtGeminiInput.Watermark = AppStrings.T(
            "Ask or command Gemini Agent (e.g. set 64px, install Proximity Invert, restart Explorer)...",
            "Hỏi hoặc ra lệnh cho Gemini Agent (VD: đổi cỡ 64px, cài Proximity Invert, restart Explorer)...");
        TxtGeminiSend.Text = AppStrings.T("Send", "Gửi");

        RefreshGeminiKeyStatus();
    }

    private void OnReloadAll(object? sender, RoutedEventArgs e)
    {
        Win32Cursor.ReloadSystemCursors();
        RefreshFromSystem();
        RebuildSkinCards();
        ShowToast("Reloaded cursor state");
    }

    private void OnResetAll(object? sender, RoutedEventArgs e)
    {
        Win32Cursor.ResetAllTweaks();
        RefreshFromSystem();
        ShowToast("Restored Windows defaults");
    }

    // ---------------- Windows Native Settings ----------------
    private void OnOpenAdditionalPointers(object? sender, RoutedEventArgs e)
    {
        Win32Cursor.OpenWindowsSettings("additional");
        ShowToast("Opened Additional Cursor Settings");
    }

    private void OnOpenWin11Pointer(object? sender, RoutedEventArgs e)
    {
        Win32Cursor.OpenWindowsSettings("win11_pointer");
        ShowToast("Opened Windows 11 Pointer Settings");
    }

    private void OnOpenCursorsFolder(object? sender, RoutedEventArgs e) => Win32Cursor.OpenWindowsSettings("cursors_folder");

    // ---------------- System Apply: Restart Explorer & Restart PC ----------------
    private async void OnRestartExplorer(object? sender, RoutedEventArgs e)
    {
        if (_isExplorerRestarting) return;
        _isExplorerRestarting = true;
        BtnRestartExplorer.IsEnabled = false;
        BtnQuickExplorer.IsEnabled = false;
        ShowToast("Restarting Windows Explorer...");
        try
        {
            var msg = await Win32Cursor.RestartExplorerAsync();
            RefreshFromSystem();
            ShowToast(msg);
        }
        catch (Exception ex) { ShowToast(ex.Message); }
        finally
        {
            _isExplorerRestarting = false;
            BtnRestartExplorer.IsEnabled = true;
            BtnQuickExplorer.IsEnabled = true;
        }
    }

    private async void OnRestartPc(object? sender, RoutedEventArgs e)
    {
        var (confirmed, msg) = await PromptAndSchedulePcRestartAsync(5);
        ShowToast(confirmed ? msg : "PC restart cancelled");
    }

    private void OnCancelReboot(object? sender, RoutedEventArgs e)
    {
        var (_, msg) = Win32Cursor.CancelComputerRestart();
        BtnCancelReboot.IsVisible = false;
        ShowToast(msg);
    }

    private async Task<(bool Confirmed, string Message)> PromptAndSchedulePcRestartAsync(int delaySeconds)
    {
        int sec = Math.Clamp(delaySeconds, 0, 300);
        bool confirmed = false;
        var dlg = new AppWindow
        {
            Title = AppStrings.T("Restart Windows PC", "Khởi động lại máy Windows"),
            Width = 420,
            Height = 205,
            WindowStartupLocation = WindowStartupLocation.CenterOwner,
            CanResize = false
        };

        var root = new StackPanel { Spacing = 14, Margin = new Thickness(20) };
        root.Children.Add(new TextBlock
        {
            Text = AppStrings.T("Restart computer to apply cursor changes?", "Khởi động lại máy để áp dụng thay đổi con trỏ?"),
            FontSize = 15,
            FontWeight = FontWeight.SemiBold,
            TextWrapping = TextWrapping.Wrap
        });
        root.Children.Add(new TextBlock
        {
            Text = AppStrings.T(
                $"Save any open work first. Windows will restart in {sec} seconds after you confirm (Tip: use Restart Explorer if you only want to refresh the shell without rebooting).",
                $"Hãy lưu công việc đang mở trước. Windows sẽ khởi động lại sau {sec} giây kể từ lúc xác nhận (Mẹo: dùng Khởi động lại Explorer nếu chỉ cần làm mới thanh tác vụ mà không cần tắt máy)."),
            FontSize = 12,
            TextWrapping = TextWrapping.Wrap,
            [!TextBlock.ForegroundProperty] = this.GetResourceObservable("WchMuted").ToBinding()
        });

        var actions = new StackPanel
        {
            Orientation = Orientation.Horizontal,
            HorizontalAlignment = HorizontalAlignment.Right,
            Spacing = 8
        };
        var btnCancel = new Button { Content = AppStrings.T("Cancel", "Huỷ"), Padding = new Thickness(14, 6) };
        btnCancel.Click += (_, _) => { confirmed = false; dlg.Close(); };

        var btnRestart = new Button
        {
            Content = AppStrings.T($"Restart PC ({sec}s)", $"Khởi động lại ({sec}s)"),
            Padding = new Thickness(14, 6),
            FontWeight = FontWeight.SemiBold
        };
        btnRestart.Classes.Add("accent");
        btnRestart.Click += (_, _) => { confirmed = true; dlg.Close(); };

        actions.Children.Add(btnCancel);
        actions.Children.Add(btnRestart);
        root.Children.Add(actions);

        dlg.Content = root;
        await dlg.ShowDialog(this);

        if (!confirmed)
            return (false, AppStrings.T("User cancelled Windows PC restart.", "Người dùng đã huỷ khởi động lại máy."));

        var (ok, msg) = Win32Cursor.ScheduleComputerRestart(sec);
        if (ok && sec > 0) BtnCancelReboot.IsVisible = true;
        return (ok, msg);
    }

    // ---------------- Page 0: Pointer ----------------
    private void OnSizeChanged(object? sender, Avalonia.Controls.Primitives.RangeBaseValueChangedEventArgs e)
    {
        if (_suppress) return;
        int px = (int)Math.Round(e.NewValue);
        _state.CursorBaseSize = px;
        ValSize.Text = $"{px} px";
        TxtLiveSummary.Text = $"{px}px · {_state.MouseSpeed}/20 ({Win32Cursor.MouseSpeedMultiplier(_state.MouseSpeed):F2}×)";
        Win32Cursor.SetCursorBaseSize(px);
    }

    private void OnSizePreset(object? sender, RoutedEventArgs e)
    {
        if (sender is Button b && int.TryParse(b.Tag?.ToString(), out int px))
        {
            SlSize.Value = px;
            ShowToast($"Cursor size → {px} px");
        }
    }

    private void OnSpeedChanged(object? sender, Avalonia.Controls.Primitives.RangeBaseValueChangedEventArgs e)
    {
        if (_suppress) return;
        int sp = (int)Math.Round(e.NewValue);
        _state.MouseSpeed = sp;
        double m = Win32Cursor.MouseSpeedMultiplier(sp);
        ValSpeed.Text = $"{sp}/20 · {m:F2}×";
        TxtLiveSummary.Text = $"{_state.CursorBaseSize}px · {sp}/20 ({m:F2}×)";
        Win32Cursor.SetMouseSpeed(sp);
    }

    private void OnAccelChanged(object? sender, RoutedEventArgs e)
    {
        if (_suppress) return;
        bool on = ChkAccel.IsChecked == true;
        _state.EnhancePrecision = on;
        CurveGraph.EnhanceOn = on;
        CurveGraph.InvalidateVisual();
        Win32Cursor.SetMouseAccel(on);
        ShowToast(on ? "Acceleration: ON" : "Acceleration: OFF");
    }

    private void OnApplyRaw1to1(object? sender, RoutedEventArgs e)
    {
        Win32Cursor.SetMouseSpeed(10);
        Win32Cursor.SetMouseAccel(false);
        Win32Cursor.ApplyCurvePreset(CurvePreset.RawLinear1to1);
        RefreshFromSystem();
        ShowToast("Applied Raw 1:1");
    }

    private void OnCurveChanged(object? sender, SelectionChangedEventArgs e)
    {
        if (_suppress) return;
        var p = (CurvePreset)Math.Clamp(CmbCurve.SelectedIndex, 0, 3);
        _state.CurvePreset = p;
        CurveGraph.Preset = p;
        CurveGraph.InvalidateVisual();
        Win32Cursor.ApplyCurvePreset(p);
        ShowToast($"Curve → {p}");
    }

    private void OnHoverChanged(object? sender, Avalonia.Controls.Primitives.RangeBaseValueChangedEventArgs e)
    {
        if (_suppress) return;
        int ms = (int)Math.Round(SlHoverMs.Value);
        int px = (int)Math.Round(SlHoverBox.Value);
        ValHoverMs.Text = $"{ms} ms";
        ValHoverBox.Text = $"{px} × {px} px";
        Win32Cursor.SetHover(px, px, ms);
    }

    private void OnDblClickChanged(object? sender, Avalonia.Controls.Primitives.RangeBaseValueChangedEventArgs e)
    {
        if (_suppress) return;
        int ms = (int)Math.Round(SlDblMs.Value);
        int px = (int)Math.Round(SlDblBox.Value);
        ValDblMs.Text = $"{ms} ms";
        ValDblBox.Text = $"{px} × {px} px";
        Win32Cursor.SetDoubleClick(ms, px, px);
    }

    // ---------------- Page 1: Effects ----------------
    private void OnEffectToggle(object? sender, RoutedEventArgs e)
    {
        if (_suppress) return;
        Win32Cursor.SetCursorShadow(ChkShadow.IsChecked == true);
        Win32Cursor.SetMouseSonar(ChkSonar.IsChecked == true);
        Win32Cursor.SetMouseVanish(ChkVanish.IsChecked == true);
        Win32Cursor.SetSnapToDefault(ChkSnap.IsChecked == true);
    }

    private void OnTouchToggle(object? sender, RoutedEventArgs e)
    {
        if (_suppress) return;
        Win32Cursor.SetTouchViz(ChkContact.IsChecked == true, ChkGesture.IsChecked == true);
    }

    private void OnTrailsChanged(object? sender, Avalonia.Controls.Primitives.RangeBaseValueChangedEventArgs e)
    {
        if (_suppress) return;
        int v = (int)Math.Round(e.NewValue);
        if (v == 1) v = 2;
        ValTrails.Text = v < 2 ? "Off" : $"{v} trails";
        Win32Cursor.SetMouseTrails(v);
    }

    private void OnXMouseChanged(object? sender, RoutedEventArgs e)
    {
        if (_suppress) return;
        Win32Cursor.SetXMouse(ChkXTrack.IsChecked == true, ChkXRaise.IsChecked == true, (int)Math.Round(SlXDelay.Value));
    }

    private void OnXMouseSliderChanged(object? sender, Avalonia.Controls.Primitives.RangeBaseValueChangedEventArgs e)
    {
        if (_suppress) return;
        int ms = (int)Math.Round(e.NewValue);
        ValXDelay.Text = $"{ms} ms";
        Win32Cursor.SetXMouse(ChkXTrack.IsChecked == true, ChkXRaise.IsChecked == true, ms);
    }

    private void OnClickLockChanged(object? sender, RoutedEventArgs e)
    {
        if (_suppress) return;
        Win32Cursor.SetClickLock(ChkClickLock.IsChecked == true, (int)Math.Round(SlClickLock.Value));
    }

    private void OnClickLockSliderChanged(object? sender, Avalonia.Controls.Primitives.RangeBaseValueChangedEventArgs e)
    {
        if (_suppress) return;
        int ms = (int)Math.Round(e.NewValue);
        ValClickLock.Text = $"{ms} ms";
        Win32Cursor.SetClickLock(ChkClickLock.IsChecked == true, ms);
    }

    private void OnScrollChanged(object? sender, Avalonia.Controls.Primitives.RangeBaseValueChangedEventArgs e)
    {
        if (_suppress) return;
        int v = (int)Math.Round(SlScrollV.Value);
        int h = (int)Math.Round(SlScrollH.Value);
        ValScrollV.Text = $"{v} lines";
        ValScrollH.Text = $"{h} chars";
        Win32Cursor.SetWheelScroll(v, h);
    }

    // ---------------- Page 2: Schemes ----------------
    private void OnApplyScheme(object? sender, RoutedEventArgs e)
    {
        int i = CmbSchemes.SelectedIndex;
        if (i < 0 || i >= _schemes.Count) return;
        var sc = _schemes[i];
        Win32Cursor.ApplyScheme(sc);
        RefreshFromSystem();
        RebuildSkinCards();
        ShowToast($"Applied {sc.Name}");
    }

    private async void OnImportFolder(object? sender, RoutedEventArgs e)
    {
        var folders = await StorageProvider.OpenFolderPickerAsync(new FolderPickerOpenOptions { Title = "Select Cursor Pack Folder" });
        var dir = folders.FirstOrDefault()?.TryGetLocalPath();
        if (string.IsNullOrEmpty(dir)) return;
        try
        {
            var (name, cnt) = Win32Cursor.ImportFolder(dir);
            RefreshFromSystem();
            RebuildSkinCards();
            ShowToast($"Imported {name} ({cnt}/17)");
        }
        catch (Exception ex) { ShowToast(ex.Message); }
    }

    private void OnRestoreDefaultScheme(object? sender, RoutedEventArgs e)
    {
        Win32Cursor.RestoreDefaultScheme();
        RefreshFromSystem();
        RebuildSkinCards();
        ShowToast("Restored Windows Default");
    }

    private void OnSlotRoleChanged(object? sender, SelectionChangedEventArgs e)
    {
        if (_suppress) return;
        UpdateSlotReadout();
    }

    private async void OnReplaceSlot(object? sender, RoutedEventArgs e)
    {
        int idx = Math.Clamp(CmbSlotRole.SelectedIndex, 0, 16);
        var files = await StorageProvider.OpenFilePickerAsync(new FilePickerOpenOptions
        {
            Title = $"Select Cursor for {Win32Cursor.Roles[idx].DisplayName}",
            FileTypeFilter = [new FilePickerFileType("Windows Cursors") { Patterns = ["*.cur", "*.ani"] }]
        });
        var path = files.FirstOrDefault()?.TryGetLocalPath();
        if (string.IsNullOrEmpty(path)) return;
        Win32Cursor.SetSingleSlot(Win32Cursor.Roles[idx].RegName, path);
        RefreshFromSystem();
        ShowToast($"Updated {Win32Cursor.Roles[idx].DisplayName}");
    }

    private void OnInspectSlotInLab(object? sender, RoutedEventArgs e)
    {
        int idx = Math.Clamp(CmbSlotRole.SelectedIndex, 0, 16);
        var raw = _slotPaths[idx];
        if (string.IsNullOrWhiteSpace(raw)) { ShowToast("Slot uses system default"); return; }
        LoadLabFile(Environment.ExpandEnvironmentVariables(raw));
        SwitchPage(4);
    }

    private void OnClearSlot(object? sender, RoutedEventArgs e)
    {
        int idx = Math.Clamp(CmbSlotRole.SelectedIndex, 0, 16);
        Win32Cursor.SetSingleSlot(Win32Cursor.Roles[idx].RegName, "");
        RefreshFromSystem();
        ShowToast($"Reset {Win32Cursor.Roles[idx].DisplayName}");
    }

    // ---------------- Page 3: Skins & Cross Series ----------------
    private void OnSkinFilterChanged(object? sender, RoutedEventArgs e)
    {
        if (_suppress) return;
        RebuildSkinCards();
    }

    private void RebuildSkinCards()
    {
        SkinsWrapPanel.Children.Clear();
        string q = (TxtSkinSearch.Text ?? "").Trim();
        string series = CmbSeriesFilter.SelectedIndex switch
        {
            1 => "Proximity",
            2 => "Invert",
            3 => "Standard",
            4 => "NoShadows",
            5 => "NoBorders",
            6 => "NoShadows+Borders",
            _ => "All"
        };

        var list = _catalog.Where(c =>
            (series == "All" || c.Series == series) &&
            (string.IsNullOrEmpty(q) ||
             c.Name.Contains(q, StringComparison.OrdinalIgnoreCase) ||
             c.Family.Contains(q, StringComparison.OrdinalIgnoreCase) ||
             c.Colorway.Contains(q, StringComparison.OrdinalIgnoreCase) ||
             c.Series.Contains(q, StringComparison.OrdinalIgnoreCase))).ToList();

        TxtCatalogCount.Text = $"{list.Count} packs";

        foreach (var item in list)
        {
            bool active = _state.ActiveScheme.Equals(item.Name, StringComparison.OrdinalIgnoreCase);
            var card = new Border
            {
                Width = 246,
                Margin = new Thickness(0, 0, 10, 10),
                Padding = new Thickness(12, 10),
                CornerRadius = new CornerRadius(10),
                BorderThickness = new Thickness(1),
                [!Border.BackgroundProperty] = this.GetResourceObservable("WchSubtleBg").ToBinding(),
                [!Border.BorderBrushProperty] = this.GetResourceObservable(active ? "AccentFillColorDefaultBrush" : "WchCardBorder").ToBinding(),
            };

            var stack = new StackPanel { Spacing = 6 };
            stack.Children.Add(new TextBlock { Text = item.Name, FontSize = 13, FontWeight = FontWeight.SemiBold, TextTrimming = TextTrimming.CharacterEllipsis });

            var meta = new TextBlock
            {
                Text = $"{item.Series} · {item.Colorway} · {item.FormatTag}",
                FontSize = 11,
                TextTrimming = TextTrimming.CharacterEllipsis,
                [!TextBlock.ForegroundProperty] = this.GetResourceObservable("WchMuted").ToBinding(),
            };
            stack.Children.Add(meta);

            var btn = new Button
            {
                Content = active ? "Active · Re-apply" : "Download & Apply",
                HorizontalAlignment = HorizontalAlignment.Stretch,
                HorizontalContentAlignment = HorizontalAlignment.Center,
                FontSize = 11.5,
                Padding = new Thickness(8, 5),
                CornerRadius = new CornerRadius(6),
                IsEnabled = !_isDownloading
            };
            if (!active) btn.Classes.Add("accent");
            btn.Click += async (_, _) => await DownloadCrossPackAsync(item);
            stack.Children.Add(btn);

            card.Child = stack;
            SkinsWrapPanel.Children.Add(card);
        }
    }

    private async Task DownloadCrossPackAsync(SkinCatalogItem item)
    {
        if (_isDownloading) return;
        _isDownloading = true;
        DlProgressCard.IsVisible = true;
        PbDownload.Value = 0;
        TxtDlStatus.Text = $"Downloading {item.Name}...";
        RebuildSkinCards();
        try
        {
            var (name, cnt) = await SkinsHub.InstallCrossPackAsync(item, (done, total, fn) =>
            {
                Dispatcher.UIThread.Post(() =>
                {
                    PbDownload.Maximum = total;
                    PbDownload.Value = done;
                    TxtDlStatus.Text = $"Downloading {item.Name} ({done}/{total}) — {fn}";
                });
            });
            RefreshFromSystem();
            ShowToast($"Installed {name} ({cnt}/17)");
        }
        catch (Exception ex) { ShowToast(ex.Message); }
        finally
        {
            _isDownloading = false;
            DlProgressCard.IsVisible = false;
            RebuildSkinCards();
        }
    }

    private async void OnImportLocalZip(object? sender, RoutedEventArgs e)
    {
        var files = await StorageProvider.OpenFilePickerAsync(new FilePickerOpenOptions
        {
            Title = "Select Cursor Skin Archive (.zip)",
            FileTypeFilter = [new FilePickerFileType("ZIP Archives") { Patterns = ["*.zip"] }]
        });
        var zipPath = files.FirstOrDefault()?.TryGetLocalPath();
        if (string.IsNullOrEmpty(zipPath)) return;

        try
        {
            var packs = SkinsHub.InspectLocalZip(zipPath);
            string? chosenSubdir = packs[0].Subdir;
            if (packs.Count > 1)
            {
                chosenSubdir = await ShowZipPackPickerDialogAsync(packs);
                if (chosenSubdir is null) return;
            }
            var (name, cnt) = SkinsHub.InstallLocalZip(zipPath, chosenSubdir);
            RefreshFromSystem();
            RebuildSkinCards();
            ShowToast($"Installed {name} ({cnt}/17)");
        }
        catch (Exception ex) { ShowToast(ex.Message); }
    }

    private async Task<string?> ShowZipPackPickerDialogAsync(List<ZipPackInfo> packs)
    {
        string? result = null;
        var dlg = new AppWindow
        {
            Title = "Choose Cursor Pack in .zip",
            Width = 420,
            Height = 360,
            WindowStartupLocation = WindowStartupLocation.CenterOwner,
            CanResize = false
        };
        var list = new StackPanel { Spacing = 6, Margin = new Thickness(14) };
        foreach (var p in packs)
        {
            var b = new Button
            {
                Content = $"{p.DisplayName}  ({p.CursorCount} files)",
                HorizontalAlignment = HorizontalAlignment.Stretch,
                HorizontalContentAlignment = HorizontalAlignment.Left,
                Padding = new Thickness(10, 7)
            };
            b.Click += (_, _) => { result = p.Subdir; dlg.Close(); };
            list.Children.Add(b);
        }
        dlg.Content = new ScrollViewer { Content = list };
        await dlg.ShowDialog(this);
        return result;
    }

    private async void OnInstallZipUrl(object? sender, RoutedEventArgs e)
    {
        var url = (TxtZipUrl.Text ?? "").Trim();
        if (string.IsNullOrEmpty(url)) { ShowToast("Enter a .zip URL first"); return; }
        BtnDownloadZipUrl.IsEnabled = false;
        try
        {
            var (name, cnt) = await SkinsHub.InstallRemoteZipAsync(url);
            TxtZipUrl.Text = "";
            RefreshFromSystem();
            RebuildSkinCards();
            ShowToast($"Installed {name} ({cnt}/17)");
        }
        catch (Exception ex) { ShowToast(ex.Message); }
        finally { BtnDownloadZipUrl.IsEnabled = true; }
    }

    // ---------------- Page 4: Lab ----------------
    private void LoadLabFile(string path)
    {
        try
        {
            var info = AniLab.Inspect(path);
            _labPath = path;
            _labInfo = info;
            TxtLabBadge.Text = info.IsAni ? $".ANI · {info.FrameCount}f · {info.Fps:F0} FPS" : $".CUR · {info.Entries.Count} sizes";
            TxtLabDetails.Text = info.FormatDetails();
            if (info.IsAni) SlPatchJif.Value = Math.Clamp((int)info.JifRate, 1, 10);
        }
        catch (Exception ex)
        {
            TxtLabBadge.Text = "Error";
            TxtLabDetails.Text = ex.Message;
        }
    }

    private async void OnLabPickFile(object? sender, RoutedEventArgs e)
    {
        var files = await StorageProvider.OpenFilePickerAsync(new FilePickerOpenOptions
        {
            Title = "Inspect .cur or .ani File",
            FileTypeFilter = [new FilePickerFileType("Windows Cursors") { Patterns = ["*.cur", "*.ani"] }]
        });
        var path = files.FirstOrDefault()?.TryGetLocalPath();
        if (!string.IsNullOrEmpty(path)) LoadLabFile(path);
    }

    private void OnLabLoadBusy(object? sender, RoutedEventArgs e)
    {
        var p = string.IsNullOrWhiteSpace(_slotPaths[3]) ? @"C:\Windows\Cursors\aero_busy.ani" : Environment.ExpandEnvironmentVariables(_slotPaths[3]);
        LoadLabFile(p);
    }

    private void OnLabLoadWorking(object? sender, RoutedEventArgs e)
    {
        var p = string.IsNullOrWhiteSpace(_slotPaths[2]) ? @"C:\Windows\Cursors\aero_working.ani" : Environment.ExpandEnvironmentVariables(_slotPaths[2]);
        LoadLabFile(p);
    }

    private void OnPatchJifChanged(object? sender, Avalonia.Controls.Primitives.RangeBaseValueChangedEventArgs e)
    {
        if (ValPatchJif is null) return;
        int j = Math.Max(1, (int)Math.Round(e.NewValue));
        ValPatchJif.Text = $"{j} ({60.0 / j:F1} FPS)";
    }

    private async void OnLabPatchSave(object? sender, RoutedEventArgs e)
    {
        if (_labPath is null || _labInfo is null || !_labInfo.IsAni) { ShowToast("Load an .ani file first"); return; }
        uint jif = (uint)Math.Max(1, (int)Math.Round(SlPatchJif.Value));
        var dst = await StorageProvider.SaveFilePickerAsync(new FilePickerSaveOptions
        {
            Title = "Save Speed-Patched .ani",
            SuggestedFileName = $"{Path.GetFileNameWithoutExtension(_labPath)}_{60 / jif}fps.ani",
            FileTypeChoices = [new FilePickerFileType("Animated Cursor") { Patterns = ["*.ani"] }]
        });
        var outPath = dst?.TryGetLocalPath();
        if (string.IsNullOrEmpty(outPath)) return;
        try
        {
            AniLab.PatchJifRate(_labPath, outPath, jif);
            LoadLabFile(outPath);
            ShowToast($"Saved patched .ani ({60 / jif} FPS)");
        }
        catch (Exception ex) { ShowToast(ex.Message); }
    }

    // ---------------- Page 5: CHRD ----------------
    private ChrdConfig ReadChrdConfig() => new(
        Math.Clamp(CmbChrdMode.SelectedIndex, 0, 4),
        (ChrdSpeedTier)Math.Clamp(CmbChrdSpeed.SelectedIndex, 0, 2),
        ChrdSizes[Math.Clamp(CmbChrdSize.SelectedIndex, 0, ChrdSizes.Length - 1)],
        ChkChrdOutline.IsChecked == true);

    private void OnChrdConfigChanged(object? sender, RoutedEventArgs e)
    {
        if (_suppress || _chrd is null) return;
        _chrd.UpdateConfig(ReadChrdConfig());
    }

    private void OnChrdToggle(object? sender, RoutedEventArgs e)
    {
        if (_chrd.IsRunning)
        {
            _chrd.Stop();
            var snap = _chrd.GetSnapshot();
            BtnChrdToggle.Content = "Start CHRD";
            TxtChrdBadge.Text = $"Idle · {snap.MonitorHz:F0} Hz";
            TxtChrdHead.Text = $"DWM VSync: {snap.MonitorHz:F1} Hz · Stopped";
            ShowToast("CHRD stopped & cursors restored");
        }
        else
        {
            _chrd.Start(ReadChrdConfig());
            var snap = _chrd.GetSnapshot();
            BtnChrdToggle.Content = "Stop & Restore";
            TxtChrdBadge.Text = $"Active · {snap.EffectiveHz:F0} Hz";
            ShowToast($"CHRD started @ {snap.EffectiveHz:F0} Hz");
        }
    }

    private void OnChrdSelfTest(object? sender, RoutedEventArgs e)
    {
        var rep = ChrdEngine.RunSelfTest(ReadChrdConfig());
        TxtChrdHead.Text = $"DWM VSync: {rep.MonitorHz:F1} Hz ({1000.0 / Math.Max(1.0, rep.MonitorHz):F2} ms) · {rep.CursorSize}px";
        TxtChrdDetails.Text = rep.FormatSummary();
        ShowToast($"Self-Test {(rep.Ok ? "PASSED" : "FAILED")} ({rep.VerifiedHandles}/{rep.TotalHandles})");
    }

    // ---------------- Page 6: Gemini Agent ----------------
    private void InitGeminiAgent()
    {
        CmbGeminiModel.Items.Clear();
        foreach (var m in GeminiAgentService.AvailableModels)
            CmbGeminiModel.Items.Add(m.Label);
        CmbGeminiModel.SelectedIndex = 0;

        RefreshGeminiKeyStatus(autoCollapse: true);
        ResetGeminiFeedWithWelcome();
    }

    private void RefreshGeminiKeyStatus(bool autoCollapse = false)
    {
        var (key, source) = GeminiAgentService.ResolveApiKey();
        bool ready = !string.IsNullOrEmpty(key);
        TxtGeminiKeySource.Text = ready ? source : AppStrings.T("Not configured", "Chưa cấu hình");
        TxtGeminiStatus.Text = ready
            ? AppStrings.T($"Ready · {source}", $"Sẵn sàng · {source}")
            : AppStrings.T("API Key Needed", "Cần nhập API Key");
        if (autoCollapse) GeminiKeyCard.IsVisible = !ready;
    }

    private void ResetGeminiFeedWithWelcome()
    {
        GeminiChatFeed.Children.Clear();
        AppendChatBubble(
            isUser: false,
            text: AppStrings.T(
                "Hello! I'm the built-in Gemini Agent inside WCH.\nAsk me to resize your cursor (16–256 px), apply Raw 1:1 mouse settings, browse & install any of the 65 Proximity / Cross Series packs, run CHRD 144Hz+, open main.cpl, or Restart Explorer / Restart PC to apply changes.",
                "Xin chào! Mình là Gemini Agent tích hợp trực tiếp trong WCH.\nBạn có thể nhờ mình chỉnh cỡ con trỏ (16–256 px), bật Raw 1:1, tìm & cài 65 bộ skin Proximity / Cross Series, bật CHRD 144Hz+, mở main.cpl, hoặc Restart Explorer / Restart PC để áp dụng thay đổi ngay."));
    }

    private void OnToggleGeminiKeyBar(object? sender, RoutedEventArgs e) =>
        GeminiKeyCard.IsVisible = !GeminiKeyCard.IsVisible;

    private void OnSaveGeminiKey(object? sender, RoutedEventArgs e)
    {
        var raw = (TxtGeminiApiKey.Text ?? "").Trim();
        if (string.IsNullOrEmpty(raw))
        {
            ShowToast("Paste a Gemini API key first");
            return;
        }
        try
        {
            GeminiAgentService.SaveApiKey(raw);
            TxtGeminiApiKey.Text = "";
            RefreshGeminiKeyStatus(autoCollapse: true);
            ShowToast("Saved Gemini API key (DPAPI encrypted)");
        }
        catch (Exception ex) { ShowToast(ex.Message); }
    }

    private void OnClearGeminiKey(object? sender, RoutedEventArgs e)
    {
        GeminiAgentService.ClearSavedApiKey();
        TxtGeminiApiKey.Text = "";
        RefreshGeminiKeyStatus(autoCollapse: false);
        ShowToast("Cleared saved Gemini API key");
    }

    private void OnGeminiNewChat(object? sender, RoutedEventArgs e)
    {
        _gemini.ResetConversation();
        ResetGeminiFeedWithWelcome();
        ShowToast("Started new Gemini Agent session");
    }

    private void OnGeminiQuickPrompt(object? sender, RoutedEventArgs e)
    {
        if (sender is Button b && b.Tag is string prompt && !string.IsNullOrWhiteSpace(prompt))
        {
            TxtGeminiInput.Text = prompt;
            _ = SendGeminiPromptAsync(prompt);
        }
    }

    private void OnGeminiInputKeyDown(object? sender, KeyEventArgs e)
    {
        if (e.Key == Key.Enter && e.KeyModifiers == KeyModifiers.None)
        {
            e.Handled = true;
            var msg = (TxtGeminiInput.Text ?? "").Trim();
            if (!string.IsNullOrEmpty(msg)) _ = SendGeminiPromptAsync(msg);
        }
    }

    private void OnGeminiSend(object? sender, RoutedEventArgs e)
    {
        var msg = (TxtGeminiInput.Text ?? "").Trim();
        if (!string.IsNullOrEmpty(msg)) _ = SendGeminiPromptAsync(msg);
    }

    private void AppendChatBubble(bool isUser, string text, bool isError = false)
    {
        var bubble = new Border
        {
            CornerRadius = new CornerRadius(10),
            Padding = new Thickness(12, 9),
            BorderThickness = new Thickness(1),
            MaxWidth = 660,
            HorizontalAlignment = isUser ? HorizontalAlignment.Right : HorizontalAlignment.Left,
            [!Border.BackgroundProperty] = this.GetResourceObservable(isUser ? "WchNavActive" : "WchSubtleBg").ToBinding(),
            [!Border.BorderBrushProperty] = this.GetResourceObservable(isUser ? "AccentFillColorDefaultBrush" : "WchCardBorder").ToBinding(),
        };

        var stack = new StackPanel { Spacing = 3 };
        stack.Children.Add(new TextBlock
        {
            Text = isUser ? "You" : (isError ? "Gemini Agent · Error" : "Gemini Agent"),
            FontSize = 10.5,
            FontWeight = FontWeight.SemiBold,
            [!TextBlock.ForegroundProperty] = this.GetResourceObservable(isUser ? "AccentTextFillColorPrimaryBrush" : "WchMuted").ToBinding()
        });
        stack.Children.Add(new SelectableTextBlock
        {
            Text = text,
            FontSize = 12.5,
            TextWrapping = TextWrapping.Wrap
        });
        bubble.Child = stack;
        GeminiChatFeed.Children.Add(bubble);
        Dispatcher.UIThread.Post(() => GeminiChatScroll.ScrollToEnd(), DispatcherPriority.Background);
    }

    private void AppendToolPill(GeminiToolLog log)
    {
        var pill = new Border
        {
            CornerRadius = new CornerRadius(7),
            Padding = new Thickness(10, 5),
            BorderThickness = new Thickness(1),
            HorizontalAlignment = HorizontalAlignment.Left,
            [!Border.BackgroundProperty] = this.GetResourceObservable("WchPillBg").ToBinding(),
            [!Border.BorderBrushProperty] = this.GetResourceObservable("WchPillBorder").ToBinding(),
        };
        var callText = string.IsNullOrEmpty(log.ArgsSummary) ? $"{log.Name}()" : $"{log.Name}({log.ArgsSummary})";
        pill.Child = new TextBlock
        {
            Text = $"Tool · {callText}  →  {log.ResultSummary}",
            FontFamily = new FontFamily("Cascadia Mono, Consolas"),
            FontSize = 11,
            TextWrapping = TextWrapping.Wrap,
            [!TextBlock.ForegroundProperty] = this.GetResourceObservable("AccentTextFillColorPrimaryBrush").ToBinding()
        };
        GeminiChatFeed.Children.Add(pill);
        Dispatcher.UIThread.Post(() => GeminiChatScroll.ScrollToEnd(), DispatcherPriority.Background);
    }

    private async Task SendGeminiPromptAsync(string prompt)
    {
        if (_isGeminiBusy) return;
        var (key, _) = GeminiAgentService.ResolveApiKey();
        if (string.IsNullOrEmpty(key))
        {
            GeminiKeyCard.IsVisible = true;
            ShowToast("Enter a Gemini API Key first");
            return;
        }

        _isGeminiBusy = true;
        BtnGeminiSend.IsEnabled = false;
        TxtGeminiInput.Text = "";
        TxtGeminiStatus.Text = "Thinking...";
        AppendChatBubble(isUser: true, text: prompt);

        int mIdx = Math.Clamp(CmbGeminiModel.SelectedIndex, 0, GeminiAgentService.AvailableModels.Length - 1);
        var modelId = GeminiAgentService.AvailableModels[mIdx].Id;

        try
        {
            var result = await _gemini.SendAsync(
                prompt,
                modelId,
                ExecuteGeminiToolAsync,
                onToolExecuted: log => Dispatcher.UIThread.Post(() => AppendToolPill(log)));

            AppendChatBubble(isUser: false, text: result.Text);
        }
        catch (Exception ex)
        {
            AppendChatBubble(isUser: false, text: ex.Message, isError: true);
        }
        finally
        {
            _isGeminiBusy = false;
            BtnGeminiSend.IsEnabled = true;
            RefreshGeminiKeyStatus();
        }
    }

    private async Task<string> ExecuteGeminiToolAsync(string name, JsonObject args, CancellationToken ct)
    {
        static int? TryInt(JsonObject o, string k)
        {
            var n = o[k];
            if (n is null) return null;
            if (n is JsonValue v)
            {
                if (v.TryGetValue<int>(out int iv)) return iv;
                if (v.TryGetValue<double>(out double dv)) return (int)Math.Round(dv);
                if (v.TryGetValue<string>(out string? sv) && int.TryParse(sv, out int pv)) return pv;
            }
            return null;
        }

        static bool? TryBool(JsonObject o, string k)
        {
            var n = o[k];
            if (n is JsonValue v)
            {
                if (v.TryGetValue<bool>(out bool bv)) return bv;
                if (v.TryGetValue<string>(out string? sv) && bool.TryParse(sv, out bool pb)) return pb;
            }
            return null;
        }

        static string? TryStr(JsonObject o, string k) => o[k]?.GetValue<string>();

        switch (name)
        {
            case "get_cursor_status":
                return await Dispatcher.UIThread.InvokeAsync(() =>
                {
                    RefreshFromSystem();
                    var snap = _chrd.GetSnapshot();
                    return JsonSerializer.Serialize(new
                    {
                        ok = true,
                        cursor_size_px = _state.CursorBaseSize,
                        mouse_speed = _state.MouseSpeed,
                        speed_multiplier = Win32Cursor.MouseSpeedMultiplier(_state.MouseSpeed),
                        enhance_precision = _state.EnhancePrecision,
                        curve_preset = _state.CurvePreset.ToString(),
                        active_scheme = _state.ActiveScheme,
                        shadow = _state.CursorShadow,
                        trails = _state.MouseTrails,
                        sonar = _state.MouseSonar,
                        vanish = _state.MouseVanish,
                        xmouse_tracking = _state.XMouseTracking,
                        xmouse_auto_raise = _state.XMouseAutoRaise,
                        chrd_running = snap.Running,
                        monitor_hz = Math.Round(snap.MonitorHz, 1),
                        catalog_pack_count = _catalog.Count
                    });
                });

            case "set_cursor_size":
            {
                int px = Math.Clamp(TryInt(args, "size_px") ?? 32, 16, 256);
                return await Dispatcher.UIThread.InvokeAsync(() =>
                {
                    Win32Cursor.SetCursorBaseSize(px);
                    RefreshFromSystem();
                    ShowToast($"Gemini Agent → Cursor size {px} px");
                    return JsonSerializer.Serialize(new { ok = true, size_px = px, message = $"Cursor size set to {px} px." });
                });
            }

            case "set_mouse_speed":
            {
                return await Dispatcher.UIThread.InvokeAsync(() =>
                {
                    var applied = new List<string>();
                    if (TryInt(args, "speed") is int sp)
                    {
                        sp = Math.Clamp(sp, 1, 20);
                        Win32Cursor.SetMouseSpeed(sp);
                        applied.Add($"speed={sp}/20");
                    }
                    if (TryBool(args, "enhance_precision") is bool acc)
                    {
                        Win32Cursor.SetMouseAccel(acc);
                        applied.Add($"accel={(acc ? "ON" : "OFF")}");
                    }
                    if (TryStr(args, "curve_preset") is string curveStr)
                    {
                        var preset = curveStr.ToLowerInvariant() switch
                        {
                            "raw_linear" or "raw" or "markc" or "linear" => CurvePreset.RawLinear1to1,
                            "precision_low_sens" or "low_sens" => CurvePreset.PrecisionLowSens,
                            "fast_flick" or "flick" => CurvePreset.FastFlick,
                            _ => CurvePreset.WindowsDefault
                        };
                        Win32Cursor.ApplyCurvePreset(preset);
                        applied.Add($"curve={preset}");
                    }
                    RefreshFromSystem();
                    var msg = applied.Count > 0 ? $"Updated {string.Join(", ", applied)}." : "No mouse speed parameters specified.";
                    ShowToast($"Gemini Agent → {msg}");
                    return JsonSerializer.Serialize(new { ok = true, message = msg });
                });
            }

            case "set_cursor_effects":
            {
                return await Dispatcher.UIThread.InvokeAsync(() =>
                {
                    var applied = new List<string>();
                    if (TryBool(args, "shadow") is bool sh) { Win32Cursor.SetCursorShadow(sh); applied.Add($"shadow={sh}"); }
                    if (TryInt(args, "trails") is int tr) { Win32Cursor.SetMouseTrails(tr); applied.Add($"trails={tr}"); }
                    if (TryBool(args, "sonar") is bool so) { Win32Cursor.SetMouseSonar(so); applied.Add($"sonar={so}"); }
                    if (TryBool(args, "vanish") is bool va) { Win32Cursor.SetMouseVanish(va); applied.Add($"vanish={va}"); }
                    if (TryBool(args, "snap_to_default") is bool sn) { Win32Cursor.SetSnapToDefault(sn); applied.Add($"snap={sn}"); }
                    bool? xt = TryBool(args, "xmouse_tracking");
                    bool? xr = TryBool(args, "xmouse_auto_raise");
                    if (xt.HasValue || xr.HasValue)
                    {
                        Win32Cursor.SetXMouse(xt ?? _state.XMouseTracking, xr ?? _state.XMouseAutoRaise, _state.XMouseDelayMs);
                        applied.Add($"xmouse=({xt ?? _state.XMouseTracking},{xr ?? _state.XMouseAutoRaise})");
                    }
                    RefreshFromSystem();
                    var msg = applied.Count > 0 ? $"Updated {string.Join(", ", applied)}." : "No effect parameters specified.";
                    return JsonSerializer.Serialize(new { ok = true, message = msg });
                });
            }

            case "list_cursor_skins":
            {
                var q = (TryStr(args, "query") ?? "").Trim();
                var series = (TryStr(args, "series") ?? "All").Trim();
                var matches = _catalog
                    .Where(c =>
                        (series.Equals("All", StringComparison.OrdinalIgnoreCase) || c.Series.Equals(series, StringComparison.OrdinalIgnoreCase)) &&
                        (string.IsNullOrEmpty(q) ||
                         c.Id.Contains(q, StringComparison.OrdinalIgnoreCase) ||
                         c.Name.Contains(q, StringComparison.OrdinalIgnoreCase) ||
                         c.Family.Contains(q, StringComparison.OrdinalIgnoreCase) ||
                         c.Colorway.Contains(q, StringComparison.OrdinalIgnoreCase)))
                    .Take(20)
                    .Select(c => new { id = c.Id, name = c.Name, series = c.Series, colorway = c.Colorway, format = c.FormatTag })
                    .ToList();
                var installed = Win32Cursor.ListSchemes().Select(s => s.Name).Take(20).ToList();
                return JsonSerializer.Serialize(new { ok = true, total_matches = matches.Count, packs = matches, installed_schemes = installed, message = $"Found {matches.Count} matching packs." });
            }

            case "install_cursor_skin":
            {
                var query = (TryStr(args, "name_or_id") ?? "").Trim();
                if (string.IsNullOrEmpty(query))
                    return JsonSerializer.Serialize(new { ok = false, error = "name_or_id is required." });

                var catHit = _catalog.FirstOrDefault(c =>
                    c.Id.Equals(query, StringComparison.OrdinalIgnoreCase) ||
                    c.Name.Equals(query, StringComparison.OrdinalIgnoreCase) ||
                    c.InstallFolder.Equals(query, StringComparison.OrdinalIgnoreCase))
                    ?? _catalog.FirstOrDefault(c =>
                        c.Name.Contains(query, StringComparison.OrdinalIgnoreCase) ||
                        c.Id.Contains(query, StringComparison.OrdinalIgnoreCase));

                if (catHit is not null)
                {
                    var (installedName, cnt) = await SkinsHub.InstallCrossPackAsync(catHit, (done, total, fn) =>
                    {
                        Dispatcher.UIThread.Post(() => TxtGeminiStatus.Text = $"Installing {catHit.Name} ({done}/{total})...");
                    }, ct);
                    await Dispatcher.UIThread.InvokeAsync(() =>
                    {
                        RefreshFromSystem();
                        RebuildSkinCards();
                        ShowToast($"Installed {installedName} ({cnt}/17)");
                    });
                    return JsonSerializer.Serialize(new { ok = true, pack = installedName, cursors = cnt, message = $"Installed & applied {installedName} ({cnt}/17)." });
                }

                var schemeHit = Win32Cursor.ListSchemes().FirstOrDefault(s =>
                    s.Name.Equals(query, StringComparison.OrdinalIgnoreCase) ||
                    s.Name.Contains(query, StringComparison.OrdinalIgnoreCase));
                if (schemeHit is not null)
                {
                    await Dispatcher.UIThread.InvokeAsync(() =>
                    {
                        Win32Cursor.ApplyScheme(schemeHit);
                        RefreshFromSystem();
                        RebuildSkinCards();
                        ShowToast($"Applied {schemeHit.Name}");
                    });
                    return JsonSerializer.Serialize(new { ok = true, scheme = schemeHit.Name, message = $"Applied installed scheme {schemeHit.Name}." });
                }

                return JsonSerializer.Serialize(new { ok = false, error = $"No pack or installed scheme matched '{query}'." });
            }

            case "restore_default_cursors":
            {
                bool resetTweaks = TryBool(args, "reset_tweaks") == true;
                return await Dispatcher.UIThread.InvokeAsync(() =>
                {
                    Win32Cursor.RestoreDefaultScheme();
                    if (resetTweaks) Win32Cursor.ResetAllTweaks();
                    RefreshFromSystem();
                    RebuildSkinCards();
                    var msg = resetTweaks ? "Restored Windows Default scheme & all pointer tweaks." : "Restored Windows Default cursor scheme.";
                    ShowToast(msg);
                    return JsonSerializer.Serialize(new { ok = true, message = msg });
                });
            }

            case "control_chrd":
            {
                var action = (TryStr(args, "action") ?? "self_test").ToLowerInvariant();
                return await Dispatcher.UIThread.InvokeAsync(() =>
                {
                    if (TryStr(args, "mode") is string m)
                    {
                        CmbChrdMode.SelectedIndex = m.ToLowerInvariant() switch
                        {
                            "working" => 1,
                            "busy" => 2,
                            "link" => 3,
                            "help" => 4,
                            _ => 0
                        };
                    }
                    if (TryStr(args, "speed") is string sp)
                    {
                        CmbChrdSpeed.SelectedIndex = sp.ToLowerInvariant() switch
                        {
                            "cap_60" or "60" => 1,
                            "cap_20" or "20" => 2,
                            _ => 0
                        };
                    }
                    if (TryInt(args, "size_px") is int sz)
                    {
                        int idx = Array.IndexOf(ChrdSizes, sz);
                        if (idx >= 0) CmbChrdSize.SelectedIndex = idx;
                    }
                    if (TryBool(args, "outline") is bool ol) ChkChrdOutline.IsChecked = ol;

                    var cfg = ReadChrdConfig();
                    if (action == "start")
                    {
                        if (!_chrd.IsRunning) _chrd.Start(cfg);
                        else _chrd.UpdateConfig(cfg);
                        var snap = _chrd.GetSnapshot();
                        BtnChrdToggle.Content = "Stop & Restore";
                        TxtChrdBadge.Text = $"Active · {snap.EffectiveHz:F0} Hz";
                        ShowToast($"CHRD started @ {snap.EffectiveHz:F0} Hz");
                        return JsonSerializer.Serialize(new { ok = true, running = true, effective_hz = Math.Round(snap.EffectiveHz, 1), message = $"CHRD active @ {snap.EffectiveHz:F1} Hz." });
                    }
                    if (action == "stop")
                    {
                        _chrd.Stop();
                        var snap = _chrd.GetSnapshot();
                        BtnChrdToggle.Content = "Start CHRD";
                        TxtChrdBadge.Text = $"Idle · {snap.MonitorHz:F0} Hz";
                        TxtChrdHead.Text = $"DWM VSync: {snap.MonitorHz:F1} Hz · Stopped";
                        ShowToast("CHRD stopped & cursors restored");
                        return JsonSerializer.Serialize(new { ok = true, running = false, message = "CHRD stopped & system cursors restored." });
                    }

                    var rep = ChrdEngine.RunSelfTest(cfg);
                    TxtChrdHead.Text = $"DWM VSync: {rep.MonitorHz:F1} Hz ({1000.0 / Math.Max(1.0, rep.MonitorHz):F2} ms) · {rep.CursorSize}px";
                    TxtChrdDetails.Text = rep.FormatSummary();
                    return JsonSerializer.Serialize(new
                    {
                        ok = rep.Ok,
                        monitor_hz = Math.Round(rep.MonitorHz, 1),
                        cursor_size = rep.CursorSize,
                        verified = $"{rep.VerifiedHandles}/{rep.TotalHandles}",
                        message = $"CHRD Self-Test {(rep.Ok ? "PASSED" : "FAILED")} ({rep.MonitorHz:F1} Hz, {rep.VerifiedHandles}/{rep.TotalHandles})."
                    });
                });
            }

            case "open_windows_settings":
            {
                var target = (TryStr(args, "target") ?? "additional").ToLowerInvariant();
                Win32Cursor.OpenWindowsSettings(target);
                return JsonSerializer.Serialize(new { ok = true, target, message = $"Opened Windows settings: {target}." });
            }

            case "restart_explorer":
            {
                var msg = await Win32Cursor.RestartExplorerAsync(ct);
                await Dispatcher.UIThread.InvokeAsync(() =>
                {
                    RefreshFromSystem();
                    ShowToast(msg);
                });
                return JsonSerializer.Serialize(new { ok = true, message = msg });
            }

            case "request_pc_restart":
            {
                int delay = Math.Clamp(TryInt(args, "delay_seconds") ?? 5, 0, 300);
                var (confirmed, msg) = await Dispatcher.UIThread.InvokeAsync(() => PromptAndSchedulePcRestartAsync(delay));
                return JsonSerializer.Serialize(new { ok = confirmed, confirmed, message = msg });
            }

            default:
                return JsonSerializer.Serialize(new { ok = false, error = $"Unknown tool: {name}" });
        }
    }
}
