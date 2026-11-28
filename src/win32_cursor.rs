//! Raw Win32 & Registry backend for WCH (Windows Cursor Helper).
//!
//! Exposes hidden and granular Windows pointer/cursor controls that Windows Settings
//! and main.cpl hide or restrict, plus live 17-slot cursor rendering & scheme management.

#![allow(non_snake_case, dead_code)]

use std::ffi::c_void;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::ptr;

use flate2::Compression;
use flate2::write::ZlibEncoder;
use serde::{Deserialize, Serialize};

type BOOL = i32;
type DWORD = u32;
type WORD = u16;
type UINT = u32;
type INT = i32;
type LONG = i32;
type HANDLE = *mut c_void;
type HKEY = HANDLE;
type HDC = HANDLE;
type HBITMAP = HANDLE;
type HICON = HANDLE;
type HGDIOBJ = HANDLE;
type HWND = HANDLE;

const HKEY_CURRENT_USER: HKEY = 0x8000_0001usize as HKEY;
const HKEY_LOCAL_MACHINE: HKEY = 0x8000_0002usize as HKEY;
const KEY_READ: DWORD = 0x0002_0019;
const KEY_WRITE: DWORD = 0x0002_0006;
const KEY_ALL: DWORD = KEY_READ | KEY_WRITE;
const REG_SZ: DWORD = 1;
const REG_EXPAND_SZ: DWORD = 2;
const REG_BINARY: DWORD = 3;
const REG_DWORD: DWORD = 4;

const SPIF_UPDATEINIFILE: UINT = 0x01;
const SPIF_SENDCHANGE: UINT = 0x02;
const SPIF_BOTH: UINT = SPIF_UPDATEINIFILE | SPIF_SENDCHANGE;

// SystemParametersInfo actions (many completely hidden in Windows 11 Settings!)
const SPI_GETMOUSE: UINT = 0x0003;
const SPI_SETMOUSE: UINT = 0x0004;
const SPI_SETDOUBLECLKWIDTH: UINT = 0x001D;
const SPI_SETDOUBLECLKHEIGHT: UINT = 0x001E;
const SPI_SETDOUBLECLICKTIME: UINT = 0x0020;
const SPI_SETCURSORS: UINT = 0x0057;
const SPI_GETMOUSETRAILS: UINT = 0x005E;
const SPI_SETMOUSETRAILS: UINT = 0x005D;
const SPI_GETSNAPTODEFBUTTON: UINT = 0x005F;
const SPI_SETSNAPTODEFBUTTON: UINT = 0x0060;
const SPI_GETMOUSEHOVERWIDTH: UINT = 0x0062;
const SPI_SETMOUSEHOVERWIDTH: UINT = 0x0063;
const SPI_GETMOUSEHOVERHEIGHT: UINT = 0x0064;
const SPI_SETMOUSEHOVERHEIGHT: UINT = 0x0065;
const SPI_GETMOUSEHOVERTIME: UINT = 0x0066;
const SPI_SETMOUSEHOVERTIME: UINT = 0x0067;
const SPI_GETWHEELSCROLLLINES: UINT = 0x0068;
const SPI_SETWHEELSCROLLLINES: UINT = 0x0069;
const SPI_GETWHEELSCROLLCHARS: UINT = 0x006C;
const SPI_SETWHEELSCROLLCHARS: UINT = 0x006D;
const SPI_GETMOUSESPEED: UINT = 0x0070;
const SPI_SETMOUSESPEED: UINT = 0x0071;
const SPI_GETACTIVEWINDOWTRACKING: UINT = 0x1000;
const SPI_SETACTIVEWINDOWTRACKING: UINT = 0x1001;
const SPI_GETACTIVEWNDTRKZORDER: UINT = 0x100C;
const SPI_SETACTIVEWNDTRKZORDER: UINT = 0x100D;
const SPI_GETCURSORSHADOW: UINT = 0x101A;
const SPI_SETCURSORSHADOW: UINT = 0x101B;
const SPI_GETMOUSESONAR: UINT = 0x101C;
const SPI_SETMOUSESONAR: UINT = 0x101D;
const SPI_GETMOUSECLICKLOCK: UINT = 0x101E;
const SPI_SETMOUSECLICKLOCK: UINT = 0x101F;
const SPI_GETMOUSEVANISH: UINT = 0x1020;
const SPI_SETMOUSEVANISH: UINT = 0x1021;
const SPI_GETACTIVEWNDTRKTIMEOUT: UINT = 0x2002;
const SPI_SETACTIVEWNDTRKTIMEOUT: UINT = 0x2003;
const SPI_GETMOUSECLICKLOCKTIME: UINT = 0x2008;
const SPI_SETMOUSECLICKLOCKTIME: UINT = 0x2009;

const SM_CXDOUBLECLK: INT = 36;
const SM_CYDOUBLECLK: INT = 37;
const IMAGE_ICON: UINT = 1;
const IMAGE_CURSOR: UINT = 2;
const LR_LOADFROMFILE: UINT = 0x0010;
const DI_NORMAL: UINT = 0x0003;
const DIB_RGB_COLORS: UINT = 0;

#[repr(C)]
struct BITMAPINFOHEADER {
    biSize: DWORD,
    biWidth: LONG,
    biHeight: LONG,
    biPlanes: WORD,
    biBitCount: WORD,
    biCompression: DWORD,
    biSizeImage: DWORD,
    biXPelsPerMeter: LONG,
    biYPelsPerMeter: LONG,
    biClrUsed: DWORD,
    biClrImportant: DWORD,
}

#[repr(C)]
struct BITMAPINFO {
    bmiHeader: BITMAPINFOHEADER,
    bmiColors: [DWORD; 1],
}

#[repr(C)]
struct OPENFILENAMEW {
    lStructSize: DWORD,
    hwndOwner: HWND,
    hInstance: HANDLE,
    lpstrFilter: *const u16,
    lpstrCustomFilter: *mut u16,
    nMaxCustFilter: DWORD,
    nFilterIndex: DWORD,
    lpstrFile: *mut u16,
    nMaxFile: DWORD,
    lpstrFileTitle: *mut u16,
    nMaxFileTitle: DWORD,
    lpstrInitialDir: *const u16,
    lpstrTitle: *const u16,
    Flags: DWORD,
    nFileOffset: WORD,
    nFileExtension: WORD,
    lpstrDefExt: *const u16,
    lCustData: isize,
    lpfnHook: HANDLE,
    lpTemplateName: *const u16,
    pvReserved: *mut c_void,
    dwReserved: DWORD,
    FlagsEx: DWORD,
}

