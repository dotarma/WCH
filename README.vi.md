<p align="right">
  <a href="README.md">English</a> | <b>Tiếng Việt</b>
</p>

<p align="center">
  <img src="assets/icon_512.png" alt="WCH App Icon" width="112"/>
</p>

<h1 align="center">WCH — Windows Cursor Helper</h1>

<p align="center">
  Công cụ desktop gọn nhẹ viết bằng <b>Rust + WinUI 3 (<code>winui3-rs</code>)</b>, mở khóa các tuỳ chỉnh con trỏ chuột, đường cong gia tốc, X-Mouse, quản lý scheme, phân tích/patch FPS <code>.cur</code>/<code>.ani</code> và <b>tích hợp sẵn CHRD DWM VSync 144Hz/240Hz+</b> — gói gọn trong một file <code>.exe</code> ~500 KB.
</p>

> [!NOTE]
> **CHRD hiện đã được đưa trực tiếp vào WCH!**
> **[CHRD — Cursor High-Refresh Daemon (`dotarma/CHRD`)](https://github.com/dotarma/CHRD)** nay đã được tích hợp sẵn ngay trong tab **CHRD 144Hz+ VSync** của WCH — không cần mở riêng tool CLI nữa. Bạn có thể bật/tắt con trỏ động 144Hz/240Hz/360Hz hardware XOR, so sánh tốc độ trực tiếp (`Native VSync` / `60 FPS` / `20 FPS`), chuyển kiểu `Pure / Outlined XOR` và chạy Self-Test an toàn ngay trong WCH.

---

## Vì sao dùng WCH?

Viết thuần trên **Rust + [`winio-winui3`](https://github.com/compio-rs/winui3-rs)** (không Electron, không WebView2, không .NET CLR), **WCH** tuân thủ chuẩn **Fluent Design Windows App SDK 1.8+** gói gọn trong một file `.exe` siêu nhẹ (~500 KB):

- **Đổi chất liệu nền trực tiếp trên TitleBar**: chuyển nhanh **Mica Base**, **Mica Alt** và **Desktop Acrylic** (tự động kiểm tra `MicaController::IsSupported()`).
- **Chế độ Sáng / Tối / Theo hệ thống trực tiếp**: dùng `ThemeDictionaries`, đồng bộ màu nhấn hệ thống Windows 11 (`AccentFillColorDefaultBrush` / `AccentTextFillColorPrimaryBrush`), chuyển `RequestedTheme` tức thì, tự bắt sự kiện `ActualThemeChanged` của OS và đồng bộ màu nút cửa sổ `AppWindowTitleBar`.
- **Chuyển động Fluent GPU & Đổ bóng chuẩn**: Composition implicit transitions (`Vector3Transition`, `ScalarTransition`, `BrushTransition`), hiệu ứng xuất hiện lệch nhịp `EntranceThemeTransition` + `RepositionThemeTransition` trên từng trang, vi chuyển động phóng nhẹ khi di chuột, xoay 360° nút Reload và thông báo nổi có bóng đổ `ThemeShadow`.
- **Trợ năng & Quản lý bộ nhớ sạch**: đầy đủ `AutomationProperties.Name`, chú thích `ToolTipService.ToolTip` hiển thị chính xác khóa Win32 `SPI_*` / Registry và giải phóng gọn timer/event khi `Window::Closed`.

![Ảnh giao diện WCH Dark Mode](assets/preview_wch.png)

<details>
<summary>Xem giao diện Light Mode (tự thích ứng <code>ThemeDictionaries</code> + <code>TitleBarTheme::Light</code>)</summary>

![Ảnh giao diện WCH Light Mode](assets/preview_wch_light.png)

</details>

---

## Những tính năng Windows Settings gốc ẩn hoặc bị giới hạn

### 1. Con trỏ & Độ chính xác (Pointer & Precision)
- **Kích thước pixel chính xác (`16–256 px`, từng 1px)** — Windows Settings chỉ cho nhảy bước thô 16px từ 32px trở lên. WCH chỉnh trực tiếp `CursorBaseSize` (ví dụ `24px`, `36px`, `40px`, `48px`, `64px`...).
- **Tốc độ chuột & hệ số Gain 1:1 chuẩn xác (`1–20`)** — Hiển thị hệ số nhân thật của Win32 (`0.03125×` → `3.500×`), đánh dấu chuẩn `10/20 = 1.000×` không nhảy pixel + nút 1 chạm **Set Raw 1:1**.
- **Đường cong gia tốc (`SmoothMouseXCurve` / `SmoothMouseYCurve`)** — Áp dụng các preset chuẩn fixed-point 16.16 (`Windows Default`, `MarkC-Style Linear 1:1`, `Precision Low-Sens`, `Fast Flick`) kèm **biểu đồ cong động trực quan**.
- **Thời gian & vùng kích hoạt Hover (`SPI_SETMOUSEHOVERWIDTH/HEIGHT/TIME`)** — Chỉnh độ trễ hiện tooltip / taskbar preview (`50–1500 ms`, mặc định `400 ms`) và vùng di lệch (`1–32 px`) — hoàn toàn bị ẩn trong Windows Settings.
- **Double-Click chính xác theo ms & vùng sai số (`100–900 ms`, `1–32 px`)** — Chỉnh chính xác mili-giây và ô vuông độ lệch tối đa giữa 2 lần click (`SPI_SETDOUBLECLKWIDTH/HEIGHT`).

### 2. Hiệu ứng, Hiển thị & X-Mouse
- **Đuôi chuột mở rộng (`0`, `2–15`)** — Vượt giới hạn 7 vệt của `main.cpl` lên tối đa 15 vệt của Win32.
- **X-Mouse Focus-Follows-Mouse (`SPI_SETACTIVEWINDOWTRACKING`)** — Di chuột qua cửa sổ nào tự focus cửa sổ đó kiểu Linux/Hyprland, chỉnh được độ trễ (`0–1000 ms`) và tuỳ chọn **Auto-Raise** tự đẩy cửa sổ lên trước.
- **ClickLock chính xác theo ms (`200–2500 ms`)**, **Cuộn ngang (`SPI_SETWHEELSCROLLCHARS`)**, **Bóng đổ con trỏ**, **Ctrl Sonar Ping**, **Ẩn khi gõ phím**, **Snap-To Default Button** và **Hiển thị chạm/cử chỉ Touch & Pen**.

### 3. Quản lý Scheme & 17 Slot trực tiếp
- **Đổi Scheme tức thì** trên mọi bộ con trỏ HKCU & HKLM đã cài.
- **Import nhanh cả thư mục Pack (không cần quyền Admin)** — Chọn thư mục chứa `.cur`/`.ani`, WCH tự khớp 17 vai trò, chép vào `%LOCALAPPDATA%\Cursors\`, đăng ký scheme và áp dụng ngay.
- **Xem trước trực tiếp 17 slot & thay lẻ từng con trỏ** — Vẽ lại chính con trỏ đang chạy của Windows (cả `.ani` chuyển động lẫn 1bpp XOR đảo màu trên nền Sáng | Tối).

### 4. Phòng Lab `.cur` / `.ani` & Patch tốc độ FPS
- Soi chi tiết cấu trúc nhị phân mọi file `.cur` / `.ani`: các độ phân giải DPI nhúng (`32–256 px`), tọa độ hotspot `(x, y)`, định dạng (`1bpp Hardware XOR`, `32-bit RGBA PNG`, `32-bit BGRA DIB`), số frame, `JifRate` và FPS thực.
- **Patch tốc độ `.ani` không phá file gốc** — Xuất bản sao `.ani` đổi `JifRate` (ví dụ tăng từ `20 FPS` lên trần **`60 FPS` `JifRate = 1`** chỉ bằng 1 cú bấm).

### 5. Tích hợp sẵn CHRD — Động cơ Con trỏ VSync 144Hz / 240Hz+
- **[CHRD (`dotarma/CHRD`)](https://github.com/dotarma/CHRD) nay đã được nhúng thẳng vào WCH** — phá trần `60 FPS` (`JifRate = 1`) của định dạng `.ani` Windows bằng cách pre-bake các handle `HCURSOR` 1bpp monochrome hardware XOR (`CreateCursor`) và đồng bộ trực tiếp theo **`DwmFlush()`** VBlank của màn hình (`144Hz`, `240Hz`, `360Hz+`).
- **Chế độ Smart Daemon** chỉ animate khi con trỏ thực sự đang ở trạng thái động (`Working`, `Busy`, `Link`, `Help`) và thực hiện **0 lần cập nhật** khi di chuột bình thường.
- **Đổi cấu hình nóng ngay khi đang chạy**: chuyển nhanh Smart Daemon ↔ Live Preview, so sánh nóng `Native VSync` / `60 FPS` / `20 FPS`, chọn cỡ (`Auto / 32–128 px`), bật/tắt viền đen `Outlined XOR`, chạy Self-Test an toàn và tự động khôi phục sạch bộ con trỏ Windows (`SPI_SETCURSORS`) khi dừng hoặc đóng WCH.

![Giao diện tab CHRD 144Hz+ VSync trong WCH](assets/preview_wch_chrd.png)

---

## Yêu cầu & Tự build

- **Môi trường chạy**: Windows 11 (hoặc Windows 10 1809+) đã cài **Windows App Runtime 1.6 / 1.8 / 2.0** (thường có sẵn trên Windows 11; tự động nạp động không cần đóng gói MSIX).
- **Biên dịch từ mã nguồn** (Rust 1.88+ với MSVC toolchain):

```powershell
cargo build --release
.\target\release\wch.exe
```

Kiểm tra khởi chạy WinUI 3 hoặc lõi CHRD an toàn (không sửa bất kỳ cài đặt nào):
```powershell
.\target\release\wch.exe --smoke-test
.\target\release\wch.exe --smoke-test --light
.\target\release\wch.exe --chrd-self-test
```
Có thể mở thẳng ở chế độ màu hoặc tab mong muốn bằng cờ `--dark`, `--light` hoặc `--page chrd`.

---

## Giấy phép

Phát hành theo **Giấy phép MIT** — xem [LICENSE.vi.md](LICENSE.vi.md) (Bản tiếng Anh chính thức: [LICENSE.md](LICENSE.md)).
