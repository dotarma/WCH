//! Built-in CHRD — Cursor High-Refresh Daemon (144Hz / 240Hz / 360Hz DWM VSync)
//!
//! Integrated directly into WCH from `dotarma/CHRD`.
//! Bypasses Windows' native `.ani` 60 FPS (`JifRate = 1`) ceiling by pre-baking 1bpp monochrome
//! hardware-XOR `HCURSOR` handles (`CreateCursor`) in memory and advancing ONLY the currently
//! visible animated cursor slot on every DWM VBlank (`DwmFlush`).

#![allow(non_snake_case, non_camel_case_types)]

use std::f64::consts::PI;
use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Instant;

type BOOL = i32;
type DWORD = u32;
type LONG = i32;
type UINT = u32;
type INT = i32;
type HANDLE = *mut c_void;
type HCURSOR = HANDLE;
type HICON = HANDLE;
type HBITMAP = HANDLE;
type HINSTANCE = HANDLE;
type HKEY = HANDLE;
type HRESULT = i32;

const OCR_NORMAL: DWORD = 32512;
const OCR_WAIT: DWORD = 32514;
const OCR_HAND: DWORD = 32649;
const OCR_APPSTARTING: DWORD = 32650;
const OCR_HELP: DWORD = 32651;

const SPI_SETCURSORS: UINT = 0x0057;
const SM_CXCURSOR: INT = 13;
const CURSOR_SHOWING: DWORD = 0x0000_0001;

const HKEY_CURRENT_USER: HKEY = 0x8000_0001usize as HKEY;
const KEY_READ: DWORD = 0x0002_0019;
const REG_DWORD: DWORD = 4;

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct POINT {
    x: LONG,
    y: LONG,
}

#[repr(C)]
struct CURSORINFO {
    cb_size: DWORD,
    flags: DWORD,
    h_cursor: HCURSOR,
    pt_screen_pos: POINT,
}

#[repr(C)]
struct ICONINFO {
    f_icon: BOOL,
    x_hotspot: DWORD,
    y_hotspot: DWORD,
    hbm_mask: HBITMAP,
    hbm_color: HBITMAP,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn CreateCursor(
        h_inst: HINSTANCE,
        x_hot_spot: INT,
        y_hot_spot: INT,
        n_width: INT,
        n_height: INT,
        pv_and_plane: *const u8,
        pv_xor_plane: *const u8,
    ) -> HCURSOR;
    fn CopyIcon(h_icon: HICON) -> HICON;
    fn DestroyCursor(h_cursor: HCURSOR) -> BOOL;
    fn SetSystemCursor(h_cur: HCURSOR, id: DWORD) -> BOOL;
    fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
    fn GetCursorInfo(pci: *mut CURSORINFO) -> BOOL;
    fn GetIconInfo(h_icon: HICON, piconinfo: *mut ICONINFO) -> BOOL;
    fn SystemParametersInfoW(
        ui_action: UINT,
        ui_param: UINT,
        pv_param: *mut c_void,
        f_win_ini: UINT,
    ) -> BOOL;
    fn GetSystemMetrics(n_index: INT) -> INT;
    fn GetDpiForSystem() -> UINT;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn DeleteObject(ho: HANDLE) -> BOOL;
}

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmFlush() -> HRESULT;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn Sleep(dw_milliseconds: DWORD);
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegOpenKeyExW(
        h_key: HKEY,
        lp_sub_key: *const u16,
        ul_options: DWORD,
        sam_desired: DWORD,
        phk_result: *mut HKEY,
    ) -> LONG;
    fn RegQueryValueExW(
        h_key: HKEY,
        lp_value_name: *const u16,
        lp_reserved: *mut DWORD,
        lp_type: *mut DWORD,
        lp_data: *mut u8,
        lpcb_data: *mut DWORD,
    ) -> LONG;
    fn RegCloseKey(h_key: HKEY) -> LONG;
}

fn restore_system_cursors() {
    unsafe {
        SystemParametersInfoW(SPI_SETCURSORS, 0, ptr::null_mut(), 0);
    }
}

struct RestoreGuard;

impl Drop for RestoreGuard {
    fn drop(&mut self) {
        restore_system_cursors();
    }
}