#[repr(C)]
struct BROWSEINFOW {
    hwndOwner: HWND,
    pidlRoot: *const c_void,
    pszDisplayName: *mut u16,
    lpszTitle: *const u16,
    ulFlags: UINT,
    lpfn: HANDLE,
    lParam: isize,
    iImage: INT,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SystemParametersInfoW(uiAction: UINT, uiParam: UINT, pvParam: *mut c_void, fWinIni: UINT) -> BOOL;
    fn GetDoubleClickTime() -> UINT;
    fn SetDoubleClickTime(uInterval: UINT) -> BOOL;
    fn GetSystemMetrics(nIndex: INT) -> INT;
    fn LoadCursorW(hInstance: HANDLE, lpCursorName: *const u16) -> HICON;
    fn LoadImageW(hInst: HANDLE, name: *const u16, r#type: UINT, cx: INT, cy: INT, fuLoad: UINT) -> HANDLE;
    fn DestroyCursor(hCursor: HICON) -> BOOL;
    fn DrawIconEx(
        hdc: HDC,
        xLeft: INT,
        yTop: INT,
        hIcon: HICON,
        cxWidth: INT,
        cyWidth: INT,
        istepIfAniCur: UINT,
        hbrFlickerFreeDraw: HANDLE,
        diFlags: UINT,
    ) -> BOOL;
    fn GetDC(hWnd: HWND) -> HDC;
    fn ReleaseDC(hWnd: HWND, hDC: HDC) -> INT;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn DeleteDC(hdc: HDC) -> BOOL;
    fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: UINT,
        ppvBits: *mut *mut c_void,
        hSection: HANDLE,
        offset: DWORD,
    ) -> HBITMAP;
    fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    fn DeleteObject(ho: HGDIOBJ) -> BOOL;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegOpenKeyExW(hKey: HKEY, lpSubKey: *const u16, ulOptions: DWORD, samDesired: DWORD, phkResult: *mut HKEY) -> LONG;
    fn RegCreateKeyExW(
        hKey: HKEY,
        lpSubKey: *const u16,
        Reserved: DWORD,
        lpClass: *const u16,
        dwOptions: DWORD,
        samDesired: DWORD,
        lpSecurityAttributes: *const c_void,
        phkResult: *mut HKEY,
        lpdwDisposition: *mut DWORD,
    ) -> LONG;
    fn RegQueryValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        lpReserved: *mut DWORD,
        lpType: *mut DWORD,
        lpData: *mut u8,
        lpcbData: *mut DWORD,
    ) -> LONG;
    fn RegSetValueExW(hKey: HKEY, lpValueName: *const u16, Reserved: DWORD, dwType: DWORD, lpData: *const u8, cbData: DWORD) -> LONG;
    fn RegEnumValueW(
        hKey: HKEY,
        dwIndex: DWORD,
        lpValueName: *mut u16,
        lpcchValueName: *mut DWORD,
        lpReserved: *mut DWORD,
        lpType: *mut DWORD,
        lpData: *mut u8,
        lpcbData: *mut DWORD,
    ) -> LONG;
    fn RegCloseKey(hKey: HKEY) -> LONG;
}

#[link(name = "comdlg32")]
unsafe extern "system" {
    fn GetOpenFileNameW(lpofn: *mut OPENFILENAMEW) -> BOOL;
    fn GetSaveFileNameW(lpofn: *mut OPENFILENAMEW) -> BOOL;
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHBrowseForFolderW(lpbi: *mut BROWSEINFOW) -> *mut c_void;
    fn SHGetPathFromIDListW(pidl: *const c_void, pszPath: *mut u16) -> BOOL;
    fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: INT,
    ) -> HANDLE;
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoTaskMemFree(pv: *mut c_void);
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn ExpandEnvironmentStringsW(lpSrc: *const u16, lpDst: *mut u16, nSize: DWORD) -> DWORD;
    fn GetModuleHandleW(lpModuleName: *const u16) -> HANDLE;
}

// ---------------------------------------------------------------------------
// Utility Helpers
// ---------------------------------------------------------------------------

pub fn wide_z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn from_wide_z(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn expand_env(s: &str) -> String {
    if !s.contains('%') {
        return s.to_string();
    }
    let src = wide_z(s);
    let mut dst = vec![0u16; 1024];
    let n = unsafe { ExpandEnvironmentStringsW(src.as_ptr(), dst.as_mut_ptr(), dst.len() as DWORD) };
    if n > 0 && (n as usize) <= dst.len() {
        from_wide_z(&dst)
    } else {
        s.to_string()
    }
}

fn reg_get_dword(root: HKEY, subkey: &str, name: &str) -> Option<u32> {
    unsafe {
        let mut hk: HKEY = ptr::null_mut();
        if RegOpenKeyExW(root, wide_z(subkey).as_ptr(), 0, KEY_READ, &mut hk) != 0 {
            return None;
        }
        let mut ty: DWORD = 0;
        let mut val: DWORD = 0;
        let mut cb: DWORD = 4;
        let rc = RegQueryValueExW(hk, wide_z(name).as_ptr(), ptr::null_mut(), &mut ty, (&mut val as *mut DWORD) as *mut u8, &mut cb);
        RegCloseKey(hk);
        if rc == 0 && ty == REG_DWORD { Some(val) } else { None }
    }
}

fn reg_set_dword(root: HKEY, subkey: &str, name: &str, val: u32) -> bool {
    unsafe {
        let mut hk: HKEY = ptr::null_mut();
        if RegCreateKeyExW(root, wide_z(subkey).as_ptr(), 0, ptr::null(), 0, KEY_WRITE, ptr::null(), &mut hk, ptr::null_mut()) != 0 {
            return false;
        }
        let rc = RegSetValueExW(hk, wide_z(name).as_ptr(), 0, REG_DWORD, (&val as *const u32) as *const u8, 4);
        RegCloseKey(hk);
        rc == 0
    }
}

fn reg_get_string(root: HKEY, subkey: &str, name: &str) -> Option<String> {
    unsafe {
        let mut hk: HKEY = ptr::null_mut();
        if RegOpenKeyExW(root, wide_z(subkey).as_ptr(), 0, KEY_READ, &mut hk) != 0 {
            return None;
        }
        let mut ty: DWORD = 0;
        let mut cb: DWORD = 0;
        let wn = wide_z(name);
        if RegQueryValueExW(hk, wn.as_ptr(), ptr::null_mut(), &mut ty, ptr::null_mut(), &mut cb) != 0 || cb == 0 {
            RegCloseKey(hk);
            return None;
        }
        let mut buf = vec![0u8; cb as usize + 2];
        let rc = RegQueryValueExW(hk, wn.as_ptr(), ptr::null_mut(), &mut ty, buf.as_mut_ptr(), &mut cb);
        RegCloseKey(hk);
        if rc == 0 && (ty == REG_SZ || ty == REG_EXPAND_SZ) {
            let u16s: Vec<u16> = buf.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            Some(from_wide_z(&u16s))
        } else {
            None
        }
    }
}

fn reg_set_string(root: HKEY, subkey: &str, name: &str, val: &str, expand: bool) -> bool {
    unsafe {
        let mut hk: HKEY = ptr::null_mut();
        if RegCreateKeyExW(root, wide_z(subkey).as_ptr(), 0, ptr::null(), 0, KEY_WRITE, ptr::null(), &mut hk, ptr::null_mut()) != 0 {
            return false;
        }
        let wv = wide_z(val);
        let bytes = std::slice::from_raw_parts(wv.as_ptr() as *const u8, wv.len() * 2);
        let ty = if expand { REG_EXPAND_SZ } else { REG_SZ };
        let rc = RegSetValueExW(hk, wide_z(name).as_ptr(), 0, ty, bytes.as_ptr(), bytes.len() as DWORD);
        RegCloseKey(hk);
        rc == 0
    }
}

fn reg_get_binary(root: HKEY, subkey: &str, name: &str) -> Option<Vec<u8>> {
    unsafe {
        let mut hk: HKEY = ptr::null_mut();
        if RegOpenKeyExW(root, wide_z(subkey).as_ptr(), 0, KEY_READ, &mut hk) != 0 {
            return None;
        }
        let mut ty: DWORD = 0;
        let mut cb: DWORD = 0;
        let wn = wide_z(name);
        if RegQueryValueExW(hk, wn.as_ptr(), ptr::null_mut(), &mut ty, ptr::null_mut(), &mut cb) != 0 || cb == 0 {
            RegCloseKey(hk);
            return None;
        }
        let mut buf = vec![0u8; cb as usize];
        let rc = RegQueryValueExW(hk, wn.as_ptr(), ptr::null_mut(), &mut ty, buf.as_mut_ptr(), &mut cb);
        RegCloseKey(hk);
        if rc == 0 && ty == REG_BINARY { Some(buf) } else { None }
    }
}

fn reg_set_binary(root: HKEY, subkey: &str, name: &str, data: &[u8]) -> bool {
    unsafe {
        let mut hk: HKEY = ptr::null_mut();
        if RegCreateKeyExW(root, wide_z(subkey).as_ptr(), 0, ptr::null(), 0, KEY_WRITE, ptr::null(), &mut hk, ptr::null_mut()) != 0 {
            return false;
        }
        let rc = RegSetValueExW(hk, wide_z(name).as_ptr(), 0, REG_BINARY, data.as_ptr(), data.len() as DWORD);
        RegCloseKey(hk);
        rc == 0
    }
}

// ---------------------------------------------------------------------------
// Cursor Roles, Acceleration Curves, and Complete System State
// ---------------------------------------------------------------------------

pub struct CursorRoleDef {
    pub reg_name: &'static str,
    pub display_name: &'static str,
    pub ocr_id: u32,
    pub match_tokens: &'static [&'static str],
}

