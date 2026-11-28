//! Binary `.cur` and `.ani` Inspector & `.ani` JifRate (FPS) Patcher.

use std::fs;
use std::path::Path;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct CurEntryInfo {
    pub width: u32,
    pub height: u32,
    pub hot_x: u16,
    pub hot_y: u16,
    pub format_desc: String,
    pub bytes: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct CursorInspection {
    pub file_name: String,
    pub file_size: usize,
    pub is_ani: bool,
    pub title: String,
    pub author: String,
    pub frame_count: u32,
    pub step_count: u32,
    pub jif_rate: u32,
    pub fps: f64,
    pub cycle_ms: f64,
    pub entries: Vec<CurEntryInfo>,
}

fn u16_le(d: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([d[off], d[off + 1]])
}

fn u32_le(d: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([d[off], d[off + 1], d[off + 2], d[off + 3]])
}

fn parse_cur_entries(data: &[u8]) -> Vec<CurEntryInfo> {
    let mut out = Vec::new();
    if data.len() < 6 {
        return out;
    }
    let count = u16_le(data, 4) as usize;
    for i in 0..count {
        let e = 6 + i * 16;
        if e + 16 > data.len() {
            break;
        }
        let w = if data[e] == 0 { 256 } else { data[e] as u32 };
        let h = if data[e + 1] == 0 { 256 } else { data[e + 1] as u32 };
        let hot_x = u16_le(data, e + 4);
        let hot_y = u16_le(data, e + 6);
        let bytes = u32_le(data, e + 8);
        let off = u32_le(data, e + 12) as usize;
        let format_desc = if off + 4 <= data.len() && &data[off..off + 4] == b"\x89PNG" {
            "32-bit RGBA (PNG)".to_string()
        } else if off + 16 <= data.len() {
            let bpp = u16_le(data, off + 14);
            match bpp {
                1 => "1bpp Monochrome Hardware XOR".to_string(),
                32 => "32-bit BGRA DIB".to_string(),
                other => format!("{other}bpp DIB"),
            }
        } else {
            "Unknown".to_string()
        };
        out.push(CurEntryInfo { width: w, height: h, hot_x, hot_y, format_desc, bytes });
    }
    out
}

pub fn inspect_cursor_file(path: &Path) -> Result<CursorInspection, String> {
    let data = fs::read(path).map_err(|e| format!("Failed to read file: {e}"))?;
    let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("cursor").to_string();

    if data.len() >= 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"ACON" {
        let mut pos = 12usize;
        let mut frame_count = 0u32;
        let mut step_count = 0u32;
        let mut jif_rate = 1u32;
        let mut title = String::new();
        let mut author = String::new();
        let mut entries = Vec::new();

        while pos + 8 <= data.len() {
            let cid = &data[pos..pos + 4];
            let csz = u32_le(&data, pos + 4) as usize;
            let body_start = pos + 8;
            let body_end = (body_start + csz).min(data.len());

            if cid == b"anih" && body_end - body_start >= 36 {
                frame_count = u32_le(&data, body_start + 4);
                step_count = u32_le(&data, body_start + 8);
                jif_rate = u32_le(&data, body_start + 28).max(1);
            } else if cid == b"LIST" && body_end - body_start >= 4 {
                let ltype = &data[body_start..body_start + 4];
                let mut sp = body_start + 4;
                while sp + 8 <= body_end {
                    let scid = &data[sp..sp + 4];
                    let scsz = u32_le(&data, sp + 4) as usize;
                    let sb0 = sp + 8;
                    let sb1 = (sb0 + scsz).min(body_end);
                    if ltype == b"INFO" {
                        let txt = String::from_utf8_lossy(&data[sb0..sb1]).trim_end_matches('\0').to_string();
                        if scid == b"INAM" {
                            title = txt;
                        } else if scid == b"IART" {
                            author = txt;
                        }
                    } else if ltype == b"fram" && scid == b"icon" && entries.is_empty() {
                        entries = parse_cur_entries(&data[sb0..sb1]);
                    }
                    sp = sb0 + scsz + (scsz & 1);
                }
            }
            pos = body_start + csz + (csz & 1);
        }

        let fps = 60.0 / (jif_rate.max(1) as f64);
        let steps = if step_count > 0 { step_count } else { frame_count.max(1) };
        let cycle_ms = (steps as f64) * (jif_rate as f64) * (1000.0 / 60.0);

        Ok(CursorInspection {
            file_name,
            file_size: data.len(),
            is_ani: true,
            title,
            author,
            frame_count,
            step_count: steps,
            jif_rate,
            fps,
            cycle_ms,
            entries,
        })
    } else if data.len() >= 6 && u16_le(&data, 2) == 2 {
        let entries = parse_cur_entries(&data);
        Ok(CursorInspection {
            file_name,
            file_size: data.len(),
            is_ani: false,
            title: String::new(),
            author: String::new(),
            frame_count: 1,
            step_count: 1,
            jif_rate: 0,
            fps: 0.0,
            cycle_ms: 0.0,
            entries,
        })
    } else {
        Err("Not a valid Windows .cur or .ani file.".to_string())
    }
}

/// Non-destructively patch an `.ani` file's JifRate (1 = 60 FPS max, 2 = 30 FPS, 3 = 20 FPS, etc.)
pub fn patch_ani_jif_rate(src: &Path, dst: &Path, new_jif: u32) -> Result<(), String> {
    if new_jif == 0 {
        return Err("Windows requires JifRate >= 1 (max native .ani speed is 60 FPS).".to_string());
    }
    let mut data = fs::read(src).map_err(|e| e.to_string())?;
    if data.len() < 12 || &data[0..4] != b"RIFF" || &data[8..12] != b"ACON" {
        return Err("Source file is not a valid RIFF ACON .ani cursor.".to_string());
    }

    let mut pos = 12usize;
    let mut patched = false;
    while pos + 8 <= data.len() {
        let cid = [data[pos], data[pos + 1], data[pos + 2], data[pos + 3]];
        let csz = u32_le(&data, pos + 4) as usize;
        let b0 = pos + 8;
        let b1 = (b0 + csz).min(data.len());
        if &cid == b"anih" && b1 - b0 >= 36 {
            data[b0 + 28..b0 + 32].copy_from_slice(&new_jif.to_le_bytes());
            patched = true;
        } else if &cid == b"rate" {
            let mut r = b0;
            while r + 4 <= b1 {
                data[r..r + 4].copy_from_slice(&new_jif.to_le_bytes());
                r += 4;
            }
        }
        pos = b0 + csz + (csz & 1);
    }
    if !patched {
        return Err("Could not locate 'anih' header chunk inside .ani file.".to_string());
    }
    fs::write(dst, &data).map_err(|e| e.to_string())
}
