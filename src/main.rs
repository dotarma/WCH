//! WCH — Windows Cursor Helper
//! Lightweight native WinUI 3 (`winui3-rs` / Windows App SDK 1.8+) application with
//! live Mica/Acrylic switching, adaptive Light/Dark/System theming + TitleBarTheme sync,
//! GPU-accelerated Composition transitions (`Vector3Transition`, `ScalarTransition`,
//! `BrushTransition`, `ThemeShadow`), hidden Windows cursor/pointer tweaks,
//! 17-slot live cursor manager, and `.cur`/`.ani` binary inspector & FPS patcher.

#![windows_subsystem = "windows"]

mod ani_lab;
mod chrd_engine;
mod ui_xaml;
mod win32_cursor;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use windows::Graphics::SizeInt32;
use windows::Storage::Streams::IBuffer;
use windows::UI::Color;
use windows::UI::Xaml::Interop::TypeName;
use windows_core::{Array, EventRevoker, HSTRING, Interface, Ref, Result, implement};
use windows_numerics::Vector3;
use windows_time::TimeSpan;

use winui3::Microsoft::UI::Composition::SystemBackdrops::{MicaController, MicaKind};
use winui3::Microsoft::UI::Dispatching::DispatcherQueueTimer;
use winui3::Microsoft::UI::Windowing::TitleBarTheme;
use winui3::Microsoft::UI::Xaml::Controls::{
    Button, CheckBox, ComboBox, ComboBoxItem, Grid, Image, ScrollViewer, Slider, TextBlock,
    XamlControlsResources,
};
use winui3::Microsoft::UI::Xaml::Markup::{
    IXamlMetadataProvider, IXamlMetadataProvider_Impl, IXamlType, XamlReader, XmlnsDefinition,
};
use winui3::Microsoft::UI::Xaml::Media::Imaging::WriteableBitmap;
use winui3::Microsoft::UI::Xaml::Media::{DesktopAcrylicBackdrop, MicaBackdrop, SolidColorBrush};
use winui3::Microsoft::UI::Xaml::XamlTypeInfo::XamlControlsXamlMetaDataProvider;
use winui3::Microsoft::UI::Xaml::{
    Application, ApplicationInitializationCallback, FrameworkElement, IApplicationOverrides,
    IApplicationOverrides_Impl, LaunchActivatedEventArgs, UIElement, Visibility, Window,
};
use winui3::{PackageDependency, WindowsAppSDKVersion};

use ani_lab::{CursorInspection, inspect_cursor_file, patch_ani_jif_rate};
use chrd_engine::{
    ChrdConfig, ChrdController, ChrdMode, ChrdSpeedTier, render_preview_bgra as render_chrd_preview_bgra,
    run_self_test as run_chrd_self_test,
};
use win32_cursor::{
    CURSOR_ROLES, CursorScheme, CursorState, CurvePreset, apply_curve_preset, apply_scheme,
    expand_env, get_current_slot_paths, import_cursor_folder, list_cursor_schemes,
    mouse_speed_multiplier, pick_cursor_file, pick_folder, pick_save_ani_file,
    reload_system_cursors, render_cursor_preview_bgra, render_ico_transparent_bgra,
    reset_all_tweaks_to_defaults, restore_windows_default_scheme, set_click_lock,
    set_cursor_base_size, set_cursor_shadow, set_double_click, set_hover, set_mouse_accel,
    set_mouse_sonar, set_mouse_speed, set_mouse_trails, set_mouse_vanish,
    set_single_cursor_slot, set_snap_to_default, set_touch_viz, set_wheel_scroll, set_xmouse,
};

// ---------------------------------------------------------------------------
// IBufferByteAccess & IFrameworkElement RequestedTheme / ActualTheme COM helpers
// ---------------------------------------------------------------------------

#[windows_core::interface("905a0fef-bc53-11df-8c49-001e4fc686da")]
unsafe trait IBufferByteAccess: windows_core::IUnknown {
    unsafe fn buffer(&self, value: *mut *mut u8) -> windows_core::HRESULT;
}

fn write_bgra_to_bitmap(wb: &WriteableBitmap, bgra: &[u8]) -> Result<()> {
    let buf: IBuffer = wb.PixelBuffer()?;
    let access: IBufferByteAccess = buf.cast()?;
    unsafe {
        let mut dst: *mut u8 = std::ptr::null_mut();
        access.buffer(&mut dst).ok()?;
        if !dst.is_null() {
            std::ptr::copy_nonoverlapping(bgra.as_ptr(), dst, bgra.len());
        }
    }
    wb.Invalidate()
}

/// ElementTheme enum (0 = Default, 1 = Light, 2 = Dark) for runtime WinUI 3 theme switching.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(i32)]
enum UiThemeMode {
    System = 0,
    Light = 1,
    Dark = 2,
}

impl UiThemeMode {
    fn next(self) -> Self {
        match self {
            Self::System => Self::Dark,
            Self::Dark => Self::Light,
            Self::Light => Self::System,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }
    fn glyph(self) -> &'static str {
        match self {
            Self::System => "\u{E793}",
            Self::Dark => "\u{E708}",
            Self::Light => "\u{E706}",
        }
    }
    fn titlebar_theme(self) -> TitleBarTheme {
        match self {
            Self::System => TitleBarTheme::UseDefaultAppMode,
            Self::Light => TitleBarTheme::Light,
            Self::Dark => TitleBarTheme::Dark,
        }
    }
}

/// Calls `IFrameworkElement::SetRequestedTheme(ElementTheme)` directly via vtable slot immediately before `IsLoaded`.
fn set_element_requested_theme(fe: &FrameworkElement, mode: UiThemeMode) -> Result<()> {
    unsafe {
        let vtbl = Interface::vtable(fe);
        let is_loaded_slot = (&vtbl.IsLoaded as *const _) as *const usize;
        let set_req_fn: unsafe extern "system" fn(*mut core::ffi::c_void, i32) -> windows_core::HRESULT =
            std::mem::transmute(*is_loaded_slot.offset(-1));
        set_req_fn(Interface::as_raw(fe), mode as i32).ok()
    }
}

