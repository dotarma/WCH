<p align="right">
  <b>English</b> | <a href="README.vi.md">Tiếng Việt</a>
</p>

<p align="center">
  <img src="assets/icon_512.png" alt="WCH v2.0 Logarithm Fluent App Icon" width="120"/>
</p>

<h1 align="center">WCH v2.0 "Logarithm" — Windows Cursor Helper</h1>

<p align="center">
  Lightweight native <b>Rust + Fluent UI React Components v9</b> desktop toolkit (~1.7 MB standalone <code>.exe</code>) featuring <b>Cursor Skins &amp; Cross Series Hub (.zip &amp; 53 GitHub packs)</b>, <b>Windows Additional Cursor Settings</b>, hidden pointer/X-Mouse tweaks, <code>.cur</code>/<code>.ani</code> inspector &amp; FPS patcher, and <b>built-in 144Hz/240Hz+ CHRD DWM VSync</b>.
</p>

> [!NOTE]
> **What's New in v2.0 "Logarithm"**
> - **Fluent UI React Components v9 UI/UX** powered by a lightweight native Rust (`tao` + `wry` + `window-vibrancy` WebView2) shell with live **Mica / Mica Alt / Acrylic** and **System / Dark / Light** themes.
> - **Cursor Skins & Cross Series Hub**: import any local or HTTPS `.zip` cursor skin (auto-detecting single-pack or multi-pack archives) or 1-click download & apply any of the **53 official Cross Series packs** (`crossplus`, `hyphencross`, `cross-special` + `NoShadows` / `NoBorders` / `NoShadows+Borders`).
> - **Windows Additional Cursor Settings Launcher**: 1-click access to classic `main.cpl` Pointers tab, Windows 11 Pointer & Touch, Windows 11 Mouse Settings, and `%LOCALAPPDATA%\Cursors`.
> - **Brand-new Windows 11 Fluent Icon** honoring codename **Logarithm** + **CHRD (`dotarma/CHRD`) built directly inside WCH**.

---

## Interface Previews

![WCH v2.0 Logarithm Dark Mode](assets/preview_wch.png)

<details>
<summary>Preview Light Mode (Fluent UI v9 adaptive Light Mica)</summary>

![WCH v2.0 Logarithm Light Mode](assets/preview_wch_light.png)

</details>

---

## Features