pub const CURSOR_ROLES: [CursorRoleDef; 17] = [
    CursorRoleDef { reg_name: "Arrow",       display_name: "Normal Select",         ocr_id: 32512, match_tokens: &["normal", "arrow", "pointer", "default"] },
    CursorRoleDef { reg_name: "Help",        display_name: "Help Select",           ocr_id: 32651, match_tokens: &["help"] },
    CursorRoleDef { reg_name: "AppStarting", display_name: "Working in Background", ocr_id: 32650, match_tokens: &["working", "work", "appstarting", "background"] },
    CursorRoleDef { reg_name: "Wait",        display_name: "Busy",                  ocr_id: 32514, match_tokens: &["busy", "wait"] },
    CursorRoleDef { reg_name: "Crosshair",   display_name: "Precision Select",      ocr_id: 32515, match_tokens: &["precision", "cross"] },
    CursorRoleDef { reg_name: "IBeam",       display_name: "Text Select",           ocr_id: 32513, match_tokens: &["text", "beam", "ibeam"] },
    CursorRoleDef { reg_name: "NWPen",       display_name: "Handwriting",           ocr_id: 32631, match_tokens: &["handwriting", "pen", "nwpen"] },
    CursorRoleDef { reg_name: "No",          display_name: "Unavailable",           ocr_id: 32648, match_tokens: &["unavailable", "unavail", "no"] },
    CursorRoleDef { reg_name: "SizeNS",      display_name: "Vertical Resize",       ocr_id: 32645, match_tokens: &["vertical", "vert", "ns"] },
    CursorRoleDef { reg_name: "SizeWE",      display_name: "Horizontal Resize",     ocr_id: 32644, match_tokens: &["horizontal", "horz", "we", "ew"] },
    CursorRoleDef { reg_name: "SizeNWSE",    display_name: "Diagonal Resize 1 (\\)", ocr_id: 32642, match_tokens: &["diagonal1", "dgn1", "nwse"] },
    CursorRoleDef { reg_name: "SizeNESW",    display_name: "Diagonal Resize 2 (/)", ocr_id: 32643, match_tokens: &["diagonal2", "dgn2", "nesw"] },
    CursorRoleDef { reg_name: "SizeAll",     display_name: "Move",                  ocr_id: 32646, match_tokens: &["move", "sizeall"] },
    CursorRoleDef { reg_name: "UpArrow",     display_name: "Alternate Select",      ocr_id: 32516, match_tokens: &["alternate", "alt", "up"] },
    CursorRoleDef { reg_name: "Hand",        display_name: "Link Select",           ocr_id: 32649, match_tokens: &["link", "hand"] },
    CursorRoleDef { reg_name: "Pin",         display_name: "Location Select",       ocr_id: 32671, match_tokens: &["pin", "location"] },
    CursorRoleDef { reg_name: "Person",      display_name: "Person Select",         ocr_id: 32672, match_tokens: &["person"] },
];

