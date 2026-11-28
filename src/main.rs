//! WCH v2.0 "Logarithm" — Windows Cursor Helper
//!
//! Lightweight native Rust desktop shell (`tao` + `wry` + `window-vibrancy` Windows 11 Mica/Acrylic)
//! hosting a modern **Fluent UI React Components v9** interface embedded directly inside the binary.
//!
//! Features:
//! - Hidden Windows pointer & precision tweaks (1px CursorBaseSize, 1:1 raw gain, SmoothMouse curves, hover/dblclick)
//! - Effects, Visibility & X-Mouse Focus-Follows-Mouse
//! - Schemes & Live 17-Slot Manager + Windows Additional Cursor Settings launcher (`main.cpl,,1` & Win11 Settings)
//! - Cursor Skins Hub: `.zip` archive importer (local or URL) & 53-pack Cross Series live GitHub downloader
//! - Binary `.cur`/`.ani` Inspector & Non-Destructive `JifRate` FPS Patcher
//! - Built-in CHRD 144Hz/240Hz+ DWM VSync Hardware-XOR Cursor Engine

#![windows_subsystem = "windows"]

mod ani_lab;
mod chrd_engine;
mod skins_hub;
mod win32_cursor;

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon, Window, WindowBuilder};
use window_vibrancy::{apply_acrylic, apply_mica, apply_tabbed, clear_acrylic, clear_mica, clear_tabbed};
use wry::http::{HeaderValue, Response, StatusCode};
use wry::{WebContext, WebViewBuilder};

use ani_lab::{inspect_cursor_file, patch_ani_jif_rate};
use chrd_engine::{
    AnimRole, ChrdConfig, ChrdController, ChrdMode, ChrdSelfTestReport, ChrdSpeedTier,
    render_preview_bgra as render_chrd_preview_bgra, run_self_test as run_chrd_self_test,
};
use skins_hub::{
    inspect_local_zip, install_cross_series_pack, install_local_zip, install_remote_zip_url,
    list_cross_series_catalog,
};
use win32_cursor::{
    CURSOR_ROLES, CursorState, CurvePreset, apply_curve_preset, apply_scheme, detect_system_dark_mode,
    encode_bgra_to_png, expand_env, get_current_slot_paths, import_cursor_folder, list_cursor_schemes,
    open_windows_cursor_settings, pick_cursor_file, pick_folder, pick_save_ani_file, pick_zip_file,
    read_windows_accent_hex, reload_system_cursors, render_cursor_preview_bgra,
    render_ico_transparent_bgra, reset_all_tweaks_to_defaults, restore_windows_default_scheme,
    set_click_lock, set_cursor_base_size, set_cursor_shadow, set_double_click, set_hover,
    set_mouse_accel, set_mouse_sonar, set_mouse_speed, set_mouse_trails, set_mouse_vanish,
    set_single_cursor_slot, set_snap_to_default, set_touch_viz, set_wheel_scroll, set_xmouse,
};

const EMBEDDED_INDEX_HTML: &[u8] = include_bytes!("../ui/dist/index.html");
const EMBEDDED_ICON_PNG: &[u8] = include_bytes!("../assets/icon_512.png");

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: *mut c_void,
        dw_attribute: u32,
        pv_attribute: *const c_void,
        cb_attribute: u32,
    ) -> i32;
}

fn apply_win11_dwm_attrs(window: &Window, is_dark: bool) {
    let hwnd = window.hwnd() as *mut c_void;
    let dark_val: i32 = if is_dark { 1 } else { 0 };
    let corner_round: u32 = 2; // DWMWCP_ROUND
    unsafe {
        // DWMWA_USE_IMMERSIVE_DARK_MODE = 20
        DwmSetWindowAttribute(hwnd, 20, (&dark_val as *const i32) as *const c_void, 4);
        // DWMWA_WINDOW_CORNER_PREFERENCE = 33
        DwmSetWindowAttribute(hwnd, 33, (&corner_round as *const u32) as *const c_void, 4);
    }
}

