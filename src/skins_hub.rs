//! Cursor Skins Hub: Local `.zip` Skin Importer & Live GitHub Cross Series Downloader.
//!
//! Uses Windows' built-in `winhttp.dll` (zero OpenSSL/rustls binary bloat, native TLS 1.3 &
//! system proxy support) and pure-Rust `zip` extraction to install cursor packs directly into
//! `%LOCALAPPDATA%\Cursors\` with zero UAC elevation required.

#![allow(non_snake_case)]

use std::collections::BTreeMap;
use std::ffi::c_void;
use std::fs::{self, File};
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::ptr;

use serde::Serialize;
use zip::ZipArchive;

use crate::win32_cursor::{CURSOR_ROLES, register_and_apply_scheme, wide_z};

// ---------------------------------------------------------------------------
// Native WinHTTP FFI (TLS 1.3 + Automatic Proxy + Redirects, 0 KB extra deps)
// ---------------------------------------------------------------------------

type HINTERNET = *mut c_void;
type BOOL = i32;
type DWORD = u32;
type WORD = u16;

const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: DWORD = 4;
const WINHTTP_FLAG_SECURE: DWORD = 0x0080_0000;
const WINHTTP_QUERY_STATUS_CODE: DWORD = 19;
const WINHTTP_QUERY_FLAG_NUMBER: DWORD = 0x2000_0000;
const WINHTTP_OPTION_REDIRECT_POLICY: DWORD = 88;
const WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS: DWORD = 2;

#[link(name = "winhttp")]
unsafe extern "system" {
    fn WinHttpOpen(
        pszAgentW: *const u16,
        dwAccessType: DWORD,
        pszProxyW: *const u16,
        pszProxyBypassW: *const u16,
        dwFlags: DWORD,
    ) -> HINTERNET;
    fn WinHttpConnect(
        hSession: HINTERNET,
        pswzServerName: *const u16,
        nServerPort: WORD,
        dwReserved: DWORD,
    ) -> HINTERNET;
    fn WinHttpOpenRequest(
        hConnect: HINTERNET,
        pwszVerb: *const u16,
        pwszObjectName: *const u16,
        pwszVersion: *const u16,
        pwszReferrer: *const u16,
        ppwszAcceptTypes: *const *const u16,
        dwFlags: DWORD,
    ) -> HINTERNET;
    fn WinHttpSetOption(
        hInternet: HINTERNET,
        dwOption: DWORD,
        lpBuffer: *const c_void,
        dwBufferLength: DWORD,
    ) -> BOOL;
    fn WinHttpSendRequest(
        hRequest: HINTERNET,
        lpszHeaders: *const u16,
        dwHeadersLength: DWORD,
        lpOptional: *const c_void,
        dwOptionalLength: DWORD,
        dwTotalLength: DWORD,
        dwContext: usize,
    ) -> BOOL;
    fn WinHttpReceiveResponse(hRequest: HINTERNET, lpReserved: *mut c_void) -> BOOL;
    fn WinHttpQueryHeaders(
        hRequest: HINTERNET,
        dwInfoLevel: DWORD,
        pwszName: *const u16,
        lpBuffer: *mut c_void,
        lpdwBufferLength: *mut DWORD,
        lpdwIndex: *mut DWORD,
    ) -> BOOL;
    fn WinHttpQueryDataAvailable(hRequest: HINTERNET, lpdwNumberOfBytesAvailable: *mut DWORD) -> BOOL;
    fn WinHttpReadData(
        hRequest: HINTERNET,
        lpBuffer: *mut c_void,
        dwNumberOfBytesToRead: DWORD,
        lpdwNumberOfBytesRead: *mut DWORD,
    ) -> BOOL;
    fn WinHttpCloseHandle(hInternet: HINTERNET) -> BOOL;
}

struct HttpHandle(HINTERNET);
impl Drop for HttpHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }
}