### 1. Cursor Skins & Cross Series Hub (`.zip` & 53 GitHub Packs)
- **Local & Remote `.zip` Skin Importer** — Pick any `.zip` cursor archive from disk or paste a direct HTTPS `.zip` URL. Single-pack archives install immediately; multi-pack `.zip` archives open a Fluent UI v9 selector dialog. Auto-maps all 17 Windows cursor roles into `%LOCALAPPDATA%\Cursors\` with zero UAC.
- **Official Cross Series Catalog (53 Packs)** — Search and filter by family (`CrossPlus Classic`, `HyphenCross`, `CrossPlus-Invert HD`, `CrossPixel HD`, `Crossquare`, `StarCross Minimalist`, `StarCross Special`, `CrossPlus Solid`) and series (`Standard`, `NoShadows`, `NoBorders`, `NoShadows+Borders`). Downloads only the 17 `.cur`/`.ani` files over native Windows `winhttp.dll` with live progress and applies immediately.

![WCH Cursor Skins & Cross Series Hub](assets/preview_wch_skins.png)

### 2. Pointer & Precision Tweaks + Additional Cursor Settings
- **Exact Pixel Cursor Base Size (`16–256 px`, 1px step)** — Breaks past Windows Settings' 16px jumps (`CursorBaseSize`).
- **Pointer Speed + True 1:1 Gain (`1–20`)** — Displays the exact Win32 multiplier (`0.03125×`–`3.500×`), one-click **Set Raw 1:1**, and authentic 40-byte 16.16 fixed-point `SmoothMouseX/YCurve` presets with a live interactive curve visualizer.
- **Hidden Hover Activation (`SPI_SETMOUSEHOVER*`) & Exact Double-Click (`SetDoubleClickTime` / `SPI_SETDOUBLECLK*`)**.
- **Windows Additional Cursor Settings Launcher** — Open **Additional Cursor Settings (`control.exe main.cpl,,1`)**, **Windows 11 Mouse Pointer & Touch (`ms-settings:easeofaccess-mousepointer`)**, **Windows 11 Mouse Settings**, or `%LOCALAPPDATA%\Cursors` directly from the TitleBar or workspace.

### 3. Effects, Visibility & X-Mouse
- **Extended Pointer Trails (`0`, `2–15`)** — Breaks past `main.cpl`'s 7-trail limit up to Win32's full 15 trails.
- **X-Mouse Focus-Follows-Mouse (`SPI_SETACTIVEWINDOWTRACKING`)** — Hover-to-focus with configurable delay (`0–1000 ms`) and optional **Auto-Raise**.
- **ClickLock Exact Duration (`200–2500 ms`)**, **Horizontal Wheel Tilt (`SPI_SETWHEELSCROLLCHARS`)**, **Cursor Shadow**, **Ctrl Sonar Ping**, **Hide While Typing**, **Snap-To Default Button**, and **Touch/Pen Visualization**.

### 4. Schemes & Live 17-Slot Manager
- Instant switching across all HKCU & HKLM schemes, zero-UAC folder or `.zip` import, and live `Light | Dark` split preview with per-slot replacement and reset.

### 5. `.cur` / `.ani` Binary Inspector & FPS Speed Patcher
- Decode embedded DPI sizes (`32–256 px`), hotspots `(x, y)`, binary encoding (`1bpp Hardware XOR`, `32-bit RGBA PNG`, `32-bit BGRA DIB`), frame counts, `JifRate`, and real FPS, plus non-destructive `.ani` FPS patching up to `60 FPS` (`JifRate = 1`).

### 6. Built-in CHRD — 144Hz / 240Hz+ DWM VSync Cursor Engine
- **[CHRD (`dotarma/CHRD`)](https://github.com/dotarma/CHRD) is built right into WCH** — bypasses Windows' native `.ani` `60 FPS` ceiling by pre-baking 1bpp monochrome hardware-XOR `HCURSOR` handles (`CreateCursor`) locked directly to **`DwmFlush()`** VBlank (`144Hz`, `240Hz`, `360Hz+`).
- **Smart Daemon Mode** makes **0 cursor updates** during normal movement, supports hot-swappable Mode / Speed Tier (`Native VSync` / `60 FPS` / `20 FPS`) / Size / `Pure` vs `Outlined` XOR, includes a safe Self-Test, and guarantees `SPI_SETCURSORS` restoration on Stop or window close.

![WCH Built-in CHRD 144Hz+ VSync Tab](assets/preview_wch_chrd.png)

---

## Download & Requirements

- **Pre-built Portable `.exe` / `.zip`**: grab the latest **`v2.0.0 "Logarithm"`** build on [GitHub Releases](https://github.com/dotarma/WCH/releases).
- **Runtime**: Windows 11 (or Windows 10 1809+) x64 with **Microsoft Edge WebView2 Runtime** (pre-installed on Windows 11).

## Building from Source

Requires **Node.js 20+** and **Rust 1.88+** (MSVC toolchain):

```powershell
# 1. Build embedded Fluent UI React v9 single-file bundle
npm --prefix ui install
npm --prefix ui run build

# 2. Build standalone native Rust executable (~1.7 MB)
cargo build --release
.\target\release\wch.exe
```

Safe CLI diagnostics (never alters your active cursor settings):
```powershell
.\target\release\wch.exe --smoke-test
.\target\release\wch.exe --chrd-self-test
.\target\release\wch.exe --dark --page skins
.\target\release\wch.exe --light --page chrd
```

---

## Cross Series Cursor Ecosystem

- **[dotarma/cross-special](https://github.com/dotarma/cross-special)** — 49 Super-HD packs (`CrossPlus-Invert HD`, `CrossPixel HD`, `Crossquare`, `StarCross Minimalist`, `StarCross`, `CrossPlus`, `HyphenCross` + `NoShadows` / `NoBorders` / `NoShadows+Borders`)
- **[dotarma/crossplus](https://github.com/dotarma/crossplus)** — Original 1bpp hardware XOR inverted `+` cursor pack
- **[dotarma/hyphencross](https://github.com/dotarma/hyphencross)** — Super-HD satin Obsidian & Frost `HyphenCross (-)`
- **[dotarma/CHRD](https://github.com/dotarma/CHRD)** — Standalone CLI version of the 144Hz/240Hz+ DWM VSync daemon (now built into WCH!)

## License

Licensed under the **MIT License** — see [LICENSE.md](LICENSE.md) ([Bản dịch Tiếng Việt](LICENSE.vi.md)).
