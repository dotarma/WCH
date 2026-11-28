#!/usr/bin/env python3
"""
Generate the new Windows 11 Fluent Design App Icon for WCH v2.0 "Logarithm":
  - Layered Microsoft Fluent glass/acrylic plates (azure/cobalt/teal depth)
  - Glowing logarithmic transfer curve accent honoring codename "Logarithm"
  - Sculpted 3D pearlescent Windows 11 Fluent cursor pointer with elevation shadow
Outputs:
  - assets/icon_512.png (512x512 showcase icon)
  - assets/wch.ico      (256, 128, 64, 48, 32, 24, 16 px PNG-in-ICO)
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


def rot_xy(x: np.ndarray, y: np.ndarray, cx: float, cy: float, deg: float) -> tuple[np.ndarray, np.ndarray]:
    rad = math.radians(deg)
    c, s = math.cos(rad), math.sin(rad)
    dx, dy = x - cx, y - cy
    return dx * c + dy * s, -dx * s + dy * c


def alpha_over(dst_rgb: np.ndarray, dst_a: np.ndarray, src_rgb, src_a: np.ndarray):
    sa = np.clip(src_a, 0.0, 1.0)[..., None]
    da = np.clip(dst_a, 0.0, 1.0)[..., None]
    out_a = sa + da * (1.0 - sa)
    s = np.array(src_rgb, dtype=np.float32)[None, None, :] if isinstance(src_rgb, tuple) else src_rgb
    out_pre = s * sa + dst_rgb * da * (1.0 - sa)
    out_rgb = np.where(out_a > 1e-6, out_pre / np.maximum(out_a, 1e-6), 0.0)
    return out_rgb, out_a[..., 0]


def render_wch_fluent_v2(size: int) -> Image.Image:
    """
    Windows 11 Fluent Design multi-layer icon for WCH v2.0 "Logarithm":
      Layer 1: Tilted cobalt-sapphire rear Fluent tile with ambient elevation shadow
      Layer 2: Front frosted azure-glass squircle tile with specular top-left bevel
      Layer 3: Luminous logarithmic precision transfer curve y = ln(1 + k*x) + node beads
      Layer 4: Sculpted 3D pearlescent Fluent pointer arrow with soft bevel & cyan tip ring
    """
    p = np.linspace(-1.0 + 1.0 / size, 1.0 - 1.0 / size, size, dtype=np.float32)
    x = p[None, :]
    y = p[:, None]
    aa = 1.6 / size

    rgb = np.zeros((size, size, 3), dtype=np.float32)
    a = np.zeros((size, size), dtype=np.float32)

    # ---- LAYER 1: Rear Tilted Fluent Cobalt-Indigo Accent Tile (gives authentic Win11 depth!) ----
    bx, by = rot_xy(x, y, 0.05, 0.02, -8.5)
    d_back_sh = sd_rbox(bx, by - 0.05, 0.0, 0.0, 0.72, 0.72, 0.21)
    sh_back = 0.28 * np.exp(-np.maximum(d_back_sh, 0.0) ** 2 / (2.0 * 0.065 ** 2))
    rgb, a = alpha_over(rgb, a, (6.0, 16.0, 48.0), sh_back)

    d_back = sd_rbox(bx, by, 0.0, 0.0, 0.72, 0.72, 0.21)
    back_cov = smoothstep(aa, -aa, d_back)
    t_b = np.clip((x + y + 1.4) / 2.8, 0.0, 1.0)[..., None]
    back_col = (
        np.array((28.0, 114.0, 232.0), dtype=np.float32) * (1.0 - t_b)
        + np.array((16.0, 56.0, 148.0), dtype=np.float32) * t_b
    )
    rgb, a = alpha_over(rgb, a, back_col, back_cov)

    # Subtle top-edge highlight on rear plate
    back_rim = smoothstep(0.022 + aa, 0.022 - aa, np.abs(d_back + 0.012)) * back_cov
    rgb, a = alpha_over(rgb, a, (147.0, 213.0, 255.0), back_rim * 0.45)

    # ---- LAYER 2: Main Front Windows 11 Fluent Frosted Azure Glass Squircle ----
    d_fr_sh = sd_rbox(x - 0.01, y - 0.06, -0.02, 0.02, 0.74, 0.74, 0.22)
    sh_fr = 0.38 * np.exp(-np.maximum(d_fr_sh, 0.0) ** 2 / (2.0 * 0.06 ** 2))
    rgb, a = alpha_over(rgb, a, (4.0, 14.0, 38.0), sh_fr)

    d_fr = sd_rbox(x, y, -0.02, 0.02, 0.74, 0.74, 0.22)
    fr_cov = smoothstep(aa, -aa, d_fr)

    # Signature Microsoft Fluent sky-to-ocean-blue luminous glass gradient
    t_f = np.clip((x * 0.65 + y * 0.85 + 1.15) / 2.3, 0.0, 1.0)[..., None]
    spec_r = np.hypot(x + 0.42, y + 0.48)
    spec_glow = np.exp(-(spec_r ** 2) / (2.0 * 0.56 ** 2))[..., None]
    teal_r = np.hypot(x - 0.52, y - 0.46)
    teal_glow = np.exp(-(teal_r ** 2) / (2.0 * 0.52 ** 2))[..., None]

    fr_col = (
        np.array((40.0, 174.0, 250.0), dtype=np.float32) * (1.0 - t_f)
        + np.array((0.0, 92.0, 198.0), dtype=np.float32) * t_f
        + np.array((96.0, 224.0, 255.0), dtype=np.float32) * spec_glow * 0.42
        + np.array((20.0, 216.0, 208.0), dtype=np.float32) * teal_glow * 0.34
    )
    rgb, a = alpha_over(rgb, a, np.clip(fr_col, 0, 255), fr_cov)

    # Frosted inner acrylic glass panel inset (gives crisp Fluent elevation layering!)
    d_inner = sd_rbox(x, y, -0.02, 0.02, 0.64, 0.64, 0.16)
    inner_cov = smoothstep(aa, -aa, d_inner) * fr_cov
    rgb, a = alpha_over(rgb, a, (255.0, 255.0, 255.0), inner_cov * 0.11)

    # Top-left bright specular glass edge + bottom-right soft inner rim
    rim_fr = smoothstep(0.024 + aa, 0.024 - aa, np.abs(d_fr + 0.012)) * fr_cov
    rim_light = np.clip((-x - y + 1.2) / 2.2, 0.20, 1.0)
    rgb, a = alpha_over(rgb, a, (230.0, 248.0, 255.0), rim_fr * rim_light * 0.72)

    # Subtle minimal precision grid ticks inside the glass panel
    gx = np.minimum(np.abs(x + 0.28), np.minimum(np.abs(x + 0.02), np.abs(x - 0.24)))
    gy = np.minimum(np.abs(y + 0.24), np.minimum(np.abs(y - 0.02), np.abs(y - 0.28)))
    grid_line = smoothstep(0.008 + aa, 0.008 - aa, np.minimum(gx, gy)) * inner_cov * 0.16
    rgb, a = alpha_over(rgb, a, (220.0, 246.0, 255.0), grid_line)

    # ---- LAYER 3: Luminous Logarithmic Curve ("Logarithm" signature transfer curve!) ----
    # Sample smooth curve y = 0.44 - 0.86 * ln(1 + 5.5*u) / ln(6.5) across x in [-0.52, +0.48]
    n_seg = 28
    u_pts = np.linspace(0.0, 1.0, n_seg + 1)
    log_norm = math.log(1.0 + 5.5)
    pts = [
        (-0.52 + u * 1.00, 0.46 - 0.88 * (math.log(1.0 + 5.5 * u) / log_norm))
        for u in u_pts
    ]
    d_curve = np.full(x.shape, 1e9, dtype=np.float32)
    for i in range(n_seg):
        x0, y0 = pts[i]
        x1, y1 = pts[i + 1]
        d_curve = np.minimum(d_curve, sd_capsule(x, y, x0, y0, x1, y1, 0.032))

    # Soft cyan-mint luminous halo + crisp white-ice core along the log curve
    curve_halo = 0.45 * np.exp(-np.maximum(d_curve, 0.0) ** 2 / (2.0 * 0.055 ** 2)) * fr_cov
    rgb, a = alpha_over(rgb, a, (110.0, 245.0, 255.0), curve_halo)
    rgb, a = alpha_over(rgb, a, (204.0, 251.0, 255.0), smoothstep(aa, -aa, d_curve) * fr_cov * 0.92)

    # Glowing logarithmic anchor bead at upper-right end of curve
    ex, ey = pts[-1]
    d_end = np.hypot(x - ex, y - ey) - 0.072
    rgb, a = alpha_over(rgb, a, (100.0, 240.0, 255.0), 0.48 * np.exp(-np.maximum(d_end, 0.0) ** 2 / (2.0 * 0.06 ** 2)) * fr_cov)
    rgb, a = alpha_over(rgb, a, (255.0, 255.0, 255.0), smoothstep(aa, -aa, d_end) * fr_cov)

    # ---- LAYER 4: Sculpted 3D Pearlescent Windows 11 Fluent Cursor Pointer ----
    arrow_verts = [
        (-0.26, -0.36),  # Crisp apex
        (-0.26,  0.34),  # Left spine
        (-0.07,  0.17),  # Inner left notch
        ( 0.09,  0.47),  # Tail bottom-left
        ( 0.22,  0.41),  # Tail bottom-right
        ( 0.06,  0.12),  # Inner right notch
        ( 0.31,  0.12),  # Right wing tip
    ]
    d_arr = sd_polygon(x, y, arrow_verts) - 0.026
    d_arr_sh = sd_polygon(x - 0.035, y - 0.065, arrow_verts) - 0.026
    arr_sh = 0.46 * np.exp(-np.maximum(d_arr_sh, 0.0) ** 2 / (2.0 * 0.055 ** 2)) * fr_cov
    rgb, a = alpha_over(rgb, a, (4.0, 22.0, 68.0), arr_sh)

    # Subtle sapphire depth rim + bright pearlescent Fluent white fill
    rgb, a = alpha_over(rgb, a, (16.0, 58.0, 128.0), smoothstep(0.022 + aa, 0.022 - aa, d_arr) * 0.68)
    at = np.clip((y + 0.38) / 0.88, 0.0, 1.0)[..., None]
    ax_s = np.clip((x + 0.30) / 0.65, 0.0, 1.0)[..., None]
    arr_col = (
        np.array((255.0, 255.0, 255.0), dtype=np.float32) * (1.0 - at * 0.55)
        + np.array((214.0, 236.0, 255.0), dtype=np.float32) * (at * 0.55)
        - np.array((14.0, 8.0, 0.0), dtype=np.float32) * ax_s * 0.45
    )
    arr_cov = smoothstep(aa, -aa, d_arr)
    rgb, a = alpha_over(rgb, a, np.clip(arr_col, 0, 255), arr_cov)

    # Crisp Fluent precision highlight ring right around the pointer apex!
    d_apex_ring = np.abs(np.hypot(x + 0.26, y + 0.36) - 0.105) - 0.018
    rgb, a = alpha_over(rgb, a, (255.0, 255.0, 255.0), smoothstep(aa, -aa, d_apex_ring) * fr_cov * 0.78)
    d_apex_dot = np.hypot(x + 0.26, y + 0.36) - 0.042
    rgb, a = alpha_over(rgb, a, (56.0, 189.0, 248.0), smoothstep(aa, -aa, d_apex_dot))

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

    out = bytearray(struct.pack("<HHH", 0, 1, len(blobs)))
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

    im512 = render_wch_fluent_v2(512)
    im512.save(assets / "icon_512.png", optimize=True)

    ico_sizes = [256, 128, 64, 48, 32, 24, 16]
    ico_imgs = [render_wch_fluent_v2(s) for s in ico_sizes]
    save_ico(ico_imgs, assets / "wch.ico")
    print(f"Generated WCH v2.0 Fluent icon -> {assets / 'icon_512.png'} & {assets / 'wch.ico'} ({(assets / 'wch.ico').stat().st_size / 1024:.1f} KB)")


if __name__ == "__main__":
    main()