fn parse_https_url(url: &str) -> Result<(String, u16, String, bool), String> {
    let (secure, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (false, r)
    } else {
        return Err(format!("Unsupported URL scheme: {url}"));
    };
    let (host_port, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = match host_port.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse::<u16>().unwrap_or(if secure { 443 } else { 80 })),
        None => (host_port.to_string(), if secure { 443 } else { 80 }),
    };
    Ok((host, port, path.to_string(), secure))
}

pub fn http_get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let (host, port, path, secure) = parse_https_url(url)?;
    unsafe {
        let agent = wide_z("WCH/2.0-Logarithm");
        let session = HttpHandle(WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        ));
        if session.0.is_null() {
            return Err("WinHttpOpen failed".into());
        }
        let policy = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        WinHttpSetOption(
            session.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            (&policy as *const DWORD) as *const c_void,
            std::mem::size_of::<DWORD>() as DWORD,
        );

        let host_w = wide_z(&host);
        let conn = HttpHandle(WinHttpConnect(session.0, host_w.as_ptr(), port, 0));
        if conn.0.is_null() {
            return Err(format!("WinHttpConnect failed for {host}"));
        }

        let verb_w = wide_z("GET");
        let path_w = wide_z(&path);
        let flags = if secure { WINHTTP_FLAG_SECURE } else { 0 };
        let req = HttpHandle(WinHttpOpenRequest(
            conn.0,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            flags,
        ));
        if req.0.is_null() {
            return Err("WinHttpOpenRequest failed".into());
        }

        if WinHttpSendRequest(req.0, ptr::null(), 0, ptr::null(), 0, 0, 0) == 0 {
            return Err(format!("Network error requesting {url}"));
        }
        if WinHttpReceiveResponse(req.0, ptr::null_mut()) == 0 {
            return Err(format!("No response received from {host}"));
        }

        let mut status: DWORD = 0;
        let mut status_len = std::mem::size_of::<DWORD>() as DWORD;
        if WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            (&mut status as *mut DWORD) as *mut c_void,
            &mut status_len,
            ptr::null_mut(),
        ) != 0
            && !(200..300).contains(&status)
        {
            return Err(format!("HTTP {status} downloading {path}"));
        }

        let mut out = Vec::new();
        loop {
            let mut avail: DWORD = 0;
            if WinHttpQueryDataAvailable(req.0, &mut avail) == 0 || avail == 0 {
                break;
            }
            let chunk_len = avail.min(262_144) as usize;
            let start = out.len();
            out.resize(start + chunk_len, 0);
            let mut read_n: DWORD = 0;
            if WinHttpReadData(
                req.0,
                out[start..].as_mut_ptr() as *mut c_void,
                chunk_len as DWORD,
                &mut read_n,
            ) == 0
            {
                return Err("WinHttpReadData failed".into());
            }
            out.truncate(start + read_n as usize);
            if read_n == 0 {
                break;
            }
        }
        Ok(out)
    }
}

// ---------------------------------------------------------------------------
// Cross Series Catalog (All 53 Packs across crossplus, hyphencross, cross-special)
// ---------------------------------------------------------------------------

const CANONICAL_FILES: [&str; 17] = [
    "normal.cur",
    "help.ani",
    "working.ani",
    "busy.ani",
    "precision.cur",
    "text.cur",
    "handwriting.cur",
    "unavailable.cur",
    "vertical.cur",
    "horizontal.cur",
    "diagonal1.cur",
    "diagonal2.cur",
    "move.cur",
    "alternate.cur",
    "link.ani",
    "pin.cur",
    "person.cur",
];

#[derive(Clone, Debug, Serialize)]
pub struct SkinCatalogItem {
    pub id: String,
    pub name: String,
    pub family: String,
    pub repo: String,
    pub repo_path: String,
    pub install_folder: String,
    pub colorway: String,
    pub series: String,
    pub format_tag: String,
    pub description: String,
    pub preview_url: String,
}