/// Exact Win32 mouse sensitivity gain factor for speeds 1..=20 (speed 10 = exact 1.000x!)
pub fn mouse_speed_multiplier(speed: u32) -> f64 {
    match speed.clamp(1, 20) {
        1 => 0.03125,
        2 => 0.0625,
        3 => 0.125,
        4 => 0.25,
        5 => 0.375,
        6 => 0.50,
        7 => 0.625,
        8 => 0.75,
        9 => 0.875,
        10 => 1.000,
        11 => 1.25,
        12 => 1.50,
        13 => 1.75,
        14 => 2.00,
        15 => 2.25,
        16 => 2.50,
        17 => 2.75,
        18 => 3.00,
        19 => 3.25,
        _ => 3.50,
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CurvePreset {
    WindowsDefault,
    RawLinear1to1,
    PrecisionLowSens,
    FastFlick,
}

impl CurvePreset {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::RawLinear1to1,
            2 => Self::PrecisionLowSens,
            3 => Self::FastFlick,
            _ => Self::WindowsDefault,
        }
    }

    pub fn points_xy(self) -> [(f64, f64); 5] {
        match self {
            Self::WindowsDefault => [(0.0, 0.0), (0.43, 1.37), (1.25, 5.30), (3.86, 24.30), (40.0, 568.0)],
            Self::RawLinear1to1 => [(0.0, 0.0), (1.0, 1.0), (4.0, 4.0), (12.0, 12.0), (40.0, 40.0)],
            Self::PrecisionLowSens => [(0.0, 0.0), (0.60, 0.45), (1.80, 1.85), (4.50, 7.20), (40.0, 140.0)],
            Self::FastFlick => [(0.0, 0.0), (0.35, 1.60), (1.10, 7.80), (3.20, 34.0), (40.0, 720.0)],
        }
    }

    /// Encode 5 (x, y) pairs as Windows 40-byte 16.16 fixed-point SmoothMouseX/YCurve blobs.
    pub fn to_reg_blobs(self) -> ([u8; 40], [u8; 40]) {
        let pts = self.points_xy();
        let mut bx = [0u8; 40];
        let mut by = [0u8; 40];
        for (i, (x, y)) in pts.iter().enumerate() {
            let fx = (x * 65536.0).round() as u64;
            let fy = (y * 65536.0).round() as u64;
            bx[i * 8..(i + 1) * 8].copy_from_slice(&fx.to_le_bytes());
            by[i * 8..(i + 1) * 8].copy_from_slice(&fy.to_le_bytes());
        }
        (bx, by)
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct CursorState {
    pub cursor_base_size: u32,
    pub mouse_speed: u32,
    pub enhance_precision: bool,
    pub mouse_threshold1: i32,
    pub mouse_threshold2: i32,
    pub hover_width: u32,
    pub hover_height: u32,
    pub hover_time_ms: u32,
    pub double_click_ms: u32,
    pub double_click_width: u32,
    pub double_click_height: u32,
    pub cursor_shadow: bool,
    pub mouse_trails: u32,
    pub mouse_sonar: bool,
    pub mouse_vanish: bool,
    pub snap_to_default: bool,
    pub click_lock: bool,
    pub click_lock_ms: u32,
    pub xmouse_tracking: bool,
    pub xmouse_autoraise: bool,
    pub xmouse_delay_ms: u32,
    pub wheel_scroll_lines: u32,
    pub wheel_scroll_chars: u32,
    pub contact_viz: bool,
    pub gesture_viz: bool,
    pub active_scheme: String,
    pub curve_preset: CurvePreset,
}

impl CursorState {
    pub fn read_from_system() -> Self {
        unsafe {
            let mut mouse_params = [0i32; 3];
            SystemParametersInfoW(SPI_GETMOUSE, 0, mouse_params.as_mut_ptr() as *mut c_void, 0);

            let mut speed: UINT = 10;
            SystemParametersInfoW(SPI_GETMOUSESPEED, 0, (&mut speed as *mut UINT) as *mut c_void, 0);

            let mut hw: UINT = 4;
            let mut hh: UINT = 4;
            let mut ht: UINT = 400;
            SystemParametersInfoW(SPI_GETMOUSEHOVERWIDTH, 0, (&mut hw as *mut UINT) as *mut c_void, 0);
            SystemParametersInfoW(SPI_GETMOUSEHOVERHEIGHT, 0, (&mut hh as *mut UINT) as *mut c_void, 0);
            SystemParametersInfoW(SPI_GETMOUSEHOVERTIME, 0, (&mut ht as *mut UINT) as *mut c_void, 0);

            let dc_ms = GetDoubleClickTime();
            let dc_w = GetSystemMetrics(SM_CXDOUBLECLK).max(1) as u32;
            let dc_h = GetSystemMetrics(SM_CYDOUBLECLK).max(1) as u32;

            let mut shadow: BOOL = 1;
            SystemParametersInfoW(SPI_GETCURSORSHADOW, 0, (&mut shadow as *mut BOOL) as *mut c_void, 0);

            let mut trails: UINT = 0;
            SystemParametersInfoW(SPI_GETMOUSETRAILS, 0, (&mut trails as *mut UINT) as *mut c_void, 0);
            if trails == 1 {
                trails = 0;
            }

            let mut sonar: BOOL = 0;
            SystemParametersInfoW(SPI_GETMOUSESONAR, 0, (&mut sonar as *mut BOOL) as *mut c_void, 0);

            let mut vanish: BOOL = 1;
            SystemParametersInfoW(SPI_GETMOUSEVANISH, 0, (&mut vanish as *mut BOOL) as *mut c_void, 0);

            let mut snap: BOOL = 0;
            SystemParametersInfoW(SPI_GETSNAPTODEFBUTTON, 0, (&mut snap as *mut BOOL) as *mut c_void, 0);

            let mut clock: BOOL = 0;
            let mut clock_ms: DWORD = 1200;
            SystemParametersInfoW(SPI_GETMOUSECLICKLOCK, 0, (&mut clock as *mut BOOL) as *mut c_void, 0);
            SystemParametersInfoW(SPI_GETMOUSECLICKLOCKTIME, 0, (&mut clock_ms as *mut DWORD) as *mut c_void, 0);

            let mut xm_track: BOOL = 0;
            let mut xm_raise: BOOL = 0;
            let mut xm_delay: DWORD = 0;
            SystemParametersInfoW(SPI_GETACTIVEWINDOWTRACKING, 0, (&mut xm_track as *mut BOOL) as *mut c_void, 0);
            SystemParametersInfoW(SPI_GETACTIVEWNDTRKZORDER, 0, (&mut xm_raise as *mut BOOL) as *mut c_void, 0);
            SystemParametersInfoW(SPI_GETACTIVEWNDTRKTIMEOUT, 0, (&mut xm_delay as *mut DWORD) as *mut c_void, 0);

            let mut w_lines: UINT = 3;
            let mut w_chars: UINT = 3;
            SystemParametersInfoW(SPI_GETWHEELSCROLLLINES, 0, (&mut w_lines as *mut UINT) as *mut c_void, 0);
            SystemParametersInfoW(SPI_GETWHEELSCROLLCHARS, 0, (&mut w_chars as *mut UINT) as *mut c_void, 0);

            let base_size = reg_get_dword(HKEY_CURRENT_USER, r"Control Panel\Cursors", "CursorBaseSize")
                .unwrap_or(32)
                .clamp(16, 256);
            let contact_viz = reg_get_dword(HKEY_CURRENT_USER, r"Control Panel\Cursors", "ContactVisualization").unwrap_or(1) != 0;
            let gesture_viz = reg_get_dword(HKEY_CURRENT_USER, r"Control Panel\Cursors", "GestureVisualization").unwrap_or(31) != 0;
            let active_scheme = reg_get_string(HKEY_CURRENT_USER, r"Control Panel\Cursors", "")
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Windows Default".to_string());

            // Detect curve preset by comparing SmoothMouseYCurve
            let curve_preset = detect_curve_preset();

            Self {
                cursor_base_size: base_size,
                mouse_speed: speed.clamp(1, 20),
                enhance_precision: mouse_params[2] != 0,
                mouse_threshold1: mouse_params[0],
                mouse_threshold2: mouse_params[1],
                hover_width: hw.clamp(1, 32),
                hover_height: hh.clamp(1, 32),
                hover_time_ms: ht.clamp(50, 2000),
                double_click_ms: dc_ms.clamp(100, 900),
                double_click_width: dc_w.clamp(1, 32),
                double_click_height: dc_h.clamp(1, 32),
                cursor_shadow: shadow != 0,
                mouse_trails: trails.min(15),
                mouse_sonar: sonar != 0,
                mouse_vanish: vanish != 0,
                snap_to_default: snap != 0,
                click_lock: clock != 0,
                click_lock_ms: clock_ms.clamp(200, 2500),
                xmouse_tracking: xm_track != 0,
                xmouse_autoraise: xm_raise != 0,
                xmouse_delay_ms: xm_delay.min(1000),
                wheel_scroll_lines: w_lines.clamp(1, 20),
                wheel_scroll_chars: w_chars.clamp(1, 20),
                contact_viz,
                gesture_viz,
                active_scheme,
                curve_preset,
            }
        }
    }
}

fn detect_curve_preset() -> CurvePreset {
    if let Some(y_blob) = reg_get_binary(HKEY_CURRENT_USER, r"Control Panel\Mouse", "SmoothMouseYCurve") {
        for preset in [
            CurvePreset::RawLinear1to1,
            CurvePreset::PrecisionLowSens,
            CurvePreset::FastFlick,
            CurvePreset::WindowsDefault,
        ] {
            let (_, py) = preset.to_reg_blobs();
            if y_blob.as_slice() == py.as_slice() {
                return preset;
            }
        }
    }
    CurvePreset::WindowsDefault
}

// ---------------------------------------------------------------------------
// Live Win32 Mutators (All Instant + Persistent via SPIF_UPDATEINIFILE | SENDCHANGE)
// ---------------------------------------------------------------------------

pub fn reload_system_cursors() {
    unsafe {
        SystemParametersInfoW(SPI_SETCURSORS, 0, ptr::null_mut(), SPIF_BOTH);
    }
}

pub fn set_cursor_base_size(px: u32) {
    let clamped = px.clamp(16, 256);
    reg_set_dword(HKEY_CURRENT_USER, r"Control Panel\Cursors", "CursorBaseSize", clamped);
    // Sync Windows 11 Accessibility slider index (1..15 = 32..256) when >= 32
    if clamped >= 32 {
        let acc_step = ((clamped - 32) / 16 + 1).clamp(1, 15);
        reg_set_dword(HKEY_CURRENT_USER, r"Software\Microsoft\Accessibility", "CursorSize", acc_step);
    }
    reload_system_cursors();
}

pub fn set_mouse_speed(speed: u32) {
    let s = speed.clamp(1, 20) as usize;
    unsafe {
        SystemParametersInfoW(SPI_SETMOUSESPEED, 0, s as *mut c_void, SPIF_BOTH);
    }
}

pub fn set_mouse_accel(enabled: bool, t1: i32, t2: i32) {
    let mut params = [if enabled { t1.max(0) } else { 0 }, if enabled { t2.max(0) } else { 0 }, if enabled { 1 } else { 0 }];
    unsafe {
        SystemParametersInfoW(SPI_SETMOUSE, 0, params.as_mut_ptr() as *mut c_void, SPIF_BOTH);
    }
}

pub fn apply_curve_preset(preset: CurvePreset) {
    let (bx, by) = preset.to_reg_blobs();
    reg_set_binary(HKEY_CURRENT_USER, r"Control Panel\Mouse", "SmoothMouseXCurve", &bx);
    reg_set_binary(HKEY_CURRENT_USER, r"Control Panel\Mouse", "SmoothMouseYCurve", &by);
    // Re-trigger SPI_SETMOUSE so kernel re-reads mouse parameters where applicable
    let st = CursorState::read_from_system();
    set_mouse_accel(st.enhance_precision, st.mouse_threshold1, st.mouse_threshold2);
}

pub fn set_hover(width: u32, height: u32, time_ms: u32) {
    unsafe {
        SystemParametersInfoW(SPI_SETMOUSEHOVERWIDTH, width.clamp(1, 32), ptr::null_mut(), SPIF_BOTH);
        SystemParametersInfoW(SPI_SETMOUSEHOVERHEIGHT, height.clamp(1, 32), ptr::null_mut(), SPIF_BOTH);
        SystemParametersInfoW(SPI_SETMOUSEHOVERTIME, time_ms.clamp(50, 2000), ptr::null_mut(), SPIF_BOTH);
    }
}

pub fn set_double_click(ms: u32, width: u32, height: u32) {
    unsafe {
        SetDoubleClickTime(ms.clamp(100, 900));
        SystemParametersInfoW(SPI_SETDOUBLECLICKTIME, ms.clamp(100, 900), ptr::null_mut(), SPIF_BOTH);
        SystemParametersInfoW(SPI_SETDOUBLECLKWIDTH, width.clamp(1, 32), ptr::null_mut(), SPIF_BOTH);
        SystemParametersInfoW(SPI_SETDOUBLECLKHEIGHT, height.clamp(1, 32), ptr::null_mut(), SPIF_BOTH);
    }
}

pub fn set_cursor_shadow(enabled: bool) {
    unsafe {
        SystemParametersInfoW(SPI_SETCURSORSHADOW, 0, (enabled as usize) as *mut c_void, SPIF_BOTH);
    }
}

pub fn set_mouse_trails(count: u32) {
    let val = if count < 2 { 0 } else { count.min(15) };
    unsafe {
        SystemParametersInfoW(SPI_SETMOUSETRAILS, val, ptr::null_mut(), SPIF_BOTH);
    }
}

pub fn set_mouse_sonar(enabled: bool) {
    unsafe {
        SystemParametersInfoW(SPI_SETMOUSESONAR, 0, (enabled as usize) as *mut c_void, SPIF_BOTH);
    }
}

pub fn set_mouse_vanish(enabled: bool) {
    unsafe {
        SystemParametersInfoW(SPI_SETMOUSEVANISH, 0, (enabled as usize) as *mut c_void, SPIF_BOTH);
    }
}

pub fn set_snap_to_default(enabled: bool) {
    unsafe {
        SystemParametersInfoW(SPI_SETSNAPTODEFBUTTON, enabled as UINT, ptr::null_mut(), SPIF_BOTH);
    }
}

pub fn set_click_lock(enabled: bool, ms: u32) {
    unsafe {
        SystemParametersInfoW(SPI_SETMOUSECLICKLOCK, 0, (enabled as usize) as *mut c_void, SPIF_BOTH);
        SystemParametersInfoW(SPI_SETMOUSECLICKLOCKTIME, 0, (ms.clamp(200, 2500) as usize) as *mut c_void, SPIF_BOTH);
    }
}

pub fn set_xmouse(tracking: bool, autoraise: bool, delay_ms: u32) {
    unsafe {
        SystemParametersInfoW(SPI_SETACTIVEWINDOWTRACKING, 0, (tracking as usize) as *mut c_void, SPIF_BOTH);
        SystemParametersInfoW(SPI_SETACTIVEWNDTRKZORDER, 0, (autoraise as usize) as *mut c_void, SPIF_BOTH);
        SystemParametersInfoW(SPI_SETACTIVEWNDTRKTIMEOUT, 0, (delay_ms.min(1000) as usize) as *mut c_void, SPIF_BOTH);
    }
}

pub fn set_wheel_scroll(lines: u32, chars: u32) {
    unsafe {
        SystemParametersInfoW(SPI_SETWHEELSCROLLLINES, lines.clamp(1, 20), ptr::null_mut(), SPIF_BOTH);
        SystemParametersInfoW(SPI_SETWHEELSCROLLCHARS, chars.clamp(1, 20), ptr::null_mut(), SPIF_BOTH);
    }
}

pub fn set_touch_viz(contact: bool, gesture: bool) {
    reg_set_dword(HKEY_CURRENT_USER, r"Control Panel\Cursors", "ContactVisualization", if contact { 1 } else { 0 });
    reg_set_dword(HKEY_CURRENT_USER, r"Control Panel\Cursors", "GestureVisualization", if gesture { 31 } else { 0 });
}

pub fn reset_all_tweaks_to_defaults() {
    set_cursor_base_size(32);
    set_mouse_speed(10);
    set_mouse_accel(true, 6, 10);
    apply_curve_preset(CurvePreset::WindowsDefault);
    set_hover(4, 4, 400);
    set_double_click(500, 4, 4);
    set_cursor_shadow(true);
    set_mouse_trails(0);
    set_mouse_sonar(false);
    set_mouse_vanish(true);
    set_snap_to_default(false);
    set_click_lock(false, 1200);
    set_xmouse(false, false, 0);
    set_wheel_scroll(3, 3);
    set_touch_viz(true, true);
}

// ---------------------------------------------------------------------------
// Cursor Schemes, Slots, Folder Pack Import, and Live BGRA Cursor Rendering
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct CursorScheme {
    pub name: String,
    pub is_user: bool,
    pub paths: Vec<String>,
}

pub fn list_cursor_schemes() -> Vec<CursorScheme> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for &(root, sub, is_user) in &[
        (HKEY_CURRENT_USER, r"Control Panel\Cursors\Schemes", true),
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Control Panel\Cursors\Schemes", false),
    ] {
        unsafe {
            let mut hk: HKEY = ptr::null_mut();
            if RegOpenKeyExW(root, wide_z(sub).as_ptr(), 0, KEY_READ, &mut hk) != 0 {
                continue;
            }
            let mut idx: DWORD = 0;
            loop {
                let mut name_buf = vec![0u16; 256];
                let mut name_len: DWORD = name_buf.len() as DWORD;
                let mut ty: DWORD = 0;
                let mut data_buf = vec![0u8; 8192];
                let mut data_len: DWORD = data_buf.len() as DWORD;
                let rc = RegEnumValueW(
                    hk,
                    idx,
                    name_buf.as_mut_ptr(),
                    &mut name_len,
                    ptr::null_mut(),
                    &mut ty,
                    data_buf.as_mut_ptr(),
                    &mut data_len,
                );
                if rc != 0 {
                    break;
                }
                idx += 1;
                if ty == REG_SZ || ty == REG_EXPAND_SZ {
                    let name = from_wide_z(&name_buf[..name_len as usize]);
                    if name.is_empty() || !seen.insert(name.clone()) {
                        continue;
                    }
                    let u16s: Vec<u16> = data_buf[..data_len as usize]
                        .chunks_exact(2)
                        .map(|c| u16::from_le_bytes([c[0], c[1]]))
                        .collect();
                    let raw = from_wide_z(&u16s);
                    let paths: Vec<String> = raw.split(',').take(17).map(|s| s.trim().to_string()).collect();
                    out.push(CursorScheme { name, is_user, paths });
                }
            }
            RegCloseKey(hk);
        }
    }
    out.sort_by(|a, b| b.is_user.cmp(&a.is_user).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    out
}

pub fn get_current_slot_paths() -> Vec<String> {
    CURSOR_ROLES
        .iter()
        .map(|r| reg_get_string(HKEY_CURRENT_USER, r"Control Panel\Cursors", r.reg_name).unwrap_or_default())
        .collect()
}

pub fn set_single_cursor_slot(role_reg_name: &str, file_path: &str) {
    reg_set_string(HKEY_CURRENT_USER, r"Control Panel\Cursors", role_reg_name, file_path, true);
    reload_system_cursors();
}

pub fn apply_scheme(scheme: &CursorScheme) {
    for (i, role) in CURSOR_ROLES.iter().enumerate() {
        let val = scheme.paths.get(i).map(|s| s.as_str()).unwrap_or("");
        reg_set_string(HKEY_CURRENT_USER, r"Control Panel\Cursors", role.reg_name, val, true);
    }
    reg_set_string(HKEY_CURRENT_USER, r"Control Panel\Cursors", "", &scheme.name, false);
    reg_set_dword(HKEY_CURRENT_USER, r"Control Panel\Cursors", "Scheme Source", if scheme.is_user { 1 } else { 2 });
    reload_system_cursors();
}

pub fn restore_windows_default_scheme() {
    for role in CURSOR_ROLES.iter() {
        reg_set_string(HKEY_CURRENT_USER, r"Control Panel\Cursors", role.reg_name, "", true);
    }
    reg_set_string(HKEY_CURRENT_USER, r"Control Panel\Cursors", "", "Windows Default", false);
    reg_set_dword(HKEY_CURRENT_USER, r"Control Panel\Cursors", "Scheme Source", 0);
    reload_system_cursors();
}

/// Auto-match and install a folder containing `.cur` / `.ani` files into `%LOCALAPPDATA%\Cursors\<name>`.
pub fn import_cursor_folder(src_dir: &Path) -> Result<(String, usize), String> {
    let folder_name = src_dir
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("Imported-Pack")
        .to_string();

    let local_app = std::env::var("LOCALAPPDATA").map_err(|_| "LOCALAPPDATA not set".to_string())?;
    let dest_dir = PathBuf::from(local_app).join("Cursors").join(&folder_name);
    fs::create_dir_all(&dest_dir).map_err(|e| e.to_string())?;

    let mut candidates: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(src_dir).map_err(|e| e.to_string())?.flatten() {
        let p = entry.path();
        if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
            let ext_l = ext.to_ascii_lowercase();
            if ext_l == "cur" || ext_l == "ani" {
                candidates.push(p);
            }
        }
    }
    if candidates.is_empty() {
        return Err("No .cur or .ani files found in selected folder.".to_string());
    }

    let mut matched_paths = vec![String::new(); 17];
    let mut matched_count = 0usize;

    for (idx, role) in CURSOR_ROLES.iter().enumerate() {
        let mut found: Option<&PathBuf> = None;
        for tok in role.match_tokens {
            if let Some(c) = candidates.iter().find(|p| {
                p.file_stem()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_ascii_lowercase().contains(tok))
                    .unwrap_or(false)
            }) {
                found = Some(c);
                break;
            }
        }
        if let Some(src_file) = found {
            let fname = src_file.file_name().unwrap();
            let dst_file = dest_dir.join(fname);
            let _ = fs::copy(src_file, &dst_file);
            matched_paths[idx] = dst_file.to_string_lossy().to_string();
            matched_count += 1;
        }
    }

    if matched_count == 0 {
        return Err("Could not match standard cursor filenames in that folder.".to_string());
    }

    let scheme_val = matched_paths.join(",");
    reg_set_string(HKEY_CURRENT_USER, r"Control Panel\Cursors\Schemes", &folder_name, &scheme_val, true);
    let scheme = CursorScheme {
        name: folder_name.clone(),
        is_user: true,
        paths: matched_paths,
    };
    apply_scheme(&scheme);
    Ok((folder_name, matched_count))
}