/// Reads `IFrameworkElement::ActualTheme()` directly via vtable slot immediately after `IsLoaded` (1 = Light, 2 = Dark).
fn get_element_actual_is_light(fe: &FrameworkElement) -> bool {
    unsafe {
        let vtbl = Interface::vtable(fe);
        let is_loaded_slot = (&vtbl.IsLoaded as *const _) as *const usize;
        let get_actual_fn: unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT =
            std::mem::transmute(*is_loaded_slot.offset(1));
        let mut actual: i32 = 2;
        let _ = get_actual_fn(Interface::as_raw(fe), &mut actual);
        actual == 1
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum BackdropMode {
    MicaBase,
    MicaAlt,
    Acrylic,
}

impl BackdropMode {
    fn next(self) -> Self {
        match self {
            Self::MicaBase => Self::MicaAlt,
            Self::MicaAlt => Self::Acrylic,
            Self::Acrylic => Self::MicaBase,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::MicaBase => "Mica",
            Self::MicaAlt => "Mica Alt",
            Self::Acrylic => "Acrylic",
        }
    }
}

fn apply_backdrop(window: &Window, mode: BackdropMode) -> BackdropMode {
    let mica_ok = MicaController::IsSupported().unwrap_or(false);
    match mode {
        BackdropMode::MicaBase if mica_ok => {
            if let Ok(m) = MicaBackdrop::new() {
                let _ = m.SetKind(MicaKind::Base);
                if window.SetSystemBackdrop(&m).is_ok() {
                    return BackdropMode::MicaBase;
                }
            }
        }
        BackdropMode::MicaAlt if mica_ok => {
            if let Ok(m) = MicaBackdrop::new() {
                let _ = m.SetKind(MicaKind::BaseAlt);
                if window.SetSystemBackdrop(&m).is_ok() {
                    return BackdropMode::MicaAlt;
                }
            }
        }
        _ => {}
    }
    if let Ok(ac) = DesktopAcrylicBackdrop::new() {
        let _ = window.SetSystemBackdrop(&ac);
    }
    BackdropMode::Acrylic
}

fn sync_titlebar_theme(window: &Window, mode: UiThemeMode, is_light: bool) {
    if let Ok(app_win) = window.AppWindow() {
        if let Ok(tb) = app_win.TitleBar() {
            let _ = tb.SetPreferredTheme(mode.titlebar_theme());
            let transparent = Color { A: 0, R: 0, G: 0, B: 0 };
            let _ = tb.SetButtonBackgroundColor(Some(transparent));
            let _ = tb.SetButtonInactiveBackgroundColor(Some(transparent));
            let fg = if is_light {
                Color { A: 255, R: 24, G: 28, B: 36 }
            } else {
                Color { A: 255, R: 242, G: 245, B: 250 }
            };
            let fg_inactive = Color { A: 140, R: fg.R, G: fg.G, B: fg.B };
            let _ = tb.SetButtonForegroundColor(Some(fg));
            let _ = tb.SetButtonInactiveForegroundColor(Some(fg_inactive));
        }
    }
}

// ---------------------------------------------------------------------------
// Theme-Adaptive Anti-Aliased Acceleration Curve Graph Renderer (240x138 BGRA)
// ---------------------------------------------------------------------------

fn render_curve_graph_bgra(preset: CurvePreset, enhance_on: bool, phase: f64, is_light: bool) -> Vec<u8> {
    let w = 240usize;
    let h = 138usize;
    let mut buf = vec![0u8; w * h * 4];

    let (bg_b, bg_g, bg_r) = if is_light { (246u8, 241, 238) } else { (30u8, 21, 18) };
    let (gr_b, gr_g, gr_r) = if is_light { (226u8, 220, 214) } else { (44u8, 36, 30) };
    let (ax_b, ax_g, ax_r) = if is_light { (168u8, 158, 150) } else { (108u8, 96, 86) };
    let (rf_b, rf_g, rf_r) = if is_light { (188u8, 178, 170) } else { (88u8, 78, 72) };

    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let on_grid = (x > 14 && x < w - 12 && (x - 14) % 42 == 0)
                || (y > 10 && y < h - 14 && (y - 10) % 28 == 0);
            let on_axis = (x == 14 && y >= 10 && y <= h - 14) || (y == h - 14 && x >= 14 && x <= w - 12);
            if on_axis {
                buf[i] = ax_b; buf[i + 1] = ax_g; buf[i + 2] = ax_r; buf[i + 3] = 255;
            } else if on_grid {
                buf[i] = gr_b; buf[i + 1] = gr_g; buf[i + 2] = gr_r; buf[i + 3] = 255;
            } else {
                buf[i] = bg_b; buf[i + 1] = bg_g; buf[i + 2] = bg_r; buf[i + 3] = 255;
            }
        }
    }

    let plot_x0 = 16.0f64;
    let plot_x1 = (w - 14) as f64;
    let plot_y0 = 12.0f64;
    let plot_y1 = (h - 16) as f64;
    let pw = plot_x1 - plot_x0;
    let ph = plot_y1 - plot_y0;

    for step in 0..220 {
        if (step / 5) % 2 == 0 {
            let t = step as f64 / 219.0;
            let px = (plot_x0 + t * pw).round() as usize;
            let py = (plot_y1 - t * ph).round() as usize;
            if px < w && py < h {
                let i = (py * w + px) * 4;
                buf[i] = rf_b; buf[i + 1] = rf_g; buf[i + 2] = rf_r; buf[i + 3] = 255;
            }
        }
    }

    let eval_y = |u: f64| -> f64 {
        if !enhance_on {
            return u;
        }
        match preset {
            CurvePreset::RawLinear1to1 => u,
            CurvePreset::WindowsDefault => (0.28 * u + 0.72 * u.powf(1.85)).clamp(0.0, 1.0),
            CurvePreset::PrecisionLowSens => (0.45 * u + 0.55 * u.powf(2.6)).clamp(0.0, 1.0),
            CurvePreset::FastFlick => (0.15 * u + 0.85 * u.powf(1.35)).clamp(0.0, 1.0),
        }
    };

    let mut blend_px = |x: i32, y: i32, b: u8, g: u8, r: u8, a: f64| {
        if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
            return;
        }
        let i = (y as usize * w + x as usize) * 4;
        let a = a.clamp(0.0, 1.0);
        buf[i] = (buf[i] as f64 * (1.0 - a) + b as f64 * a) as u8;
        buf[i + 1] = (buf[i + 1] as f64 * (1.0 - a) + g as f64 * a) as u8;
        buf[i + 2] = (buf[i + 2] as f64 * (1.0 - a) + r as f64 * a) as u8;
    };

    let (cb, cg, cr) = if !enhance_on || preset == CurvePreset::RawLinear1to1 {
        if is_light { (110u8, 165, 16) } else { (165u8, 232, 86) }
    } else if is_light {
        (196u8, 103, 0) // Windows 11 Light Fluent Accent Blue #0067C0
    } else {
        (248u8, 189, 56) // Dark Fluent Electric Sky #38BDF8
    };

    for px in plot_x0 as i32..=plot_x1 as i32 {
        let u = (px as f64 - plot_x0) / pw;
        let y_val = eval_y(u);
        let cy = plot_y1 - y_val * ph;

        for fy in (cy.ceil() as i32)..=(plot_y1 as i32) {
            let fade = ((plot_y1 - fy as f64) / ph).clamp(0.0, 1.0) * 0.16;
            blend_px(px, fy, cb, cg, cr, fade);
        }

        for dy in -3..=3 {
            let py = cy.round() as i32 + dy;
            let dist = (py as f64 - cy).abs();
            if dist < 2.6 {
                let core = (1.0 - (dist / 1.45).min(1.0)).powf(1.4);
                let glow = (1.0 - (dist / 2.6).min(1.0)) * 0.35;
                blend_px(px, py, cb, cg, cr, (core + glow).min(1.0));
            }
        }
    }

    let bead_u = 0.5 * (1.0 - (phase * std::f64::consts::TAU).cos());
    let bx = plot_x0 + bead_u * pw;
    let by = plot_y1 - eval_y(bead_u) * ph;
    let (dot_b, dot_g, dot_r) = if is_light { (255u8, 255, 255) } else { (255u8, 255, 255) };
    for dy in -6..=6 {
        for dx in -6..=6 {
            let d = (dx as f64).hypot(dy as f64);
            if d < 5.8 {
                let halo = (1.0 - d / 5.8).powf(2.0) * 0.6;
                blend_px(bx.round() as i32 + dx, by.round() as i32 + dy, cb, cg, cr, halo);
            }
            if d < 2.6 {
                blend_px(bx.round() as i32 + dx, by.round() as i32 + dy, dot_b, dot_g, dot_r, 1.0 - d / 2.8);
            }
        }
    }

    buf
}

// ---------------------------------------------------------------------------
// App State & WinUI 3 Application Subclass
// ---------------------------------------------------------------------------

struct AppShared {
    suppress_events: bool,
    state: CursorState,
    schemes: Vec<CursorScheme>,
    slot_paths: Vec<String>,
    selected_slot: usize,
    lab_file: Option<PathBuf>,
    lab_info: Option<CursorInspection>,
    toast_ticks_left: i32,
    anim_tick: u32,
    active_page: usize,
    pending_page_reveal: Option<usize>,
    theme_mode: UiThemeMode,
    backdrop_mode: BackdropMode,
    reload_angle: f32,
    chrd: ChrdController,
    chrd_cfg: ChrdConfig,
}

#[implement(IApplicationOverrides, IXamlMetadataProvider)]
struct WchApp {
    provider: XamlControlsXamlMetaDataProvider,
    smoke_ticks: Option<u32>,
    initial_theme: UiThemeMode,
    initial_page: usize,
    window: Mutex<Option<Window>>,
}

impl IXamlMetadataProvider_Impl for WchApp_Impl {
    fn GetXamlType(&self, r#type: &TypeName) -> Result<IXamlType> {
        self.provider.GetXamlType(r#type)
    }
    fn GetXamlTypeByFullName(&self, full_name: &HSTRING) -> Result<IXamlType> {
        self.provider.GetXamlTypeByFullName(full_name)
    }
    fn GetXmlnsDefinitions(&self) -> Result<Array<XmlnsDefinition>> {
        self.provider.GetXmlnsDefinitions()
    }
}

impl IApplicationOverrides_Impl for WchApp_Impl {
    fn OnLaunched(&self, _args: Ref<LaunchActivatedEventArgs>) -> Result<()> {
        let app = Application::Current()?;
        let resources = XamlControlsResources::new()?;
        app.Resources()?.MergedDictionaries()?.Append(&resources)?;

        let window = Window::new()?;
        window.SetTitle(&HSTRING::from("WCH — Windows Cursor Helper"))?;

        let actual_backdrop = apply_backdrop(&window, BackdropMode::MicaBase);

        let root_obj = XamlReader::Load(&HSTRING::from(ui_xaml::MAIN_XAML))?;
        let root_grid: Grid = root_obj.cast()?;
        let root_fe: FrameworkElement = root_grid.cast()?;

        if self.initial_theme != UiThemeMode::System {
            let _ = set_element_requested_theme(&root_fe, self.initial_theme);
        }

        window.SetContent(&root_grid)?;
        window.SetExtendsContentIntoTitleBar(true)?;

        if let Ok(tb_el) = root_fe.FindName(&HSTRING::from("AppTitleBar")) {
            if let Ok(tb_ui) = tb_el.cast::<UIElement>() {
                let _ = window.SetTitleBar(&tb_ui);
            }
        }

        if let Ok(app_win) = window.AppWindow() {
            let _ = app_win.Resize(SizeInt32 { Width: 1120, Height: 824 });
            if let Some(ico) = find_asset_path("wch.ico") {
                let _ = app_win.SetIcon(&HSTRING::from(ico.to_string_lossy().as_ref()));
            }
        }

        let is_light = get_element_actual_is_light(&root_fe);
        sync_titlebar_theme(&window, self.initial_theme, is_light);

        wire_ui(&root_fe, &window, self.smoke_ticks, self.initial_theme, actual_backdrop, self.initial_page)?;

        window.Activate()?;
        *self.window.lock().unwrap() = Some(window);
        Ok(())
    }
}

fn find_asset_path(name: &str) -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors().take(5) {
            let cand = ancestor.join("assets").join(name);
            if cand.exists() {
                return Some(cand);
            }
        }
    }
    let cwd_cand = PathBuf::from("assets").join(name);
    if cwd_cand.exists() { Some(cwd_cand) } else { None }
}

fn find_el<T: Interface>(root: &FrameworkElement, name: &str) -> Result<T> {
    root.FindName(&HSTRING::from(name))?.cast()
}