pub fn list_cross_series_catalog() -> Vec<SkinCatalogItem> {
    let mut items = Vec::new();

    // 1) dotarma/crossplus (Original Hardware XOR)
    items.push(SkinCatalogItem {
        id: "crossplus-orig-invert".into(),
        name: "Cross+ Invert (Classic)".into(),
        family: "CrossPlus Classic".into(),
        repo: "dotarma/crossplus".into(),
        repo_path: "CrossPlus-Invert".into(),
        install_folder: "CrossPlus-Invert-Classic".into(),
        colorway: "Hardware XOR".into(),
        series: "Standard".into(),
        format_tag: "1bpp XOR · 60 FPS".into(),
        description: "Original ultra-minimal 1bpp monochrome hardware XOR inverted + crosshair.".into(),
        preview_url: "https://raw.githubusercontent.com/dotarma/crossplus/main/previews/preview_1920x1080.png".into(),
    });
    items.push(SkinCatalogItem {
        id: "crossplus-orig-outlined".into(),
        name: "Cross+ Invert Outlined".into(),
        family: "CrossPlus Classic".into(),
        repo: "dotarma/crossplus".into(),
        repo_path: "CrossPlus-Invert-Outlined".into(),
        install_folder: "CrossPlus-Invert-Outlined".into(),
        colorway: "Outlined XOR".into(),
        series: "Standard".into(),
        format_tag: "1bpp XOR + Rim · 60 FPS".into(),
        description: "Hardware XOR inverted + crosshair with crisp 1px black border for 50% gray contrast.".into(),
        preview_url: "https://raw.githubusercontent.com/dotarma/crossplus/main/previews/preview_1920x1080.png".into(),
    });

    // 2) dotarma/hyphencross (Super-HD Obsidian & Frost)
    items.push(SkinCatalogItem {
        id: "hyphencross-obsidian".into(),
        name: "HyphenCross Obsidian".into(),
        family: "HyphenCross".into(),
        repo: "dotarma/hyphencross".into(),
        repo_path: "HyphenCross-Obsidian".into(),
        install_folder: "HyphenCross-Obsidian".into(),
        colorway: "Obsidian".into(),
        series: "Standard".into(),
        format_tag: "Super-HD 256px · 60 FPS".into(),
        description: "Wide horizon cross (-) in satin obsidian with electric cyan optical pinpoint.".into(),
        preview_url: "https://raw.githubusercontent.com/dotarma/hyphencross/main/previews/preview_1920x1080.png".into(),
    });
    items.push(SkinCatalogItem {
        id: "hyphencross-frost".into(),
        name: "HyphenCross Frost".into(),
        family: "HyphenCross".into(),
        repo: "dotarma/hyphencross".into(),
        repo_path: "HyphenCross-Frost".into(),
        install_folder: "HyphenCross-Frost".into(),
        colorway: "Frost".into(),
        series: "Standard".into(),
        format_tag: "Super-HD 256px · 60 FPS".into(),
        description: "Wide horizon cross (-) in pearl frost with sapphire optical pinpoint.".into(),
        preview_url: "https://raw.githubusercontent.com/dotarma/hyphencross/main/previews/preview_1920x1080.png".into(),
    });

    // 3) dotarma/cross-special — CrossPlus-Invert HD
    items.push(SkinCatalogItem {
        id: "special-crossplus-invert-hd".into(),
        name: "CrossPlus Invert HD".into(),
        family: "CrossPlus-Invert HD".into(),
        repo: "dotarma/cross-special".into(),
        repo_path: "CrossPlus-Invert".into(),
        install_folder: "CrossPlus-Invert".into(),
        colorway: "Hardware XOR".into(),
        series: "Standard".into(),
        format_tag: "Super-HD 256px XOR · 60 FPS".into(),
        description: "Analytical SDF 1bpp Hardware XOR Invert up to 256×256 with tapered 60 FPS comet.".into(),
        preview_url: "https://raw.githubusercontent.com/dotarma/cross-special/main/previews/crossplus_invert_1920x1080.png".into(),
    });

    // 4) dotarma/cross-special — 6 Solid Families x 2 Colorways x 4 Series (48 packs!)
    let families = [
        (
            "Crossquare",
            "Crossquare",
            "crossquare",
            "100% razor-sharp 90° square & orthogonal geometry — zero circles or round caps.",
        ),
        (
            "CrossPixel",
            "CrossPixel HD",
            "crosspixel",
            "Artisan 32×32 pixel-art cross scaled Nearest-Neighbor up to 256×256.",
        ),
        (
            "StarCross-Minimalist",
            "StarCross Minimalist",
            "starcross_minimalist",
            "Restrained 4-pointed star (✦) with ultra-clean minimalist utility cursors.",
        ),
        (
            "StarCross",
            "StarCross Special",
            "starcross",
            "Sculpted 4-pointed astroid sparkle star (✦) with orbiting constellation animations.",
        ),
        (
            "CrossPlus",
            "CrossPlus Solid",
            "crossplus",
            "Architectural square cross (+) in pure Solid White or Solid Black SDF.",
        ),
        (
            "HyphenCross",
            "HyphenCross Solid",
            "hyphencross",
            "Aerodynamic horizon cross (-) in pure monochrome Solid White or Solid Black.",
        ),
    ];

    let series_defs = [
        ("Standard", ""),
        ("NoShadows", "NoShadows"),
        ("NoBorders", "NoBorders"),
        ("NoShadows+Borders", "NoShadows+Borders"),
    ];

    for (prefix, family_label, prev_key, desc) in families {
        for (series_label, sub) in series_defs {
            for colorway in ["White", "Black"] {
                let folder = format!("{prefix}-{colorway}");
                let repo_path = if sub.is_empty() {
                    folder.clone()
                } else {
                    format!("{sub}/{folder}")
                };
                let install_folder = if sub.is_empty() {
                    folder.clone()
                } else {
                    format!("{folder}-{sub}")
                };
                let scheme_name = if sub.is_empty() {
                    format!("{} {}", prefix.replace('-', " "), colorway)
                } else {
                    format!("{} {} ({series_label})", prefix.replace('-', " "), colorway)
                };
                let id = format!(
                    "special-{}-{}-{}",
                    prefix.to_ascii_lowercase(),
                    colorway.to_ascii_lowercase(),
                    series_label.to_ascii_lowercase().replace('+', "_")
                );
                let format_tag = if prefix == "CrossPixel" {
                    "HD Pixel Art · 256px · 60 FPS"
                } else if prefix == "Crossquare" {
                    "100% Square SDF · 256px · 60 FPS"
                } else {
                    "Super-HD 256px · 60 FPS"
                };
                items.push(SkinCatalogItem {
                    id,
                    name: scheme_name,
                    family: family_label.into(),
                    repo: "dotarma/cross-special".into(),
                    repo_path,
                    install_folder,
                    colorway: format!("Solid {colorway}"),
                    series: series_label.into(),
                    format_tag: format_tag.into(),
                    description: desc.into(),
                    preview_url: format!(
                        "https://raw.githubusercontent.com/dotarma/cross-special/main/previews/{prev_key}_1920x1080.png"
                    ),
                });
            }
        }
    }

    items
}

