# FastRestore v2 Plan (Rust + Win32 Native)

## Mục tiêu
Một file thực thi portable duy nhất `FastRestore.exe` (`x86_64-pc-windows-msvc`, `+crt-static`) chạy trên Windows 10/11 x64 và WinPE x64, không phụ thuộc WebView2, Python, WinGet hay Scoop runtime, giữ tương thích đọc bản sao lưu Python v1 cũ.

## Trạng thái các hạng mục

### Đã hoàn tất và kiểm thử trên Windows
- [x] **Kiến trúc lõi & Win32 Native UI**: tách module sạch (`drivers/`, `apps/`, `ui_win32/`, `app_data.rs`, `vault.rs`, `bundle.rs`, `path_env.rs`, `winpe.rs`, `usb_rescue.rs`), bỏ Python/PyQt6.
- [x] **Luồng Tổng quan theo ngữ cảnh**:
  - Windows: 2 luồng chính `Tạo bản sao lưu` (Chọn đích -> Chọn nội dung -> Xem lại -> Bắt đầu) và `Mở bản sao lưu`; khu vực WinPE tách riêng bên dưới.
  - WinPE: chọn phân vùng Windows cần cứu, chọn hồ sơ người dùng offline (`NTUSER.DAT`), chọn USB lưu backup, hỗ trợ `Drvload` và `DISM` offline servicing.
- [x] **Driver Store & Cứu mạng ngoại tuyến**:
  - 4 phạm vi đồng bộ 1 logic (`Chỉ driver mạng`, `Ngoài mạng` gồm VB-Audio Virtual Cable, `Tất cả bên thứ ba` gồm gói chưa gắn thiết bị, `Mục đã chọn`), tách riêng gói chưa rõ nhóm.
  - Bảng đồng bộ trực tiếp với danh sách INF xem trước (`DỰ KIẾN XUẤT DRIVER`) và xuất thực tế; giữ dấu tích theo INF khi đổi phạm vi/tìm kiếm; vô hiệu hóa sao lưu khi phạm vi rỗng.
- [x] **Ứng dụng & Dữ liệu app**:
  - Đối chiếu Uninstall Registry / WinGet / Scoop catalog an toàn; bỏ qua `.cli-lock`; xử lý từng app độc lập; lưu đường dẫn tương đối chịu đổi ký tự ổ USB.
  - Presets `PowerToys`, `Fastfetch`, `PowerShell`, `Windows Terminal`, tệp/thư mục tự chọn kèm xem trước dung lượng, guard tiến trình `ZaloData` (loại trừ bộ cài `Programs\Zalo`), loại trừ bắt buộc Chrome/Edge/phiên đăng nhập.
  - Khôi phục qua thư mục/tệp tạm trong cùng thư mục cha + `.bak-<timestamp>` và tự hoàn tác khi lỗi hoán đổi.
- [x] **Gói mã hóa Wi-Fi & SSH (`.frvault`)**:
  - Argon2id + AES-256-GCM mở bằng mật khẩu trên Windows mới / WinPE (không cần DPAPI máy cũ); không ghi khóa/mật khẩu rõ ra log hay manifest.
  - Khôi phục SSH qua tệp tạm giới hạn DACL chỉ dành cho tài khoản đích (`target_sid`), bảo toàn khóa cũ + `.bak` khi lỗi ghi/hoán đổi.
  - Hộp thoại cấu hình gọn 2 bước nội tuyến (hỗ trợ danh sách dài có cuộn, trả focus đúng Bước 2, thoát sạch bằng `Hủy`/`Esc`/`[X]`).
- [x] **UI/UX Responsive**: loại bỏ dòng mô tả nhỏ thừa trên các bảng Driver / Dữ liệu app / PATH; kiểm thử `800×650` & `1024×768` ở `96`/`144 DPI` (VI/EN).

### Hạng mục nghiệm thu còn mở
- [ ] **Nghiệm thu thực tế trên USB WinPE x64**: chép `FastRestore.exe` lên USB cứu hộ thật, boot WinPE x64 để kiểm tra nhận phân vùng Windows đích, nạp `NTUSER.DAT`, `Drvload` và `DISM /Export-Driver` / `/Add-Driver`.
