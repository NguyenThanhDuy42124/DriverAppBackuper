# FastRestore (Rust + Win32 Native)

Một file thực thi duy nhất `FastRestore.exe` viết bằng **Rust + Win32 native** (liên kết tĩnh CRT `+crt-static`), chép trực tiếp lên USB để dùng trong **WinPE x64** và **Windows đã khởi động**. Không yêu cầu WebView2, Python, Node.js, WinGet hay Scoop runtime.

---

## 1. Cấu trúc dự án

```text
FastRestore/
├── .cargo/config.toml        # Cấu hình +crt-static cho MSVC x64
├── Cargo.toml / Cargo.lock
├── build.rs                  # Nhúng icon & app.manifest (PerMonitorV2 DPI)
├── app.manifest
├── easy-installation.ico
├── src/
│   ├── lib.rs / main.rs      # Entrypoint GUI & elevated CLI helper
│   ├── drivers/              # SetupAPI + Driver Store + Export/Restore INF
│   ├── apps/                 # Uninstall/WinGet/Scoop catalog + khôi phục app
│   ├── ui_win32/             # Giao diện Win32 native đa DPI (VI/EN)
│   ├── app_data.rs           # AppData presets, Zalo guard & safe atomic swap
│   ├── vault.rs              # Gói mã hóa Wi-Fi & SSH (Argon2id + AES-256-GCM)
│   ├── bundle.rs             # Sao lưu/khôi phục hợp nhất (+ đọc backup cũ)
│   ├── path_env.rs           # Sao lưu & hợp nhất User/System PATH
│   ├── winpe.rs              # Nhận diện ổ Windows, hồ sơ offline, Drvload/DISM
│   ├── usb_rescue.rs         # Nhận diện USB cứu hộ & dò lại khi đổi ký tự ổ
│   └── elevation.rs / http_client.rs / logger.rs / models.rs / system.rs
└── tests/
    └── core_tests.rs         # Unit & integration tests (Windows live + fixtures)
```

---

## 2. Kiến trúc & Hai chế độ hoạt động

Tự động phát hiện môi trường qua Registry (`HKLM\SYSTEM\CurrentControlSet\Control\MiniNT` / `WinPE`):

### Chế độ 1: Trong WinPE x64 (`WinPE Rescue`)
- **Chọn phân vùng Windows cần cứu và hồ sơ người dùng**: Quét các ổ `C:`–`Z:` tìm hệ điều hành Windows đang tắt (do ký tự ổ trong WinPE thường khác với lúc boot Windows), đọc `SYSTEM\Select\Current` để xác định đúng `ControlSet001/002` đang hoạt động và liệt kê hồ sơ người dùng (`Users\<Tên>`) kèm trạng thái `NTUSER.DAT`. Giao diện luôn hiển thị rõ **phân vùng**, **hồ sơ** và **USB lưu backup** đang chọn trước khi thao tác.
- **Nạp driver nóng cho phiên cứu hộ (`Drvload`)**: Nạp nhanh `.inf` của card mạng hoặc điều khiển ổ đĩa/NVMe vào phiên WinPE đang chạy, sau đó quét lại phân vùng. Lưu ý: hoạt động Wi-Fi ngay trong WinPE phụ thuộc bản PE và thành phần tùy chọn tích hợp sẵn (`WinPE-WiFi` / WMI...), nên không đảm bảo mọi card Wi-Fi hoạt động ngay sau `Drvload`.
- **DISM offline servicing (`Thêm/Xuất driver Windows trên ổ đĩa`)**:
  - Sao lưu driver từ Windows đang tắt: `dism /Image:<Target> /Export-Driver /Destination:<Dir>`
  - Thêm driver `.inf` vào bản Windows đang tắt: `dism /Image:<Target> /Add-Driver /Driver:<Dir> /Recurse` (tương thích cả thư mục backup cũ; không bỏ qua kiểm tra chữ ký).