/// Download all 17 `.cur`/`.ani` files for a Cross Series pack directly from GitHub Raw CDN,
/// save to `%LOCALAPPDATA%\Cursors\<install_folder>`, register scheme, and apply immediately!
pub fn install_cross_series_pack<F>(pack_id: &str, mut on_progress: F) -> Result<(String, usize), String>
where
    F: FnMut(usize, usize, &str),
{
    let catalog = list_cross_series_catalog();
    let item = catalog
        .into_iter()
        .find(|c| c.id == pack_id)
        .ok_or_else(|| format!("Unknown Cross Series pack id: {pack_id}"))?;

    let local_app = std::env::var("LOCALAPPDATA").map_err(|_| "LOCALAPPDATA not set".to_string())?;
    let dest_dir = PathBuf::from(local_app).join("Cursors").join(&item.install_folder);
    fs::create_dir_all(&dest_dir).map_err(|e| format!("Failed to create target folder: {e}"))?;

    let encoded_path = item.repo_path.replace('+', "%2B").replace(' ', "%20");
    let mut matched_paths = vec![String::new(); 17];
    let mut downloaded = 0usize;

    for (idx, fn_name) in CANONICAL_FILES.iter().enumerate() {
        on_progress(idx + 1, 17, fn_name);
        let url = format!(
            "https://raw.githubusercontent.com/{}/main/{}/{}",
            item.repo, encoded_path, fn_name
        );
        let bytes = http_get_bytes(&url)?;
        let dst = dest_dir.join(fn_name);
        fs::write(&dst, &bytes).map_err(|e| format!("Failed writing {fn_name}: {e}"))?;
        matched_paths[idx] = dst.to_string_lossy().to_string();
        downloaded += 1;
    }

    register_and_apply_scheme(&item.name, matched_paths);
    Ok((item.name, downloaded))
}