// ---------------------------------------------------------------------------
// 1bpp Analytical Hardware-XOR Renderer
// ---------------------------------------------------------------------------

const TRANS: u8 = 0;
const INVERT: u8 = 1;
const BLACK: u8 = 2;
const WHITE: u8 = 3;

struct Canvas {
    size: usize,
    scale: f64,
    cx: f64,
    cy: f64,
    grid: Vec<u8>,
    hotspot: (i32, i32),
}

impl Canvas {
    fn new(size: usize, parity_odd: bool) -> Self {
        let scale = size as f64 / 32.0;
        let stroke_px = ((if parity_odd { 1.0 } else { 2.0 }) * scale).round() as usize;
        let (cx, cy) = if stroke_px % 2 == 0 {
            (size as f64 / 2.0 - 0.5, size as f64 / 2.0 - 0.5)
        } else {
            (size as f64 / 2.0 - 1.0, size as f64 / 2.0 - 1.0)
        };
        let hx = (cx + 0.01).floor() as i32;
        let hy = (cy + 0.01).floor() as i32;
        Self {
            size,
            scale,
            cx,
            cy,
            grid: vec![TRANS; size * size],
            hotspot: (hx, hy),
        }
    }

    fn snap_px(&self, logical_val: f64) -> f64 {
        (logical_val * self.scale).round() / self.scale
    }

    fn set_hotspot_logical(&mut self, lx: f64, ly: f64) {
        let max_i = (self.size as i32) - 1;
        let px = (self.cx + lx * self.scale).round() as i32;
        let py = (self.cy + ly * self.scale).round() as i32;
        self.hotspot = (px.clamp(0, max_i), py.clamp(0, max_i));
    }

    #[inline]
    fn fill_fn<F: Fn(f64, f64) -> bool>(&mut self, f: F, val: u8) {
        let s = self.scale;
        let cx = self.cx;
        let cy = self.cy;
        let n = self.size;
        for py in 0..n {
            let ly = (py as f64 - cy) / s;
            let row = py * n;
            for px in 0..n {
                let lx = (px as f64 - cx) / s;
                if f(lx, ly) {
                    self.grid[row + px] = val;
                }
            }
        }
    }