- **Trích xuất danh sách App & PATH từ Windows đang tắt**: Tạm nạp offline `SYSTEM`, `SOFTWARE` và `NTUSER.DAT` của đúng hồ sơ đã chọn (luôn tự `reg unload` sau khi đọc) để lưu `apps-manifest.json` và `path-backup.json`, giữ nguyên kiểu Registry gốc (`REG_SZ` hoặc `REG_EXPAND_SZ`).
- **Ưu tiên trong WinPE**: Tập trung cứu ổ đĩa, cứu driver và lấy dữ liệu cấu hình app/PATH ra USB; việc cài lại ứng dụng, cập nhật PATH và phục hồi cấu hình thực hiện sau khi boot vào Windows đích.

### Chế độ 2: Trong Windows đã khởi động
- **Tổng quan (Windows đã khởi động)**:
  - Chia 2 luồng tác vụ chính ngay màn đầu: **`Tạo bản sao lưu`** (chọn ổ đích -> chọn nội dung -> xem lại & bắt đầu) và **`Mở bản sao lưu`** (kiểm tra nội dung bản sao lưu mới hoặc bản cũ rồi chọn phần khôi phục). Khu vực **WinPE / Windows ngoại tuyến** đặt tách riêng bên dưới, không lẫn vào thao tác Windows thường.
  - Thanh trạng thái đáy màn hình gọn một dòng (kèm nút **`Thử lại`** khi có lỗi/mất mạng và **`Xem chi tiết (+)`** để mở/thu gọn nhật ký kỹ thuật).
  - *Sao lưu trước khi cài Windows*: Tạo bundle thống nhất gồm driver bên thứ 3, gói cứu mạng + báo cáo Hardware ID, danh sách ứng dụng, dữ liệu app, PATH (`fastrestore-bundle.json`) và tùy chọn đính kèm gói mã hóa Wi-Fi & SSH (`.frvault`).
- **Driver & Cứu mạng ngoại tuyến**:
  - Liệt kê thiết bị qua **SetupAPI & Configuration Manager** (`SetupDiGetClassDevsW`, `DEVPKEY_Device_*`, `CM_Get_DevNode_Status`) kết hợp danh sách gói trong Driver Store (`pnputil /enum-drivers`, không dùng cờ `/format xml`).
  - Phân tách rõ 4 phạm vi sao lưu đồng bộ giữa bảng và xem trước xuất: **`Chỉ driver mạng (LAN/Wi-Fi)`**, **`Ngoài mạng`** (gồm driver ảo/bổ sung như VB-Audio Virtual Cable), **`Tất cả bên thứ ba`** (gồm cả gói chưa gắn thiết bị), và **`Mục đã chọn`** (giữ dấu tích theo INF qua tìm kiếm/đổi phạm vi). Các gói chưa rõ nhóm được giữ riêng, không tự gom vào nhóm ngoài mạng.
  - Xuất driver qua `pnputil /export-driver`; khôi phục qua `pnputil /add-driver ... /install` + `pnputil /scan-devices`; xuất báo cáo Hardware ID và mở tra cứu Microsoft Update Catalog / trang hãng khi có mạng.
- **Ứng dụng (Offline + Danh mục Scoop giới hạn gói đã kiểm thử + WinGet tùy chọn)**:
  - Đối chiếu qua Windows Uninstall Registry (+ `winget list` nếu có WinGet), hỗ trợ đọc `apps-manifest.json` v2, JSON cũ và `winget export`.
  - Chỉ các gói Scoop đã kiểm thử không kèm script/dependency (`ripgrep`, `fd`, `fzf`, `jq`, `fastfetch`, `gh`) được phép tải/cài tự động không cần Scoop runtime; các gói có script hoặc dependency hiển thị **`Cài thủ công`**.
  - Lưu đường dẫn tương đối để chịu được việc đổi ký tự ổ USB (`E:` -> `F:`), xác minh SHA256 trước khi chạy, bỏ qua khóa `.cli-lock` và giữ kết quả các app khác nếu một app gặp lỗi.