fn apply_window_backdrop(window: &Window, backdrop: &str, is_dark: bool) -> &'static str {
    let _ = clear_mica(window);
    let _ = clear_tabbed(window);
    let _ = clear_acrylic(window);
    apply_win11_dwm_attrs(window, is_dark);

    match backdrop {
        "mica_alt" => {
            if apply_tabbed(window, Some(is_dark)).is_ok() {
                return "mica_alt";
            }
        }
        "acrylic" => {
            let tint = if is_dark { Some((18, 20, 28, 175)) } else { Some((244, 246, 250, 185)) };
            if apply_acrylic(window, tint).is_ok() {
                return "acrylic";
            }
        }
        _ => {
            if apply_mica(window, Some(is_dark)).is_ok() {
                return "mica";
            }
        }
    }
    let _ = apply_mica(window, Some(is_dark));
    "mica"
}

fn build_window_icon() -> Option<Icon> {
    let bgra = render_ico_transparent_bgra(None, 32);
    let mut rgba = vec![0u8; bgra.len()];
    for (src, dst) in bgra.chunks_exact(4).zip(rgba.chunks_exact_mut(4)) {
        dst[0] = src[2];
        dst[1] = src[1];
        dst[2] = src[0];
        dst[3] = src[3];
    }
    Icon::from_rgba(rgba, 32, 32).ok()
}

#[derive(Debug)]
enum UserEvent {
    EvalJs(String),
    WindowAction(String),
    Appearance { theme: String, backdrop: String },
    ExitApp,
}

#[derive(Deserialize)]
struct IpcMessage {
    id: u64,
    cmd: String,
    #[serde(default)]
    args: Value,
}

#[derive(Serialize)]
struct RoleDescriptor {
    index: usize,
    reg_name: &'static str,
    display_name: &'static str,
    ocr_id: u32,
}

struct BackendState {
    chrd: ChrdController,
    chrd_cfg: ChrdConfig,
    chrd_init_report: ChrdSelfTestReport,
    initial_theme: String,
    initial_page: String,
    lab_file: Option<PathBuf>,
}

fn send_ipc_result(proxy: &EventLoopProxy<UserEvent>, id: u64, res: Result<Value, String>) {
    let payload = match res {
        Ok(v) => json!({ "id": id, "ok": true, "data": v }),
        Err(e) => json!({ "id": id, "ok": false, "error": e }),
    };
    let js = format!("window.__wchResolve && window.__wchResolve({});", payload);
    let _ = proxy.send_event(UserEvent::EvalJs(js));
}

fn send_ipc_event(proxy: &EventLoopProxy<UserEvent>, name: &str, data: Value) {
    let payload = json!({ "name": name, "data": data });
    let js = format!("window.__wchEvent && window.__wchEvent({});", payload);
    let _ = proxy.send_event(UserEvent::EvalJs(js));
}

fn parse_query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(url_decode(v));
            }
        }
    }
    None
}

fn url_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn build_png_response(png: Vec<u8>) -> Response<std::borrow::Cow<'static, [u8]>> {
    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", HeaderValue::from_static("image/png"))
        .header("Cache-Control", HeaderValue::from_static("no-store"))
        .body(std::borrow::Cow::Owned(png))
        .unwrap()
}