    fn rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, val: u8) {
        let eps = 1e-6;
        let (lo_x, hi_x) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
        let (lo_y, hi_y) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
        let mx = 0.5 * (lo_x + hi_x);
        let my = 0.5 * (lo_y + hi_y);
        let hx = 0.5 * (hi_x - lo_x) - eps;
        let hy = 0.5 * (hi_y - lo_y) - eps;
        self.fill_fn(|x, y| (x - mx).abs() < hx && (y - my).abs() < hy, val);
    }

    fn cross(&mut self, cx: f64, cy: f64, arm: f64, thickness: f64, val: u8) {
        let hw = thickness / 2.0;
        self.rect(cx - arm, cy - hw, cx + arm, cy + hw, val);
        self.rect(cx - hw, cy - arm, cx + hw, cy + arm, val);
    }

    fn rotated_cross(&mut self, cx: f64, cy: f64, arm: f64, thickness: f64, angle_rad: f64, val: u8) {
        let ca = angle_rad.cos();
        let sa = angle_rad.sin();
        let hw = thickness / 2.0 - 1e-6;
        let arm_lim = arm - 1e-6;
        self.fill_fn(
            |x, y| {
                let rx = x - cx;
                let ry = y - cy;
                let u = (rx * ca + ry * sa).abs();
                let v = (-rx * sa + ry * ca).abs();
                (u <= arm_lim && v < hw) || (v <= arm_lim && u < hw)
            },
            val,
        );
    }

    fn ring_arc(
        &mut self,
        cx: f64,
        cy: f64,
        radius: f64,
        thickness: f64,
        start_deg: f64,
        sweep_deg: f64,
        val: u8,
    ) {
        let r_in = radius - thickness / 2.0;
        let r_out = radius + thickness / 2.0;
        let start = start_deg.rem_euclid(360.0);
        self.fill_fn(
            |x, y| {
                let dx = x - cx;
                let dy = y - cy;
                let r = dx.hypot(dy);
                if r < r_in || r > r_out {
                    return false;
                }
                if sweep_deg >= 360.0 {
                    return true;
                }
                let ang = dx.atan2(-dy).to_degrees().rem_euclid(360.0);
                let rel = (ang - start).rem_euclid(360.0);
                rel <= sweep_deg
            },
            val,
        );
    }

    fn corner_brackets(&mut self, cx: f64, cy: f64, dist: f64, leg: f64, thickness: f64, val: u8) {
        for &sx in &[-1.0_f64, 1.0] {
            for &sy in &[-1.0_f64, 1.0] {
                let x_outer = cx + sx * dist;
                let x_inner = cx + sx * (dist - leg);
                let y_outer = cy + sy * dist;
                let y_t = y_outer - sy * thickness;
                self.rect(x_outer, y_outer, x_inner, y_t, val);

                let y_inner = cy + sy * (dist - leg);
                let x_t = x_outer - sx * thickness;
                self.rect(x_outer, y_outer, x_t, y_inner, val);
            }
        }
    }

    fn apply_outline(&mut self) {
        let radius = self.scale.round().max(1.0) as isize;
        let r2 = (radius * radius) as f64 + 0.5;
        let n = self.size as isize;
        let src = self.grid.clone();
        for y in 0..n {
            for x in 0..n {
                let idx = (y * n + x) as usize;
                if src[idx] != TRANS {
                    continue;
                }
                let mut hit = false;
                'outer: for dy in -radius..=radius {
                    let ny = y + dy;
                    if ny < 0 || ny >= n {
                        continue;
                    }
                    for dx in -radius..=radius {
                        if ((dx * dx + dy * dy) as f64) <= r2 {
                            let nx = x + dx;
                            if nx >= 0 && nx < n && src[(ny * n + nx) as usize] == INVERT {
                                hit = true;
                                break 'outer;
                            }
                        }
                    }
                }
                if hit {
                    self.grid[idx] = BLACK;
                }
            }
        }
    }

    fn to_hcursor(&self) -> HCURSOR {
        let w = self.size;
        let h = self.size;
        let row_bytes = ((w + 15) / 16) * 2;
        let mut and_plane = vec![0u8; row_bytes * h];
        let mut xor_plane = vec![0u8; row_bytes * h];

        for y in 0..h {
            let g_row = y * w;
            let p_row = y * row_bytes;
            for x in 0..w {
                let v = self.grid[g_row + x];
                let byte_i = p_row + (x >> 3);
                let bit = 1u8 << (7 - (x & 7));
                match v {
                    TRANS => and_plane[byte_i] |= bit,
                    INVERT => {
                        and_plane[byte_i] |= bit;
                        xor_plane[byte_i] |= bit;
                    }
                    BLACK => {}
                    WHITE => xor_plane[byte_i] |= bit,
                    _ => and_plane[byte_i] |= bit,
                }
            }
        }

        unsafe {
            CreateCursor(
                ptr::null_mut(),
                self.hotspot.0,
                self.hotspot.1,
                w as INT,
                h as INT,
                and_plane.as_ptr(),
                xor_plane.as_ptr(),
            )
        }
    }
}

