# VelCtx

Công cụ Windows desktop gọn nhẹ, hoạt động **100% Offline** để gom mã nguồn và cấu trúc thư mục thành một tệp `.txt` hoặc `.md` sạch gửi cho AI.

- **Nền tảng:** Rust + Tauri v2, giao diện HTML / CSS / Vanilla JS thuần (không `node_modules`, không bundler).
- **Single Instance:** Khóa tiến trình duy nhất mỗi phiên Windows bằng Named Mutex (`Local\VelCtx_SingleInstance_Mutex`), hiện thông báo đúng ngôn ngữ nếu mở lần 2.
- **Song ngữ:** Chuyển đổi tức thì **Tiếng Việt / English (`VN` | `EN`)** trên thanh trên cùng và lưu bền vững trong cấu hình.

## Tính năng chính

- **Quản lý nhiều thư mục nguồn:** Chọn hoặc kéo thả trực tiếp nhiều thư mục vào cửa sổ; tự chuẩn hóa đường dẫn, hỗ trợ gốc ổ đĩa (`D:\` -> `D_Drive`), xử lý trùng tên thư mục cuối (*leaf collision*), khử trùng lặp tệp toàn cục khi chọn cả thư mục cha lẫn con, và tự loại trừ chính tệp đầu ra cùng các bản xuất cũ (`bundle_all_*`, `velctx_*`).
- **Quét nền an toàn & lọc thông minh:** Chạy trên luồng nền không treo WebView2, tắt theo dõi symlink/junction, hỗ trợ công tắc `.gitignore`, bỏ qua thư mục rác và tệp lock/minified, nhận diện tệp không đuôi (`Dockerfile`, `Makefile`, `.htaccess`, `Procfile`), tự phát hiện tệp nhị phân (8 KB đầu), giải mã `UTF-8` / `UTF-16 LE` / `UTF-16 BE` chuẩn tiếng Việt, và tách riêng tệp nhạy cảm (`.env`, `config.json`, `*.key`, `*.pem`, `Web.config`, `appsettings*.json`) sang tab **Bị bỏ qua** kèm lý do.
- **Hai định dạng xuất & ghi theo luồng:**
  - `TXT (<file path>)`: tương thích script gộp truyền thống, tự đổi ranh giới an toàn nếu nội dung chứa `</file>`.
  - `Markdown (.md)`: đầu tệp có cây thư mục ASCII (`├──`, `└──`), tùy chọn liệt kê tệp nhị phân trong cây, gắn đúng ngôn ngữ và tự tính độ dài backtick fence động.
  - Ghi streaming trực tiếp từ Rust xuống đĩa (UTF-8 không BOM) và hỗ trợ **Chép Clipboard** kèm cảnh báo xác nhận khi dung lượng dự kiến vượt `5 MB`.
- **Tiết kiệm token (4 mức) kèm nút hướng dẫn `?`:**
  - `Nguyên bản` (0%): giữ nguyên 100% ký tự và số dòng gốc.
  - `Cơ bản` (~10-25%): bỏ khoảng trắng cuối dòng, gộp dòng trống thừa, rút gọn chuỗi base64 và SVG `d="..."` quá dài.
  - `Trung bình` (~30-50%): xóa comment thường bằng máy trạng thái nhận diện chuỗi (giữ URL, `TODO`/`FIXME`, shebang, `#hex` CSS, thụt lề Python/YAML, DDL SQL), gộp chuỗi `INSERT INTO` dài, nén thụt lề `{}` và JSON.
  - `Siêu tiết kiệm` (~60-85%): gấp thân hàm dài (>10 dòng) thành khung xương và cắt phần giữa tệp văn bản/dữ liệu dài (>120 dòng), giữ nguyên cấu hình trọng yếu (`package.json`, `Cargo.toml`, `tauri.conf.json`, `*.csproj`...) và DDL SQL.
  - Có chuyển nhanh `Xem gốc` / `Xem sau tối ưu` trên từng tệp và ước lượng token thực tế `~gốc -> ~sau tối ưu (-X%)` ở chân trang.
- **Secret Guard (quét & che khóa bí mật):** Quét nhanh khóa API (`AIza...`, `AQ....`, `cfut_...`, `cfat_...`, `ghp_...`, `github_pat_...`, `sk-...`, `xox...`), khối `PRIVATE KEY`, `Authorization: Bearer` và chuỗi mật khẩu kết nối trước khi lưu/chép. Cho phép **Che tự động (`[REDACTED]`)**, **Bỏ các tệp này** hoặc **Hủy**; tuyệt đối không chỉnh sửa tệp mã nguồn gốc trên ổ đĩa.
- **Tab `Nặng nhất`:** Liệt kê Top 15 tệp đang chọn chiếm nhiều dung lượng nhất kèm tỷ lệ `%` và nút `Bỏ chọn` 1 chạm.
- **5 Preset bộ lọc & lưu cấu hình:** Tự động lưu tùy chọn tại `%APPDATA%\VelCtx\config.json` (có 5 preset: `Tất cả`, `Web (HTML/CSS/JS/PHP)`, `ASP.NET / C#`, `Rust / Tauri`, `Flutter / Dart`, thêm thư mục bỏ qua và đuôi tệp bổ sung).
- **Phím tắt nhanh:** `Ctrl+O` (Thêm thư mục), `Ctrl+S` (Lưu file), `Ctrl+Shift+C` (Chép Clipboard), `F5` (Quét lại).

## Tự biên dịch từ mã nguồn

Yêu cầu trên Windows: Rust toolchain (`rustc` + `cargo`), Visual Studio Build Tools (MSVC C++), và WebView2 Runtime (có sẵn trên Windows 10/11).

```powershell
# Chạy toàn bộ unit test
cargo test --manifest-path src-tauri/Cargo.toml

# Biên dịch bản Release tối ưu dung lượng
cargo build --release --manifest-path src-tauri/Cargo.toml
```

Tệp thực thi sau khi biên dịch nằm tại `src-tauri\target\release\velctx.exe`.

## Lưu ý cảnh báo Windows SmartScreen

Do bản phát hành độc lập chưa ký chứng chỉ Code Signing thương mại, Windows Defender SmartScreen có thể hiển thị cảnh báo **"Windows protected your PC"** ở lần chạy đầu tiên. Bạn có thể bấm **More info -> Run anyway**, hoặc tự biên dịch trực tiếp từ mã nguồn ở trên, và đối chiếu mã kiểm toàn vẹn **SHA-256** trước khi chạy:

| Tệp phát hành | Kích thước | Mã SHA-256 |
| --- | --- | --- |
| `velctx.exe` | 4.60 MB (`4,827,136` bytes) | `C317F355FF4801BDDC44F8498C59C18B2500C0957F987855D425A7C81FBF0C33` |
| `velctx-v1.0.0-win-x64.zip` | 1.99 MB (`2,085,620` bytes) | `87BB974ADD13D23246678E15A6C1388FE2BF599E91A46010DDD124499D2AB389` |

- **Kiểm tra VirusTotal (`velctx.exe` v1.0.0):** https://www.virustotal.com/gui/file/c317f355ff4801bddc44f8498c59c18b2500c0957f987855d425a7c81fbf0c33
  - Kết quả quét **1/70**: 69/70 trình diệt virus (gồm Microsoft Defender, BitDefender, Avast, Bkav Pro...) báo sạch (`Undetected`); duy nhất `SecureAge` báo nhầm heuristic trên tệp Rust chưa ký chứng chỉ số.

Lệnh kiểm tra nhanh trên PowerShell:

```powershell
Get-FileHash .\velctx.exe -Algorithm SHA256
Get-FileHash .\velctx-v1.0.0-win-x64.zip -Algorithm SHA256
```

## Giấy phép

Phát hành theo giấy phép [MIT License](LICENSE).

Tên tác giả: Phạm Ngọc Trí
