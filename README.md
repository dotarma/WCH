<p align="right">
  <b>English</b> | <a href="README.vi.md">Tiếng Việt</a>
</p>

<p align="center">
  <img src="assets/icon_512.png" alt="WCH v2.5 Matrix Logarithm Icon" width="104"/>
</p>

<h1 align="center">WCH v2.5 - "Matrix Logarithm"</h1>

<p align="center">
  Minimal <b>FluentAvalonia (WinUI 3)</b> Windows Cursor Helper — hidden pointer tweaks, Cursor Skins &amp; Cross Series Hub, Windows Additional Cursor Settings, <code>.cur</code>/<code>.ani</code> Lab, and built-in <b>CHRD 144Hz+ VSync</b>.
</p>

![WCH v2.5 Matrix Logarithm Preview](assets/preview_wch.png)

<details>
<summary>More previews (Light Mode, Skins &amp; Cross Series, CHRD 144Hz+)</summary>

![Light Mode](assets/preview_wch_light.png)
![Skins & Cross Series](assets/preview_wch_skins.png)
![CHRD 144Hz+ VSync](assets/preview_wch_chrd.png)

</details>

---

## Features

- **WinUI 3 FluentAvalonia UI** — Native Windows 11 `AppWindow` with Mica/Acrylic, automatic system accent color sync, System/Dark/Light themes, concentric radii, layered elevation shadows, and interruptible `ease-out` micro-motion respecting OS reduced-motion.
- **Pointer & Apply Actions** — Exact cursor size (`16–256 px`), true 1:1 raw speed + `SmoothMouse` curves with live graph, hover delay/box, double-click ms/drift box, 1-click **Additional Cursor Settings (`main.cpl`)**, plus **Restart Explorer** & confirmed **Restart PC** to apply stubborn cursor changes cleanly.
- **Effects & X-Mouse** — Extended pointer trails (`0–15`), X-Mouse focus-follows-mouse + auto-raise, ClickLock ms, horizontal scroll tilt, shadow, sonar, and touch feedback.
- **Schemes & 17 Slots** — Instant scheme switcher, zero-UAC folder/`.zip` import, and live `Light | Dark` slot preview.
- **Skins & Cross Series** — Import local or HTTPS `.zip` cursor skins, or 1-click install all **65 Proximity & Cross Series packs** (`Proximity Dot/Square/Acrylic/Solid/Invert`, `CrossPlus`, `CrossPixel`, `Crossquare`, `HyphenCross`, `StarCross`, Invert HD & NoShadows/NoBorders variants).
- **`.cur` / `.ani` Lab** — Inspect DPI bitmaps, hotspots, formats, and patch `.ani` `JifRate` up to `60 FPS`.
- **Built-in CHRD** — **[dotarma/CHRD](https://github.com/dotarma/CHRD)** 144Hz/240Hz+ `DwmFlush()` hardware-XOR engine integrated directly inside WCH (auto-restores on stop or exit).
- **Built-in Gemini Agent** — Powered by the **Gemini Interactions API (`v1/interactions`)** (`gemini-4-hydrogen/argon/neon/carbon`, `gemini-3.5-flash-lite`) with Windows DPAPI key encryption and 11 direct function-calling tools to tweak size/speed/effects, install cursor skins, control CHRD, open Windows settings, or restart Explorer / prompt PC reboot.

---

## Download & Build

Download `wch.exe` from **[GitHub Releases](https://github.com/dotarma/WCH/releases)** *(Windows 10/11 x64 + .NET 8/9/10 Runtime)*.

```powershell
dotnet publish WCH.csproj -c Release -r win-x64 --self-contained false -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true -o publish
.\publish\wch.exe
```

CLI flags: `--dark`, `--light`, `--lang <en|vi>`, `--page <pointer|effects|schemes|skins|lab|chrd|gemini>`, `--smoke-test`, `--chrd-self-test`.

---

## Cross Series

[CIE](https://github.com/dotarma/CIE) · [proximity](https://github.com/dotarma/proximity) · [cross-special](https://github.com/dotarma/cross-special) · [crossplus](https://github.com/dotarma/crossplus) · [hyphencross](https://github.com/dotarma/hyphencross) · [CHRD](https://github.com/dotarma/CHRD)

Licensed under **MIT** — [LICENSE.md](LICENSE.md) | [LICENSE.vi.md](LICENSE.vi.md).