fn draw_question_mark(c: &mut Canvas, bx: f64, by: f64, thin: bool) {
    if thin {
        c.rect(bx - 2.4, by - 5.0, bx + 2.4, by - 3.8, INVERT);
        c.rect(bx - 2.8, by - 4.4, bx - 1.6, by - 2.6, INVERT);
        c.rect(bx + 1.6, by - 4.4, bx + 2.8, by - 1.0, INVERT);
        c.rect(bx - 0.6, by - 1.6, bx + 2.2, by - 0.4, INVERT);
        c.rect(bx - 0.6, by - 1.2, bx + 0.6, by + 1.4, INVERT);
        c.rect(bx - 0.7, by + 3.0, bx + 0.7, by + 4.4, INVERT);
    } else {
        c.rect(bx - 2.6, by - 5.2, bx + 2.6, by - 3.6, INVERT);
        c.rect(bx - 3.2, by - 4.4, bx - 1.6, by - 2.4, INVERT);
        c.rect(bx + 1.6, by - 4.4, bx + 3.2, by - 0.8, INVERT);
        c.rect(bx - 0.8, by - 1.6, bx + 2.4, by + 0.0, INVERT);
        c.rect(bx - 0.8, by - 1.2, bx + 0.8, by + 1.6, INVERT);
        c.rect(bx - 0.9, by + 3.0, bx + 0.9, by + 4.8, INVERT);
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AnimRole {
    Working,
    Busy,
    Link,
    Help,
}

impl AnimRole {
    fn ocr_id(self) -> DWORD {
        match self {
            AnimRole::Working => OCR_APPSTARTING,
            AnimRole::Busy => OCR_WAIT,
            AnimRole::Link => OCR_HAND,
            AnimRole::Help => OCR_HELP,
        }
    }
}

fn render_canvas(role: AnimRole, size: usize, t: f64, outline: bool) -> Canvas {
    let mut c = Canvas::new(size, false);
    match role {
        AnimRole::Working => {
            c.cross(0.0, 0.0, 6.0, if outline { 1.2 } else { 2.0 }, INVERT);
            let start_deg = t * 360.0;
            let sweep = 120.0 + 30.0 * (2.0 * PI * t).sin();
            let ring_t = if outline { 1.4 } else { 2.15 };
            c.ring_arc(0.0, 0.0, 11.0, ring_t, start_deg, sweep, INVERT);
        }
        AnimRole::Busy => {
            let sine_ease = 0.5 * (1.0 - (PI * t).cos());
            let u = 0.25 * t + 0.75 * sine_ease;
            let angle = u * (PI / 2.0);
            let diag_boost = 0.22 * (2.0 * angle).sin();
            let base_t = if outline { 1.3 } else { 2.05 };
            let arm = 7.8 - 0.6 * (2.0 * angle).sin();
            c.rotated_cross(0.0, 0.0, arm, base_t + diag_boost, angle, INVERT);

            let d = 10.5;
            let dot_r = if outline { 0.75 } else { 1.0 };
            for &sx in &[-1.0_f64, 1.0] {
                for &sy in &[-1.0_f64, 1.0] {
                    c.rect(sx * d - dot_r, sy * d - dot_r, sx * d + dot_r, sy * d + dot_r, INVERT);
                }
            }
        }
        AnimRole::Link => {
            c.cross(0.0, 0.0, 6.0, if outline { 1.2 } else { 2.0 }, INVERT);
            let breath = 0.5 * (1.0 - (2.0 * PI * t).cos());
            let dist = c.snap_px(11.4 - 2.4 * breath);
            let thick = c.snap_px(if outline { 1.2 } else { 2.0 }).max(1.0 / c.scale);
            c.corner_brackets(0.0, 0.0, dist, 3.8, thick, INVERT);
        }
        AnimRole::Help => {
            let (hx, hy) = (-4.0, -4.0);
            c.cross(hx, hy, 6.5, if outline { 1.2 } else { 2.0 }, INVERT);
            c.set_hotspot_logical(hx, hy);
            let bob = c.snap_px(-1.2 * (2.0 * PI * t).sin());
            draw_question_mark(&mut c, 6.8, 6.8 + bob, outline);
        }
    }
    if outline {
        c.apply_outline();
    }
    c
}

struct FrameBank {
    working: Vec<HCURSOR>,
    busy: Vec<HCURSOR>,
    link: Vec<HCURSOR>,
    help: Vec<HCURSOR>,
    normal: HCURSOR,
}

impl FrameBank {
    fn build(size: usize, fps: usize, outline: bool) -> Self {
        let n_fast = ((fps as f64) * 0.85).round().clamp(24.0, 360.0) as usize;
        let n_help = (fps as f64).round().clamp(24.0, 360.0) as usize;

        let build_seq = |role: AnimRole, count: usize| -> Vec<HCURSOR> {
            (0..count)
                .map(|i| render_canvas(role, size, i as f64 / count as f64, outline).to_hcursor())
                .collect()
        };

        let mut nc = Canvas::new(size, outline);
        nc.cross(0.0, 0.0, 9.0, if outline { 1.0 } else { 2.0 }, INVERT);
        if outline {
            nc.apply_outline();
        }
        let normal = nc.to_hcursor();

        Self {
            working: build_seq(AnimRole::Working, n_fast),
            busy: build_seq(AnimRole::Busy, n_fast),
            link: build_seq(AnimRole::Link, n_fast),
            help: build_seq(AnimRole::Help, n_help),
            normal,
        }
    }

    fn frames(&self, role: AnimRole) -> &[HCURSOR] {
        match role {
            AnimRole::Working => &self.working,
            AnimRole::Busy => &self.busy,
            AnimRole::Link => &self.link,
            AnimRole::Help => &self.help,
        }
    }

    fn total_handles(&self) -> usize {
        self.working.len() + self.busy.len() + self.link.len() + self.help.len() + 1
    }
}

impl Drop for FrameBank {
    fn drop(&mut self) {
        unsafe {
            for &h in self
                .working
                .iter()
                .chain(self.busy.iter())
                .chain(self.link.iter())
                .chain(self.help.iter())
            {
                if !h.is_null() {
                    DestroyCursor(h);
                }
            }
            if !self.normal.is_null() {
                DestroyCursor(self.normal);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Public API for WCH GUI
// ---------------------------------------------------------------------------

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ChrdMode {
    SmartDaemon,
    Preview(AnimRole),
}

impl ChrdMode {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::Preview(AnimRole::Working),
            2 => Self::Preview(AnimRole::Busy),
            3 => Self::Preview(AnimRole::Link),
            4 => Self::Preview(AnimRole::Help),
            _ => Self::SmartDaemon,
        }
    }

    pub fn preview_role(self) -> AnimRole {
        match self {
            Self::SmartDaemon => AnimRole::Busy,
            Self::Preview(r) => r,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ChrdSpeedTier {
    NativeVSync,
    Cap60,
    Cap20,
}

impl ChrdSpeedTier {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::Cap60,
            2 => Self::Cap20,
            _ => Self::NativeVSync,
        }
    }

    pub fn effective_hz(self, monitor_hz: f64) -> f64 {
        match self {
            Self::NativeVSync => monitor_hz,
            Self::Cap60 => 60.0_f64.min(monitor_hz),
            Self::Cap20 => 20.0_f64.min(monitor_hz),
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ChrdConfig {
    pub mode: ChrdMode,
    pub speed: ChrdSpeedTier,
    /// `0` = Auto-detect from Windows DPI & CursorBaseSize; otherwise 32/48/64/96/128.
    pub size_px: usize,
    pub outline: bool,
}

impl Default for ChrdConfig {
    fn default() -> Self {
        Self {
            mode: ChrdMode::SmartDaemon,
            speed: ChrdSpeedTier::NativeVSync,
            size_px: 0,
            outline: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ChrdSelfTestReport {
    pub monitor_hz: f64,
    pub cursor_size: usize,
    pub outline: bool,
    pub working_frames: usize,
    pub busy_frames: usize,
    pub link_frames: usize,
    pub help_frames: usize,
    pub verified_handles: usize,
    pub total_handles: usize,
    pub build_ms: f64,
}

impl ChrdSelfTestReport {
    pub fn ok(&self) -> bool {
        self.verified_handles == self.total_handles && self.total_handles > 0
    }

    pub fn format_summary(&self) -> String {
        format!(
            "CHRD Self-Test — {}\n\
             DWM VSync Measured : {:.1} Hz ({:.2} ms/VBlank)\n\
             Cursor Size        : {}×{} px ({})\n\
             Pre-baked Handles  : working={}, busy={}, link={}, help={} (built in {:.1} ms)\n\
             Win32 1bpp XOR OK  : {}/{} verified via GetIconInfo",
            if self.ok() { "PASSED" } else { "FAILED" },
            self.monitor_hz,
            1000.0 / self.monitor_hz.max(1.0),
            self.cursor_size,
            self.cursor_size,
            if self.outline { "Outlined XOR" } else { "Pure Hardware XOR" },
            self.working_frames,
            self.busy_frames,
            self.link_frames,
            self.help_frames,
            self.build_ms,
            self.verified_handles,
            self.total_handles
        )
    }
}

fn wide_z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn read_cursor_base_size() -> u32 {
    unsafe {
        let subkey = wide_z(r"Control Panel\Cursors");
        let valname = wide_z("CursorBaseSize");
        let mut hkey: HKEY = ptr::null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return 32;
        }
        let mut ty: DWORD = 0;
        let mut data: DWORD = 32;
        let mut cb: DWORD = std::mem::size_of::<DWORD>() as DWORD;
        let rc = RegQueryValueExW(
            hkey,
            valname.as_ptr(),
            ptr::null_mut(),
            &mut ty,
            (&mut data as *mut DWORD) as *mut u8,
            &mut cb,
        );
        RegCloseKey(hkey);
        if rc == 0 && ty == REG_DWORD && (16..=256).contains(&data) {
            data
        } else {
            32
        }
    }
}

pub fn detect_cursor_size() -> usize {
    unsafe {
        let dpi = GetDpiForSystem().max(96) as f64;
        let base = read_cursor_base_size() as f64;
        let sm = GetSystemMetrics(SM_CXCURSOR).max(32) as f64;
        let physical = (base * (dpi / 96.0)).max(sm);
        ((physical / 16.0).round() as usize * 16).clamp(32, 128)
    }
}

pub fn measure_dwm_hz() -> f64 {
    unsafe {
        if DwmFlush() != 0 {
            return 60.0;
        }
        let samples = 12;
        let t0 = Instant::now();
        for _ in 0..samples {
            if DwmFlush() != 0 {
                return 60.0;
            }
        }
        let dt = t0.elapsed().as_secs_f64();
        if dt > 0.0 {
            (samples as f64 / dt).clamp(30.0, 500.0)
        } else {
            60.0
        }
    }
}

pub fn run_self_test(cfg: ChrdConfig) -> ChrdSelfTestReport {
    let monitor_hz = measure_dwm_hz();
    let target_fps = monitor_hz.round().clamp(20.0, 360.0) as usize;
    let size = if cfg.size_px == 0 { detect_cursor_size() } else { cfg.size_px.clamp(32, 128) };
    let t0 = Instant::now();
    let bank = FrameBank::build(size, target_fps, cfg.outline);
    let build_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let mut verified = 0usize;
    let total = bank.total_handles();
    unsafe {
        for &h in bank
            .working
            .iter()
            .chain(bank.busy.iter())
            .chain(bank.link.iter())
            .chain(bank.help.iter())
            .chain(std::iter::once(&bank.normal))
        {
            if h.is_null() {
                continue;
            }
            let mut info: ICONINFO = std::mem::zeroed();
            if GetIconInfo(h, &mut info) != 0 {
                let is_mono_xor = info.f_icon == 0 && info.hbm_color.is_null() && !info.hbm_mask.is_null();
                if is_mono_xor {
                    verified += 1;
                }
                if !info.hbm_mask.is_null() {
                    DeleteObject(info.hbm_mask);
                }
                if !info.hbm_color.is_null() {
                    DeleteObject(info.hbm_color);
                }
            }
        }
    }

    ChrdSelfTestReport {
        monitor_hz,
        cursor_size: size,
        outline: cfg.outline,
        working_frames: bank.working.len(),
        busy_frames: bank.busy.len(),
        link_frames: bank.link.len(),
        help_frames: bank.help.len(),
        verified_handles: verified,
        total_handles: total,
        build_ms,
    }
}

/// Renders an in-app real-XOR live preview of CHRD on a Light | Dark split canvas (size × size BGRA).
pub fn render_preview_bgra(role: AnimRole, phase: f64, outline: bool, size: usize) -> Vec<u8> {
    let canvas = render_canvas(role, size, phase.fract(), outline);
    let mut bgra = vec![0u8; size * size * 4];
    let half = size / 2;

    for y in 0..size {
        for x in 0..size {
            let (mut b, mut g, mut r) = if x < half {
                (22u8, 17u8, 15u8) // Dark half
            } else {
                (248u8, 245u8, 242u8) // Light half
            };
            if x == half {
                b = 110; g = 104; r = 98;
            }
            match canvas.grid[y * size + x] {
                INVERT => {
                    b = 255 - b;
                    g = 255 - g;
                    r = 255 - r;
                }
                BLACK => {
                    b = 12; g = 12; r = 16;
                }
                WHITE => {
                    b = 250; g = 250; r = 252;
                }
                _ => {}
            }
            let idx = (y * size + x) * 4;
            bgra[idx] = b;
            bgra[idx + 1] = g;
            bgra[idx + 2] = r;
            bgra[idx + 3] = 255;
        }
    }
    bgra
}

fn load_system_cursor_handle(ocr_id: DWORD) -> HCURSOR {
    unsafe { LoadCursorW(ptr::null_mut(), ocr_id as usize as *const u16) }
}

fn get_active_cursor_handle() -> Option<HCURSOR> {
    unsafe {
        let mut ci = CURSORINFO {
            cb_size: std::mem::size_of::<CURSORINFO>() as DWORD,
            flags: 0,
            h_cursor: ptr::null_mut(),
            pt_screen_pos: POINT::default(),
        };
        if GetCursorInfo(&mut ci) != 0 && (ci.flags & CURSOR_SHOWING) != 0 && !ci.h_cursor.is_null() {
            Some(ci.h_cursor)
        } else {
            None
        }
    }
}

fn apply_cursor_frame(template: HCURSOR, ocr_id: DWORD) {
    if template.is_null() {
        return;
    }
    unsafe {
        let cloned = CopyIcon(template);
        if !cloned.is_null() && SetSystemCursor(cloned, ocr_id) == 0 {
            DestroyCursor(cloned);
        }
    }
}

#[derive(Clone, Debug)]
pub struct ChrdSnapshot {
    pub running: bool,
    pub monitor_hz: f64,
    pub effective_hz: f64,
    pub actual_size: usize,
    pub total_handles: usize,
    pub frames_pushed: u64,
    pub outline: bool,
}

pub struct ChrdController {
    running: Arc<AtomicBool>,
    cfg_shared: Arc<Mutex<ChrdConfig>>,
    stats_handles: Arc<AtomicU64>,
    stats_pushed: Arc<AtomicU64>,
    stats_size: Arc<AtomicU64>,
    monitor_hz_x10: Arc<AtomicU64>,
    worker: Option<JoinHandle<()>>,
}

impl ChrdController {
    pub fn new(initial_hz: f64) -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            cfg_shared: Arc::new(Mutex::new(ChrdConfig::default())),
            stats_handles: Arc::new(AtomicU64::new(0)),
            stats_pushed: Arc::new(AtomicU64::new(0)),
            stats_size: Arc::new(AtomicU64::new(detect_cursor_size() as u64)),
            monitor_hz_x10: Arc::new(AtomicU64::new((initial_hz * 10.0).round() as u64)),
            worker: None,
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    pub fn config(&self) -> ChrdConfig {
        *self.cfg_shared.lock().unwrap()
    }

    pub fn update_config(&self, cfg: ChrdConfig) {
        *self.cfg_shared.lock().unwrap() = cfg;
    }

    pub fn snapshot(&self) -> ChrdSnapshot {
        let cfg = self.config();
        let mon_hz = (self.monitor_hz_x10.load(Ordering::Relaxed) as f64) / 10.0;
        let mon_hz = if mon_hz < 30.0 { 60.0 } else { mon_hz };
        ChrdSnapshot {
            running: self.is_running(),
            monitor_hz: mon_hz,
            effective_hz: cfg.speed.effective_hz(mon_hz),
            actual_size: self.stats_size.load(Ordering::Relaxed) as usize,
            total_handles: self.stats_handles.load(Ordering::Relaxed) as usize,
            frames_pushed: self.stats_pushed.load(Ordering::Relaxed),
            outline: cfg.outline,
        }
    }

    pub fn start(&mut self, cfg: ChrdConfig) {
        if self.is_running() {
            self.update_config(cfg);
            return;
        }
        *self.cfg_shared.lock().unwrap() = cfg;
        self.running.store(true, Ordering::SeqCst);
        self.stats_pushed.store(0, Ordering::Relaxed);

        let running = self.running.clone();
        let cfg_shared = self.cfg_shared.clone();
        let stats_handles = self.stats_handles.clone();
        let stats_pushed = self.stats_pushed.clone();
        let stats_size = self.stats_size.clone();
        let monitor_hz_x10 = self.monitor_hz_x10.clone();

        self.worker = Some(thread::spawn(move || {
            let _guard = RestoreGuard;
            let monitor_hz = measure_dwm_hz();
            monitor_hz_x10.store((monitor_hz * 10.0).round() as u64, Ordering::Relaxed);
            let bank_fps = monitor_hz.round().clamp(20.0, 360.0) as usize;

            let mut cur_cfg = *cfg_shared.lock().unwrap();
            let mut active_size = if cur_cfg.size_px == 0 {
                detect_cursor_size()
            } else {
                cur_cfg.size_px.clamp(32, 128)
            };
            let mut active_outline = cur_cfg.outline;
            let mut active_mode = cur_cfg.mode;

            let mut bank = FrameBank::build(active_size, bank_fps, active_outline);
            stats_size.store(active_size as u64, Ordering::Relaxed);
            stats_handles.store(bank.total_handles() as u64, Ordering::Relaxed);

            let start_time = Instant::now();
            let mut last_step_time = Instant::now();
            let mut last_idx = [usize::MAX; 4];
            let mut last_idx_preview = usize::MAX;

            const ROLES: [(AnimRole, f64); 4] = [
                (AnimRole::Working, 0.85),
                (AnimRole::Busy, 0.85),
                (AnimRole::Link, 0.85),
                (AnimRole::Help, 1.0),
            ];

            while running.load(Ordering::Relaxed) {
                cur_cfg = *cfg_shared.lock().unwrap();
                let desired_size = if cur_cfg.size_px == 0 {
                    detect_cursor_size()
                } else {
                    cur_cfg.size_px.clamp(32, 128)
                };

                if desired_size != active_size || cur_cfg.outline != active_outline {
                    active_size = desired_size;
                    active_outline = cur_cfg.outline;
                    bank = FrameBank::build(active_size, bank_fps, active_outline);
                    stats_size.store(active_size as u64, Ordering::Relaxed);
                    stats_handles.store(bank.total_handles() as u64, Ordering::Relaxed);
                    last_idx = [usize::MAX; 4];
                    last_idx_preview = usize::MAX;
                }

                if cur_cfg.mode != active_mode {
                    active_mode = cur_cfg.mode;
                    if active_mode == ChrdMode::SmartDaemon {
                        restore_system_cursors();
                    }
                    last_idx = [usize::MAX; 4];
                    last_idx_preview = usize::MAX;
                }

                let dwm_rc = unsafe { DwmFlush() };
                if dwm_rc != 0 {
                    unsafe { Sleep(7) };
                }

                let target_hz = cur_cfg.speed.effective_hz(monitor_hz);
                let is_native = cur_cfg.speed == ChrdSpeedTier::NativeVSync;
                if !is_native && last_step_time.elapsed().as_secs_f64() < (1.0 / target_hz) * 0.90 {
                    continue;
                }
                last_step_time = Instant::now();

                let elapsed = start_time.elapsed().as_secs_f64();
                match active_mode {
                    ChrdMode::Preview(role) => {
                        let cycle = if role == AnimRole::Help { 1.0 } else { 0.85 };
                        let phase = (elapsed / cycle).fract();
                        let frames = bank.frames(role);
                        let idx = ((phase * frames.len() as f64) as usize) % frames.len();
                        if idx != last_idx_preview {
                            apply_cursor_frame(frames[idx], OCR_NORMAL);
                            last_idx_preview = idx;
                            stats_pushed.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    ChrdMode::SmartDaemon => {
                        if let Some(cur) = get_active_cursor_handle() {
                            for (slot, &(role, cycle)) in ROLES.iter().enumerate() {
                                let ocr = role.ocr_id();
                                if cur == load_system_cursor_handle(ocr) {
                                    let phase = (elapsed / cycle).fract();
                                    let frames = bank.frames(role);
                                    let idx = ((phase * frames.len() as f64) as usize) % frames.len();
                                    if idx != last_idx[slot] {
                                        apply_cursor_frame(frames[idx], ocr);
                                        last_idx[slot] = idx;
                                        stats_pushed.fetch_add(1, Ordering::Relaxed);
                                    }
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }));
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
    }
}

impl Drop for ChrdController {
    fn drop(&mut self) {
        self.stop();
    }
}
