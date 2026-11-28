<p align="right">
  <a href="README.md">English</a> | <b>Tiếng Việt</b>
</p>

<p align="center">
  <img src="assets/icon_512.png" alt="Icon Fluent WCH v2.0 Logarithm" width="120"/>
</p>

<h1 align="center">WCH v2.0 "Logarithm" — Windows Cursor Helper</h1>

<p align="center">
  Công cụ desktop gọn nhẹ viết bằng <b>Rust + Fluent UI React Components v9</b> (file <code>.exe</code> độc lập chỉ ~1.7 MB), tích hợp <b>Kho tải Cursor Skins &amp; dòng Cross Series (.zip &amp; 53 bộ GitHub)</b>, mở nhanh <b>Additional Cursor Settings của Windows</b>, mở khóa các tuỳ chỉnh chuột ẩn, phòng Lab <code>.cur</code>/<code>.ani</code> và <b>động cơ CHRD DWM VSync 144Hz/240Hz+ tích hợp sẵn</b>.
</p>

> [!NOTE]
> **Có gì mới trong v2.0 "Logarithm"**
> - **Chuyển toàn bộ UI/UX sang Fluent UI React Components v9** chạy trên shell Rust gọn nhẹ (`tao` + `wry` + `window-vibrancy` WebView2), hỗ trợ đổi nóng **Mica / Mica Alt / Acrylic** và **System / Dark / Light**.
> - **Kho tải Cursor Skins & Cross Series**: nhập trực tiếp bất kỳ gói `.zip` nào (từ máy hoặc link HTTPS, tự động nhận diện kho nén 1 bộ hoặc nhiều bộ) hoặc tải & áp dụng 1 chạm toàn bộ **53 bộ dòng Cross Series** (`crossplus`, `hyphencross`, `cross-special` + 3 series `NoShadows` / `NoBorders` / `NoShadows+Borders`).
> - **Mở nhanh Additional Cursor Settings của Windows**: nút truy cập trực tiếp hộp thoại `main.cpl` (tab Pointers), Windows 11 Pointer & Touch, Mouse Settings và thư mục `%LOCALAPPDATA%\Cursors`.
> - **Icon Fluent Windows 11 mới toanh** mang dấu ấn đường cong logarit của bản **Logarithm** + **CHRD (`dotarma/CHRD`) tích hợp thẳng trong WCH**.

---

## Ảnh giao diện thực tế

![Giao diện WCH v2.0 Logarithm Dark Mode](assets/preview_wch.png)

<details>
<summary>Xem giao diện Light Mode (Fluent UI v9 thích ứng Light Mica)</summary>

![Giao diện WCH v2.0 Logarithm Light Mode](assets/preview_wch_light.png)

</details>

---

## Tính năng chính

