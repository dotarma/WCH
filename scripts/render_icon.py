#!/usr/bin/env python3
"""
Generate the Windows 11 Fluent App Icon for WCH (Windows Cursor Helper):
  - assets/icon_512.png (512x512 high-res showcase / README icon)
  - assets/wch.ico      (256, 128, 64, 48, 32, 24, 16 px PNG-in-ICO for exe & AppWindow)
"""

from __future__ import annotations

import io
import math
import struct
from pathlib import Path

import numpy as np
from PIL import Image


def smoothstep(e0: float, e1: float, x: np.ndarray) -> np.ndarray:
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def sd_rbox(x: np.ndarray, y: np.ndarray, cx: float, cy: float, hx: float, hy: float, r: float) -> np.ndarray:
    qx = np.abs(x - cx) - (hx - r)
    qy = np.abs(y - cy) - (hy - r)
    return np.hypot(np.maximum(qx, 0.0), np.maximum(qy, 0.0)) + np.minimum(np.maximum(qx, qy), 0.0) - r


def sd_capsule(x: np.ndarray, y: np.ndarray, x0: float, y0: float, x1: float, y1: float, r: float) -> np.ndarray:
    pax, pay = x - x0, y - y0
    bax, bay = x1 - x0, y1 - y0
    h = np.clip((pax * bax + pay * bay) / max(1e-12, bax * bax + bay * bay), 0.0, 1.0)
    return np.hypot(pax - bax * h, pay - bay * h) - r


def sd_polygon(x: np.ndarray, y: np.ndarray, verts: list[tuple[float, float]]) -> np.ndarray:
    """Exact signed distance field of a simple 2D polygon."""
    n = len(verts)
    d2 = np.full(x.shape, 1e9, dtype=np.float32)
    s = np.ones(x.shape, dtype=np.float32)
    for i in range(n):
        vx, vy = verts[i]
        wx, wy = verts[(i - 1) % n]
        ex, ey = wx - vx, wy - vy
        px, py = x - vx, y - vy
        denom = ex * ex + ey * ey
        t = np.clip((px * ex + py * ey) / max(1e-12, denom), 0.0, 1.0)
        bx = px - ex * t
        by = py - ey * t
        d2 = np.minimum(d2, bx * bx + by * by)

        c1 = y >= vy
        c2 = y < wy
        c3 = ex * py > ey * px
        flip = (c1 & c2 & c3) | ((~c1) & (~c2) & (~c3))
        s = np.where(flip, -s, s)
    return s * np.sqrt(d2)


def alpha_over(dst_rgb: np.ndarray, dst_a: np.ndarray, src_rgb, src_a: np.ndarray):
    sa = np.clip(src_a, 0.0, 1.0)[..., None]
    da = np.clip(dst_a, 0.0, 1.0)[..., None]
    out_a = sa + da * (1.0 - sa)
    s = np.array(src_rgb, dtype=np.float32)[None, None, :] if isinstance(src_rgb, tuple) else src_rgb
    out_pre = s * sa + dst_rgb * da * (1.0 - sa)
    out_rgb = np.where(out_a > 1e-6, out_pre / np.maximum(out_a, 1e-6), 0.0)
    return out_rgb, out_a[..., 0]


