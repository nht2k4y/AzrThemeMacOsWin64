<div align="center">
<img src="./assets/brand/azr-liquid-glass.png" width="144" alt="Logo Azr">
<h1>Azr — bản tùy biến của Zane</h1>
<p>Tùy biến giao diện Windows 11 theo phong cách macOS.</p>

[English](README.md) · [Tiếng Việt](README.vi.md)

[![Build](https://github.com/nht2k4y/AzrThemeMacOsWin64/actions/workflows/ci.yml/badge.svg)](https://github.com/nht2k4y/AzrThemeMacOsWin64/actions/workflows/ci.yml)
![Windows 11](https://img.shields.io/badge/Windows-11-0078D4)
[![License](https://img.shields.io/badge/license-PolyForm%20Noncommercial-64748b)](LICENSE.md)
</div>

> **Đây là bản fork cá nhân.** Azr do **[Ericismee](https://github.com/Ericismee)** phát triển; mã gốc ở **[github.com/Ericismee/Azr](https://github.com/Ericismee/Azr)**. Toàn bộ công sức và bản quyền của Azr thuộc về tác giả gốc. Repo này chỉ là bản **Zane** ([nht2k4y](https://github.com/nht2k4y)) chỉnh sửa lại theo sở thích cá nhân, không phải bản chính thức và không liên kết với tác giả.

Azr là ứng dụng tùy biến giao diện dành cho **Windows 11**, lấy cảm hứng từ macOS: Dock, Dynamic Island, thanh menu, bảng điều khiển nhanh, widget, Launchpad và Tìm kiếm nhanh. Hỗ trợ tiếng Việt và tiếng Anh.

## Những gì bản này thay đổi so với bản gốc

- **Dock tách riêng các app web.** Ứng dụng web cài từ Chrome, Edge hoặc Brave (như Messenger) hiện thành biểu tượng riêng trên Dock, giống taskbar của Windows, thay vì bị gộp chung với trình duyệt.
- **Phím Windows mở Tìm kiếm nhanh.** Có thêm tùy chọn *Cài đặt → Tìm kiếm nhanh → Phím Windows mở Tìm kiếm nhanh*. Khi bật, nhấn phím Win một mình sẽ mở ô tìm kiếm của Azr thay cho Start; các tổ hợp như Win+S, Win+X, Win+R vẫn hoạt động. Mặc định tắt.
- **Menu chuột phải của Windows trong Tìm kiếm nhanh và Launchpad.** Chuột phải vào một app hoặc file sẽ hiện đúng menu của Windows: *Run as administrator*, *Open file location*, *Pin to Start*, *Uninstall*… Với file có thêm mục *Mở vị trí file*.
- **Mở bằng quyền quản trị bằng phím tắt.** Nhấn **Ctrl+Shift+Enter** hoặc **Ctrl+Shift+click** vào kết quả để chạy app bằng quyền admin, giống Start của Windows.

Mọi tính năng khác giữ nguyên như bản gốc.

## Tính năng chính (từ bản gốc)

- **Dock và Launchpad:** Truy cập ứng dụng thường dùng, xem danh sách ứng dụng, mở thư mục Tải xuống và Thùng rác. Dock hỗ trợ phóng to khi rê chuột và tùy chỉnh cách hiển thị biểu tượng.
- **Dynamic Island:** Hiển thị đồng hồ và cung cấp không gian tương tác với nhạc, hẹn giờ và tệp.
- **Thanh menu và điều khiển nhanh:** Theo dõi trạng thái hệ thống, truy cập các điều khiển âm thanh, hiển thị và kết nối.
- **Widget màn hình nền:** Đồng hồ, lịch, thông tin pin và mức sử dụng hệ thống.
- **Tìm kiếm và quản lý cửa sổ:** Tìm ứng dụng, chuyển đổi cửa sổ và thiết lập hành động cho các góc màn hình.
- **Tùy chỉnh giao diện:** Chủ đề sáng/tối, chất liệu kính, độ trong suốt, màu sắc, kiểu biểu tượng, hình dáng Dock và logo thanh menu.

## Ảnh giao diện

<details>
<summary>Nhấn để xem ảnh (ảnh của bản gốc)</summary>

<p align="center">
<a href="docs/assets/settings-appearance.png"><img src="docs/assets/settings-appearance-preview.jpg" alt="Cài đặt giao diện Azr"></a>
<br><em>Hình 1. Giao diện cài đặt Azr.</em>
</p>

<p align="center">
<a href="docs/assets/quick-controls.png"><img src="docs/assets/quick-controls-preview.jpg" alt="Bảng điều khiển nhanh"></a>
<br><em>Hình 2. Bảng điều khiển nhanh.</em>
</p>

<p align="center">
<a href="docs/assets/dynamic-island-media.png"><img src="docs/assets/dynamic-island-media-preview.jpg" alt="Dynamic Island"></a>
<br><em>Hình 3. Dynamic Island.</em>
</p>

<p align="center">
<a href="docs/assets/launchpad.png"><img src="docs/assets/launchpad-preview.jpg" alt="Launchpad"></a>
<br><em>Hình 4. Launchpad.</em>
</p>

<p align="center">
<a href="docs/assets/quick-search.png"><img src="docs/assets/quick-search-preview.jpg" alt="Tìm kiếm nhanh"></a>
<br><em>Hình 5. Tìm kiếm nhanh.</em>
</p>

</details>

## Cài đặt và sử dụng

Bản này được dùng dưới dạng **tự build từ mã nguồn** (xem [hướng dẫn build](docs/BUILD.md)). Nếu repo có mục [Releases](https://github.com/nht2k4y/AzrThemeMacOsWin64/releases), bạn có thể tải bản portable ở đó: giải nén toàn bộ file ZIP rồi mở `azr.exe`.

Lưu ý:

- File EXE **chưa được ký số**. Windows (Smart App Control / SmartScreen) có thể chặn hoặc cảnh báo khi chạy.
- Nút **Kiểm tra cập nhật** trong Azr lấy bản mới từ [Releases của repo này](https://github.com/nht2k4y/AzrThemeMacOsWin64/releases).

## Cấu hình và quyền riêng tư

Tự khởi động, thay thế thanh tác vụ, lịch sử bảng nhớ tạm, lời bài hát trực tuyến, chia sẻ tệp nội bộ và tùy chọn phím Windows đều **mặc định tắt**. Thiết lập lưu tại `%APPDATA%\Azr`. Tiến trình đi kèm giúp khôi phục thanh tác vụ khi bật chế độ thay thế mà Azr dừng bất thường.

Lời bài hát trực tuyến dùng dịch vụ bên ngoài. Chia sẻ tệp nội bộ dùng HTTP không mã hóa, nên chỉ bật trên mạng tin cậy. Với bản portable, muốn gỡ thì tắt tự khởi động, thoát ứng dụng rồi xóa thư mục giải nén; xóa thêm `%APPDATA%\Azr` nếu muốn bỏ cả thiết lập.

## Báo lỗi

Báo lỗi hoặc góp ý tại [Issues của repo này](https://github.com/nht2k4y/AzrThemeMacOsWin64/issues).

## Giấy phép và ghi công

- Azr © [Ericismee](https://github.com/Ericismee) — mã gốc: [github.com/Ericismee/Azr](https://github.com/Ericismee/Azr).
- Bản chỉnh sửa này do Zane ([nht2k4y](https://github.com/nht2k4y)) thực hiện, phát hành theo cùng giấy phép **[PolyForm Noncommercial 1.0.0](LICENSE.md)**: chỉ dùng cho mục đích **phi thương mại**. Khi chia sẻ lại, phải kèm theo giấy phép này.
- [Thành phần bên thứ ba](legal/THIRD-PARTY-LICENSES.md).

Azr là dự án độc lập dành cho Windows, không liên kết với Apple hay Microsoft.