// ---------------------------------------------------------------------------
// Local & Remote `.zip` Cursor Skin Importer (Single-Pack or Multi-Pack!)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct ZipPackInfo {
    pub subdir: String,
    pub display_name: String,
    pub cursor_count: usize,
}

fn sanitize_folder_name(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '+' | ' ' | '.') { c } else { '_' })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() { "Imported-Zip-Skin".to_string() } else { trimmed.to_string() }
}

fn scan_zip_packs_from_bytes(bytes: &[u8], fallback_name: &str) -> Result<Vec<ZipPackInfo>, String> {
    let reader = Cursor::new(bytes);
    let mut archive = ZipArchive::new(reader).map_err(|e| format!("Invalid ZIP archive: {e}"))?;

    let mut groups: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..archive.len() {
        let entry = archive.by_index(i).map_err(|e| format!("ZIP read error: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().map_err(|e| format!("ZIP filename error: {e}"))?.replace('\\', "/");
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".cur") || lower.ends_with(".ani") {
            let dir = match name.rfind('/') {
                Some(pos) => name[..pos].to_string(),
                None => String::new(),
            };
            *groups.entry(dir).or_insert(0) += 1;
        }
    }

    if groups.is_empty() {
        return Err("No .cur or .ani cursor files found inside this ZIP archive.".to_string());
    }

    let mut out = Vec::new();
    for (subdir, count) in groups {
        let display_name = if subdir.is_empty() {
            sanitize_folder_name(fallback_name)
        } else {
            let clean = subdir.trim_end_matches('/');
            let tail = clean.rsplit('/').next().unwrap_or(fallback_name);
            // If parent folder is a variant series name (e.g. NoShadows/Crossquare-White), preserve it!
            let parts: Vec<&str> = clean.split('/').collect();
            if parts.len() >= 2 && matches!(parts[parts.len() - 2], "NoShadows" | "NoBorders" | "NoShadows+Borders") {
                format!("{} ({})", tail.replace('-', " "), parts[parts.len() - 2])
            } else {
                sanitize_folder_name(tail)
            }
        };
        out.push(ZipPackInfo {
            subdir,
            display_name,
            cursor_count: count,
        });
    }
    Ok(out)
}

pub fn inspect_local_zip(zip_path: &Path) -> Result<Vec<ZipPackInfo>, String> {
    let bytes = fs::read(zip_path).map_err(|e| format!("Failed reading ZIP file: {e}"))?;
    let stem = zip_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imported-Zip-Skin");
    scan_zip_packs_from_bytes(&bytes, stem)
}

fn install_zip_from_bytes(bytes: &[u8], fallback_name: &str, chosen_subdir: Option<&str>) -> Result<(String, usize), String> {
    let packs = scan_zip_packs_from_bytes(bytes, fallback_name)?;
    let chosen = match chosen_subdir {
        Some(sd) => packs
            .iter()
            .find(|p| p.subdir == sd)
            .cloned()
            .ok_or_else(|| format!("Pack folder '{sd}' not found inside ZIP."))?,
        None => packs
            .iter()
            .max_by_key(|p| p.cursor_count)
            .cloned()
            .unwrap(),
    };

    let install_folder = sanitize_folder_name(&chosen.display_name);
    let local_app = std::env::var("LOCALAPPDATA").map_err(|_| "LOCALAPPDATA not set".to_string())?;
    let dest_dir = PathBuf::from(local_app).join("Cursors").join(&install_folder);
    fs::create_dir_all(&dest_dir).map_err(|e| format!("Failed creating install directory: {e}"))?;

    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("ZIP open error: {e}"))?;
    let mut extracted_files: Vec<PathBuf> = Vec::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| format!("ZIP entry error: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let norm = entry.name().map_err(|e| format!("ZIP filename error: {e}"))?.replace('\\', "/");
        let lower = norm.to_ascii_lowercase();
        if !(lower.ends_with(".cur") || lower.ends_with(".ani")) {
            continue;
        }
        let dir = match norm.rfind('/') {
            Some(pos) => &norm[..pos],
            None => "",
        };
        if dir != chosen.subdir {
            continue;
        }
        let file_name = norm.rsplit('/').next().unwrap_or("");
        if file_name.is_empty() || file_name.contains("..") {
            continue;
        }
        let mut buf = Vec::new();
        entry.read_to_end(&mut buf).map_err(|e| format!("ZIP extract error on {file_name}: {e}"))?;
        let dst = dest_dir.join(file_name);
        fs::write(&dst, &buf).map_err(|e| format!("Failed writing {file_name}: {e}"))?;
        extracted_files.push(dst);
    }

    if extracted_files.is_empty() {
        return Err("No .cur or .ani files were extracted from the selected ZIP pack.".to_string());
    }

    let mut matched_paths = vec![String::new(); 17];
    let mut matched_count = 0usize;

    for (idx, role) in CURSOR_ROLES.iter().enumerate() {
        let mut found: Option<&PathBuf> = None;
        for tok in role.match_tokens {
            if let Some(c) = extracted_files.iter().find(|p| {
                p.file_stem()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_ascii_lowercase().contains(tok))
                    .unwrap_or(false)
            }) {
                found = Some(c);
                break;
            }
        }
        if let Some(f) = found {
            matched_paths[idx] = f.to_string_lossy().to_string();
            matched_count += 1;
        }
    }

    if matched_count == 0 {
        // Fallback: if single .cur/.ani was inside zip, assign it to Arrow!
        if let Some(first) = extracted_files.first() {
            matched_paths[0] = first.to_string_lossy().to_string();
            matched_count = 1;
        }
    }

    register_and_apply_scheme(&chosen.display_name, matched_paths);
    Ok((chosen.display_name, matched_count))
}

pub fn install_local_zip(zip_path: &Path, chosen_subdir: Option<&str>) -> Result<(String, usize), String> {
    let mut f = File::open(zip_path).map_err(|e| format!("Failed opening ZIP: {e}"))?;
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes).map_err(|e| format!("Failed reading ZIP: {e}"))?;
    let stem = zip_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imported-Zip-Skin");
    install_zip_from_bytes(&bytes, stem, chosen_subdir)
}

pub fn install_remote_zip_url(url: &str, chosen_subdir: Option<&str>) -> Result<(String, usize), String> {
    let bytes = http_get_bytes(url)?;
    let fallback = url
        .split('?')
        .next()
        .unwrap_or(url)
        .rsplit('/')
        .next()
        .unwrap_or("Remote-Zip-Skin")
        .trim_end_matches(".zip")
        .trim_end_matches(".ZIP");
    install_zip_from_bytes(&bytes, fallback, chosen_subdir)
}
