using Avalonia;
using Avalonia.Animation;
using Avalonia.Animation.Easings;
using Avalonia.Controls;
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
    private readonly ScrollViewer[] _pages;
    private static readonly int[] ChrdSizes = [0, 32, 48, 64, 96, 128];

    public MainWindow()
    {
        InitializeComponent();

        // Native FluentAvalonia WinUI 3 TitleBar integration (Windows 11 Snap Layouts + DWM Mica)
        TitleBar.ExtendsContentIntoTitleBar = true;
        TitleBar.TitleBarHitTestType = TitleBarHitTestType.Complex;
        TitleBar.Height = 46;

        _navBtns = [Nav0, Nav1, Nav2, Nav3, Nav4, Nav5];
        _pages = [Page0, Page1, Page2, Page3, Page4, Page5];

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

        int initPage = Program.InitialPage switch
        {
            "effects" or "1" => 1,
            "schemes" or "2" => 2,
            "skins" or "cross" or "3" => 3,
            "lab" or "4" => 4,
            "chrd" or "5" => 5,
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
            1 => "Invert",
            2 => "Standard",
            3 => "NoShadows",
            4 => "NoBorders",
            5 => "NoShadows+Borders",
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
}