/// Render an active cursor (by file path or fallback OCR ID) into a premultiplied BGRA buffer
/// over a dual Light|Dark split backdrop so BOTH 1bpp XOR cursors and 32bpp RGBA cursors render cleanly!
pub fn render_cursor_preview_bgra(path_opt: Option<&str>, ocr_id: u32, size: u32, anim_step: u32) -> Vec<u8> {
    let w = size as i32;
    let h = size as i32;
    let mut out = vec![0u8; (size * size * 4) as usize];

    unsafe {
        let screen_dc = GetDC(ptr::null_mut());
        let mem_dc = CreateCompatibleDC(screen_dc);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as DWORD,
                biWidth: w,
                biHeight: -h, // top-down DIB!
                biPlanes: 1,
                biBitCount: 32,
                biCompression: 0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [0],
        };
        let mut bits_ptr: *mut c_void = ptr::null_mut();
        let hbm = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, ptr::null_mut(), 0);
        if !hbm.is_null() && !bits_ptr.is_null() {
            let old = SelectObject(mem_dc, hbm);
            let pixels = std::slice::from_raw_parts_mut(bits_ptr as *mut u8, (size * size * 4) as usize);

            // Paint a clean split Light (#EEF1F6) | Dark (#131620) backdrop so XOR & RGBA both shine!
            for y in 0..size {
                for x in 0..size {
                    let i = ((y * size + x) * 4) as usize;
                    if x < size / 2 {
                        pixels[i] = 246;     // B
                        pixels[i + 1] = 241; // G
                        pixels[i + 2] = 238; // R
                        pixels[i + 3] = 255;
                    } else {
                        pixels[i] = 32;      // B
                        pixels[i + 1] = 22;  // G
                        pixels[i + 2] = 19;  // R
                        pixels[i + 3] = 255;
                    }
                }
            }

            let mut loaded_custom: HICON = ptr::null_mut();
            let hcur = if let Some(raw_p) = path_opt.filter(|s| !s.is_empty()) {
                let exp = expand_env(raw_p);
                let h_img = LoadImageW(ptr::null_mut(), wide_z(&exp).as_ptr(), IMAGE_CURSOR, w, h, LR_LOADFROMFILE);
                if !h_img.is_null() {
                    loaded_custom = h_img;
                    h_img
                } else {
                    LoadCursorW(ptr::null_mut(), ocr_id as usize as *const u16)
                }
            } else {
                LoadCursorW(ptr::null_mut(), ocr_id as usize as *const u16)
            };

            if !hcur.is_null() {
                let pad = (size / 6) as i32;
                let draw_sz = w - pad * 2;
                let ok = DrawIconEx(mem_dc, pad, pad, hcur, draw_sz, draw_sz, anim_step, ptr::null_mut(), DI_NORMAL);
                if ok == 0 && anim_step > 0 {
                    DrawIconEx(mem_dc, pad, pad, hcur, draw_sz, draw_sz, 0, ptr::null_mut(), DI_NORMAL);
                }
            }

            // Force opaque alpha = 255 (GDI DrawIconEx on 1bpp XOR can zero alpha channel!)
            for px in pixels.chunks_exact_mut(4) {
                px[3] = 255;
            }
            out.copy_from_slice(pixels);

            if !loaded_custom.is_null() {
                DestroyCursor(loaded_custom);
            }
            SelectObject(mem_dc, old);
            DeleteObject(hbm);
        }
        DeleteDC(mem_dc);
        ReleaseDC(ptr::null_mut(), screen_dc);
    }

    out
}

