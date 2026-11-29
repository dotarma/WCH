<p align="right">
  <a href="README.md">English</a> | <b>Tiếng Việt</b>
</p>

<p align="center">
  <img src="assets/icon_512.png" alt="Icon WCH v2.5 Matrix Logarithm" width="104"/>
</p>

<h1 align="center">WCH v2.5 - "Matrix Logarithm"</h1>

<p align="center">
  Công cụ tuỳ chỉnh con trỏ Windows tối giản dùng <b>FluentAvalonia (WinUI 3)</b> — chỉnh chuột ẩn, kho tải skin <code>.zip</code> &amp; dòng Cross Series, mở nhanh Additional Cursor Settings, <code>.cur</code>/<code>.ani</code> Lab và <b>CHRD 144Hz+ VSync tích hợp sẵn</b>.
</p>

![Ảnh giao diện WCH v2.5 Matrix Logarithm](assets/preview_wch.png)

<details>
<summary>Xem thêm (Light Mode, Skins &amp; Cross Series, CHRD 144Hz+)</summary>

![Light Mode](assets/preview_wch_light.png)
![Skins & Cross Series](assets/preview_wch_skins.png)
![CHRD 144Hz+ VSync](assets/preview_wch_chrd.png)

</details>

---

## Tính năng chính

- **Giao diện WinUI 3 FluentAvalonia** — Cửa sổ `AppWindow` Windows 11 thật với Mica/Acrylic, tự đồng bộ màu nhấn hệ thống, đổi nhanh System/Dark/Light, bán kính đồng tâm, đổ bóng nổi khối và chuyển động `ease-out` mượt mà tôn trọng cài đặt giảm chuyển động của Windows.
- **Pointer & Apply thay đổi** — Chỉnh cỡ từng 1px (`16–256 px`), tốc độ chuột Raw 1:1 + đường cong `SmoothMouse` trực quan, độ trễ/vùng Hover, Double-Click theo ms/px, nút mở nhanh **Additional Cursor Settings (`main.cpl`)**, cùng **Restart Explorer** & **Restart PC** (có hộp thoại xác nhận) để áp dụng triệt để các thay đổi con trỏ.
- **Effects & X-Mouse** — Đuôi chuột mở rộng (`0–15`), X-Mouse di chuột tự focus + tự đẩy cửa sổ, ClickLock ms, cuộn ngang, bóng đổ, sonar và phản hồi chạm.
- **Schemes & 17 Slots** — Đổi scheme tức thì, import thư mục/`.zip` không cần Admin và xem trước trực tiếp 17 slot trên nền Sáng | Tối.
- **Skins & Cross Series** — Cài skin `.zip` từ máy hoặc link HTTPS, hoặc cài 1 chạm toàn bộ **65 bộ Proximity & Cross Series** (`Proximity Dot/Square/Acrylic/Solid/Invert`, `CrossPlus`, `CrossPixel`, `Crossquare`, `HyphenCross`, `StarCross`, các bản Invert HD & series NoShadows/NoBorders).
- **`.cur` / `.ani` Lab** — Soi cỡ DPI, hotspot, định dạng nhị phân và patch tốc độ `JifRate` lên tối đa `60 FPS`.
- **Tích hợp sẵn CHRD** — Động cơ **[dotarma/CHRD](https://github.com/dotarma/CHRD)** 144Hz/240Hz+ `DwmFlush()` Hardware XOR tích hợp thẳng trong WCH (tự khôi phục con trỏ khi dừng hoặc thoát).
- **Tích hợp sẵn Gemini Agent** — Dùng **Gemini Interactions API (`v1/interactions`)** (`gemini-4-hydrogen/argon/neon/carbon`, `gemini-3.5-flash-lite`), lưu API key mã hoá Windows DPAPI và 11 công cụ function calling thực thi trực tiếp trong WCH (đổi cỡ/tốc độ, cài skin, bật CHRD, mở `main.cpl`, Restart Explorer / hỏi xác nhận Restart PC).

---

## Tải về & Tự build

Tải `wch.exe` tại **[GitHub Releases](https://github.com/dotarma/WCH/releases)** *(Windows 10/11 x64 + .NET 8/9/10 Runtime)*.

```powershell
dotnet publish WCH.csproj -c Release -r win-x64 --self-contained false -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true -o publish
.\publish\wch.exe
```

Cờ CLI hỗ trợ: `--dark`, `--light`, `--lang <en|vi>`, `--page <pointer|effects|schemes|skins|lab|chrd|gemini>`, `--smoke-test`, `--chrd-self-test`.

---

## Hệ sinh thái Cross Series

[CIE](https://github.com/dotarma/CIE) · [proximity](https://github.com/dotarma/proximity) · [cross-special](https://github.com/dotarma/cross-special) · [crossplus](https://github.com/dotarma/crossplus) · [hyphencross](https://github.com/dotarma/hyphencross) · [CHRD](https://github.com/dotarma/CHRD)

Giấy phép **MIT** — [LICENSE.vi.md](LICENSE.vi.md) | [LICENSE.md](LICENSE.md).
