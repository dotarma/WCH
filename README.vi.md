<p align="right">
  <a href="README.md">English</a> | <b>Tiếng Việt</b>
</p>

<p align="center">
  <img src="assets/icon_512.png" alt="WCH App Icon" width="112"/>
</p>

<h1 align="center">WCH — Windows Cursor Helper</h1>

<p align="center">
  Công cụ desktop gọn nhẹ viết bằng <b>Rust + WinUI 3 (<code>winui3-rs</code>)</b>, mở khóa các tuỳ chỉnh con trỏ chuột, đường cong gia tốc, X-Mouse, quản lý scheme và phân tích/patch FPS <code>.cur</code>/<code>.ani</code> mà Windows Settings gốc không cho chỉnh.
</p>

---

## Vì sao dùng WCH?

Viết thuần trên **Rust + [`winio-winui3`](https://github.com/compio-rs/winui3-rs)** (không Electron, không WebView2, không .NET CLR), **WCH** chạy thẳng WinUI 3 native với nền **Mica** Windows 11, TitleBar tuỳ biến, hiệu ứng chuyển cảnh GPU **Composition (`Vector3Transition` / `ScalarTransition`)**, xem trước con trỏ đang chạy trực tiếp và biểu đồ đường cong gia tốc động — gói gọn trong một file `.exe` siêu nhẹ.

![WCH Screenshot](assets/preview_wch.png)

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

---

## Yêu cầu & Tự build

- **Môi trường chạy**: Windows 11 (hoặc Windows 10 1809+) đã cài **Windows App Runtime 1.6 / 1.8 / 2.0** (thường có sẵn trên Windows 11; tự động nạp động không cần đóng gói MSIX).
- **Biên dịch từ mã nguồn** (Rust 1.88+ với MSVC toolchain):

```powershell
cargo build --release
.\target\release\wch.exe
```

Kiểm tra khởi chạy WinUI 3 an toàn (không sửa bất kỳ cài đặt nào):
```powershell
.\target\release\wch.exe --smoke-test
```

---

## Giấy phép

Phát hành theo **Giấy phép MIT** — xem [LICENSE.vi.md](LICENSE.vi.md) (Bản tiếng Anh chính thức: [LICENSE.md](LICENSE.md)).