/// Render an `.ico` file onto a transparent premultiplied BGRA buffer for the custom TitleBar icon.
pub fn render_ico_transparent_bgra(ico_path: Option<&str>, size: u32) -> Vec<u8> {
    let w = size as i32;
    let h = size as i32;
    let mut out = vec![0u8; (size * size * 4) as usize];
    unsafe {
        let screen_dc = GetDC(ptr::null_mut());
        let mem_dc = CreateCompatibleDC(screen_dc);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as DWORD,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: 0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [0],
        };
        let mut bits_ptr: *mut c_void = ptr::null_mut();
        let hbm = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, ptr::null_mut(), 0);
        if !hbm.is_null() && !bits_ptr.is_null() {
            let old = SelectObject(mem_dc, hbm);
            let pixels = std::slice::from_raw_parts_mut(bits_ptr as *mut u8, (size * size * 4) as usize);
            pixels.fill(0);
            let mut hico = ico_path
                .map(|p| LoadImageW(ptr::null_mut(), wide_z(p).as_ptr(), IMAGE_ICON, w, h, LR_LOADFROMFILE))
                .unwrap_or(ptr::null_mut());
            if hico.is_null() {
                let hmod = GetModuleHandleW(ptr::null());
                hico = LoadImageW(hmod, 1usize as *const u16, IMAGE_ICON, w, h, 0);
            }
            if !hico.is_null() {
                DrawIconEx(mem_dc, 0, 0, hico, w, h, 0, ptr::null_mut(), DI_NORMAL);
                DestroyCursor(hico);
            }
            out.copy_from_slice(pixels);
            SelectObject(mem_dc, old);
            DeleteObject(hbm);
        }
        DeleteDC(mem_dc);
        ReleaseDC(ptr::null_mut(), screen_dc);
    }
    out
}