### 1. Kho tải Cursor Skins & Dòng Cross Series (`.zip` & 53 bộ GitHub)
- **Cài skin `.zip` nội bộ hoặc qua link HTTPS** — Chọn file `.zip` từ máy hoặc dán URL trực tiếp; kho 1 bộ sẽ cài và áp dụng ngay, kho nhiều bộ sẽ mở hộp thoại Fluent UI v9 để chọn bộ muốn cài. Tự khớp đủ 17 vai trò con trỏ vào `%LOCALAPPDATA%\Cursors\` không cần quyền Admin.
- **Thư viện chính thức dòng Cross Series (53 bộ)** — Tìm kiếm và lọc theo dòng (`CrossPlus Classic`, `HyphenCross`, `CrossPlus-Invert HD`, `CrossPixel HD`, `Crossquare`, `StarCross Minimalist`, `StarCross Special`, `CrossPlus Solid`) và series (`Standard`, `NoShadows`, `NoBorders`, `NoShadows+Borders`). Tải trực tiếp đúng 17 file `.cur`/`.ani` qua `winhttp.dll` gốc của Windows có thanh tiến độ thực và áp dụng tức thì.

![Kho Cursor Skins & Cross Series Hub trong WCH](assets/preview_wch_skins.png)

### 2. Con trỏ, Độ chính xác & Mở nhanh Additional Cursor Settings
- **Kích thước pixel chính xác (`16–256 px`, từng 1px)** — Vượt giới hạn nhảy bước 16px của Windows Settings (`CursorBaseSize`).
- **Tốc độ chuột & Gain 1:1 (`1–20`)** — Hiển thị hệ số nhân Win32 chính xác (`0.03125×`–`3.500×`), nút 1 chạm **Set Raw 1:1** và bộ preset `SmoothMouseX/YCurve` chuẩn fixed-point 16.16 kèm biểu đồ cong trực quan.
- **Chỉnh Hover (`SPI_SETMOUSEHOVER*`) & Double-Click (`SetDoubleClickTime` / `SPI_SETDOUBLECLK*`) chính xác từng mili-giây & pixel**.
- **Mở nhanh Cài đặt Con trỏ Windows** — Truy cập 1 chạm vào **Additional Cursor Settings (`control.exe main.cpl,,1`)**, **Windows 11 Mouse Pointer & Touch**, **Windows 11 Mouse Settings** và `%LOCALAPPDATA%\Cursors` ngay trên thanh tiêu đề hoặc trong giao diện.

### 3. Hiệu ứng, Hiển thị & X-Mouse
- **Đuôi chuột mở rộng (`0`, `2–15`)** — Vượt mức trần 7 vệt của `main.cpl` lên tối đa 15 vệt của Win32.
- **X-Mouse Focus-Follows-Mouse (`SPI_SETACTIVEWINDOWTRACKING`)** — Di chuột qua cửa sổ nào tự focus cửa sổ đó, chỉnh độ trễ (`0–1000 ms`) và tuỳ chọn **Auto-Raise**.
- **ClickLock chính xác (`200–2500 ms`)**, **Cuộn ngang (`SPI_SETWHEELSCROLLCHARS`)**, **Bóng đổ con trỏ**, **Ctrl Sonar Ping**, **Ẩn khi gõ phím**, **Snap-To Default Button** và **Phản hồi chạm Touch/Pen**.

### 4. Quản lý Scheme & 17 Slot trực tiếp
- Đổi scheme tức thì giữa mọi bộ HKCU/HKLM, import cả thư mục hoặc `.zip` không cần Admin, xem trước trực tiếp trên nền Sáng | Tối và thay/reset lẻ từng slot.

### 5. Phòng Lab `.cur` / `.ani` & Patch tốc độ FPS
- Soi chi tiết cỡ DPI nhúng (`32–256 px`), hotspot `(x, y)`, định dạng (`1bpp Hardware XOR`, `32-bit RGBA PNG`, `32-bit BGRA DIB`), số frame, `JifRate` và FPS thực; hỗ trợ patch tốc độ `.ani` không phá file gốc lên tới trần **`60 FPS` (`JifRate = 1`)**.

### 6. Tích hợp sẵn CHRD — Động cơ Con trỏ VSync 144Hz / 240Hz+
- **[CHRD (`dotarma/CHRD`)](https://github.com/dotarma/CHRD) nay đã được đưa thẳng vào WCH** — phá trần `60 FPS` của `.ani` bằng các handle `HCURSOR` 1bpp hardware XOR pre-bake đồng bộ trực tiếp **`DwmFlush()`** (`144Hz`, `240Hz`, `360Hz+`).
- **Smart Daemon** thực hiện **0 lần cập nhật** khi di chuột bình thường, đổi nóng Mode / Tốc độ (`Native VSync` / `60 FPS` / `20 FPS`) / Cỡ / Viền `Outlined XOR`, có Self-Test an toàn và tự động khôi phục sạch con trỏ Windows (`SPI_SETCURSORS`) khi dừng hoặc đóng app.

![Tab CHRD 144Hz+ VSync tích hợp trong WCH](assets/preview_wch_chrd.png)

---

## Tải về & Yêu cầu

- **Bản chạy ngay (`.exe` / `.zip`)**: tải trực tiếp **`v2.0.0 "Logarithm"`** tại [GitHub Releases](https://github.com/dotarma/WCH/releases).
- **Môi trường chạy**: Windows 11 (hoặc Windows 10 1809+) x64 đã có **Microsoft Edge WebView2 Runtime** (cài sẵn trên Windows 11).

## Tự build từ mã nguồn

Yêu cầu **Node.js 20+** và **Rust 1.88+** (MSVC toolchain):

```powershell
# 1. Build gói giao diện Fluent UI React v9 nhúng
npm --prefix ui install
npm --prefix ui run build

# 2. Biên dịch file thực thi Rust độc lập (~1.7 MB)
cargo build --release
.\target\release\wch.exe
```

Các cờ kiểm tra an toàn qua CLI (không sửa cài đặt chuột của máy):
```powershell
.\target\release\wch.exe --smoke-test
.\target\release\wch.exe --chrd-self-test
.\target\release\wch.exe --dark --page skins
.\target\release\wch.exe --light --page chrd
```

---

## Hệ sinh thái Cross Series

- **[dotarma/cross-special](https://github.com/dotarma/cross-special)** — 49 bộ Super-HD (`CrossPlus-Invert HD`, `CrossPixel HD`, `Crossquare`, `StarCross Minimalist`, `StarCross`, `CrossPlus`, `HyphenCross` + `NoShadows` / `NoBorders` / `NoShadows+Borders`)
- **[dotarma/crossplus](https://github.com/dotarma/crossplus)** — Bản gốc `+` tối giản 1bpp hardware XOR invert thật
- **[dotarma/hyphencross](https://github.com/dotarma/hyphencross)** — Bản Super-HD satin Obsidian & Frost `HyphenCross (-)`
- **[dotarma/CHRD](https://github.com/dotarma/CHRD)** — Bản CLI độc lập của daemon VSync 144Hz/240Hz+ (đã tích hợp sẵn vào WCH!)

## Giấy phép

Phát hành theo **Giấy phép MIT** — xem [LICENSE.vi.md](LICENSE.vi.md) (Bản tiếng Anh chính thức: [LICENSE.md](LICENSE.md)).