def render_wch_icon(size: int) -> Image.Image:
    """Render WCH Fluent squircle icon analytically in normalized [-1, +1] space."""
    p = np.linspace(-1.0 + 1.0 / size, 1.0 - 1.0 / size, size, dtype=np.float32)
    x = p[None, :]
    y = p[:, None]
    aa = 1.6 / size

    rgb = np.zeros((size, size, 3), dtype=np.float32)
    a = np.zeros((size, size), dtype=np.float32)

    # 1) Squircle backdrop with subtle drop shadow
    d_sq_sh = sd_rbox(x, y - 0.04, 0.0, 0.0, 0.86, 0.86, 0.24)
    sh = 0.42 * np.exp(-np.maximum(d_sq_sh, 0.0) ** 2 / (2.0 * 0.06 ** 2))
    rgb, a = alpha_over(rgb, a, (2.0, 6.0, 18.0), sh)

    d_sq = sd_rbox(x, y, 0.0, 0.0, 0.86, 0.86, 0.24)
    sq_cov = smoothstep(aa, -aa, d_sq)

    # Rich Windows 11 midnight sapphire-indigo radial/linear glass gradient
    t_diag = np.clip((x + y + 1.6) / 3.2, 0.0, 1.0)[..., None]
    glow_r = np.hypot(x + 0.35, y + 0.35)
    top_glow = np.exp(-(glow_r ** 2) / (2.0 * 0.58 ** 2))[..., None]
    base_col = (
        np.array((24.0, 38.0, 68.0), dtype=np.float32) * (1.0 - t_diag)
        + np.array((10.0, 14.0, 26.0), dtype=np.float32) * t_diag
        + np.array((22.0, 88.0, 140.0), dtype=np.float32) * top_glow * 0.48
    )
    rgb, a = alpha_over(rgb, a, np.clip(base_col, 0, 255), sq_cov)

    # Subtle iridescent glass rim inside the squircle edge
    rim_band = smoothstep(0.036 + aa, 0.036 - aa, np.abs(d_sq + 0.02)) * sq_cov
    rim_t = np.clip((x - y + 1.4) / 2.8, 0.0, 1.0)[..., None]
    rim_col = (
        np.array((125.0, 211.0, 252.0), dtype=np.float32) * (1.0 - rim_t)
        + np.array((129.0, 140.0, 248.0), dtype=np.float32) * rim_t
    )
    rgb, a = alpha_over(rgb, a, rim_col, rim_band * 0.58)

    # 2) Precision glowing orbital reticle ring + 4 horizon/cross ticks (behind pointer!)
    r_orb = np.hypot(x - 0.04, y - 0.04)
    d_ring = np.abs(r_orb - 0.50) - 0.026
    ang = np.degrees(np.arctan2(x - 0.04, -(y - 0.04))) % 360.0
    # Open comet sweep from 35 deg to 315 deg
    ring_fade = np.clip(1.0 - ((315.0 - ang) % 360.0) / 280.0, 0.0, 1.0)
    ring_vis = smoothstep(aa, -aa, d_ring) * np.where(((315.0 - ang) % 360.0) <= 280.0, 0.25 + 0.75 * ring_fade ** 1.4, 0.14)

    # Soft cyan aura glow around the orbital reticle
    aura = 0.28 * np.exp(-np.maximum(d_ring, 0.0) ** 2 / (2.0 * 0.065 ** 2)) * sq_cov
    rgb, a = alpha_over(rgb, a, (56.0, 189.0, 248.0), aura)
    rgb, a = alpha_over(rgb, a, (125.0, 211.0, 252.0), ring_vis * sq_cov)

    # 4 crisp precision crosshair ticks around the ring
    ticks = np.minimum(
        np.minimum(
            sd_capsule(x, y, -0.62, 0.04, -0.44, 0.04, 0.024),
            sd_capsule(x, y, 0.52, 0.04, 0.70, 0.04, 0.024),
        ),
        np.minimum(
            sd_capsule(x, y, 0.04, -0.62, 0.04, -0.44, 0.024),
            sd_capsule(x, y, 0.04, 0.52, 0.04, 0.70, 0.024),
        ),
    )
    rgb, a = alpha_over(rgb, a, (186.0, 230.0, 253.0), smoothstep(aa, -aa, ticks) * 0.85)

    # 3) Sculpted Windows 11 Fluent Pointer Arrow (crisp porcelain white + cyan inner sheen + shadow)
    # Offset cleanly so tip points top-left (-0.30, -0.36) inside the precision ring!
    arrow_verts = [
        (-0.28, -0.38),  # Sharp apex
        (-0.28,  0.34),  # Left vertical spine
        (-0.08,  0.16),  # Inner notch left
        ( 0.08,  0.46),  # Tail bottom-left
        ( 0.21,  0.40),  # Tail bottom-right
        ( 0.05,  0.11),  # Inner notch right
        ( 0.30,  0.11),  # Right wing tip
    ]
    # Round corners slightly via SDF offset -0.024
    d_arr = sd_polygon(x, y, arrow_verts) - 0.022
    d_arr_sh = sd_polygon(x - 0.03, y - 0.05, arrow_verts) - 0.022
    arr_sh = 0.52 * np.exp(-np.maximum(d_arr_sh, 0.0) ** 2 / (2.0 * 0.045 ** 2)) * sq_cov
    rgb, a = alpha_over(rgb, a, (2.0, 6.0, 18.0), arr_sh)

    # Outer crisp deep rim around arrow
    rgb, a = alpha_over(rgb, a, (10.0, 18.0, 34.0), smoothstep(0.028 + aa, 0.028 - aa, d_arr))

    # Luminous white-to-ice-silver vertical gradient arrow fill
    at = np.clip((y + 0.42) / 0.90, 0.0, 1.0)[..., None]
    arr_col = (
        np.array((255.0, 255.0, 255.0), dtype=np.float32) * (1.0 - at)
        + np.array((214.0, 232.0, 252.0), dtype=np.float32) * at
    )
    rgb, a = alpha_over(rgb, a, arr_col, smoothstep(aa, -aa, d_arr))

    # Pinpoint electric cyan precision dot right at the arrow apex
    d_tip = np.hypot(x + 0.28, y + 0.38) - 0.055
    rgb, a = alpha_over(rgb, a, (56.0, 189.0, 248.0), smoothstep(aa, -aa, d_tip) * 0.92)

    out = np.empty((size, size, 4), dtype=np.uint8)
    out[..., :3] = np.clip(np.round(rgb), 0, 255).astype(np.uint8)
    out[..., 3] = np.clip(np.round(a * 255.0), 0, 255).astype(np.uint8)
    return Image.fromarray(out, mode="RGBA")


def save_ico(images: list[Image.Image], path: Path) -> None:
    blobs = []
    for im in images:
        buf = io.BytesIO()
        im.save(buf, format="PNG", compress_level=9)
        blobs.append((im.size[0], im.size[1], buf.getvalue()))

    out = bytearray(struct.pack("<HHH", 0, 1, len(blobs)))  # type=1 ICON
    off = 6 + 16 * len(blobs)
    for w, h, data in blobs:
        out.extend(struct.pack("<BBBBHHII", w if w < 256 else 0, h if h < 256 else 0, 0, 0, 1, 32, len(data), off))
        off += len(data)
    for _, _, data in blobs:
        out.extend(data)
    path.write_bytes(out)


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    assets = root / "assets"
    assets.mkdir(parents=True, exist_ok=True)

    im512 = render_wch_icon(512)
    im512.save(assets / "icon_512.png", optimize=True)

    ico_sizes = [256, 128, 64, 48, 32, 24, 16]
    ico_imgs = [render_wch_icon(s) for s in ico_sizes]
    save_ico(ico_imgs, assets / "wch.ico")
    print(f"Generated {assets / 'icon_512.png'} and {assets / 'wch.ico'} ({(assets / 'wch.ico').stat().st_size / 1024:.1f} KB)")


if __name__ == "__main__":
    main()