// ---------------------------------------------------------------------------
// Native Win32 File & Folder Dialogs
// ---------------------------------------------------------------------------

pub fn pick_cursor_file(title: &str) -> Option<PathBuf> {
    let mut file_buf = vec![0u16; 1024];
    let filter: Vec<u16> = "Windows Cursors (*.cur;*.ani)\0*.cur;*.ani\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title_w = wide_z(title);
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as DWORD;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as DWORD;
    ofn.lpstrTitle = title_w.as_ptr();
    ofn.Flags = 0x0008_0000 | 0x0000_1000 | 0x0000_0008; // OFN_EXPLORER | FILEMUSTEXIST | NOCHANGEDIR
    if unsafe { GetOpenFileNameW(&mut ofn) } != 0 {
        let s = from_wide_z(&file_buf);
        if !s.is_empty() {
            return Some(PathBuf::from(s));
        }
    }
    None
}

pub fn pick_save_ani_file(default_name: &str) -> Option<PathBuf> {
    let mut file_buf = vec![0u16; 1024];
    let dn = wide_z(default_name);
    let n = dn.len().min(file_buf.len());
    file_buf[..n].copy_from_slice(&dn[..n]);
    let filter: Vec<u16> = "Animated Cursor (*.ani)\0*.ani\0\0".encode_utf16().collect();
    let title_w = wide_z("Save Speed-Patched .ani Cursor");
    let def_ext = wide_z("ani");
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as DWORD;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as DWORD;
    ofn.lpstrTitle = title_w.as_ptr();
    ofn.lpstrDefExt = def_ext.as_ptr();
    ofn.Flags = 0x0008_0000 | 0x0000_0002 | 0x0000_0008; // EXPLORER | OVERWRITEPROMPT | NOCHANGEDIR
    if unsafe { GetSaveFileNameW(&mut ofn) } != 0 {
        let s = from_wide_z(&file_buf);
        if !s.is_empty() {
            return Some(PathBuf::from(s));
        }
    }
    None
}