fn handle_ipc_command(
    cmd: &str,
    args: &Value,
    backend: &Arc<Mutex<BackendState>>,
    proxy: &EventLoopProxy<UserEvent>,
) -> Result<Value, String> {
    match cmd {
        "get_bootstrap" => {
            let state = CursorState::read_from_system();
            let schemes = list_cursor_schemes();
            let slot_paths = get_current_slot_paths();
            let roles: Vec<RoleDescriptor> = CURSOR_ROLES
                .iter()
                .enumerate()
                .map(|(index, r)| RoleDescriptor {
                    index,
                    reg_name: r.reg_name,
                    display_name: r.display_name,
                    ocr_id: r.ocr_id,
                })
                .collect();

            let (initial_theme, initial_page, chrd_report, chrd_snap, lab_info, lab_path) = {
                let mut b = backend.lock().unwrap();
                let init_lab = b.lab_file.clone().or_else(|| {
                    let raw = slot_paths.get(3).cloned().unwrap_or_default();
                    let p = if raw.is_empty() {
                        PathBuf::from(r"C:\Windows\Cursors\aero_busy.ani")
                    } else {
                        PathBuf::from(expand_env(&raw))
                    };
                    if p.exists() {
                        b.lab_file = Some(p.clone());
                        Some(p)
                    } else {
                        None
                    }
                });
                let info = init_lab.as_ref().and_then(|p| inspect_cursor_file(p).ok());
                (
                    b.initial_theme.clone(),
                    b.initial_page.clone(),
                    b.chrd_init_report.clone(),
                    b.chrd.snapshot(),
                    info,
                    init_lab.map(|p| p.to_string_lossy().into_owned()),
                )
            };

            Ok(json!({
                "version": "2.0.0",
                "codename": "Logarithm",
                "state": state,
                "schemes": schemes,
                "slotPaths": slot_paths,
                "roles": roles,
                "systemDark": detect_system_dark_mode(),
                "accentHex": read_windows_accent_hex(),
                "initialTheme": initial_theme,
                "initialPage": initial_page,
                "chrdReport": chrd_report,
                "chrdReportText": chrd_report.format_summary(),
                "chrdSnapshot": chrd_snap,
                "labInfo": lab_info,
                "labPath": lab_path,
                "catalog": list_cross_series_catalog(),
            }))
        }
        "refresh_all" => {
            reload_system_cursors();
            Ok(json!({
                "state": CursorState::read_from_system(),
                "schemes": list_cursor_schemes(),
                "slotPaths": get_current_slot_paths(),
            }))
        }
        "reset_all_tweaks" => {
            reset_all_tweaks_to_defaults();
            Ok(json!({
                "state": CursorState::read_from_system(),
                "schemes": list_cursor_schemes(),
                "slotPaths": get_current_slot_paths(),
            }))
        }
        "set_cursor_size" => {
            let px = args["px"].as_u64().unwrap_or(32) as u32;
            set_cursor_base_size(px);
            Ok(json!({ "px": px }))
        }
        "set_mouse_speed" => {
            let speed = args["speed"].as_u64().unwrap_or(10) as u32;
            set_mouse_speed(speed);
            Ok(json!({ "speed": speed }))
        }
        "set_mouse_accel" => {
            let enabled = args["enabled"].as_bool().unwrap_or(false);
            let (t1, t2) = if enabled { (6, 10) } else { (0, 0) };
            set_mouse_accel(enabled, t1, t2);
            Ok(json!({ "enabled": enabled }))
        }
        "apply_raw_1to1" => {
            set_mouse_speed(10);
            set_mouse_accel(false, 0, 0);
            apply_curve_preset(CurvePreset::RawLinear1to1);
            Ok(json!({ "state": CursorState::read_from_system() }))
        }
        "apply_curve_preset" => {
            let idx = args["index"].as_u64().unwrap_or(0) as usize;
            let preset = CurvePreset::from_index(idx);
            apply_curve_preset(preset);
            Ok(json!({ "preset": preset }))
        }
        "set_hover" => {
            let w = args["width"].as_u64().unwrap_or(4) as u32;
            let h = args["height"].as_u64().unwrap_or(w as u64) as u32;
            let ms = args["ms"].as_u64().unwrap_or(400) as u32;
            set_hover(w, h, ms);
            Ok(json!({ "width": w, "height": h, "ms": ms }))
        }
        "set_double_click" => {
            let ms = args["ms"].as_u64().unwrap_or(500) as u32;
            let w = args["width"].as_u64().unwrap_or(4) as u32;
            let h = args["height"].as_u64().unwrap_or(w as u64) as u32;
            set_double_click(ms, w, h);
            Ok(json!({ "ms": ms, "width": w, "height": h }))
        }
        "set_cursor_shadow" => {
            set_cursor_shadow(args["enabled"].as_bool().unwrap_or(true));
            Ok(json!(true))
        }
        "set_mouse_sonar" => {
            set_mouse_sonar(args["enabled"].as_bool().unwrap_or(false));
            Ok(json!(true))
        }
        "set_mouse_vanish" => {
            set_mouse_vanish(args["enabled"].as_bool().unwrap_or(true));
            Ok(json!(true))
        }
        "set_snap_to_default" => {
            set_snap_to_default(args["enabled"].as_bool().unwrap_or(false));
            Ok(json!(true))
        }
        "set_touch_viz" => {
            let c = args["contact"].as_bool().unwrap_or(true);
            let g = args["gesture"].as_bool().unwrap_or(true);
            set_touch_viz(c, g);
            Ok(json!(true))
        }
        "set_mouse_trails" => {
            let count = args["count"].as_u64().unwrap_or(0) as u32;
            let v = if count == 1 { 2 } else { count };
            set_mouse_trails(v);
            Ok(json!({ "count": v }))
        }
        "set_xmouse" => {
            let track = args["tracking"].as_bool().unwrap_or(false);
            let raise = args["autoraise"].as_bool().unwrap_or(false);
            let delay = args["delayMs"].as_u64().unwrap_or(0) as u32;
            set_xmouse(track, raise, delay);
            Ok(json!(true))
        }
        "set_click_lock" => {
            let en = args["enabled"].as_bool().unwrap_or(false);
            let ms = args["ms"].as_u64().unwrap_or(1200) as u32;
            set_click_lock(en, ms);
            Ok(json!(true))
        }
        "set_wheel_scroll" => {
            let lines = args["lines"].as_u64().unwrap_or(3) as u32;
            let chars = args["chars"].as_u64().unwrap_or(3) as u32;
            set_wheel_scroll(lines, chars);
            Ok(json!(true))
        }
        "open_windows_settings" => {
            let target = args["target"].as_str().unwrap_or("additional");
            open_windows_cursor_settings(target)?;
            Ok(json!({ "opened": target }))
        }
        "apply_scheme" => {
            let name = args["name"].as_str().ok_or("Missing scheme name")?;
            let schemes = list_cursor_schemes();
            let sc = schemes
                .iter()
                .find(|s| s.name == name)
                .ok_or_else(|| format!("Scheme '{name}' not found"))?;
            apply_scheme(sc);
            Ok(json!({
                "state": CursorState::read_from_system(),
                "slotPaths": get_current_slot_paths(),
            }))
        }
        "import_folder" => {
            let Some(dir) = pick_folder("Select Cursor Pack Folder (contains .cur / .ani files)") else {
                return Ok(json!({ "cancelled": true }));
            };
            let (name, count) = import_cursor_folder(&dir)?;
            Ok(json!({
                "cancelled": false,
                "name": name,
                "count": count,
                "state": CursorState::read_from_system(),
                "schemes": list_cursor_schemes(),
                "slotPaths": get_current_slot_paths(),
            }))
        }
        "restore_default_scheme" => {
            restore_windows_default_scheme();
            Ok(json!({
                "state": CursorState::read_from_system(),
                "slotPaths": get_current_slot_paths(),
            }))
        }
        "replace_slot" => {
            let idx = (args["index"].as_u64().unwrap_or(0) as usize).min(16);
            let role = &CURSOR_ROLES[idx];
            let Some(file) = pick_cursor_file(&format!("Choose .cur or .ani for {}", role.display_name)) else {
                return Ok(json!({ "cancelled": true }));
            };
            let p_str = file.to_string_lossy().to_string();
            set_single_cursor_slot(role.reg_name, &p_str);
            Ok(json!({
                "cancelled": false,
                "role": role.display_name,
                "slotPaths": get_current_slot_paths(),
            }))
        }
        "clear_slot" => {
            let idx = (args["index"].as_u64().unwrap_or(0) as usize).min(16);
            let role = &CURSOR_ROLES[idx];
            set_single_cursor_slot(role.reg_name, "");
            Ok(json!({
                "role": role.display_name,
                "slotPaths": get_current_slot_paths(),
            }))
        }
        "pick_and_inspect_zip" => {
            let Some(zip_path) = pick_zip_file("Select Cursor Skin Archive (.zip)") else {
                return Ok(json!({ "cancelled": true }));
            };
            let packs = inspect_local_zip(&zip_path)?;
            if packs.len() == 1 {
                let (name, count) = install_local_zip(&zip_path, Some(&packs[0].subdir))?;
                return Ok(json!({
                    "cancelled": false,
                    "installed": true,
                    "name": name,
                    "count": count,
                    "state": CursorState::read_from_system(),
                    "schemes": list_cursor_schemes(),
                    "slotPaths": get_current_slot_paths(),
                }));
            }
            Ok(json!({
                "cancelled": false,
                "installed": false,
                "zipPath": zip_path.to_string_lossy(),
                "packs": packs,
            }))
        }
        "install_local_zip" => {
            let zip_path = PathBuf::from(args["zipPath"].as_str().ok_or("Missing zipPath")?);
            let subdir = args["subdir"].as_str();
            let (name, count) = install_local_zip(&zip_path, subdir)?;
            Ok(json!({
                "name": name,
                "count": count,
                "state": CursorState::read_from_system(),
                "schemes": list_cursor_schemes(),
                "slotPaths": get_current_slot_paths(),
            }))
        }
        "install_remote_zip" => {
            let url = args["url"].as_str().ok_or("Missing .zip URL")?.trim();
            if url.is_empty() {
                return Err("Please enter a valid HTTPS .zip URL.".into());
            }
            let (name, count) = install_remote_zip_url(url, None)?;
            Ok(json!({
                "name": name,
                "count": count,
                "state": CursorState::read_from_system(),
                "schemes": list_cursor_schemes(),
                "slotPaths": get_current_slot_paths(),
            }))
        }
        "install_cross_pack" => {
            let pack_id = args["packId"].as_str().ok_or("Missing packId")?;
            let pid_str = pack_id.to_string();
            let (name, count) = install_cross_series_pack(pack_id, |done, total, file| {
                send_ipc_event(
                    proxy,
                    "download_progress",
                    json!({ "packId": pid_str, "done": done, "total": total, "file": file }),
                );
            })?;
            Ok(json!({
                "name": name,
                "count": count,
                "state": CursorState::read_from_system(),
                "schemes": list_cursor_schemes(),
                "slotPaths": get_current_slot_paths(),
            }))
        }
        "lab_pick_file" => {
            let Some(p) = pick_cursor_file("Inspect .cur or .ani File") else {
                return Ok(json!({ "cancelled": true }));
            };
            let info = inspect_cursor_file(&p)?;
            backend.lock().unwrap().lab_file = Some(p.clone());
            Ok(json!({ "cancelled": false, "path": p.to_string_lossy(), "info": info }))
        }
        "lab_load_path" => {
            let raw = args["path"].as_str().ok_or("Missing path")?;
            let p = PathBuf::from(expand_env(raw));
            let info = inspect_cursor_file(&p)?;
            backend.lock().unwrap().lab_file = Some(p.clone());
            Ok(json!({ "path": p.to_string_lossy(), "info": info }))
        }
        "lab_load_active_slot" => {
            let idx = (args["index"].as_u64().unwrap_or(3) as usize).min(16);
            let paths = get_current_slot_paths();
            let raw = paths.get(idx).cloned().unwrap_or_default();
            let p = if raw.is_empty() {
                if idx == 2 {
                    PathBuf::from(r"C:\Windows\Cursors\aero_working.ani")
                } else {
                    PathBuf::from(r"C:\Windows\Cursors\aero_busy.ani")
                }
            } else {
                PathBuf::from(expand_env(&raw))
            };
            let info = inspect_cursor_file(&p)?;
            backend.lock().unwrap().lab_file = Some(p.clone());
            Ok(json!({ "path": p.to_string_lossy(), "info": info }))
        }
        "lab_patch_save" => {
            let new_jif = args["jifRate"].as_u64().unwrap_or(1).max(1) as u32;
            let src = backend
                .lock()
                .unwrap()
                .lab_file
                .clone()
                .ok_or("Load an .ani file first!")?;
            let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("cursor");
            let def = format!("{stem}_{}fps.ani", 60 / new_jif);
            let Some(dst) = pick_save_ani_file(&def) else {
                return Ok(json!({ "cancelled": true }));
            };
            patch_ani_jif_rate(&src, &dst, new_jif)?;
            let info = inspect_cursor_file(&dst)?;
            backend.lock().unwrap().lab_file = Some(dst.clone());
            Ok(json!({ "cancelled": false, "path": dst.to_string_lossy(), "info": info }))
        }
        "chrd_toggle" => {
            let mut b = backend.lock().unwrap();
            if b.chrd.is_running() {
                b.chrd.stop();
            } else {
                let cfg = b.chrd_cfg;
                b.chrd.start(cfg);
            }
            let snap = b.chrd.snapshot();
            Ok(json!({ "snapshot": snap }))
        }
        "chrd_update_config" => {
            let mut b = backend.lock().unwrap();
            let mode_idx = args["modeIndex"].as_u64().unwrap_or(0) as usize;
            let speed_idx = args["speedIndex"].as_u64().unwrap_or(0) as usize;
            let size_px = args["sizePx"].as_u64().unwrap_or(0) as usize;
            let outline = args["outline"].as_bool().unwrap_or(false);
            b.chrd_cfg = ChrdConfig {
                mode: ChrdMode::from_index(mode_idx),
                speed: ChrdSpeedTier::from_index(speed_idx),
                size_px,
                outline,
            };
            let cfg = b.chrd_cfg;
            b.chrd.update_config(cfg);
            Ok(json!({ "snapshot": b.chrd.snapshot() }))
        }
        "chrd_self_test" => {
            let cfg = backend.lock().unwrap().chrd_cfg;
            let report = run_chrd_self_test(cfg);
            let text = report.format_summary();
            Ok(json!({ "report": report, "text": text, "ok": report.ok() }))
        }
        "chrd_snapshot" => {
            let snap = backend.lock().unwrap().chrd.snapshot();
            Ok(json!({ "snapshot": snap }))
        }
        "set_window_appearance" => {
            let theme = args["theme"].as_str().unwrap_or("system").to_string();
            let backdrop = args["backdrop"].as_str().unwrap_or("mica").to_string();
            let _ = proxy.send_event(UserEvent::Appearance { theme, backdrop });
            Ok(json!(true))
        }
        "window_action" => {
            let action = args["action"].as_str().unwrap_or("").to_string();
            let _ = proxy.send_event(UserEvent::WindowAction(action));
            Ok(json!(true))
        }
        other => Err(format!("Unknown command: {other}")),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--chrd-self-test") {
        let rep = run_chrd_self_test(ChrdConfig::default());
        std::process::exit(if rep.ok() { 0 } else { 1 });
    }

    let auto_close_ms: Option<u64> = if args.iter().any(|a| a == "--smoke-test") {
        Some(1800)
    } else if args.iter().any(|a| a == "--preview-capture") {
        Some(3800)
    } else {
        None
    };

    let initial_theme = if args.iter().any(|a| a == "--light") {
        "light".to_string()
    } else if args.iter().any(|a| a == "--dark") {
        "dark".to_string()
    } else {
        "system".to_string()
    };

    let initial_page = args
        .windows(2)
        .find(|w| w[0] == "--page")
        .map(|w| match w[1].to_ascii_lowercase().as_str() {
            "effects" | "1" => "effects",
            "schemes" | "2" => "schemes",
            "skins" | "cross" | "3" => "skins",
            "lab" | "4" => "lab",
            "chrd" | "5" => "chrd",
            _ => "tweaks",
        })
        .unwrap_or("tweaks")
        .to_string();

    let init_chrd_cfg = ChrdConfig::default();
    let init_chrd_report = run_chrd_self_test(init_chrd_cfg);
    let backend = Arc::new(Mutex::new(BackendState {
        chrd: ChrdController::new(init_chrd_report.monitor_hz),
        chrd_cfg: init_chrd_cfg,
        chrd_init_report: init_chrd_report,
        initial_theme: initial_theme.clone(),
        initial_page,
        lab_file: None,
    }));

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut wb = WindowBuilder::new()
        .with_title("WCH v2.0 \"Logarithm\" — Windows Cursor Helper")
        .with_inner_size(LogicalSize::new(1180.0, 824.0))
        .with_min_inner_size(LogicalSize::new(960.0, 680.0))
        .with_decorations(false)
        .with_transparent(true);
    if let Some(ico) = build_window_icon() {
        wb = wb.with_window_icon(Some(ico));
    }
    let window = wb.build(&event_loop).expect("Failed to create WCH window");

    let start_dark = match initial_theme.as_str() {
        "light" => false,
        "dark" => true,
        _ => detect_system_dark_mode(),
    };
    let _ = apply_window_backdrop(&window, "mica", start_dark);

    let backend_ipc = backend.clone();
    let proxy_ipc = proxy.clone();

    let web_data_dir = std::env::var("LOCALAPPDATA")
        .map(|base| PathBuf::from(base).join("WCH").join("WebView2"))
        .ok();
    if let Some(ref d) = web_data_dir {
        let _ = std::fs::create_dir_all(d);
    }
    let mut web_context = WebContext::new(web_data_dir);

    let webview = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_transparent(true)
        .with_custom_protocol("wch".into(), move |_webview_id, req| {
            let uri = req.uri();
            let path = uri.path();
            let query = uri.query().unwrap_or("");

            if path == "/" || path == "/index.html" {
                return Response::builder()
                    .status(StatusCode::OK)
                    .header("Content-Type", HeaderValue::from_static("text/html; charset=utf-8"))
                    .body(std::borrow::Cow::Borrowed(EMBEDDED_INDEX_HTML))
                    .unwrap();
            }
            if path == "/icon.png" {
                return Response::builder()
                    .status(StatusCode::OK)
                    .header("Content-Type", HeaderValue::from_static("image/png"))
                    .header("Cache-Control", HeaderValue::from_static("public, max-age=86400"))
                    .body(std::borrow::Cow::Borrowed(EMBEDDED_ICON_PNG))
                    .unwrap();
            }
            if path == "/preview/slot" {
                let idx = parse_query_param(query, "idx")
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(0)
                    .min(16);
                let step = parse_query_param(query, "step")
                    .and_then(|s| s.parse::<u32>().ok())
                    .unwrap_or(0);
                let size = parse_query_param(query, "size")
                    .and_then(|s| s.parse::<u32>().ok())
                    .unwrap_or(76)
                    .clamp(32, 256);
                let paths = get_current_slot_paths();
                let p = paths.get(idx).map(|s| s.as_str());
                let bgra = render_cursor_preview_bgra(p, CURSOR_ROLES[idx].ocr_id, size, step);
                return build_png_response(encode_bgra_to_png(&bgra, size, size));
            }
            if path == "/preview/file" {
                let raw_path = parse_query_param(query, "path").unwrap_or_default();
                let step = parse_query_param(query, "step")
                    .and_then(|s| s.parse::<u32>().ok())
                    .unwrap_or(0);
                let size = parse_query_param(query, "size")
                    .and_then(|s| s.parse::<u32>().ok())
                    .unwrap_or(136)
                    .clamp(32, 256);
                let expanded = expand_env(&raw_path);
                let bgra = render_cursor_preview_bgra(Some(&expanded), 32514, size, step);
                return build_png_response(encode_bgra_to_png(&bgra, size, size));
            }
            if path == "/preview/chrd" {
                let role = match parse_query_param(query, "role").as_deref() {
                    Some("working") => AnimRole::Working,
                    Some("link") => AnimRole::Link,
                    Some("help") => AnimRole::Help,
                    _ => AnimRole::Busy,
                };
                let phase = parse_query_param(query, "phase")
                    .and_then(|s| s.parse::<f64>().ok())
                    .unwrap_or(0.25);
                let outline = parse_query_param(query, "outline").as_deref() == Some("1");
                let size = parse_query_param(query, "size")
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(148)
                    .clamp(32, 256);
                let bgra = render_chrd_preview_bgra(role, phase, outline, size);
                return build_png_response(encode_bgra_to_png(&bgra, size as u32, size as u32));
            }

            Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(std::borrow::Cow::Borrowed(&b"Not Found"[..]))
                .unwrap()
        })
        .with_ipc_handler(move |req| {
            let body = req.body().clone();
            let backend = backend_ipc.clone();
            let proxy = proxy_ipc.clone();
            if let Ok(msg) = serde_json::from_str::<IpcMessage>(&body) {
                let is_async = matches!(
                    msg.cmd.as_str(),
                    "install_cross_pack"
                        | "install_local_zip"
                        | "install_remote_zip"
                        | "pick_and_inspect_zip"
                        | "import_folder"
                        | "replace_slot"
                        | "lab_pick_file"
                        | "lab_patch_save"
                        | "chrd_self_test"
                );
                if is_async {
                    thread::spawn(move || {
                        let res = handle_ipc_command(&msg.cmd, &msg.args, &backend, &proxy);
                        send_ipc_result(&proxy, msg.id, res);
                    });
                } else {
                    let res = handle_ipc_command(&msg.cmd, &msg.args, &backend, &proxy);
                    send_ipc_result(&proxy, msg.id, res);
                }
            }
        })
        .with_url("http://wch.localhost/")
        .build(&window)
        .expect("Failed to initialize WebView2");

    if let Some(ms) = auto_close_ms {
        let p_exit = proxy.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(ms));
            let _ = p_exit.send_event(UserEvent::ExitApp);
        });
    }

    let backend_close = backend.clone();
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                backend_close.lock().unwrap().chrd.stop();
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::ExitApp) => {
                backend_close.lock().unwrap().chrd.stop();
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::EvalJs(js)) => {
                let _ = webview.evaluate_script(&js);
            }
            Event::UserEvent(UserEvent::Appearance { theme, backdrop }) => {
                let is_dark = match theme.as_str() {
                    "light" => false,
                    "dark" => true,
                    _ => detect_system_dark_mode(),
                };
                let _ = apply_window_backdrop(&window, &backdrop, is_dark);
            }
            Event::UserEvent(UserEvent::WindowAction(action)) => match action.as_str() {
                "drag" => {
                    let _ = window.drag_window();
                }
                "minimize" => {
                    window.set_minimized(true);
                }
                "toggle_maximize" => {
                    window.set_maximized(!window.is_maximized());
                }
                "close" => {
                    backend_close.lock().unwrap().chrd.stop();
                    *control_flow = ControlFlow::Exit;
                }
                _ => {}
            },
            _ => {}
        }
    });
}