/// Wraps `EventRevoker` for UI-thread-only cleanup inside `Window::Closed` (WinUI 3 callbacks run on STA).
struct SendRevoker(#[allow(dead_code)] EventRevoker);
unsafe impl Send for SendRevoker {}

fn wire_ui(
    root: &FrameworkElement,
    window: &Window,
    smoke_ticks: Option<u32>,
    initial_theme: UiThemeMode,
    initial_backdrop: BackdropMode,
    initial_page: usize,
) -> Result<()> {
    // Store all EventRevokers in a clean lifetime bag released on Window::Closed (zero leaks!)
    let revokers: Arc<Mutex<Vec<SendRevoker>>> = Arc::new(Mutex::new(Vec::new()));
    let keep = |rev: EventRevoker| {
        revokers.lock().unwrap().push(SendRevoker(rev));
    };

    if let Ok(tb_img) = find_el::<Image>(root, "TitleBarIcon") {
        if let Some(ico_path) = find_asset_path("wch.ico") {
            let bgra = render_ico_transparent_bgra(&ico_path.to_string_lossy(), 32);
            if let Ok(wb) = WriteableBitmap::CreateInstanceWithDimensions(32, 32) {
                let _ = write_bgra_to_bitmap(&wb, &bgra);
                let _ = tb_img.SetSource(&wb);
            }
        }
    }

    let state = CursorState::read_from_system();
    let schemes = list_cursor_schemes();
    let slot_paths = get_current_slot_paths();
    let init_chrd_cfg = ChrdConfig::default();
    let init_chrd_report = run_chrd_self_test(init_chrd_cfg);

    let shared = Arc::new(Mutex::new(AppShared {
        suppress_events: true,
        state,
        schemes,
        slot_paths,
        selected_slot: 0,
        lab_file: None,
        lab_info: None,
        toast_ticks_left: 0,
        anim_tick: 0,
        active_page: initial_page.min(4),
        pending_page_reveal: Some(initial_page.min(4)),
        theme_mode: initial_theme,
        backdrop_mode: initial_backdrop,
        reload_angle: 0.0,
        chrd: ChrdController::new(init_chrd_report.monitor_hz),
        chrd_cfg: init_chrd_cfg,
    }));

    // Lookup controls
    let title_scheme_pill: TextBlock = find_el(root, "TitleSchemePill")?;
    let txt_backdrop_mode: TextBlock = find_el(root, "TxtBackdropMode")?;
    let txt_theme_mode: TextBlock = find_el(root, "TxtThemeMode")?;
    let icon_theme_mode: TextBlock = find_el(root, "IconThemeMode")?;
    let _ = txt_backdrop_mode.SetText(&HSTRING::from(initial_backdrop.label()));
    let _ = txt_theme_mode.SetText(&HSTRING::from(initial_theme.label()));
    let _ = icon_theme_mode.SetText(&HSTRING::from(initial_theme.glyph()));

    let live_stats_text: TextBlock = find_el(root, "LiveStatsText")?;
    let live_dot: UIElement = find_el(root, "LiveDot")?;
    let live_card: UIElement = find_el(root, "LiveCard")?;
    let icon_reload: UIElement = find_el(root, "IconReload")?;
    let nav_pill: UIElement = find_el(root, "NavPill")?;
    let toast_banner: UIElement = find_el(root, "ToastBanner")?;
    let toast_text: TextBlock = find_el(root, "ToastText")?;

    // Set CenterPoint for clean centered rotation/scale animations!
    let _ = icon_reload.SetCenterPoint(Vector3 { x: 6.0, y: 6.0, z: 0.0 });
    let _ = live_card.SetCenterPoint(Vector3 { x: 105.0, y: 95.0, z: 0.0 });
    // Elevate ToastBanner on Z=32 so its ThemeShadow casts genuine Composition depth!
    let _ = toast_banner.SetTranslation(Vector3 { x: 0.0, y: 14.0, z: 32.0 });

    // Subtle tactile hover scale micro-animation on the Live Pointer card
    {
        let lc1 = live_card.clone();
        let lc2 = live_card.clone();
        keep(live_card.PointerEntered(move |_, _| {
            let _ = lc1.SetScale(Vector3 { x: 1.022, y: 1.022, z: 1.0 });
            Ok(())
        })?);
        keep(live_card.PointerExited(move |_, _| {
            let _ = lc2.SetScale(Vector3 { x: 1.0, y: 1.0, z: 1.0 });
            Ok(())
        })?);
    }

    let nav_bgs: Vec<Grid> = (0..5).map(|i| find_el(root, &format!("NavBg{i}"))).collect::<Result<_>>()?;
    let nav_btns: Vec<Button> = (0..5).map(|i| find_el(root, &format!("NavBtn{i}"))).collect::<Result<_>>()?;
    let pages: Vec<ScrollViewer> = (0..5).map(|i| find_el(root, &format!("Page{i}"))).collect::<Result<_>>()?;

    // Page 0 controls
    let slider_size: Slider = find_el(root, "SliderCursorSize")?;
    let val_size: TextBlock = find_el(root, "ValCursorSize")?;
    let slider_speed: Slider = find_el(root, "SliderMouseSpeed")?;
    let val_speed: TextBlock = find_el(root, "ValMouseSpeed")?;
    let chk_enhance: CheckBox = find_el(root, "ChkEnhancePrecision")?;
    let combo_curve: ComboBox = find_el(root, "ComboCurve")?;
    let slider_hover_t: Slider = find_el(root, "SliderHoverTime")?;
    let val_hover_t: TextBlock = find_el(root, "ValHoverTime")?;
    let slider_hover_b: Slider = find_el(root, "SliderHoverBox")?;
    let val_hover_b: TextBlock = find_el(root, "ValHoverBox")?;
    let slider_dc_t: Slider = find_el(root, "SliderDblClickTime")?;
    let val_dc_t: TextBlock = find_el(root, "ValDblClickTime")?;
    let slider_dc_b: Slider = find_el(root, "SliderDblClickBox")?;
    let val_dc_b: TextBlock = find_el(root, "ValDblClickBox")?;

    // Page 1 controls
    let chk_shadow: CheckBox = find_el(root, "ChkShadow")?;
    let chk_sonar: CheckBox = find_el(root, "ChkSonar")?;
    let chk_vanish: CheckBox = find_el(root, "ChkVanish")?;
    let chk_snap: CheckBox = find_el(root, "ChkSnapTo")?;
    let chk_contact: CheckBox = find_el(root, "ChkContactViz")?;
    let chk_gesture: CheckBox = find_el(root, "ChkGestureViz")?;
    let slider_trails: Slider = find_el(root, "SliderTrails")?;
    let val_trails: TextBlock = find_el(root, "ValTrails")?;
    let chk_xm_track: CheckBox = find_el(root, "ChkXMouseTrack")?;
    let chk_xm_raise: CheckBox = find_el(root, "ChkXMouseRaise")?;
    let slider_xm_delay: Slider = find_el(root, "SliderXMouseDelay")?;
    let val_xm_delay: TextBlock = find_el(root, "ValXMouseDelay")?;
    let chk_cl: CheckBox = find_el(root, "ChkClickLock")?;
    let slider_cl_ms: Slider = find_el(root, "SliderClickLockMs")?;
    let val_cl_ms: TextBlock = find_el(root, "ValClickLockMs")?;
    let slider_scroll_l: Slider = find_el(root, "SliderScrollLines")?;
    let val_scroll_l: TextBlock = find_el(root, "ValScrollLines")?;
    let slider_scroll_c: Slider = find_el(root, "SliderScrollChars")?;
    let val_scroll_c: TextBlock = find_el(root, "ValScrollChars")?;

    // Page 2 controls
    let combo_schemes: ComboBox = find_el(root, "ComboSchemes")?;
    let combo_slot_role: ComboBox = find_el(root, "ComboSlotRole")?;
    let txt_slot_path: TextBlock = find_el(root, "TxtSlotPath")?;
    let slot_preview_img: Image = find_el(root, "SlotPreviewImg")?;
    let slot_preview_lbl: TextBlock = find_el(root, "SlotPreviewLabel")?;

    // Page 3 (.ani Lab) controls
    let lab_preview_img: Image = find_el(root, "LabPreviewImg")?;
    let lab_badge: TextBlock = find_el(root, "LabFormatBadge")?;
    let txt_lab_details: TextBlock = find_el(root, "TxtLabDetails")?;
    let slider_patch_jif: Slider = find_el(root, "SliderPatchJif")?;
    let val_patch_jif: TextBlock = find_el(root, "ValPatchJif")?;

    // Page 4 (Built-in CHRD 144Hz+ VSync) controls
    let chrd_status_badge: TextBlock = find_el(root, "ChrdStatusBadge")?;
    let txt_chrd_headline: TextBlock = find_el(root, "TxtChrdHeadline")?;
    let txt_chrd_toggle: TextBlock = find_el(root, "TxtChrdToggle")?;
    let combo_chrd_mode: ComboBox = find_el(root, "ComboChrdMode")?;
    let combo_chrd_speed: ComboBox = find_el(root, "ComboChrdSpeed")?;
    let combo_chrd_size: ComboBox = find_el(root, "ComboChrdSize")?;
    let chk_chrd_outline: CheckBox = find_el(root, "ChkChrdOutline")?;
    let chrd_preview_img: Image = find_el(root, "ChrdPreviewImg")?;
    let txt_chrd_details: TextBlock = find_el(root, "TxtChrdDetails")?;

    // Populate initial measured DWM VSync & safe self-test readout on CHRD tab
    let _ = txt_chrd_headline.SetText(&HSTRING::from(format!(
        "Monitor DWM VSync: {:.1} Hz ({:.2} ms/frame) · {}×{} px",
        init_chrd_report.monitor_hz,
        1000.0 / init_chrd_report.monitor_hz.max(1.0),
        init_chrd_report.cursor_size,
        init_chrd_report.cursor_size,
    )));
    let _ = chrd_status_badge.SetText(&HSTRING::from(format!(
        "Idle · {:.0} Hz Ready",
        init_chrd_report.monitor_hz
    )));
    let _ = txt_chrd_details.SetText(&HSTRING::from(init_chrd_report.format_summary()));

    // Live Bitmaps
    let wb_live_arrow = WriteableBitmap::CreateInstanceWithDimensions(76, 76)?;
    let wb_live_busy = WriteableBitmap::CreateInstanceWithDimensions(76, 76)?;
    let wb_curve = WriteableBitmap::CreateInstanceWithDimensions(240, 138)?;
    let wb_slot = WriteableBitmap::CreateInstanceWithDimensions(116, 116)?;
    let wb_lab = WriteableBitmap::CreateInstanceWithDimensions(136, 136)?;
    let wb_chrd = WriteableBitmap::CreateInstanceWithDimensions(148, 148)?;

    find_el::<Image>(root, "LiveArrowPreview")?.SetSource(&wb_live_arrow)?;
    find_el::<Image>(root, "LiveBusyPreview")?.SetSource(&wb_live_busy)?;
    find_el::<Image>(root, "CurveCanvasImg")?.SetSource(&wb_curve)?;
    slot_preview_img.SetSource(&wb_slot)?;
    lab_preview_img.SetSource(&wb_lab)?;
    chrd_preview_img.SetSource(&wb_chrd)?;

    // Helper: show ThemeShadow-elevated floating ToastBanner
    let show_toast = {
        let sh = shared.clone();
        let tb = toast_banner.clone();
        let tt = toast_text.clone();
        move |msg: &str| {
            let _ = tt.SetText(&HSTRING::from(msg));
            let _ = tb.SetTranslation(Vector3 { x: 0.0, y: 0.0, z: 32.0 });
            let _ = tb.SetOpacity(1.0);
            sh.lock().unwrap().toast_ticks_left = 75;
        }
    };

    // Helper: update nav tab active tint via Border.BackgroundTransition respecting Light/Dark theme
    let update_nav_brushes = {
        let root_fe = root.clone();
        let nav_bgs = nav_bgs.clone();
        move |active_idx: usize| {
            let is_light = get_element_actual_is_light(&root_fe);
            let active_col = if is_light {
                Color { A: 18, R: 0, G: 0, B: 0 }
            } else {
                Color { A: 24, R: 255, G: 255, B: 255 }
            };
            let active_b = SolidColorBrush::CreateInstanceWithColor(active_col);
            let transp_b = SolidColorBrush::CreateInstanceWithColor(Color { A: 0, R: 0, G: 0, B: 0 });
            if let (Ok(ab), Ok(tb)) = (active_b, transp_b) {
                for (i, b) in nav_bgs.iter().enumerate() {
                    let _ = b.SetBackground(if i == active_idx { &ab } else { &tb });
                }
            }
        }
    };

    // React dynamically when Windows OS Dark/Light mode changes while in System theme
    {
        let sh = shared.clone();
        let win = window.clone();
        let upd_nav = update_nav_brushes.clone();
        keep(root.ActualThemeChanged(move |sender, _| {
            if let Some(fe) = sender.as_ref() {
                let (mode, active_p) = {
                    let app = sh.lock().unwrap();
                    (app.theme_mode, app.active_page)
                };
                let is_light = get_element_actual_is_light(fe);
                sync_titlebar_theme(&win, mode, is_light);
                upd_nav(active_p);
            }
            Ok(())
        })?);
    }

    // TitleBar Quick Switchers: Backdrop (Mica / Mica Alt / Acrylic) & Theme (System / Dark / Light)
    {
        let sh = shared.clone();
        let win = window.clone();
        let lbl = txt_backdrop_mode.clone();
        let toast = show_toast.clone();
        keep(find_el::<Button>(root, "BtnCycleBackdrop")?.Click(move |_, _| {
            let next = {
                let mut app = sh.lock().unwrap();
                let n = app.backdrop_mode.next();
                let actual = apply_backdrop(&win, n);
                app.backdrop_mode = actual;
                actual
            };
            let _ = lbl.SetText(&HSTRING::from(next.label()));
            toast(&format!("Backdrop → {}", next.label()));
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let win = window.clone();
        let root_fe = root.clone();
        let lbl = txt_theme_mode.clone();
        let icn = icon_theme_mode.clone();
        let upd_nav = update_nav_brushes.clone();
        let toast = show_toast.clone();
        keep(find_el::<Button>(root, "BtnCycleTheme")?.Click(move |_, _| {
            let (next, active_p) = {
                let mut app = sh.lock().unwrap();
                app.theme_mode = app.theme_mode.next();
                (app.theme_mode, app.active_page)
            };
            let _ = set_element_requested_theme(&root_fe, next);
            let is_light = get_element_actual_is_light(&root_fe);
            sync_titlebar_theme(&win, next, is_light);
            upd_nav(active_p);
            let _ = lbl.SetText(&HSTRING::from(next.label()));
            let _ = icn.SetText(&HSTRING::from(next.glyph()));
            toast(&format!("Theme → {} mode", next.label()));
            Ok(())
        })?);
    }

    // Helper: sync all controls from CursorState
    let sync_ui_from_state = {
        let sh = shared.clone();
        let title_scheme_pill = title_scheme_pill.clone();
        let live_stats_text = live_stats_text.clone();
        let slider_size = slider_size.clone();
        let val_size = val_size.clone();
        let slider_speed = slider_speed.clone();
        let val_speed = val_speed.clone();
        let chk_enhance = chk_enhance.clone();
        let combo_curve = combo_curve.clone();
        let slider_hover_t = slider_hover_t.clone();
        let val_hover_t = val_hover_t.clone();
        let slider_hover_b = slider_hover_b.clone();
        let val_hover_b = val_hover_b.clone();
        let slider_dc_t = slider_dc_t.clone();
        let val_dc_t = val_dc_t.clone();
        let slider_dc_b = slider_dc_b.clone();
        let val_dc_b = val_dc_b.clone();
        let chk_shadow = chk_shadow.clone();
        let chk_sonar = chk_sonar.clone();
        let chk_vanish = chk_vanish.clone();
        let chk_snap = chk_snap.clone();
        let chk_contact = chk_contact.clone();
        let chk_gesture = chk_gesture.clone();
        let slider_trails = slider_trails.clone();
        let val_trails = val_trails.clone();
        let chk_xm_track = chk_xm_track.clone();
        let chk_xm_raise = chk_xm_raise.clone();
        let slider_xm_delay = slider_xm_delay.clone();
        let val_xm_delay = val_xm_delay.clone();
        let chk_cl = chk_cl.clone();
        let slider_cl_ms = slider_cl_ms.clone();
        let val_cl_ms = val_cl_ms.clone();
        let slider_scroll_l = slider_scroll_l.clone();
        let val_scroll_l = val_scroll_l.clone();
        let slider_scroll_c = slider_scroll_c.clone();
        let val_scroll_c = val_scroll_c.clone();
        let combo_schemes = combo_schemes.clone();
        let txt_slot_path = txt_slot_path.clone();
        let slot_preview_lbl = slot_preview_lbl.clone();
        move || {
            let mut app = sh.lock().unwrap();
            app.suppress_events = true;
            let st = app.state.clone();

            let _ = title_scheme_pill.SetText(&HSTRING::from(st.active_scheme.as_str()));
            let mult = mouse_speed_multiplier(st.mouse_speed);
            let _ = live_stats_text.SetText(&HSTRING::from(format!(
                "{}px · {}/20 ({:.2}x) · Hover {}ms",
                st.cursor_base_size, st.mouse_speed, mult, st.hover_time_ms
            )));

            let _ = slider_size.SetValue(st.cursor_base_size as f64);
            let _ = val_size.SetText(&HSTRING::from(format!("{} px", st.cursor_base_size)));

            let _ = slider_speed.SetValue(st.mouse_speed as f64);
            let _ = val_speed.SetText(&HSTRING::from(format!("{}/20 · {:.3}x", st.mouse_speed, mult)));

            let _ = chk_enhance.SetIsChecked(Some(st.enhance_precision));
            let cidx = match st.curve_preset {
                CurvePreset::WindowsDefault => 0,
                CurvePreset::RawLinear1to1 => 1,
                CurvePreset::PrecisionLowSens => 2,
                CurvePreset::FastFlick => 3,
            };
            let _ = combo_curve.SetSelectedIndex(cidx);

            let _ = slider_hover_t.SetValue(st.hover_time_ms as f64);
            let _ = val_hover_t.SetText(&HSTRING::from(format!("{} ms", st.hover_time_ms)));
            let _ = slider_hover_b.SetValue(st.hover_width as f64);
            let _ = val_hover_b.SetText(&HSTRING::from(format!("{} × {} px", st.hover_width, st.hover_height)));

            let _ = slider_dc_t.SetValue(st.double_click_ms as f64);
            let _ = val_dc_t.SetText(&HSTRING::from(format!("{} ms", st.double_click_ms)));
            let _ = slider_dc_b.SetValue(st.double_click_width as f64);
            let _ = val_dc_b.SetText(&HSTRING::from(format!("{} × {} px", st.double_click_width, st.double_click_height)));

            let _ = chk_shadow.SetIsChecked(Some(st.cursor_shadow));
            let _ = chk_sonar.SetIsChecked(Some(st.mouse_sonar));
            let _ = chk_vanish.SetIsChecked(Some(st.mouse_vanish));
            let _ = chk_snap.SetIsChecked(Some(st.snap_to_default));
            let _ = chk_contact.SetIsChecked(Some(st.contact_viz));
            let _ = chk_gesture.SetIsChecked(Some(st.gesture_viz));

            let _ = slider_trails.SetValue(st.mouse_trails as f64);
            let tr_lbl = if st.mouse_trails < 2 { "Off (0)".to_string() } else { format!("{} trails", st.mouse_trails) };
            let _ = val_trails.SetText(&HSTRING::from(tr_lbl));

            let _ = chk_xm_track.SetIsChecked(Some(st.xmouse_tracking));
            let _ = chk_xm_raise.SetIsChecked(Some(st.xmouse_autoraise));
            let _ = slider_xm_delay.SetValue(st.xmouse_delay_ms as f64);
            let _ = val_xm_delay.SetText(&HSTRING::from(format!("{} ms", st.xmouse_delay_ms)));

            let _ = chk_cl.SetIsChecked(Some(st.click_lock));
            let _ = slider_cl_ms.SetValue(st.click_lock_ms as f64);
            let _ = val_cl_ms.SetText(&HSTRING::from(format!("{} ms", st.click_lock_ms)));

            let _ = slider_scroll_l.SetValue(st.wheel_scroll_lines as f64);
            let _ = val_scroll_l.SetText(&HSTRING::from(format!("{} lines", st.wheel_scroll_lines)));
            let _ = slider_scroll_c.SetValue(st.wheel_scroll_chars as f64);
            let _ = val_scroll_c.SetText(&HSTRING::from(format!("{} chars", st.wheel_scroll_chars)));

            if let Ok(items) = combo_schemes.Items() {
                let _ = items.Clear();
                let mut active_idx: i32 = 0;
                for (idx, sc) in app.schemes.iter().enumerate() {
                    if let (Ok(ci), Ok(tb)) = (ComboBoxItem::new(), TextBlock::new()) {
                        let tag = if sc.is_user { " [User]" } else { "" };
                        let _ = tb.SetText(&HSTRING::from(format!("{}{}", sc.name, tag)));
                        let _ = ci.SetContent(&tb);
                        let _ = items.Append(&ci);
                    }
                    if sc.name.eq_ignore_ascii_case(&st.active_scheme) {
                        active_idx = idx as i32;
                    }
                }
                if !app.schemes.is_empty() {
                    let _ = combo_schemes.SetSelectedIndex(active_idx);
                }
            }

            let sel = app.selected_slot.min(16);
            let p_str = app.slot_paths.get(sel).cloned().unwrap_or_default();
            let _ = txt_slot_path.SetText(&HSTRING::from(if p_str.is_empty() { "(Windows System Default)" } else { p_str.as_str() }));
            let _ = slot_preview_lbl.SetText(&HSTRING::from(CURSOR_ROLES[sel].display_name));

            app.suppress_events = false;
        }
    };

    if let Ok(items) = combo_slot_role.Items() {
        for (i, r) in CURSOR_ROLES.iter().enumerate() {
            if let (Ok(ci), Ok(tb)) = (ComboBoxItem::new(), TextBlock::new()) {
                let _ = tb.SetText(&HSTRING::from(format!("{:02}. {} ({})", i + 1, r.display_name, r.reg_name)));
                let _ = ci.SetContent(&tb);
                let _ = items.Append(&ci);
            }
        }
        let _ = combo_slot_role.SetSelectedIndex(0);
    }

    sync_ui_from_state();

    // Helper: inspect file in .ani Lab
    let load_lab_file = {
        let sh = shared.clone();
        let badge = lab_badge.clone();
        let details = txt_lab_details.clone();
        let slider_jif = slider_patch_jif.clone();
        let val_jif = val_patch_jif.clone();
        move |path: PathBuf| match inspect_cursor_file(&path) {
            Ok(info) => {
                let kind_txt = if info.is_ani {
                    format!(".ANI · {}f @ {:.1} FPS", info.frame_count, info.fps)
                } else {
                    format!(".CUR · {} DPI sizes", info.entries.len())
                };
                let _ = badge.SetText(&HSTRING::from(kind_txt));
                let mut lines = Vec::new();
                lines.push(format!("File   : {} ({:.1} KB)", info.file_name, info.file_size as f64 / 1024.0));
                if info.is_ani {
                    if !info.title.is_empty() { lines.push(format!("Title  : {}", info.title)); }
                    if !info.author.is_empty() { lines.push(format!("Author : {}", info.author)); }
                    lines.push(format!(
                        "Timing : {} frames / {} steps · JifRate={} ({:.1} FPS · {:.0} ms/loop)",
                        info.frame_count, info.step_count, info.jif_rate, info.fps, info.cycle_ms
                    ));
                    let _ = slider_jif.SetValue(info.jif_rate.clamp(1, 10) as f64);
                    let _ = val_jif.SetText(&HSTRING::from(format!("JifRate = {} ({:.1} FPS)", info.jif_rate, info.fps)));
                }
                lines.push("Embedded DPI Images:".to_string());
                for e in &info.entries {
                    lines.push(format!(
                        "  • {:>3}×{:<3} px  hot=({:>3},{:>3})  {}  ({:.1} KB)",
                        e.width, e.height, e.hot_x, e.hot_y, e.format_desc, e.bytes as f64 / 1024.0
                    ));
                }
                let _ = details.SetText(&HSTRING::from(lines.join("\n")));
                let mut app = sh.lock().unwrap();
                app.lab_file = Some(path);
                app.lab_info = Some(info);
            }
            Err(err) => {
                let _ = badge.SetText(&HSTRING::from("Invalid file"));
                let _ = details.SetText(&HSTRING::from(err));
            }
        }
    };

    // Animated tab switching with next-frame GPU Composition slide-up + fade-in
    let switch_page = {
        let sh = shared.clone();
        let nav_pill = nav_pill.clone();
        let upd_nav = update_nav_brushes.clone();
        let pages = pages.clone();
        move |idx: usize| {
            {
                let mut app = sh.lock().unwrap();
                app.active_page = idx;
                app.pending_page_reveal = Some(idx);
            }
            let _ = nav_pill.SetTranslation(Vector3 { x: 0.0, y: (idx as f32) * 50.0, z: 0.0 });
            upd_nav(idx);
            for (i, p) in pages.iter().enumerate() {
                if let Ok(ui) = p.cast::<UIElement>() {
                    if i == idx {
                        let _ = ui.SetVisibility(Visibility::Visible);
                        let _ = ui.SetOpacity(0.0);
                        let _ = ui.SetTranslation(Vector3 { x: 0.0, y: 20.0, z: 0.0 });
                    } else {
                        let _ = ui.SetVisibility(Visibility::Collapsed);
                    }
                }
            }
        }
    };

    switch_page(initial_page.min(4));

    for (idx, btn) in nav_btns.iter().enumerate() {
        let sw = switch_page.clone();
        keep(btn.Click(move |_, _| {
            sw(idx);
            Ok(())
        })?);
    }

    // ---------------- Wire Page 0 Controls ----------------
    {
        let sh = shared.clone();
        let vs = val_size.clone();
        let ls = live_stats_text.clone();
        let toast = show_toast.clone();
        keep(slider_size.ValueChanged(move |_, args| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let px = args.as_ref().and_then(|a| a.NewValue().ok()).unwrap_or(32.0).round() as u32;
            app.state.cursor_base_size = px;
            let _ = vs.SetText(&HSTRING::from(format!("{px} px")));
            let mult = mouse_speed_multiplier(app.state.mouse_speed);
            let _ = ls.SetText(&HSTRING::from(format!(
                "{px}px · {}/20 ({mult:.2}x) · Hover {}ms",
                app.state.mouse_speed, app.state.hover_time_ms
            )));
            drop(app);
            set_cursor_base_size(px);
            toast(&format!("Cursor size → {px} px"));
            Ok(())
        })?);
    }

    for &(btn_name, px) in &[("BtnSize24", 24u32), ("BtnSize32", 32), ("BtnSize48", 48), ("BtnSize64", 64), ("BtnSize96", 96)] {
        let sl = slider_size.clone();
        keep(find_el::<Button>(root, btn_name)?.Click(move |_, _| {
            let _ = sl.SetValue(px as f64);
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let vs = val_speed.clone();
        let ls = live_stats_text.clone();
        let toast = show_toast.clone();
        keep(slider_speed.ValueChanged(move |_, args| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let sp = args.as_ref().and_then(|a| a.NewValue().ok()).unwrap_or(10.0).round() as u32;
            app.state.mouse_speed = sp;
            let mult = mouse_speed_multiplier(sp);
            let _ = vs.SetText(&HSTRING::from(format!("{sp}/20 · {mult:.3}x")));
            let _ = ls.SetText(&HSTRING::from(format!(
                "{}px · {sp}/20 ({mult:.2}x) · Hover {}ms",
                app.state.cursor_base_size, app.state.hover_time_ms
            )));
            drop(app);
            set_mouse_speed(sp);
            toast(&format!("Pointer speed → {sp}/20 ({mult:.3}x)"));
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let toast = show_toast.clone();
        let on_chk = move |checked: bool| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return; }
            app.state.enhance_precision = checked;
            let (t1, t2) = (if checked { 6 } else { 0 }, if checked { 10 } else { 0 });
            app.state.mouse_threshold1 = t1;
            app.state.mouse_threshold2 = t2;
            drop(app);
            set_mouse_accel(checked, t1, t2);
            toast(if checked { "Enhance Pointer Precision: ON" } else { "Enhance Pointer Precision: OFF (Raw)" });
        };
        let f1 = on_chk.clone();
        keep(chk_enhance.Checked(move |_, _| { f1(true); Ok(()) })?);
        keep(chk_enhance.Unchecked(move |_, _| { on_chk(false); Ok(()) })?);
    }

    {
        let sh = shared.clone();
        let sl = slider_speed.clone();
        let chk = chk_enhance.clone();
        let cc = combo_curve.clone();
        let toast = show_toast.clone();
        keep(find_el::<Button>(root, "BtnRaw1to1")?.Click(move |_, _| {
            {
                let mut app = sh.lock().unwrap();
                app.suppress_events = true;
                app.state.mouse_speed = 10;
                app.state.enhance_precision = false;
                app.state.curve_preset = CurvePreset::RawLinear1to1;
                let _ = sl.SetValue(10.0);
                let _ = chk.SetIsChecked(Some(false));
                let _ = cc.SetSelectedIndex(1);
                app.suppress_events = false;
            }
            set_mouse_speed(10);
            set_mouse_accel(false, 0, 0);
            apply_curve_preset(CurvePreset::RawLinear1to1);
            toast("Applied True 1:1 Raw Input (10/20 + Linear Curve)");
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let cc = combo_curve.clone();
        let toast = show_toast.clone();
        keep(combo_curve.SelectionChanged(move |_, _| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let idx = cc.SelectedIndex().unwrap_or(0).max(0) as usize;
            let preset = CurvePreset::from_index(idx);
            app.state.curve_preset = preset;
            drop(app);
            apply_curve_preset(preset);
            toast("Updated SmoothMouseX/YCurve in Registry");
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let vt = val_hover_t.clone();
        let ls = live_stats_text.clone();
        let toast = show_toast.clone();
        keep(slider_hover_t.ValueChanged(move |_, args| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let ms = args.as_ref().and_then(|a| a.NewValue().ok()).unwrap_or(400.0).round() as u32;
            app.state.hover_time_ms = ms;
            let (hw, hh) = (app.state.hover_width, app.state.hover_height);
            let mult = mouse_speed_multiplier(app.state.mouse_speed);
            let _ = vt.SetText(&HSTRING::from(format!("{ms} ms")));
            let _ = ls.SetText(&HSTRING::from(format!("{}px · {}/20 ({mult:.2}x) · Hover {ms}ms", app.state.cursor_base_size, app.state.mouse_speed)));
            drop(app);
            set_hover(hw, hh, ms);
            toast(&format!("Hover activation delay → {ms} ms"));
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let vb = val_hover_b.clone();
        let toast = show_toast.clone();
        keep(slider_hover_b.ValueChanged(move |_, args| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let px = args.as_ref().and_then(|a| a.NewValue().ok()).unwrap_or(4.0).round() as u32;
            app.state.hover_width = px;
            app.state.hover_height = px;
            let ms = app.state.hover_time_ms;
            let _ = vb.SetText(&HSTRING::from(format!("{px} × {px} px")));
            drop(app);
            set_hover(px, px, ms);
            toast(&format!("Hover box → {px}×{px} px"));
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let vt = val_dc_t.clone();
        let toast = show_toast.clone();
        keep(slider_dc_t.ValueChanged(move |_, args| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let ms = args.as_ref().and_then(|a| a.NewValue().ok()).unwrap_or(500.0).round() as u32;
            app.state.double_click_ms = ms;
            let (w, h) = (app.state.double_click_width, app.state.double_click_height);
            let _ = vt.SetText(&HSTRING::from(format!("{ms} ms")));
            drop(app);
            set_double_click(ms, w, h);
            toast(&format!("Double-click interval → {ms} ms"));
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let vb = val_dc_b.clone();
        let toast = show_toast.clone();
        keep(slider_dc_b.ValueChanged(move |_, args| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let px = args.as_ref().and_then(|a| a.NewValue().ok()).unwrap_or(4.0).round() as u32;
            app.state.double_click_width = px;
            app.state.double_click_height = px;
            let ms = app.state.double_click_ms;
            let _ = vb.SetText(&HSTRING::from(format!("{px} × {px} px")));
            drop(app);
            set_double_click(ms, px, px);
            toast(&format!("Double-click box → {px}×{px} px"));
            Ok(())
        })?);
    }

    // ---------------- Wire Page 1 Controls (Effects & X-Mouse) ----------------
    macro_rules! wire_bool_chk {
        ($chk:expr, $field:ident, $setter:expr, $label:expr) => {{
            let sh = shared.clone();
            let toast = show_toast.clone();
            let apply = move |v: bool| {
                let mut app = sh.lock().unwrap();
                if app.suppress_events { return; }
                app.state.$field = v;
                drop(app);
                $setter(v);
                toast(&format!("{}: {}", $label, if v { "ON" } else { "OFF" }));
            };
            let a1 = apply.clone();
            keep($chk.Checked(move |_, _| { a1(true); Ok(()) })?);
            keep($chk.Unchecked(move |_, _| { apply(false); Ok(()) })?);
        }};
    }

    wire_bool_chk!(chk_shadow, cursor_shadow, set_cursor_shadow, "Cursor Shadow");
    wire_bool_chk!(chk_sonar, mouse_sonar, set_mouse_sonar, "Ctrl Sonar Ping");
    wire_bool_chk!(chk_vanish, mouse_vanish, set_mouse_vanish, "Hide While Typing");
    wire_bool_chk!(chk_snap, snap_to_default, set_snap_to_default, "Snap-To Default Button");

    {
        let sh = shared.clone();
        let toast = show_toast.clone();
        let upd = move |is_contact: bool, v: bool| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return; }
            if is_contact { app.state.contact_viz = v; } else { app.state.gesture_viz = v; }
            let (c, g) = (app.state.contact_viz, app.state.gesture_viz);
            drop(app);
            set_touch_viz(c, g);
            toast("Updated touch/pen cursor feedback");
        };
        let u1 = upd.clone(); let u2 = upd.clone(); let u3 = upd.clone();
        keep(chk_contact.Checked(move |_, _| { u1(true, true); Ok(()) })?);
        keep(chk_contact.Unchecked(move |_, _| { u2(true, false); Ok(()) })?);
        keep(chk_gesture.Checked(move |_, _| { u3(false, true); Ok(()) })?);
        keep(chk_gesture.Unchecked(move |_, _| { upd(false, false); Ok(()) })?);
    }

    {
        let sh = shared.clone();
        let vt = val_trails.clone();
        let toast = show_toast.clone();
        keep(slider_trails.ValueChanged(move |_, args| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let raw = args.as_ref().and_then(|a| a.NewValue().ok()).unwrap_or(0.0).round() as u32;
            let v = if raw == 1 { 2 } else { raw };
            app.state.mouse_trails = v;
            let _ = vt.SetText(&HSTRING::from(if v < 2 { "Off (0)".to_string() } else { format!("{v} trails") }));
            drop(app);
            set_mouse_trails(v);
            toast(&format!("Pointer trails → {v}"));
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let toast = show_toast.clone();
        let upd = move |which: u8, v: bool| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return; }
            if which == 0 { app.state.xmouse_tracking = v; } else { app.state.xmouse_autoraise = v; }
            let (tr, ra, dl) = (app.state.xmouse_tracking, app.state.xmouse_autoraise, app.state.xmouse_delay_ms);
            drop(app);
            set_xmouse(tr, ra, dl);
            toast(if tr { "X-Mouse Focus-Follows-Mouse: ON" } else { "X-Mouse Focus-Follows-Mouse: OFF" });
        };
        let u1 = upd.clone(); let u2 = upd.clone(); let u3 = upd.clone();
        keep(chk_xm_track.Checked(move |_, _| { u1(0, true); Ok(()) })?);
        keep(chk_xm_track.Unchecked(move |_, _| { u2(0, false); Ok(()) })?);
        keep(chk_xm_raise.Checked(move |_, _| { u3(1, true); Ok(()) })?);
        keep(chk_xm_raise.Unchecked(move |_, _| { upd(1, false); Ok(()) })?);
    }

    {
        let sh = shared.clone();
        let vd = val_xm_delay.clone();
        let toast = show_toast.clone();
        keep(slider_xm_delay.ValueChanged(move |_, args| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let ms = args.as_ref().and_then(|a| a.NewValue().ok()).unwrap_or(0.0).round() as u32;
            app.state.xmouse_delay_ms = ms;
            let (tr, ra) = (app.state.xmouse_tracking, app.state.xmouse_autoraise);
            let _ = vd.SetText(&HSTRING::from(format!("{ms} ms")));
            drop(app);
            set_xmouse(tr, ra, ms);
            toast(&format!("X-Mouse delay → {ms} ms"));
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let toast = show_toast.clone();
        let upd = move |v: bool| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return; }
            app.state.click_lock = v;
            let ms = app.state.click_lock_ms;
            drop(app);
            set_click_lock(v, ms);
            toast(if v { "ClickLock: ON" } else { "ClickLock: OFF" });
        };
        let u1 = upd.clone();
        keep(chk_cl.Checked(move |_, _| { u1(true); Ok(()) })?);
        keep(chk_cl.Unchecked(move |_, _| { upd(false); Ok(()) })?);
    }

    {
        let sh = shared.clone();
        let vm = val_cl_ms.clone();
        let toast = show_toast.clone();
        keep(slider_cl_ms.ValueChanged(move |_, args| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let ms = args.as_ref().and_then(|a| a.NewValue().ok()).unwrap_or(1200.0).round() as u32;
            app.state.click_lock_ms = ms;
            let en = app.state.click_lock;
            let _ = vm.SetText(&HSTRING::from(format!("{ms} ms")));
            drop(app);
            set_click_lock(en, ms);
            toast(&format!("ClickLock hold → {ms} ms"));
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let vl = val_scroll_l.clone();
        let toast = show_toast.clone();
        keep(slider_scroll_l.ValueChanged(move |_, args| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let l = args.as_ref().and_then(|a| a.NewValue().ok()).unwrap_or(3.0).round() as u32;
            app.state.wheel_scroll_lines = l;
            let c = app.state.wheel_scroll_chars;
            let _ = vl.SetText(&HSTRING::from(format!("{l} lines")));
            drop(app);
            set_wheel_scroll(l, c);
            toast(&format!("Vertical scroll → {l} lines"));
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let vc = val_scroll_c.clone();
        let toast = show_toast.clone();
        keep(slider_scroll_c.ValueChanged(move |_, args| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let c = args.as_ref().and_then(|a| a.NewValue().ok()).unwrap_or(3.0).round() as u32;
            app.state.wheel_scroll_chars = c;
            let l = app.state.wheel_scroll_lines;
            let _ = vc.SetText(&HSTRING::from(format!("{c} chars")));
            drop(app);
            set_wheel_scroll(l, c);
            toast(&format!("Horizontal tilt → {c} chars"));
            Ok(())
        })?);
    }

    // ---------------- Wire Page 2 Controls (Schemes & 17 Slots) ----------------
    {
        let sh = shared.clone();
        let cs = combo_schemes.clone();
        let sync = sync_ui_from_state.clone();
        let toast = show_toast.clone();
        keep(find_el::<Button>(root, "BtnApplyScheme")?.Click(move |_, _| {
            let idx = cs.SelectedIndex().unwrap_or(-1);
            let maybe_sc = {
                let app = sh.lock().unwrap();
                if idx >= 0 && (idx as usize) < app.schemes.len() {
                    Some(app.schemes[idx as usize].clone())
                } else { None }
            };
            if let Some(sc) = maybe_sc {
                apply_scheme(&sc);
                {
                    let mut app = sh.lock().unwrap();
                    app.state = CursorState::read_from_system();
                    app.slot_paths = get_current_slot_paths();
                }
                sync();
                toast(&format!("Applied scheme: {}", sc.name));
            }
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let sync = sync_ui_from_state.clone();
        let toast = show_toast.clone();
        keep(find_el::<Button>(root, "BtnImportFolder")?.Click(move |_, _| {
            if let Some(dir) = pick_folder("Select Cursor Pack Folder (contains .cur / .ani files)") {
                match import_cursor_folder(&dir) {
                    Ok((name, cnt)) => {
                        {
                            let mut app = sh.lock().unwrap();
                            app.state = CursorState::read_from_system();
                            app.schemes = list_cursor_schemes();
                            app.slot_paths = get_current_slot_paths();
                        }
                        sync();
                        toast(&format!("Imported '{name}' ({cnt}/17 slots applied!)"));
                    }
                    Err(e) => toast(&e),
                }
            }
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let sync = sync_ui_from_state.clone();
        let toast = show_toast.clone();
        keep(find_el::<Button>(root, "BtnRestoreDefaultScheme")?.Click(move |_, _| {
            restore_windows_default_scheme();
            {
                let mut app = sh.lock().unwrap();
                app.state = CursorState::read_from_system();
                app.slot_paths = get_current_slot_paths();
            }
            sync();
            toast("Restored Windows Default cursor scheme");
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let csr = combo_slot_role.clone();
        let tp = txt_slot_path.clone();
        let lbl = slot_preview_lbl.clone();
        keep(combo_slot_role.SelectionChanged(move |_, _| {
            let idx = csr.SelectedIndex().unwrap_or(0).clamp(0, 16) as usize;
            let mut app = sh.lock().unwrap();
            app.selected_slot = idx;
            let p_str = app.slot_paths.get(idx).cloned().unwrap_or_default();
            let _ = tp.SetText(&HSTRING::from(if p_str.is_empty() { "(Windows System Default)" } else { p_str.as_str() }));
            let _ = lbl.SetText(&HSTRING::from(CURSOR_ROLES[idx].display_name));
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let sync = sync_ui_from_state.clone();
        let toast = show_toast.clone();
        keep(find_el::<Button>(root, "BtnReplaceSlot")?.Click(move |_, _| {
            let idx = sh.lock().unwrap().selected_slot.min(16);
            let role = &CURSOR_ROLES[idx];
            if let Some(file) = pick_cursor_file(&format!("Choose .cur or .ani for {}", role.display_name)) {
                let p_str = file.to_string_lossy().to_string();
                set_single_cursor_slot(role.reg_name, &p_str);
                sh.lock().unwrap().slot_paths = get_current_slot_paths();
                sync();
                toast(&format!("Updated {} slot", role.display_name));
            }
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let sync = sync_ui_from_state.clone();
        let toast = show_toast.clone();
        keep(find_el::<Button>(root, "BtnClearSlot")?.Click(move |_, _| {
            let idx = sh.lock().unwrap().selected_slot.min(16);
            let role = &CURSOR_ROLES[idx];
            set_single_cursor_slot(role.reg_name, "");
            sh.lock().unwrap().slot_paths = get_current_slot_paths();
            sync();
            toast(&format!("Reset {} to system default", role.display_name));
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let load_lab = load_lab_file.clone();
        let sw = switch_page.clone();
        let toast = show_toast.clone();
        keep(find_el::<Button>(root, "BtnInspectSlotInLab")?.Click(move |_, _| {
            let idx = sh.lock().unwrap().selected_slot.min(16);
            let raw = sh.lock().unwrap().slot_paths.get(idx).cloned().unwrap_or_default();
            if raw.is_empty() {
                toast("That slot uses Windows default (no custom file path)");
            } else {
                load_lab(PathBuf::from(expand_env(&raw)));
                sw(3);
            }
            Ok(())
        })?);
    }

    // ---------------- Wire Page 3 Controls (.cur / .ani FPS Lab) ----------------
    {
        let load_lab = load_lab_file.clone();
        keep(find_el::<Button>(root, "BtnLabPickFile")?.Click(move |_, _| {
            if let Some(p) = pick_cursor_file("Inspect .cur or .ani File") {
                load_lab(p);
            }
            Ok(())
        })?);
    }

    for &(btn_name, slot_idx) in &[("BtnLabLoadActiveBusy", 3usize), ("BtnLabLoadActiveWorking", 2usize)] {
        let sh = shared.clone();
        let load_lab = load_lab_file.clone();
        let toast = show_toast.clone();
        keep(find_el::<Button>(root, btn_name)?.Click(move |_, _| {
            let raw = sh.lock().unwrap().slot_paths.get(slot_idx).cloned().unwrap_or_default();
            if raw.is_empty() {
                let fallback = if slot_idx == 3 { r"C:\Windows\Cursors\aero_busy.ani" } else { r"C:\Windows\Cursors\aero_working.ani" };
                load_lab(PathBuf::from(fallback));
            } else {
                load_lab(PathBuf::from(expand_env(&raw)));
            }
            toast("Loaded active cursor into Lab");
            Ok(())
        })?);
    }

    {
        let vj = val_patch_jif.clone();
        keep(slider_patch_jif.ValueChanged(move |_, args| {
            let j = args.as_ref().and_then(|a| a.NewValue().ok()).unwrap_or(1.0).round().max(1.0) as u32;
            let fps = 60.0 / (j as f64);
            let tag = if j == 1 { " — Native Max" } else if j == 3 { " — Aero Speed" } else { "" };
            let _ = vj.SetText(&HSTRING::from(format!("JifRate = {j} ({fps:.1} FPS{tag})")));
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let sj = slider_patch_jif.clone();
        let load_lab = load_lab_file.clone();
        let toast = show_toast.clone();
        keep(find_el::<Button>(root, "BtnLabPatchSave")?.Click(move |_, _| {
            let src_opt = sh.lock().unwrap().lab_file.clone();
            let Some(src) = src_opt else {
                toast("Load an .ani file first!");
                return Ok(());
            };
            let new_jif = sj.Value().unwrap_or(1.0).round().max(1.0) as u32;
            let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("cursor");
            let default_name = format!("{stem}_{}fps.ani", 60 / new_jif);
            if let Some(dst) = pick_save_ani_file(&default_name) {
                match patch_ani_jif_rate(&src, &dst, new_jif) {
                    Ok(()) => {
                        load_lab(dst.clone());
                        toast(&format!("Saved patched .ani (JifRate={new_jif}, {:.0} FPS)!", 60.0 / new_jif as f64));
                    }
                    Err(e) => toast(&e),
                }
            }
            Ok(())
        })?);
    }

    // ---------------- Wire Page 4 Controls (Built-in CHRD 144Hz+ VSync) ----------------
    {
        let sh = shared.clone();
        let badge = chrd_status_badge.clone();
        let toggle_txt = txt_chrd_toggle.clone();
        let details = txt_chrd_details.clone();
        let toast = show_toast.clone();
        keep(find_el::<Button>(root, "BtnChrdToggle")?.Click(move |_, _| {
            let (now_running, snap) = {
                let mut app = sh.lock().unwrap();
                if app.chrd.is_running() {
                    app.chrd.stop();
                    (false, app.chrd.snapshot())
                } else {
                    let cfg = app.chrd_cfg;
                    app.chrd.start(cfg);
                    (true, app.chrd.snapshot())
                }
            };
            if now_running {
                let _ = toggle_txt.SetText(&HSTRING::from("Stop & Restore Cursors"));
                let _ = badge.SetText(&HSTRING::from(format!("Active · {:.0} Hz VSync", snap.effective_hz)));
                let _ = details.SetText(&HSTRING::from(format!(
                    "CHRD Engine ACTIVE\n\
                     DWM VSync Target : {:.1} Hz (Monitor {:.1} Hz)\n\
                     Cursor Format    : {}×{} px ({})\n\
                     Auto-Restore     : Guaranteed via SPI_SETCURSORS on Stop or WCH exit",
                    snap.effective_hz,
                    snap.monitor_hz,
                    snap.actual_size,
                    snap.actual_size,
                    if snap.outline { "Outlined XOR" } else { "Pure Hardware XOR" },
                )));
                toast(&format!("CHRD started at {:.0} Hz DWM VSync!", snap.effective_hz));
            } else {
                let _ = toggle_txt.SetText(&HSTRING::from("Start CHRD Engine"));
                let _ = badge.SetText(&HSTRING::from(format!("Idle · {:.0} Hz Ready", snap.monitor_hz)));
                let _ = details.SetText(&HSTRING::from("CHRD Engine stopped — Windows cursor scheme restored cleanly via SPI_SETCURSORS."));
                toast("CHRD stopped & Windows cursors restored");
            }
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let headline = txt_chrd_headline.clone();
        let details = txt_chrd_details.clone();
        let toast = show_toast.clone();
        keep(find_el::<Button>(root, "BtnChrdSelfTest")?.Click(move |_, _| {
            let cfg = sh.lock().unwrap().chrd_cfg;
            let report = run_chrd_self_test(cfg);
            let _ = headline.SetText(&HSTRING::from(format!(
                "Monitor DWM VSync: {:.1} Hz ({:.2} ms/frame) · {}×{} px",
                report.monitor_hz,
                1000.0 / report.monitor_hz.max(1.0),
                report.cursor_size,
                report.cursor_size,
            )));
            let _ = details.SetText(&HSTRING::from(report.format_summary()));
            toast(&format!(
                "CHRD Self-Test {}: {}/{} 1bpp XOR OK @ {:.0} Hz",
                if report.ok() { "PASSED" } else { "FAILED" },
                report.verified_handles,
                report.total_handles,
                report.monitor_hz
            ));
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let cm = combo_chrd_mode.clone();
        let toast = show_toast.clone();
        keep(combo_chrd_mode.SelectionChanged(move |_, _| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let idx = cm.SelectedIndex().unwrap_or(0).max(0) as usize;
            app.chrd_cfg.mode = ChrdMode::from_index(idx);
            let cfg = app.chrd_cfg;
            app.chrd.update_config(cfg);
            let running = app.chrd.is_running();
            drop(app);
            if running {
                toast("CHRD mode hot-switched live");
            }
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let cs = combo_chrd_speed.clone();
        let badge = chrd_status_badge.clone();
        let toast = show_toast.clone();
        keep(combo_chrd_speed.SelectionChanged(move |_, _| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let idx = cs.SelectedIndex().unwrap_or(0).max(0) as usize;
            app.chrd_cfg.speed = ChrdSpeedTier::from_index(idx);
            let cfg = app.chrd_cfg;
            app.chrd.update_config(cfg);
            let snap = app.chrd.snapshot();
            drop(app);
            if snap.running {
                let _ = badge.SetText(&HSTRING::from(format!("Active · {:.0} Hz VSync", snap.effective_hz)));
                toast(&format!("CHRD speed → {:.0} FPS", snap.effective_hz));
            }
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let cz = combo_chrd_size.clone();
        let toast = show_toast.clone();
        keep(combo_chrd_size.SelectionChanged(move |_, _| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return Ok(()); }
            let sizes = [0usize, 32, 48, 64, 96, 128];
            let idx = (cz.SelectedIndex().unwrap_or(0).max(0) as usize).min(sizes.len() - 1);
            app.chrd_cfg.size_px = sizes[idx];
            let cfg = app.chrd_cfg;
            app.chrd.update_config(cfg);
            let running = app.chrd.is_running();
            drop(app);
            if running {
                toast("CHRD cursor size re-baked live");
            }
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let toast = show_toast.clone();
        let upd = move |outlined: bool| {
            let mut app = sh.lock().unwrap();
            if app.suppress_events { return; }
            app.chrd_cfg.outline = outlined;
            let cfg = app.chrd_cfg;
            app.chrd.update_config(cfg);
            let running = app.chrd.is_running();
            drop(app);
            if running {
                toast(if outlined { "CHRD style → Outlined XOR" } else { "CHRD style → Pure Hardware XOR" });
            }
        };
        let u1 = upd.clone();
        keep(chk_chrd_outline.Checked(move |_, _| { u1(true); Ok(()) })?);
        keep(chk_chrd_outline.Unchecked(move |_, _| { upd(false); Ok(()) })?);
    }

    // Sidebar Reload (with smooth 360-deg GPU RotationTransition spin!) & Reset All
    {
        let sh = shared.clone();
        let sync = sync_ui_from_state.clone();
        let toast = show_toast.clone();
        let ir = icon_reload.clone();
        keep(find_el::<Button>(root, "BtnRefreshSys")?.Click(move |_, _| {
            reload_system_cursors();
            let next_angle = {
                let mut app = sh.lock().unwrap();
                app.state = CursorState::read_from_system();
                app.schemes = list_cursor_schemes();
                app.slot_paths = get_current_slot_paths();
                app.reload_angle += 360.0;
                app.reload_angle
            };
            let _ = ir.SetRotation(next_angle);
            sync();
            toast("Reloaded Windows cursor state");
            Ok(())
        })?);
    }

    {
        let sh = shared.clone();
        let sync = sync_ui_from_state.clone();
        let toast = show_toast.clone();
        keep(find_el::<Button>(root, "BtnResetAll")?.Click(move |_, _| {
            reset_all_tweaks_to_defaults();
            {
                let mut app = sh.lock().unwrap();
                app.state = CursorState::read_from_system();
                app.slot_paths = get_current_slot_paths();
            }
            sync();
            toast("Reset all pointer tweaks to Windows defaults");
            Ok(())
        })?);
    }

    // Auto-load current active Busy cursor into Lab on startup
    {
        let busy_raw = shared.lock().unwrap().slot_paths.get(3).cloned().unwrap_or_default();
        let init_lab_path = if busy_raw.is_empty() {
            PathBuf::from(r"C:\Windows\Cursors\aero_busy.ani")
        } else {
            PathBuf::from(expand_env(&busy_raw))
        };
        if init_lab_path.exists() {
            load_lab_file(init_lab_path);
        }
    }

    // ---------------- Non-Blocking 30 FPS Live Animation Timer ----------------
    let dq = window.DispatcherQueue()?;
    let timer: DispatcherQueueTimer = dq.CreateTimer()?;
    timer.SetInterval(TimeSpan { duration: 333_333 })?;
    timer.SetIsRepeating(true)?;

    let win_close = window.clone();
    let root_fe_tick = root.clone();
    let pages_anim = pages.clone();
    let shared_tick = shared.clone();
    let chrd_badge_tick = chrd_status_badge.clone();
    let chrd_head_tick = txt_chrd_headline.clone();
    keep(timer.Tick(move |_, _| {
        let mut app = shared_tick.lock().unwrap();
        app.anim_tick = app.anim_tick.wrapping_add(1);
        let tick = app.anim_tick;

        if let Some(pidx) = app.pending_page_reveal.take() {
            if let Some(p) = pages_anim.get(pidx) {
                if let Ok(ui) = p.cast::<UIElement>() {
                    let _ = ui.SetTranslation(Vector3 { x: 0.0, y: 0.0, z: 0.0 });
                    let _ = ui.SetOpacity(1.0);
                }
            }
        }

        if tick % 18 == 0 {
            let _ = live_dot.SetOpacity(if (tick / 18) % 2 == 0 { 1.0 } else { 0.32 });
        }

        if app.toast_ticks_left > 0 {
            app.toast_ticks_left -= 1;
            if app.toast_ticks_left == 0 {
                let _ = toast_banner.SetTranslation(Vector3 { x: 0.0, y: 14.0, z: 32.0 });
                let _ = toast_banner.SetOpacity(0.0);
            }
        }

        let arrow_path = app.slot_paths.first().cloned().unwrap_or_default();
        let busy_path = app.slot_paths.get(3).cloned().unwrap_or_default();
        let sel_slot = app.selected_slot.min(16);
        let sel_path = app.slot_paths.get(sel_slot).cloned().unwrap_or_default();
        let lab_path = app.lab_file.clone();
        let lab_frames = app.lab_info.as_ref().map(|i| i.frame_count.max(1)).unwrap_or(1);
        let curve_preset = app.state.curve_preset;
        let enhance_on = app.state.enhance_precision;
        let active_page = app.active_page;
        let chrd_cfg = app.chrd_cfg;
        let chrd_snap = if active_page == 4 && tick % 10 == 0 {
            Some(app.chrd.snapshot())
        } else {
            None
        };
        drop(app);

        if tick == 1 || tick % 20 == 0 {
            let bgra = render_cursor_preview_bgra(Some(&arrow_path), 32512, 76, 0);
            let _ = write_bgra_to_bitmap(&wb_live_arrow, &bgra);
        }
        let busy_bgra = render_cursor_preview_bgra(Some(&busy_path), 32514, 76, tick % 60);
        let _ = write_bgra_to_bitmap(&wb_live_busy, &busy_bgra);

        if active_page == 0 {
            let phase = (tick as f64) / 90.0;
            let is_light = get_element_actual_is_light(&root_fe_tick);
            let c_bgra = render_curve_graph_bgra(curve_preset, enhance_on, phase, is_light);
            let _ = write_bgra_to_bitmap(&wb_curve, &c_bgra);
        } else if active_page == 2 {
            let s_bgra = render_cursor_preview_bgra(Some(&sel_path), CURSOR_ROLES[sel_slot].ocr_id, 116, tick % 60);
            let _ = write_bgra_to_bitmap(&wb_slot, &s_bgra);
        } else if active_page == 3 {
            if let Some(lp) = lab_path {
                let l_bgra = render_cursor_preview_bgra(Some(&lp.to_string_lossy()), 32514, 136, tick % lab_frames);
                let _ = write_bgra_to_bitmap(&wb_lab, &l_bgra);
            }
        } else if active_page == 4 {
            let step_div = match chrd_cfg.speed {
                ChrdSpeedTier::NativeVSync => 1u32,
                ChrdSpeedTier::Cap60 => 1u32,
                ChrdSpeedTier::Cap20 => 2u32,
            };
            let q_tick = (tick / step_div) * step_div;
            let phase = ((q_tick as f64) / 28.0).fract();
            let ch_bgra = render_chrd_preview_bgra(chrd_cfg.mode.preview_role(), phase, chrd_cfg.outline, 148);
            let _ = write_bgra_to_bitmap(&wb_chrd, &ch_bgra);
            if let Some(snap) = chrd_snap {
                if snap.running {
                    let _ = chrd_badge_tick.SetText(&HSTRING::from(format!("Active · {:.0} Hz VSync", snap.effective_hz)));
                    let _ = chrd_head_tick.SetText(&HSTRING::from(format!(
                        "CHRD Active: {:.1} Hz VSync · {} handles · {} frames pushed",
                        snap.effective_hz, snap.total_handles, snap.frames_pushed
                    )));
                }
            }
        }

        if let Some(limit) = smoke_ticks {
            if tick >= limit {
                let _ = win_close.Close();
            }
        }
        Ok(())
    })?);
    timer.Start()?;

    // Cleanly stop CHRD engine (restoring Windows cursors!), stop timer & release all EventRevokers on Window::Closed!
    let rev_cleanup = revokers.clone();
    let timer_stop = timer.clone();
    let shared_close = shared.clone();
    let closed_rev = window.Closed(move |_, _| {
        shared_close.lock().unwrap().chrd.stop();
        let _ = timer_stop.Stop();
        let drained = std::mem::take(&mut *rev_cleanup.lock().unwrap());
        drop(drained);
        Ok(())
    })?;
    revokers.lock().unwrap().push(SendRevoker(closed_rev));

    Ok(())
}

fn init_windows_app_sdk() -> Result<PackageDependency> {
    let candidates = [
        WindowsAppSDKVersion::V1_8,
        WindowsAppSDKVersion::V2,
        WindowsAppSDKVersion::V1_6,
        WindowsAppSDKVersion::Cbs1_8,
        WindowsAppSDKVersion::Cbs1_6,
        WindowsAppSDKVersion::V1_7,
        WindowsAppSDKVersion::V1_5,
    ];
    let mut last_err = None;
    for ver in candidates {
        match PackageDependency::initialize_version(ver) {
            Ok(dep) => return Ok(dep),
            Err(e) => last_err = Some(e),
        }
    }
    Err(last_err.unwrap())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let smoke_ticks = if args.iter().any(|a| a == "--smoke-test") {
        Some(20)
    } else if args.iter().any(|a| a == "--preview-capture") {
        Some(95)
    } else {
        None
    };

    let initial_theme = if args.iter().any(|a| a == "--light") {
        UiThemeMode::Light
    } else if args.iter().any(|a| a == "--dark") {
        UiThemeMode::Dark
    } else {
        UiThemeMode::System
    };

    let initial_page = args
        .windows(2)
        .find(|w| w[0] == "--page")
        .map(|w| match w[1].to_ascii_lowercase().as_str() {
            "chrd" | "4" => 4,
            "lab" | "3" => 3,
            "schemes" | "2" => 2,
            "effects" | "1" => 1,
            _ => 0,
        })
        .unwrap_or(0);

    if args.iter().any(|a| a == "--chrd-self-test") {
        let rep = run_chrd_self_test(ChrdConfig::default());
        std::process::exit(if rep.ok() { 0 } else { 1 });
    }

    let _dep = init_windows_app_sdk()?;

    Application::Start(&ApplicationInitializationCallback::new(move |_| {
        let provider = XamlControlsXamlMetaDataProvider::new()?;
        let _app = Application::compose(WchApp {
            provider,
            smoke_ticks,
            initial_theme,
            initial_page,
            window: Mutex::new(None),
        })?;
        Ok(())
    }))?;

    Ok(())
}