pub fn pick_folder(title: &str) -> Option<PathBuf> {
    let mut display = vec![0u16; 512];
    let title_w = wide_z(title);
    let mut bi: BROWSEINFOW = unsafe { std::mem::zeroed() };
    bi.pszDisplayName = display.as_mut_ptr();
    bi.lpszTitle = title_w.as_ptr();
    bi.ulFlags = 0x0000_0040 | 0x0000_0001; // BIF_NEWDIALOGSTYLE | BIF_RETURNONLYFSDIRS
    unsafe {
        let pidl = SHBrowseForFolderW(&mut bi);
        if pidl.is_null() {
            return None;
        }
        let mut path_buf = vec![0u16; 1024];
        let ok = SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr());
        CoTaskMemFree(pidl);
        if ok != 0 {
            let s = from_wide_z(&path_buf);
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
    }
    None
}

pub fn pick_zip_file(title: &str) -> Option<PathBuf> {
    let mut file_buf = vec![0u16; 1024];
    let filter: Vec<u16> = "Cursor Skin Archives (*.zip)\0*.zip\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title_w = wide_z(title);
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as DWORD;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as DWORD;
    ofn.lpstrTitle = title_w.as_ptr();
    ofn.Flags = 0x0008_0000 | 0x0000_1000 | 0x0000_0008;
    if unsafe { GetOpenFileNameW(&mut ofn) } != 0 {
        let s = from_wide_z(&file_buf);
        if !s.is_empty() {
            return Some(PathBuf::from(s));
        }
    }
    None
}

/// Launch Windows native cursor & mouse settings panels cleanly without flashing a console.
pub fn open_windows_cursor_settings(target: &str) -> Result<(), String> {
    let (file, params) = match target {
        "additional" | "pointers" => ("control.exe", Some("main.cpl,,1")),
        "mouse_cpl" => ("control.exe", Some("main.cpl")),
        "win11_pointer" => ("ms-settings:easeofaccess-mousepointer", None),
        "win11_mouse" => ("ms-settings:mousetouchpad", None),
        "cursors_folder" => {
            let local_app = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| r"C:\Windows".into());
            let dir = PathBuf::from(local_app).join("Cursors");
            let _ = fs::create_dir_all(&dir);
            let dir_s = dir.to_string_lossy().into_owned();
            let op = wide_z("open");
            let f = wide_z(&dir_s);
            let rc = unsafe { ShellExecuteW(ptr::null_mut(), op.as_ptr(), f.as_ptr(), ptr::null(), ptr::null(), 1) } as isize;
            return if rc > 32 { Ok(()) } else { Err(format!("ShellExecute failed ({rc})")) };
        }
        other => return Err(format!("Unknown Windows settings target: {other}")),
    };
    let op = wide_z("open");
    let f = wide_z(file);
    let p_vec = params.map(wide_z);
    let p_ptr = p_vec.as_ref().map(|v| v.as_ptr()).unwrap_or(ptr::null());
    let rc = unsafe { ShellExecuteW(ptr::null_mut(), op.as_ptr(), f.as_ptr(), p_ptr, ptr::null(), 1) } as isize;
    if rc > 32 {
        Ok(())
    } else {
        Err(format!("Failed to open Windows settings ({target}, code {rc})"))
    }
}

/// Read Windows 11 system Dark/Light app mode preference (`true` = Dark).
pub fn detect_system_dark_mode() -> bool {
    reg_get_dword(
        HKEY_CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "AppsUseLightTheme",
    )
    .map(|v| v == 0)
    .unwrap_or(true)
}

/// Read user's Windows 11 DWM Accent Color as `#RRGGBB`.
pub fn read_windows_accent_hex() -> String {
    if let Some(abgr) = reg_get_dword(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\DWM", "AccentColor") {
        let r = (abgr & 0xFF) as u8;
        let g = ((abgr >> 8) & 0xFF) as u8;
        let b = ((abgr >> 16) & 0xFF) as u8;
        return format!("#{r:02x}{g:02x}{b:02x}");
    }
    "#0078d4".to_string()
}

/// Register and immediately apply a list of 17 cursor slot paths under `scheme_name`.
pub fn register_and_apply_scheme(scheme_name: &str, matched_paths: Vec<String>) {
    let scheme_val = matched_paths.join(",");
    reg_set_string(HKEY_CURRENT_USER, r"Control Panel\Cursors\Schemes", scheme_name, &scheme_val, true);
    let scheme = CursorScheme {
        name: scheme_name.to_string(),
        is_user: true,
        paths: matched_paths,
    };
    apply_scheme(&scheme);
}

/// Pure-Rust zero-dependency RGBA PNG encoder from a premultiplied/straight BGRA pixel buffer.
pub fn encode_bgra_to_png(bgra: &[u8], w: u32, h: u32) -> Vec<u8> {
    fn crc32(data: &[u8]) -> u32 {
        let mut crc: u32 = 0xFFFF_FFFF;
        for &b in data {
            crc ^= b as u32;
            for _ in 0..8 {
                crc = if (crc & 1) != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
            }
        }
        !crc
    }
    fn push_chunk(out: &mut Vec<u8>, ctype: &[u8; 4], payload: &[u8]) {
        out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        out.extend_from_slice(ctype);
        out.extend_from_slice(payload);
        let mut crc_buf = Vec::with_capacity(4 + payload.len());
        crc_buf.extend_from_slice(ctype);
        crc_buf.extend_from_slice(payload);
        out.extend_from_slice(&crc32(&crc_buf).to_be_bytes());
    }

    let mut raw = Vec::with_capacity((h as usize) * (1 + (w as usize) * 4));
    for y in 0..h as usize {
        raw.push(0); // Filter type 0 (None)
        let row = &bgra[y * (w as usize) * 4..(y + 1) * (w as usize) * 4];
        for px in row.chunks_exact(4) {
            raw.push(px[2]); // R
            raw.push(px[1]); // G
            raw.push(px[0]); // B
            raw.push(px[3]); // A
        }
    }

    let mut enc = ZlibEncoder::new(Vec::new(), Compression::fast());
    let _ = enc.write_all(&raw);
    let idat = enc.finish().unwrap_or_default();

    let mut png = Vec::with_capacity(idat.len() + 64);
    png.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&w.to_be_bytes());
    ihdr[4..8].copy_from_slice(&h.to_be_bytes());
    ihdr[8] = 8; // bit depth
    ihdr[9] = 6; // RGBA
    push_chunk(&mut png, b"IHDR", &ihdr);
    push_chunk(&mut png, b"IDAT", &idat);
    push_chunk(&mut png, b"IEND", &[]);
    png
}