- **Dữ liệu app (`App Data & Tài liệu`)**:
  - Hỗ trợ sao lưu và phục hồi có chọn lọc cấu hình **PowerToys**, **Fastfetch**, **PowerShell / WindowsPowerShell**, **Windows Terminal**, tệp/thư mục cá nhân (xem trước dung lượng), và **`%AppData%\ZaloData`** (kiểm tra tiến trình Zalo trước khi sao lưu, loại trừ bộ cài `%LocalAppData%\Programs\Zalo`).
  - **Loại trừ bắt buộc**: Chrome, Edge, dữ liệu trình duyệt, cookies, cache và phiên đăng nhập.
  - Phục hồi theo cơ chế sao lưu `.bak-<timestamp>` + ghi tạm trong cùng thư mục cha và tự hoàn tác nếu bước hoán đổi thất bại.
- **Gói mã hóa Wi-Fi & SSH (`.frvault`, tùy chọn nâng cao)**:
  - Mặc định bỏ chọn; cho chọn từng hồ sơ Wi-Fi và từng tệp trong `.ssh` (đánh dấu khóa riêng), dẫn xuất khóa bằng **Argon2id** và mã hóa **AES-256-GCM** kèm mật khẩu tự đặt để mở được trên Windows mới hoặc WinPE (không phụ thuộc DPAPI máy cũ).
  - Không ghi mật khẩu/khóa rõ vào log hay manifest; dùng thư mục tạm hạn chế quyền và dọn sạch sau khi xong; khi khôi phục khóa SSH ghi qua tệp tạm giới hạn DACL cho tài khoản đích và giữ bản `.bak`.
- **PATH**:
  - Sao lưu và hợp nhất PATH người dùng (`HKCU`) và PATH hệ thống (`HKLM`) giữ nguyên thứ tự, biến môi trường và đúng kiểu Registry (`REG_SZ` / `REG_EXPAND_SZ`), có xem trước từng mục và nút hoàn tác.

---

## 3. Build, Kiểm thử và Nghiệm thu

### Kiểm tra format, lint và test
```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Build bản phát hành đơn file (`FastRestore.exe`)
```powershell
cargo build --release
```
Sản phẩm đầu ra nằm tại `target\release\FastRestore.exe`. Chỉ cần chép duy nhất file `FastRestore.exe` này lên USB để chạy trên Windows 10/11 x64 và WinPE x64.

### Lưu ý tương thích & Nghiệm thu trên WinPE
- Không cần WebView2, Python, WinGet hay Scoop runtime.
- `winhttp.dll` được nạp động chỉ khi tra cứu/tải danh mục Scoop trực tuyến trên Windows; bảng Import tĩnh thực tế của bản release `x64` chỉ gồm các DLL hệ thống Windows (`kernel32.dll`, `api-ms-win-core-synch-l1-2-0.dll`, `bcryptprimitives.dll`, `bcrypt.dll`, `advapi32.dll`, `shell32.dll`, `user32.dll`, `ole32.dll`, `comctl32.dll`, `gdi32.dll`, `comdlg32.dll`, `setupapi.dll`, `cfgmgr32.dll`, `ntdll.dll`).
- Việc nghiệm thu thực tế trên **WinPE x64 boot từ USB** (chọn phân vùng/hồ sơ ngoại tuyến, `Drvload` và `DISM /Export-Driver` / `/Add-Driver`) là bước kiểm chứng bắt buộc trên phần cứng đích.
- Khả năng chạy Wi-Fi ngay trong WinPE phụ thuộc bản WinPE và gói thành phần tùy chọn đi kèm (`WinPE-WiFi`...), không thể cam kết hoạt động với mọi phần cứng chỉ bằng `Drvload`.

## Giấy phép

MIT License. Xem [LICENSE](LICENSE).
