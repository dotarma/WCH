<p align="right">
  <b>English</b> | <a href="README.vi.md">Tiếng Việt</a>
</p>

<p align="center">
  <img src="assets/icon_512.png" alt="WCH App Icon" width="112"/>
</p>

<h1 align="center">WCH — Windows Cursor Helper</h1>

<p align="center">
  Lightweight native <b>WinUI 3 (<code>winui3-rs</code> / Rust)</b> desktop utility unlocking hidden Windows pointer, cursor, X-Mouse, scheme, <code>.cur</code>/<code>.ani</code> tuning, and <b>built-in 144Hz/240Hz+ CHRD DWM VSync cursor animation</b> — all in one ~500 KB standalone <code>.exe</code>.
</p>

> [!NOTE]
> **CHRD is now built directly into WCH!**
> **[CHRD — Cursor High-Refresh Daemon (`dotarma/CHRD`)](https://github.com/dotarma/CHRD)** has been integrated directly into WCH as the **CHRD 144Hz+ VSync** tab — no separate CLI daemon needed. Start/stop 144Hz/240Hz/360Hz hardware-XOR cursor animations, live-compare speeds (`Native VSync` vs `60 FPS` vs `20 FPS`), switch Pure/Outlined XOR, and run safe self-tests right inside WCH.

---

## Why WCH?

Built directly on **Rust + [`winio-winui3`](https://github.com/compio-rs/winui3-rs)** (no Electron, no WebView2, no .NET CLR), **WCH** follows **Windows App SDK 1.8+ Fluent Design** standards in a lightweight standalone `.exe` (~500 KB):

- **Live SystemBackdrop Switcher**: cycle **Mica Base**, **Mica Alt**, and **Desktop Acrylic** right from the custom Windows 11 TitleBar (`MicaController::IsSupported()` fallback aware).
- **Adaptive Light / Dark / System Theming**: semantic `ThemeDictionaries`, native Windows 11 accent harmonization (`AccentFillColorDefaultBrush` / `AccentTextFillColorPrimaryBrush`), live `RequestedTheme` switching, automatic OS `ActualThemeChanged` tracking, and `AppWindowTitleBar` caption color sync.
- **GPU-Accelerated Fluent Motion & Elevation**: Composition implicit transitions (`Vector3Transition`, `ScalarTransition`, `BrushTransition`), staggered `EntranceThemeTransition` + `RepositionThemeTransition` per page, hover scale micro-animations, spinning reload glyph, and `ThemeShadow`-elevated toast notifications.
- **Accessible & Leak-Free**: `AutomationProperties.Name` across interactive controls, informative Win32 `SPI_*` / Registry `ToolTipService.ToolTip` hints, and deterministic `Window::Closed` timer/event-revoker cleanup.

![WCH Dark Mode Screenshot](assets/preview_wch.png)

<details>
<summary>Preview Light Mode (adaptive <code>ThemeDictionaries</code> + <code>TitleBarTheme::Light</code>)</summary>

![WCH Light Mode Screenshot](assets/preview_wch_light.png)

</details>

---

## Features Windows Settings Hides or Restricts

### 1. Pointer & Precision Tweaks
- **Exact Pixel Cursor Base Size (`16–256 px`, 1px step)** — Windows Settings restricts you to coarse 16px jumps starting at 32px. WCH writes `CursorBaseSize` directly so you can dial in `24px`, `36px`, `40px`, `48px`, `64px`, etc.
- **Pointer Speed + True 1:1 Gain Readout (`1–20`)** — Shows the exact Win32 sensitivity multiplier (`0.03125×` to `3.500×`), clearly marking `10/20 = 1.000×` zero-skip raw movement + one-click **Set Raw 1:1**.
- **SmoothMouse Acceleration Curves (`SmoothMouseXCurve` / `SmoothMouseYCurve`)** — Apply authentic 40-byte 16.16 fixed-point curves (`Windows Default`, `MarkC-Style Linear 1:1`, `Precision Low-Sens`, `Fast Flick`) with an **animated real-time X → Y curve graph**.
- **Hidden Hover Activation (`SPI_SETMOUSEHOVERWIDTH/HEIGHT/TIME`)** — Tune tooltip & taskbar hover delay (`50–1500 ms`, default `400 ms`) and tolerance box (`1–32 px`) — completely hidden from Windows Settings.
- **Exact Double-Click Milliseconds & Drift Box (`100–900 ms`, `1–32 px`)** — Configure exact double-click time and max pixel drift box (`SPI_SETDOUBLECLKWIDTH/HEIGHT`).

### 2. Effects, Visibility & X-Mouse
- **Extended Pointer Trails (`0`, `2–15`)** — Breaks past the `main.cpl` 7-trail UI cap up to Win32's full 15 trails.
- **X-Mouse Focus-Follows-Mouse (`SPI_SETACTIVEWINDOWTRACKING`)** — Enable Linux/tiling-WM style hover-to-focus with configurable activation delay (`0–1000 ms`) and optional **Auto-Raise (`SPI_SETACTIVEWNDTRKZORDER`)**.
- **ClickLock Exact Duration (`200–2500 ms`)**, **Horizontal Wheel Tilt Chars (`SPI_SETWHEELSCROLLCHARS`)**, **Cursor Shadow**, **Ctrl Sonar Ping**, **Hide While Typing**, **Snap-To Default Button**, and **Touch/Pen Contact & Gesture Visualization**.

### 3. Schemes & Live 17-Slot Manager
- **Instant Scheme Switcher** across all HKCU & HKLM Windows cursor schemes.
- **Zero-UAC Folder Pack Importer** — Select any folder containing `.cur`/`.ani` files and WCH auto-maps all 17 roles, installs to `%LOCALAPPDATA%\Cursors\`, registers the scheme, and applies immediately.
- **Live 17-Slot Preview & Individual Replacement** — Renders your actual active Windows cursors (including animating `.ani` frames and 1bpp XOR inversion on a Light | Dark split canvas).

### 4. `.cur` / `.ani` Binary Inspector & FPS Speed Patcher
- Inspect any `.cur` or `.ani` file: embedded DPI sizes (`32–256 px`), exact hotspots `(x, y)`, binary encoding (`1bpp Hardware XOR`, `32-bit RGBA PNG`, `32-bit BGRA DIB`), frame count, `JifRate`, and real FPS.
- **Non-Destructive `.ani` FPS Patcher** — Boost any sluggish `20 FPS` (`JifRate = 3`) `.ani` cursor up to native max **`60 FPS` (`JifRate = 1`)** or slow it down in one click.

### 5. Built-in CHRD — 144Hz / 240Hz+ DWM VSync Cursor Engine
- **[CHRD (`dotarma/CHRD`)](https://github.com/dotarma/CHRD) is now integrated directly inside WCH** — bypasses Windows' native `.ani` `60 FPS` (`JifRate = 1`) ceiling by pre-baking 1bpp monochrome hardware-XOR `HCURSOR` handles (`CreateCursor`) locked directly to your monitor's **`DwmFlush()`** VBlank (`144Hz`, `240Hz`, `360Hz+`).
- **Smart Daemon Mode** inspects `GetCursorInfo()` and makes **0 cursor updates** during normal pointer movement, animating only `Working`, `Busy`, `Link`, and `Help` when visible.
- **Hot-Swappable Live Controls**: switch between Smart Daemon and Live Pointer Previews, compare `Native VSync` vs `60 FPS` vs `20 FPS` live, choose size (`Auto / 32–128 px`), toggle `Pure XOR` ↔ `Outlined XOR`, run a safe non-destructive Self-Test, and enjoy guaranteed `SPI_SETCURSORS` restoration on Stop or window close.

![WCH Built-in CHRD 144Hz+ VSync Tab](assets/preview_wch_chrd.png)

---

## Requirements & Building

- **Runtime**: Windows 11 (or Windows 10 1809+) with **Windows App Runtime 1.6 / 1.8 / 2.0** installed (pre-installed on most Windows 11 machines; dynamically bootstrapped unpackaged — no MSIX needed).
- **Build from source** (Rust 1.88+ with MSVC toolchain):

```powershell
cargo build --release
.\target\release\wch.exe
```

Verify WinUI 3 bootstrap or built-in CHRD engine safely without modifying any settings:
```powershell
.\target\release\wch.exe --smoke-test
.\target\release\wch.exe --smoke-test --light
.\target\release\wch.exe --chrd-self-test
```
You can also launch directly into a specific theme or tab with `--dark`, `--light`, or `--page chrd`.

---

## License

Licensed under the **MIT License** — see [LICENSE.md](LICENSE.md) ([Bản dịch Tiếng Việt](LICENSE.vi.md)).
