# TÀI LIỆU PHÂN TÍCH VÀ THIẾT KẾ HỆ THỐNG (SAD)
## PHẦN MỀM CHUYỂN ĐỔI TỆP ĐA PHƯƠNG TIỆN NATIVE WINDOWS — ALLCONVERT RUST (`v1.1.1R`)

- **Tên hệ thống:** AllConvert Rust (`AllConvert-Rust.exe`, phiên bản `v1.1.1R`)
- **Nền tảng mục tiêu:** Microsoft Windows 10 / 11 (x64 & ARM64 qua lớp tương thích x64)
- **Kho mã nguồn:** https://github.com/HoangMon/AllConvert-Rust
- **Trang giới thiệu:** https://hoangmon.github.io/AllConvert-Rust/
- **Ngày biên soạn:** 25 tháng 12 năm 2026

---

## MỤC LỤC

- [CHƯƠNG 1. GIỚI THIỆU](#chương-1-giới-thiệu)
  - [1.1. Lý do chọn đề tài](#11-lý-do-chọn-đề-tài)
  - [1.2. Mục tiêu của đề tài](#12-mục-tiêu-của-đề-tài)
  - [1.3. Phạm vi của đề tài](#13-phạm-vi-của-đề-tài)
  - [1.4. Phương pháp nghiên cứu và tiếp cận](#14-phương-pháp-nghiên-cứu-và-tiếp-cận)
  - [1.5. Công cụ và công nghệ sử dụng](#15-công-cụ-và-công-nghệ-sử-dụng)
- [CHƯƠNG 2. CƠ SỞ LÝ THUYẾT](#chương-2-cơ-sở-lý-thuyết)
  - [2.1. Khung lý thuyết nền tảng](#21-khung-lý-thuyết-nền-tảng)
  - [2.2. Khung lý thuyết liên quan đến đề tài](#22-khung-lý-thuyết-liên-quan-đến-đề-tài)
  - [2.3. Phân tích dữ liệu đầu vào (Input)](#23-phân-tích-dữ-liệu-đầu-vào-input)
  - [2.4. Phân tích quá trình xử lý (Processing)](#24-phân-tích-quá-trình-xử-lý-processing)
  - [2.5. Phân tích dữ liệu đầu ra (Output)](#25-phân-tích-dữ-liệu-đầu-ra-output)
- [CHƯƠNG 3. PHÂN TÍCH YÊU CẦU HỆ THỐNG](#chương-3-phân-tích-yêu-cầu-hệ-thống)
  - [3.1. Mô tả bài toán](#31-mô-tả-bài-toán)
  - [3.2. Xác định các bên liên quan (Stakeholders)](#32-xác-định-các-bên-liên-quan-stakeholders)
  - [3.3. Context Diagram (Sơ đồ ngữ cảnh)](#33-context-diagram-sơ-đồ-ngữ-cảnh)
  - [3.4. Đặc tả yêu cầu hệ thống (SRS)](#34-đặc-tả-yêu-cầu-hệ-thống-srs)
  - [3.5. Phạm vi và ràng buộc](#35-phạm-vi-và-ràng-buộc)
- [CHƯƠNG 4. ĐẶC TẢ VÀ THIẾT KẾ HỆ THỐNG](#chương-4-đặc-tả-và-thiết-kế-hệ-thống)
  - [4.1. Biểu đồ Use Case](#41-biểu-đồ-use-case)
  - [4.2. Biểu đồ hoạt động (Activity Diagram)](#42-biểu-đồ-hoạt-động-activity-diagram)
  - [4.3. Biểu đồ tuần tự (Sequence Diagram)](#43-biểu-đồ-tuần-tự-sequence-diagram)
  - [4.4. Biểu đồ trạng thái (State Diagram)](#44-biểu-đồ-trạng-thái-state-diagram)
  - [4.5. Biểu đồ lớp (Class Diagram)](#45-biểu-đồ-lớp-class-diagram)
  - [4.6. Mô hình lưu trữ dữ liệu và Từ điển dữ liệu](#46-mô-hình-lưu-trữ-dữ-liệu-và-từ-điển-dữ-liệu)
- [CHƯƠNG 5. THIẾT KẾ GIAO DIỆN, KIỂM THỬ VÀ ĐÁNH GIÁ](#chương-5-thiết-kế-giao-diện-kiểm-thử-và-đánh-giá)
  - [5.1. Kiến trúc tổng thể của ứng dụng](#51-kiến-trúc-tổng-thể-của-ứng-dụng)
  - [5.2. Thiết kế các chức năng chính](#52-thiết-kế-các-chức-năng-chính)
  - [5.3. Thiết kế mô hình dữ liệu và cơ chế lưu trữ cục bộ](#53-thiết-kế-mô-hình-dữ-liệu-và-cơ-chế-lưu-trữ-cục-bộ)
  - [5.4. Thiết kế cơ chế thông báo, chẩn đoán và báo cáo sự cố](#54-thiết-kế-cơ-chế-thông-báo-chẩn-đoán-và-báo-cáo-sự-cố)
  - [5.5. Nguyên tắc thiết kế giao diện và tổ chức màn hình](#55-nguyên-tắc-thiết-kế-giao-diện-và-tổ-chức-màn-hình)
  - [5.6. Giao diện Màn hình Chuyển đổi (Convert) & Hàng đợi song song](#56-giao-diện-màn-hình-chuyển-đổi-convert--hàng-đợi-song-song)
  - [5.7. Giao diện Vòng xoay nhanh (Radial Wheel) & Ctrl + Drag nổi](#57-giao-diện-vòng-xoay-nhanh-radial-wheel--ctrl--drag-nổi)
  - [5.8. Giao diện Cài đặt (General, Preset Studio, Radial Wheel Customizer, Diagnostics)](#58-giao-diện-cài-đặt-general-preset-studio-radial-wheel-customizer-diagnostics)
  - [5.9. Giao diện Hướng dẫn (Help), Khay hệ thống & Cập nhật tự động](#59-giao-diện-hướng-dẫn-help-khay-hệ-thống--cập-nhật-tự-động)
  - [5.10. Kiểm thử và đánh giá hiệu năng](#510-kiểm-thử-và-đánh-giá-hiệu-năng)
- [CHƯƠNG 6. KẾT LUẬN VÀ HƯỚNG PHÁT TRIỂN](#chương-6-kết-luận-và-hướng-phát-triển)
  - [6.1. Kết quả đạt được](#61-kết-quả-đạt-được)
  - [6.2. Hạn chế](#62-hạn-chế)
  - [6.3. Hướng phát triển](#63-hướng-phát-triển)

---

## CHƯƠNG 1. GIỚI THIỆU

### 1.1. Lý do chọn đề tài

Trong công việc văn phòng, thiết kế đồ họa, biên tập nội dung và phát triển phần mềm hằng ngày trên Windows, người dùng thường xuyên cần chuyển đổi qua lại giữa nhiều định dạng tệp khác nhau như hình ảnh (`PNG`, `JPG`, `WEBP`, `AVIF`, `HEIC`, `ICO`, `PSD`, Camera `RAW`), tài liệu (`PDF` đổi khổ giấy, nén dung lượng, xuất `PDF → PNG`), video (`MP4`, `MKV`, `WEBM`, `GIF`) và âm thanh (`MP3`, `FLAC`, `WAV`, `OPUS`).

Các giải pháp hiện có thường tồn tại những bất cập rõ rệt:
- **Công cụ chuyển đổi trực tuyến (Web converters):** Yêu cầu tải tệp lên máy chủ bên thứ ba, tiềm ẩn rủi ro lộ lọt dữ liệu nhạy cảm, bị giới hạn dung lượng tệp và phụ thuộc vào tốc độ mạng.
- **Ứng dụng desktop viết bằng nền tảng quản lý bộ nhớ (.NET WPF / Electron):** Dung lượng đóng gói lớn (thường từ `80 MB` đến trên `150 MB`), thời gian khởi động lạnh lâu (`2–4 giây`), tiêu tốn `140–300 MB` RAM vật lý ngay cả khi chạy ngầm ở khay hệ thống, và đôi khi yêu cầu quyền Administrator để cài đặt vào menu chuột phải Windows Explorer.
- **Thao tác rườm rà:** Người dùng phải mở ứng dụng, chọn thư mục, tìm preset, rồi mới kéo thả tệp; khi chọn nhiều tệp từ Explorer dễ bị mở trùng nhiều cửa sổ ứng dụng cùng lúc.

Từ thực tế đó, phần mềm **AllConvert Rust (`v1.1.1R`)** được phân tích, thiết kế và hiện thực hoàn toàn bằng ngôn ngữ **Rust** với kiến trúc native không sử dụng Garbage Collector. Hệ thống tích hợp sâu vào hệ điều hành Windows thông qua **vòng xoay chuyển đổi nhanh `Ctrl + Drag`**, **menu chuột phải Windows Explorer lọc theo từng phần mở rộng (không cần quyền Admin)**, **IPC đơn tiến trình có xác thực token**, **bộ xử lý ảnh/PDF native** và **cơ chế tự động cập nhật từ GitHub Releases**.

### 1.2. Mục tiêu của đề tài

Mục tiêu tổng quát là phân tích, thiết kế và xây dựng một ứng dụng desktop chuyển đổi tệp đa phương tiện native trên Windows đạt tốc độ phản hồi gần như tức thì, tiêu thụ bộ nhớ nền tối thiểu và có khả năng chạy độc lập không phụ thuộc runtime ngoài. Các mục tiêu cụ thể gồm:

- Thiết kế kiến trúc tách biệt rõ tầng lõi xử lý (`allconvert-core`) và tầng giao diện/tích hợp hệ điều hành (`allconvert-app`).
- Hỗ trợ chuyển đổi song song đa luồng cho 4 nhóm định dạng chính: **Hình ảnh** (bao gồm WebP lossy sâu, PSD, 400+ Camera RAW, HEIC/AVIF, ICO đa kích cỡ), **Tài liệu PDF** (tạo PDF, đổi khổ giấy bảo toàn vector, nén ảnh nhúng, xuất PDF ra ảnh qua PDFium gốc không cần Ghostscript), **Video** và **Âm thanh** (qua FFmpeg hỗ trợ tăng tốc phần cứng GPU).
- Xây dựng trải nghiệm thao tác một chạm với **Vòng xoay Radial Wheel** (cả nhúng trong ứng dụng lẫn lớp phủ trong suốt `Ctrl + Drag` toàn hệ thống) có đồng bộ hai chiều thời gian thực với Preset Studio.
- Tích hợp **Menu chuột phải Windows Explorer** phân nhánh theo từng loại tệp dưới khóa `HKCU` (Zero-Admin), kết hợp **Single-Instance IPC** để chọn hàng loạt tệp chỉ mở đúng 1 cửa sổ hàng đợi.
- Đảm bảo tính di động cao trên mọi máy Windows 10/11 (kể cả máy ảo và Windows on ARM Snapdragon) bằng liên kết tĩnh `+crt-static` và cơ chế dự phòng đồ họa 3 tầng (`OpenGL → DirectX 12 FXC → Microsoft WARP`).
- Xây dựng cơ chế **tự kiểm tra và cập nhật phần mềm từ GitHub Releases** (`.exe`/`.zip`/`.rar`) bằng NTFS live rename an toàn, cùng hệ thống **giám sát treo giao diện (`FreezeWatchdog`)** và **báo cáo sự cố 1 chạm (`crash.log` + GitHub Issue)**.

### 1.3. Phạm vi của đề tài

- **Đối tượng sử dụng:** Người dùng cuối trên Windows (nhân viên văn phòng, sinh viên, lập trình viên, nhà thiết kế) cần chuyển đổi tệp cục bộ nhanh chóng, bảo mật, ngoại tuyến.
- **Phạm vi nghiệp vụ:**
  - Chuyển đổi tệp đơn lẻ và hàng loạt song song (`ConversionManager` worker pool).
  - Quản lý cấu hình chuyển đổi (`Preset Studio`: tạo, nhân bản, gắn sao bảo vệ chống xóa, xuất/nhập JSON).
  - Tùy biến vòng xoay nhanh (`Radial Wheel Customizer`: nhiều mặt Face, 8 lát cắt/mặt, đồng bộ 2 chiều với Preset).
  - Quản lý mẫu tên tệp đầu ra (`OutputPathTemplateEngine`) và hậu xử lý tệp nguồn (`None`, `MoveInArchiveFolder`, `MoveToRecycleBin`, `Delete`).
  - Tích hợp hệ điều hành: khởi động cùng Windows (`--startup` ẩn vào System Tray), menu chuột phải Windows Explorer, quản lý công cụ ngoài (`FFmpeg` & `pdfium.dll` với bộ tải 3 mirror có hủy tức thì hoặc chọn tệp tải ngoài), tự động cập nhật từ GitHub Releases, song ngữ `vi-VN` / `en-US` và 2 giao diện Sáng / Tối.
- **Phạm vi kỹ thuật:** Ứng dụng desktop native biên dịch ra 1 tệp thực thi duy nhất `AllConvert-Rust.exe` (`11.42 MB`, target `x86_64-pc-windows-msvc`, `+crt-static`, `lto = "fat"`). Toàn bộ dữ liệu cấu hình và nhật ký lưu cục bộ trong `%LOCALAPPDATA%\AllConvertRust\`. Không phụ thuộc máy chủ xử lý trung tâm; kết nối mạng chỉ dùng cho 3 tác vụ tùy chọn: tải FFmpeg, tải `pdfium.dll` và kiểm tra/tải bản cập nhật GitHub Releases.

### 1.4. Phương pháp nghiên cứu và tiếp cận

Dự án áp dụng phương pháp **Phân tích và Thiết kế Hệ thống Hướng Đối tượng (OOAD)** kết hợp **Kỹ thuật hệ thống hiệu năng cao (Systems Engineering)** và **Kiểm thử tự động tích hợp**:

1. Phân tích bài toán thực tiễn và đo đối chuẩn với phiên bản nền tảng C# / .NET 8 WPF (`AllConvert v2.3`).
2. Đặc tả yêu cầu chức năng (`FR`) và phi chức năng (`NFR`), xác định ranh giới hệ thống và các tác nhân tương tác.
3. Mô hình hóa hành vi và cấu trúc bằng tập biểu đồ UML: Use Case, Activity, Sequence, State và Class Diagram.
4. Hiện thực theo kiến trúc Cargo Workspace 2 tầng (`allconvert-core` không phụ thuộc GUI, `allconvert-app` xử lý hiển thị & Win32 API).
5. Kiểm chứng bằng bộ **59 test tự động (`cargo test --workspace`)**, **50 kịch bản kiểm thử chức năng & E2E (`TEST_CASES.md`)**, kiểm tra tĩnh nghiêm ngặt (`cargo clippy -- -D warnings`, 0 cảnh báo, 0 `.unwrap()` trong mã production) và đo benchmark thực nghiệm (`BENCHMARK.md`).

### 1.5. Công cụ và công nghệ sử dụng

| Nhóm | Công nghệ / Thư viện | Vai trò trong hệ thống |
|---|---|---|
| **Ngôn ngữ & Trình biên dịch** | Rust `1.100.1` (Edition 2021), `fat LTO`, `+crt-static` | Biên dịch mã máy native x64, không GC, không cần `VCRUNTIME140.dll` |
| **Giao diện & Đồ họa** | `eframe` / `egui 0.31`, `glow` (OpenGL), `wgpu 24` (`dx12` FXC + WARP) | Giao diện phản hồi 60fps, tự dự phòng đồ họa 3 tầng cho mọi GPU/VM |
| **Xử lý hình ảnh** | `image 0.25`, `webp 0.3` (Google `libwebp`), `psd 0.3`, `rawloader 0.37`, `ico 0.4`, `rayon` | Giải mã/mã hóa ảnh song song, WebP lossy/lossless, PSD, 400+ Camera RAW, ICO |
| **Xử lý PDF** | `lopdf 0.34`, `libloading` (FFI động tới `pdfium.dll`) | Tạo PDF, resize giữ vector, nén ảnh JPEG, render PDF → Ảnh không cần Ghostscript |
| **Xử lý Video & Audio** | `FFmpeg` (gọi tiến trình trực tiếp không qua shell, đọc `-progress pipe:1`) | Chuyển đổi Video/Audio/GIF 2-pass palette, tăng tốc GPU NVENC/AMF/QSV |
| **Tích hợp Windows** | `windows-sys 0.59`, `winreg 0.55`, `rfd 0.15`, `winresource` | System Tray (`NIF_GUID`), Global `Ctrl+Drag`, `CreateEllipticRgn`, Registry `HKCU`, hộp thoại tệp bất đồng bộ |
| **Lưu trữ & Tiện ích** | `serde` / `serde_json`, `uuid`, `chrono` | Tuần tự hóa `settings.json`, gói tin IPC, mã hóa định danh công việc |
| **Kiểm thử & Quản lý** | `cargo test`, `cargo clippy`, `tempfile`, Git / GitHub Releases & Pages | 59 test tự động, kiểm soát chất lượng tĩnh 0 cảnh báo, phát hành & trang docs |

---

## CHƯƠNG 2. CƠ SỞ LÝ THUYẾT

### 2.1. Khung lý thuyết nền tảng

- **Phân tích và Thiết kế Hệ thống (SAD):** Quá trình chuyển hóa nhu cầu thực tế thành tập yêu cầu rõ ràng, mô hình hóa luồng dữ liệu, hành vi và cấu trúc phần mềm trước và song song với quá trình hiện thực, nhằm đảm bảo hệ thống đúng chức năng, dễ bảo trì và có thể kiểm chứng.
- **Thiết kế hướng mô-đun & tách biệt tầng (Layered & Modular Architecture):** Tách riêng tầng nghiệp vụ thuần túy (`allconvert-core`) khỏi tầng giao diện và tương tác hệ điều hành (`allconvert-app`). Nhờ đó toàn bộ engine chuyển đổi, template, hàng đợi và cấu hình có thể được kiểm thử tự động độc lập mà không cần khởi tạo cửa sổ đồ họa.
- **Biên dịch Ahead-of-Time (AOT) so với Managed Runtime:** Khác với ứng dụng .NET phải khởi động CLR, nạp assembly và biên dịch JIT ở mỗi lần gọi CLI từ menu chuột phải, mã Rust biên dịch trực tiếp thành mã máy bản địa giúp rút ngắn thời gian khởi động ấm xuống `31 ms` và loại bỏ đột biến bộ nhớ do Garbage Collector.
- **Mô hình hóa bằng UML:** Sử dụng các biểu đồ chuẩn (Context, Use Case, Activity, Sequence, State, Class) để đặc tả nhất quán cả góc nhìn người dùng lẫn cấu trúc kỹ thuật bên trong mã nguồn.

### 2.2. Khung lý thuyết liên quan đến đề tài

- **Pipeline chuyển đổi đa phương tiện (Media Conversion Pipeline):** Mỗi tác vụ chuyển đổi tuân theo 4 bước chuẩn: *(1) Phân tích định dạng đầu vào & giải mã (Decode)* → *(2) Biến đổi hình học/chất lượng (Transform: Resize Lanczos3, Rotate, PDF MediaBox transform, Audio filter)* → *(3) Mã hóa đầu ra (Encode)* → *(4) Hậu xử lý tệp nguồn (Post-conversion action)*.
- **Tương tác Radial / Pie Menu (Fitts's Law):** Theo định luật Fitts trong tương tác người–máy (HCI), khoảng cách từ tâm vòng tròn đến 8 lát cắt xung quanh là bằng nhau và ngắn nhất, giúp người dùng chọn định dạng đích bằng một thao tác kéo chuột duy nhất (`Ctrl + Drag`) nhanh và ít sai sót hơn so với menu thả xuống truyền thống; vùng tâm đóng vai trò vùng hủy an toàn (Cancel Hub).
- **Single-Instance IPC cục bộ có xác thực:** Khi Windows Explorer truyền $N$ tệp được chọn bằng cách gọi $N$ tiến trình song song, cơ chế ràng buộc cổng loopback `127.0.0.1:47921` kết hợp tệp token phiên (`ipc.token`) cho phép các tiến trình phụ chuyển tiếp danh sách tệp về tiến trình chính trong `< 5 ms` rồi tự thoát, tránh mở nhiều cửa sổ và ngăn tiến trình lạ gửi lệnh trái phép.
- **Tối ưu bộ nhớ chạy nền (`WorkingSet` Trimming):** Giữ nguyên ngữ cảnh OpenGL (`egui`/`glow`) để đánh thức cửa sổ tức thì, đồng thời gọi `HeapCompact` và `SetProcessWorkingSetSize(-1, -1)` khi ứng dụng ở trạng thái nền hoặc ẩn xuống System Tray để giải phóng các trang nhớ tạm sau khởi động, đưa RAM vật lý về mức `~5.2 MB`.
- **Tự cập nhật an toàn trên Windows NTFS (Live Rename):** Hệ thống tệp NTFS không cho ghi đè trực tiếp tệp `.exe` đang thực thi nhưng cho phép đổi tên tệp đó (`AllConvert-Rust.exe → AllConvert-Rust.exe.old`). Ứng dụng tận dụng cơ chế này để chép tệp mới đã kiểm tra header PE (`MZ`) vào đúng vị trí gốc, tự hoàn tác nếu lỗi, sau đó khởi chạy bản mới kèm `--after-update-pid` để bản mới dọn tệp `.old`.

### 2.3. Phân tích dữ liệu đầu vào (Input)

1. **Tệp đa phương tiện nguồn:** Đường dẫn tệp cục bộ truyền qua 4 kênh: kéo thả vào cửa sổ chính, thao tác `Ctrl + Drag` từ Explorer/Desktop, hộp thoại chọn tệp bất đồng bộ (`+ Thêm tệp...` / `Ctrl + O`), và tham số dòng lệnh CLI (`--convert`, `--wheel`, `--settings`, `--startup`).
2. **Cấu hình người dùng (`AppSettings`):** Ngôn ngữ (`vi-VN`/`en-US`), chế độ giao diện (`dark_mode`), số luồng song song (`max_parallel_jobs`), chế độ tăng tốc GPU (`hardware_acceleration`), hành động hậu xử lý mặc định, tùy chọn khởi động cùng Windows / ẩn khay hệ thống, bật/tắt tự tải FFmpeg/PDFium/Auto-Update, đường dẫn công cụ ngoài (`custom_ffmpeg_path`, `custom_pdfium_path`).
3. **Danh sách Preset & Cấu trúc Vòng xoay:** 17 preset mặc định hoặc do người dùng tùy chỉnh (`ConversionPreset`) và cấu hình 4 nhóm × nhiều mặt × 8 lát cắt (`RadialWheelConfig`), cùng tệp JSON khi Import preset.
4. **Dữ liệu sự kiện hệ điều hành:** Trạng thái phím/chuột toàn cục (`GetAsyncKeyState`, `GetCursorPos`), lớp cửa sổ dưới con trỏ (`WindowFromPoint`, `GetAncestor`), sự kiện khay hệ thống (`WM_TRAYICON`), và phản hồi JSON từ GitHub Releases API.

### 2.4. Phân tích quá trình xử lý (Processing)

- **Định tuyến tác vụ (`ConversionManager::execute_job`):**
  1. Đích là `PDF` → gọi `PdfEngine::convert_to_pdf` (hỗ trợ `Image → PDF`, `TXT/MD → PDF`, và `PDF → PDF` Resize/Compress).
  2. Nguồn là `PDF` và đích là Ảnh → gọi `PdfEngine::render_pdf_to_images_with_custom` (nạp động `pdfium.dll`).
  3. Nguồn là Ảnh (không phải Video) và đích là Ảnh → gọi `ImageEngine::convert` (hỗ trợ `PNG/JPG/WEBP/ICO/BMP/TIFF/GIF/PSD/RAW/HEIC/AVIF/EXR/HDR/QOI/TGA`).
  4. Các trường hợp Video, Audio hoặc `Video → GIF` → tìm `ffmpeg.exe` và gọi `FfmpegEngine::convert` với đọc tiến trình trực tiếp từ `-progress pipe:1`.
- **Sinh đường dẫn đích an toàn (`OutputPathTemplateEngine`):** Phân giải các token `(p)`, `(f)/(F)`, `(o)/(O)`, `(i)/(I)`, `(d0)/(d1)`, `(n:i)/(n:c)`, `(d:yyyyMMdd)` và tự động chạy `ensure_unique()` thêm hậu tố `(1)`, `(2)` khi trùng tên tệp.
- **Điều phối hàng đợi song song:** Dùng Semaphore/Atomic đếm giới hạn theo `max_parallel_jobs` (mặc định `2..8` luồng theo số nhân CPU), cập nhật tiến độ thời gian thực và hỗ trợ hủy tác vụ (`Cancel All`) hoặc xóa chọn lọc nhiều mục.
- **Bảo vệ ổn định giao diện:** Mọi hộp thoại `rfd::FileDialog`, tác vụ tải FFmpeg/PDFium/Update và kiểm tra GitHub API đều chạy trên luồng nền gửi kết quả qua `mpsc` channel; `FreezeWatchdog` giám sát khung hình UI bằng RAII `FreezeFrameGuard`.

### 2.5. Phân tích dữ liệu đầu ra (Output)

1. **Tệp đã chuyển đổi trên đĩa:** Ảnh, PDF, Video hoặc Audio tại đường dẫn do mẫu template quyết định, kèm kích thước tệp nguồn/đích và thời gian xử lý (ms).
2. **Tệp cấu hình & trạng thái cục bộ (`%LOCALAPPDATA%\AllConvertRust\`):**
   - `settings.json`: lưu toàn bộ cài đặt, presets và cấu hình Radial Wheel.
   - `ipc.token`: mã xác thực phiên cho Single-Instance IPC.
   - `crash.log`: thông số máy khách (OS, CPU, RAM, GPU/Driver, FFmpeg/PDFium) và chi tiết sự cố kèm mã định danh `AC-<CATEGORY>-<HEX>`.
   - `tools\ffmpeg.exe` và `tools\pdfium.dll`: công cụ bổ trợ tải về qua mirror.
3. **Khóa Windows Registry (`HKCU`):**
   - `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\AllConvertRust` (khởi động cùng Windows).
   - `HKCU\Software\Classes\SystemFileAssociations\.<ext>\shell\AllConvertRust` (menu chuột phải theo từng phần mở rộng).
4. **Thông báo và phản hồi giao diện:** Tiến độ từng job, vòng tiến trình ngay tâm Radial Wheel, toast thông báo kết quả, hộp thoại cập nhật mới / hoàn tất cập nhật, và liên kết mở trang GitHub Issues đã điền sẵn `crash.log`.

---

## CHƯƠNG 3. PHÂN TÍCH YÊU CẦU HỆ THỐNG

### 3.1. Mô tả bài toán

Người dùng Windows cần một phần mềm chuyển đổi tệp đa định dạng chạy hoàn toàn cục bộ, có thể kích hoạt ngay lập tức từ Windows Explorer hoặc Desktop mà không làm gián đoạn luồng làm việc. Hệ thống phải giải quyết đồng thời 5 bài toán kỹ thuật:

1. **Hiệu năng & gọn nhẹ:** Khởi động tức thì khi gọi từ menu chuột phải, tiêu thụ RAM nền cực thấp khi ẩn dưới khay hệ thống, và chuyển đổi nhanh tận dụng đa nhân CPU.
2. **Đa dạng định dạng thực tế:** Bao phủ từ ảnh phổ thông, WebP nén sâu, ảnh chuyên dụng (PSD, Camera RAW, HEIC/AVIF) đến xử lý PDF chuyên sâu (resize giữ vector, nén, xuất ảnh không cần Ghostscript) và Video/Audio qua FFmpeg.
3. **Tương tác nhanh, không xung đột:** Hỗ trợ vòng xoay `Ctrl + Drag` chỉ kích hoạt trên cửa sổ quản lý tệp (không bật nhầm khi bôi đen văn bản hay mở hộp thoại chọn tệp), gom nhiều tệp chọn cùng lúc vào đúng 1 hàng đợi duy nhất.
4. **Tương thích phần cứng rộng & bảo mật:** Chạy được trên máy Windows sạch không cài runtime, máy ảo không GPU rời, máy Windows on ARM (Snapdragon Adreno), chống tràn bộ nhớ/giả mạo IPC và xác thực nguồn tải khi tự cập nhật.
5. **Tự phục hồi & bảo trì dễ dàng:** Tự tải/hủy tải công cụ phụ (FFmpeg, PDFium) qua nhiều mirror hoặc dùng bản ngoài, tự cập nhật phiên bản mới, và hỗ trợ báo cáo lỗi chuẩn hóa về GitHub Issues.

### 3.2. Xác định các bên liên quan (Stakeholders)

| Bên liên quan | Vai trò & Nhu cầu chính |
|---|---|
| **Người dùng phổ thông (End User)** | Chuyển đổi nhanh Ảnh, PDF, Video, Audio bằng kéo thả, `Ctrl + Drag` hoặc chuột phải Explorer; giao diện tiếng Việt/Anh dễ dùng, không cần cài đặt phức tạp. |
| **Người dùng nâng cao (Power User / Designer)** | Tạo và khóa sao Preset tùy chỉnh (chất lượng WebP, kích thước PDF mm, bitrate, tham số FFmpeg riêng), tùy biến mặt vòng xoay, dùng mẫu đặt tên tệp linh hoạt, chọn bản FFmpeg/PDFium ngoài. |
| **Nhà phát triển / Bảo trì (Maintainer)** | Nhận báo cáo sự cố kèm mã lỗi duy nhất (`AC-CRASH/FREEZE/GFX/REPORT-XXXXXX`) và cấu hình máy khách tự động điền trên GitHub Issues; phát hành bản cập nhật mới qua GitHub Releases. |
| **Hệ điều hành Windows (OS Shell & Registry)** | Cung cấp Explorer Context Menu (`HKCU`), System Tray, quản lý tiến trình, NTFS và các API đồ họa (OpenGL / DirectX 12 / WARP). |
| **Dịch vụ bên ngoài (GitHub Releases & Mirrors)** | Cung cấp metadata phiên bản mới, tệp phát hành (`.exe`/`.zip`/`.rar`) và các mirror tải FFmpeg / `pdfium.dll` (chỉ kết nối khi cần). |

### 3.3. Context Diagram (Sơ đồ ngữ cảnh)

```mermaid
flowchart LR
    User["Người dùng Windows\n(End User / Power User)"]
    Explorer["Windows Explorer &\nDesktop Shell"]
    FS["Hệ thống tệp cục bộ\n(NTFS / %LOCALAPPDATA%)"]
    ExtTools["Công cụ cục bộ\n(FFmpeg / pdfium.dll)"]
    GitHub["GitHub Releases &\nIssues + Mirror CDN"]

    System["AllConvert Rust (v1.1.1R)\nHệ thống chuyển đổi tệp Native"]

    User -- "Kéo thả tệp, Ctrl+Drag,\nCấu hình Preset/Wheel" --> System
    System -- "Tiến độ, Vòng xoay nổi,\nThông báo, Giao diện VI/EN" --> User

    Explorer -- "CLI (--convert / --wheel),\nContext Menu HKCU" --> System
    System -- "Đăng ký Registry HKCU,\nSystem Tray Icon" --> Explorer

    System -- "Đọc tệp nguồn, ghi tệp đích,\nlưu settings.json & crash.log" --> FS
    FS -- "Dữ liệu tệp & cấu hình" --> System

    System -- "Gọi FFmpeg / FFI PDFium" --> ExtTools
    ExtTools -- "Tiến trình & dữ liệu ảnh/media" --> System

    System -- "Kiểm tra bản mới, tải update/\nFFmpeg/PDFium, mở GitHub Issue" --> GitHub
    GitHub -- "Release JSON, gói cài đặt\n(.exe/.zip/.rar/.tgz)" --> System
```

### 3.4. Đặc tả yêu cầu hệ thống (SRS)

#### 3.4.1. Yêu cầu chức năng (Functional Requirements)

| Mã | Tên chức năng | Mô tả chi tiết |
|---|---|---|
| **FR-01** | Chuyển đổi hình ảnh & định dạng hiếm | Chuyển đổi `PNG, JPG, WEBP` (lossy `1..99` & lossless `100`), `BMP, TIFF, GIF, ICO` (đa kích cỡ `16..256px`); hỗ trợ đọc `PSD, RAW (400+), HEIC/HEIF, AVIF, EXR, HDR, QOI, TGA`; hỗ trợ phóng to/thu nhỏ Lanczos3 và xoay `0°/90°/180°/270°`. |
| **FR-02** | Xử lý & Resize PDF | Tạo PDF từ Ảnh/TXT/Markdown; đổi khổ giấy `PDF → PDF` (`A4/A5/A3/Letter/Legal/Custom mm/Scale %`) giữ nguyên vector, tùy chọn hướng giấy/Fit mode và nén ảnh JPEG nhúng; xuất `PDF → Ảnh` qua `pdfium.dll`. |
| **FR-03** | Chuyển đổi Video & Âm thanh | Chuyển đổi `MP4, MKV, WEBM, AVI, MOV, GIF` (2-pass palette) và `MP3, FLAC, WAV, AAC, OGG, OPUS`; hỗ trợ tăng tốc GPU (`Auto/None/NVENC/AMF/QSV`), chỉnh tốc độ/cao độ âm thanh và tham số FFmpeg tùy chỉnh. |
| **FR-04** | Hàng đợi đa luồng & quản lý tác vụ | Xử lý song song theo `max_parallel_jobs`, hiển thị tiến độ từng tệp, rút gọn tên tệp dài (`...` + tooltip), cho phép chọn nhiều mục để xóa, thử lại tác vụ lỗi hoặc hủy toàn bộ. |
| **FR-05** | Vòng xoay nhanh (`Radial Wheel`) | Hiển thị 8 lát cắt/mặt theo 4 nhóm tệp (`IMG/PDF/VID/AUD`), đổi mặt bằng `Tab` hoặc cuộn chuột, hiển thị vòng tiến trình ngay trong tâm, kéo vào tâm để hủy. Hoạt động đồng nhất cả khi nhúng trong tab Chuyển đổi lẫn khi `Ctrl + Drag` nổi ngoài màn hình. |
| **FR-06** | Quản lý Preset & Đồng bộ 2 chiều | Tạo, sửa, nhân bản, xóa preset; hỗ trợ **gắn sao (`is_starred`)** khóa không cho xóa; xuất/nhập JSON; tùy biến mặt/lát cắt vòng xoay và tự động đồng bộ hai chiều liên tục giữa `Preset Studio` và `Radial Wheel`. |
| **FR-07** | Tích hợp Windows Explorer & Startup | Đăng ký/gỡ menu chuột phải phân nhánh **theo đúng phần mở rộng tệp** dưới `HKCU` (không cần Admin); bật/tắt khởi động cùng Windows ở chế độ ẩn khay hệ thống (`--startup`). |
| **FR-08** | Single-Instance IPC & Auto-Close | Khi chọn nhiều tệp từ Explorer, các tiến trình phụ chuyển tiếp danh sách tệp qua `127.0.0.1:47921` có xác thực token về tiến trình chính; tự đóng/ẩn cửa sổ sau khi lô chuyển đổi hoàn tất không lỗi. |
| **FR-09** | Mẫu tên tệp & Hậu xử lý tệp nguồn | Hỗ trợ các token `(p), (f)/(F), (o)/(O), (i)/(I), (d0)/(d1), (n:i)/(n:c), (d:yyyyMMdd)`, chống trùng tên tự động; hỗ trợ lưu trữ (`Conversion Archives`), đưa vào Recycle Bin hoặc xóa tệp gốc sau khi thành công. |
| **FR-10** | Quản lý FFmpeg & PDFium linh hoạt | Tự kiểm tra công cụ; hỗ trợ tự tải 3-mirror kèm thanh tiến trình và **nút hủy tải tức thì**; cho phép tắt tự động tải khi khởi động, chọn tệp/thư mục tải ngoài (`Browse`) hoặc mở nhanh thư mục `tools`. |
| **FR-11** | Tự động cập nhật GitHub Releases | Kiểm tra bản mới ở nền hoặc thủ công; hiển thị hộp thoại thông báo + ghi chú phát hành; tải `.exe`/`.zip`/`.rar` có thanh tiến trình, kiểm tra header PE `MZ`, tự ghi đè bằng NTFS live rename, tự khởi động lại và hiện thông báo hoàn tất. |
| **FR-12** | Đa ngôn ngữ & Giao diện Sáng/Tối | Chuyển đổi tức thì giữa Tiếng Việt (`vi-VN`) và Tiếng Anh (`en-US`) trên toàn bộ màn hình (kể cả Hướng dẫn & Hộp thoại cập nhật); chuyển đổi 2 giao diện Sáng (Trắng) / Tối (Xanh đậm). |
| **FR-13** | Chẩn đoán & Báo cáo sự cố tự động | Xem/sao chép nhật ký hệ thống; tự động phát hiện Crash (`panic hook`), Treo UI (`FreezeWatchdog` >10s), Lỗi đồ họa (`GFX`), lưu `crash.log` kèm cấu hình máy khách và mở trang GitHub Issues đã điền sẵn nội dung. |

#### 3.4.2. Yêu cầu phi chức năng (Non-Functional Requirements)

| Mã | Thuộc tính | Tiêu chí định lượng / Kỹ thuật |
|---|---|---|
| **NFR-01** | Hiệu năng khởi động | Khởi động ấm `<= 50 ms` (đạt `31 ms`); khởi động lạnh `<= 500 ms` (đạt `331 ms`). |
| **NFR-02** | Tiêu thụ bộ nhớ nền | RAM vật lý (`WorkingSet`) khi chạy nền/ẩn khay hệ thống `<= 15 MB` (đạt `5.2 MB`) mà vẫn giữ OpenGL context hoạt động. |
| **NFR-03** | Tính di động & tương thích | 1 tệp `.exe` duy nhất (`11.42 MB`), không phụ thuộc `VCRUNTIME140.dll` (`+crt-static`); tự dự phòng đồ họa 3 tầng (`OpenGL → DX12 FXC → WARP`) chạy được trên Windows 10/11, máy ảo và Windows on ARM. |
| **NFR-04** | Bảo mật cục bộ | Không dùng quyền Admin; khóa domain HTTPS GitHub khi tự cập nhật; chống Zip Slip (`canonicalize().starts_with`) khi giải nén; IPC nội bộ giới hạn `64 KB` + xác thực `ipc.token`; lọc ký tự chữ-số cho khóa Registry; truyền tham số FFmpeg trực tiếp không qua shell. |
| **NFR-05** | Độ ổn định & phản hồi UI | Hộp thoại chọn tệp chạy trên luồng nền (không khóa luồng UI); `0` cảnh báo `cargo clippy -- -D warnings`; `0` lời gọi `.unwrap()` trong mã production. |
| **NFR-06** | Khả năng tiếp cận (Accessibility) | Độ tương phản chữ/nền đạt chuẩn **WCAG AA (>= 4.5:1)** ở cả 2 chế độ Sáng và Tối; tuân thủ 0 emoji thô trong toàn bộ giao diện và chuỗi bản địa hóa. |
| **NFR-07** | Khả năng bảo trì & kiểm thử | Tách biệt `allconvert-core` và `allconvert-app`; duy trì bộ kiểm thử tự động đạt `100%` (`59/59` Cargo tests, `50/50` Test Cases). |

### 3.5. Phạm vi và ràng buộc

- **Ràng buộc hệ điều hành:** Các tính năng tích hợp sâu (System Tray Win32 `NIF_GUID`, Global `Ctrl + Drag` qua `GetAsyncKeyState`/`WindowFromPoint`, `CreateEllipticRgn`, Registry `HKCU`, NTFS live rename) được thiết kế chuyên biệt cho **Windows 10/11**. Các phần cốt lõi trong `allconvert-core` biên dịch chuẩn Rust tiêu chuẩn.
- **Ràng buộc công cụ ngoài:** Chuyển đổi Video/Audio yêu cầu `ffmpeg.exe` và chuyển đổi `PDF → Ảnh` yêu cầu `pdfium.dll` (cả hai đều có cơ chế tự tải qua 3 mirror có nút hủy hoặc chọn bản tải ngoài). Các tính năng chuyển đổi ảnh, tạo PDF và Resize/Compress PDF chạy 100% độc lập không cần công cụ ngoài.
- **Ràng buộc đồ họa trên máy ảo (`wgpu`):** Khi chạy bằng trình dựng phần mềm Microsoft WARP trên máy ảo không có GPU rời, tốc độ khung hình giao diện thấp hơn OpenGL phần cứng, song tốc độ chuyển đổi tệp (CPU-bound) vẫn giữ nguyên.

---

## CHƯƠNG 4. ĐẶC TẢ VÀ THIẾT KẾ HỆ THỐNG

### 4.1. Biểu đồ Use Case

#### 4.1.1. Xác định tác nhân

Hệ thống có **04 tác nhân chính** (02 nhóm người dùng và 02 tác nhân hệ thống):
1. **Người dùng phổ thông (Standard User):** Thực hiện chuyển đổi tệp qua giao diện chính, kéo thả, vòng xoay `Ctrl + Drag` hoặc menu chuột phải Windows Explorer; quản lý hàng đợi và xem hướng dẫn.
2. **Người dùng nâng cao (Power User):** Kế thừa mọi quyền của Người dùng phổ thông, đồng thời tùy chỉnh Preset Studio, gắn sao khóa Preset, tùy biến mặt/lát cắt Radial Wheel, cấu hình tích hợp Windows và quản lý công cụ ngoài (FFmpeg/PDFium).
3. **Windows Shell / OS:** Kích hoạt ứng dụng qua dòng lệnh khi người dùng chọn tệp trong Explorer hoặc khi đăng nhập Windows (`--startup`), cung cấp sự kiện khay hệ thống và tọa độ chuột toàn cục.
4. **GitHub & Mirror Servers:** Cung cấp API kiểm tra phiên bản mới, lưu trữ tệp phát hành cập nhật, tiếp nhận trang tạo Issue và cung cấp gói tải FFmpeg / `pdfium.dll`.

#### 4.1.2. Biểu đồ Use Case tổng quát

```mermaid
flowchart LR
    SU["Người dùng phổ thông"]
    PU["Người dùng nâng cao"]
    OS["Windows Shell / OS"]
    GH["GitHub & Mirror Servers"]

    subgraph AllConvert["Hệ thống AllConvert Rust (v1.1.1R)"]
        UC1["UC01: Chuyển đổi tệp qua giao diện & hàng đợi"]
        UC2["UC02: Chuyển đổi nhanh bằng Ctrl + Drag Radial Wheel"]
        UC3["UC03: Chuyển đổi hàng loạt từ Explorer Context Menu"]
        UC4["UC04: Resize & nén PDF / xuất PDF ra Ảnh"]
        UC5["UC05: Quản lý Preset Studio & khóa sao"]
        UC6["UC06: Tùy biến Radial Wheel & đồng bộ 2 chiều"]
        UC7["UC07: Tải / chọn ngoài FFmpeg & pdfium.dll"]
        UC8["UC08: Tự động kiểm tra & cập nhật từ GitHub"]
        UC9["UC09: Chẩn đoán & gửi báo cáo sự cố GitHub Issue"]
    end

    PU -->|kế thừa| SU
    SU --> UC1
    SU --> UC2
    SU --> UC3
    SU --> UC4
    SU --> UC9

    PU --> UC5
    PU --> UC6
    PU --> UC7
    PU --> UC8

    OS --> UC2
    OS --> UC3
    UC7 --> GH
    UC8 --> GH
    UC9 --> GH
```

#### 4.1.3. Đặc tả các Use Case chính

1. **UC01: Chuyển đổi tệp qua giao diện chính & hàng đợi**
   - *Tác nhân chính:* Người dùng phổ thông.
   - *Luồng chính:* (1) Chọn preset đích hoặc kéo thả tệp vào vùng Chuyển đổi / vòng xoay nhúng (hoặc bấm `+ Thêm tệp...` mở hộp thoại trên luồng nền). (2) `ConversionManager` phân giải tên tệp đích không trùng lặp và đẩy vào hàng đợi. (3) Worker pool thực thi song song, cập nhật tiến độ `%` và dung lượng trước/sau. (4) Hoàn tất chuyển trạng thái `Completed`, cho phép mở thư mục chứa tệp hoặc chọn nhiều mục để xóa khỏi hàng đợi.
2. **UC02: Chuyển đổi nhanh bằng `Ctrl + Drag` Radial Wheel**
   - *Tác nhân chính:* Người dùng phổ thông; *Tác nhân phụ:* Windows Shell.
   - *Luồng chính:* (1) Người dùng giữ `Ctrl` và kéo tệp từ Windows Explorer hoặc Desktop. (2) `GlobalDragWatcher` xác minh cửa sổ gốc là `CabinetWClass`/`ExploreWClass`/`Progman`/`WorkerW` (loại trừ trình duyệt, ô nhập chữ, hộp thoại `#32770`). (3) Hiện vòng xoay trong suốt ngay tại con trỏ, tự nhận diện nhóm tệp (`IMG/PDF/VID/AUD`). (4) Người dùng cuộn chuột/`Tab` đổi mặt nếu cần rồi thả tệp vào lát cắt mong muốn → vòng tiến trình chạy ngay trong tâm vòng xoay rồi tự đóng sau `900 ms`.
   - *Luồng rẽ nhánh:* Thả tệp vào tâm vòng xoay hoặc nhấn `Esc` → hủy thao tác, không tạo job.
3. **UC03: Chuyển đổi hàng loạt từ Windows Explorer Context Menu**
   - *Tác nhân chính:* Người dùng phổ thông, Windows Shell.
   - *Luồng chính:* (1) Người dùng chọn $N$ tệp cùng lúc trong Explorer, chuột phải → `AllConvert Rust` (chỉ hiện các preset tương thích phần mở rộng tệp) → chọn preset. (2) Windows khởi chạy $N$ tiến trình với `--convert "<Preset>" "<File>"`. (3) Tiến trình #1 chiếm cổng IPC `127.0.0.1:47921` và sinh `ipc.token`; tiến trình #2..#$N$ gửi tệp qua IPC rồi thoát ngay (`< 5 ms`). (4) Cửa sổ duy nhất chạy hết hàng đợi và tự đóng/ẩn về System Tray sau `1.2 s` nếu 0 lỗi.
4. **UC04: Resize & nén PDF / xuất PDF ra ảnh**
   - *Tác nhân chính:* Người dùng phổ thông.
   - *Luồng chính:* (1) Chọn tệp `.pdf` và preset PDF Resize (`A4/A5/A3/Letter/Legal/Custom mm/Scale %`) hoặc preset ảnh (`PNG/JPG/WEBP`). (2) Nếu đích là PDF: `PdfEngine` biến đổi `MediaBox` + ma trận CTM bảo toàn vector và nén ảnh nhúng nếu bật. (3) Nếu đích là Ảnh: `PdfEngine` tìm `pdfium.dll` (custom/tools/exe dir), nạp FFI động và render từng trang theo DPI đã chọn.
5. **UC05: Quản lý Preset Studio & bảo vệ khóa sao**
   - *Tác nhân chính:* Người dùng nâng cao.
   - *Luồng chính:* (1) Mở `Cài đặt → Preset Studio`, tạo mới/nhân bản/sửa preset (chất lượng, tỉ lệ, xoay, mẫu tên tệp, hành động sau chuyển đổi). (2) Bấm biểu tượng ngôi sao để bật `is_starred = true` → nút Xóa tự động bị vô hiệu hóa cho đến khi bỏ gắn sao. (3) Hỗ trợ Xuất/Nhập JSON qua hộp thoại nền và lưu vào `settings.json`.
6. **UC06: Tùy biến Radial Wheel & đồng bộ 2 chiều**
   - *Tác nhân chính:* Người dùng nâng cao.
   - *Luồng chính:* (1) Mở `Cài đặt → Vòng xoay`, chọn nhóm tệp, thêm/xóa/đổi tên Face và chỉnh từng lát cắt (`DonutSlice`). (2) Mọi thay đổi trên lát cắt có `linked_preset_id` tự động cập nhật ngược vào `Preset Studio` và ngược lại theo thời gian thực.
7. **UC07: Tải / chọn ngoài FFmpeg & `pdfium.dll`**
   - *Tác nhân chính:* Người dùng nâng cao; *Tác nhân phụ:* Mirror Servers.
   - *Luồng chính:* (1) Trong `Cài đặt → Chung`, người dùng chọn tự tải qua 3 mirror luân phiên (hiển thị thanh tiến trình + nút **Hủy tải** dừng ngay bằng `taskkill`), hoặc chọn tệp/thư mục tải ngoài (`Browse`), hoặc bật/tắt tự động tải khi khởi động.
8. **UC08: Tự động kiểm tra & cập nhật từ GitHub Releases**
   - *Tác nhân chính:* Người dùng nâng cao; *Tác nhân phụ:* GitHub Releases.
   - *Luồng chính:* (1) Sau khởi động `1.5 s` (hoặc bấm thủ công), `updater` gọi GitHub API so sánh `CURRENT_VERSION` với `tag_name`. (2) Nếu có bản mới, hiện hộp thoại hỏi xác nhận kèm ghi chú phát hành. (3) Người dùng chọn **Cập nhật ngay** → xác thực URL HTTPS GitHub → tải `.exe`/`.zip`/`.rar` có tiến trình → kiểm tra Zip Slip & header PE `MZ` → NTFS live rename `AllConvert-Rust.exe → .old` → chép bản mới → khởi chạy `--after-update-pid` + `--updated` → bản mới xóa `.old` và hiện hộp thoại **Cập nhật hoàn tất**.

#### 4.1.4. Quan hệ Include và Extend

| STT | Use Case cơ sở (Base) | Quan hệ | Use Case liên quan | Ý nghĩa nghiệp vụ |
|---|---|---|---|---|
| 1 | Chuyển đổi tệp (`UC01/02/03`) | `<<include>>` | Sinh tên tệp đích chống trùng lặp | Mọi tác vụ chuyển đổi đều phải phân giải template và gọi `ensure_unique()` để không ghi đè mất tệp có sẵn. |
| 2 | Chuyển đổi từ Explorer (`UC03`) | `<<include>>` | Xác thực & chuyển tiếp IPC đơn tiến trình | Luôn gộp nhiều tiến trình Explorer vào 1 cửa sổ duy nhất qua `127.0.0.1:47921` + `ipc.token`. |
| 3 | Cập nhật tự động (`UC08`) | `<<include>>` | Xác thực URL HTTPS, Zip Slip & PE `MZ` | Bắt buộc kiểm tra nguồn tin cậy và tính toàn vẹn tệp thực thi trước khi ghi đè. |
| 4 | Chuyển đổi `Ctrl + Drag` (`UC02`) | `<<extend>>` | Hủy tại tâm vòng xoay / phím `Esc` | Chỉ kích hoạt khi người dùng di chuột vào vùng tâm hoặc bấm `Esc` trước khi thả tệp. |
| 5 | Tải FFmpeg / PDFium (`UC07`) | `<<extend>>` | Hủy tải tức thì & dọn tệp tạm | Kích hoạt khi người dùng bấm nút **Hủy tải** trong quá trình tải từ mirror. |
| 6 | Khởi chạy & Vận hành ứng dụng | `<<extend>>` | Báo cáo sự cố tự động (`UC09`) | Chỉ kích hoạt khi xảy ra panic (`CRASH`), treo UI >10s (`FREEZE`), hoặc lỗi khởi tạo đồ họa (`GFX`). |

---

### 4.2. Biểu đồ hoạt động (Activity Diagram)

#### 4.2.1. Luồng hoạt động `Ctrl + Drag` Radial Wheel

```mermaid
flowchart TD
    A(["Người dùng giữ Ctrl + kéo chuột"]) --> B{"Cửa sổ gốc là Explorer\nhoặc Desktop?\n(không phải Edit/#32770)"}
    B -- "Không" --> Z(["Bỏ qua, không kích hoạt"])
    B -- "Có" --> C{"Khoảng cách kéo >= 18px\nvà không có dialog mở?"}
    C -- "Không" --> Z
    C -- "Có" --> D["Mở lớp phủ Radial Wheel\ntại vị trí con trỏ"]
    D --> E["Nhận diện nhóm tệp\n(IMG / PDF / VID / AUD)"]
    E --> F{"Thao tác khi kéo"}
    F -- "Cuộn chuột / Tab" --> G["Chuyển Face kế tiếp"] --> F
    F -- "Nhấn Esc hoặc\nthả vào tâm vòng xoay" --> H["Đóng vòng xoay (Hủy)"] --> Z
    F -- "Thả tệp vào lát cắt" --> I["Đẩy lô tệp vào ConversionManager"]
    I --> J["Hiển thị vòng tiến trình %\nngay tâm Radial Wheel"]
    J --> K{"Hoàn tất toàn bộ job?"}
    K -- "Chưa" --> J
    K -- "Rồi" --> L["Hiển thị 100% trong 900ms\nvà tự đóng vòng xoay"] --> Z
```

#### 4.2.2. Luồng hoạt động Tự động cập nhật (NTFS Live Self-Update)

```mermaid
flowchart TD
    A(["Kiểm tra GitHub Releases API"]) --> B{"remote_version > CURRENT_VERSION?"}
    B -- "Không" --> C(["Giữ nguyên bản hiện tại"])
    B -- "Có" --> D["Xác thực URL tải HTTPS GitHub"]
    D --> E["Hiện hộp thoại hỏi người dùng\nkèm ghi chú phát hành"]
    E --> F{"Người dùng chọn?"}
    F -- "Để sau" --> C
    F -- "Cập nhật ngay" --> G["Tải luồng (.exe/.zip/.rar)\ncó thanh tiến trình % & MB"]
    G --> H{"Là file nén .zip/.rar?"}
    H -- "Có" --> I["Giải nén & kiểm tra chống Zip Slip"] --> J
    H -- "Không" --> J["Kiểm tra kích thước >= 512KB\nvà header PE 'MZ'"]
    J --> K["Đổi tên file đang chạy:\nAllConvert-Rust.exe -> .old"]
    K --> L["Chép file mới vào AllConvert-Rust.exe"]
    L --> M{"Chép thành công?"}
    M -- "Lỗi" --> N["Hoàn tác .old -> AllConvert-Rust.exe\nvà báo lỗi"] --> C
    M -- "Thành công" --> O["Xóa ipc.token, khởi chạy bản mới\nvới --after-update-pid & --updated"]
    O --> P["Tắt System Tray & thoát bản cũ"]
    P --> Q["Bản mới chờ PID cũ thoát,\nxóa file .old & hiện 'Cập nhật hoàn tất'"]
```

---

### 4.3. Biểu đồ tuần tự (Sequence Diagram)

#### 4.3.1. Chọn nhiều tệp từ Explorer → Single-Instance IPC → Worker Pool

```mermaid
sequenceDiagram
    actor User as Người dùng
    participant Exp as Windows Explorer
    participant P1 as AllConvert-Rust #1 (Primary)
    participant P2 as AllConvert-Rust #2..N
    participant Mgr as ConversionManager
    participant Eng as Image/PDF/FFmpeg Engine

    User->>Exp: Chọn N tệp → Chuột phải → Chọn Preset
    par Explorer khởi chạy song song
        Exp->>P1: --convert "To Webp" file1.png
        Exp->>P2: --convert "To Webp" file2.png
    end

    P1->>P1: TcpListener::bind(127.0.0.1:47921) & ghi ipc.token
    P2->>P2: Bind thất bại → đọc ipc.token
    P2->>P1: Gửi IpcEnvelope { token, payload: [file2.png] } (<=64KB)
    P2-->>Exp: Thoát ngay (< 5 ms)

    P1->>P1: Xác thực token & đưa file1, file2 vào hàng đợi
    P1->>Mgr: enqueue_batch([file1, file2], preset, settings)
    Mgr->>Eng: Thực thi song song trên Worker Pool
    Eng-->>Mgr: Báo cáo progress (0.0 -> 1.0)
    Mgr-->>P1: Cập nhật UI hàng đợi (80 ms/khung)
    P1->>P1: Sau khi 100% Done (0 lỗi) → chờ 1.2s → Tự đóng/ẩn về Tray
```

#### 4.3.2. Khởi tạo đồ họa 3 tầng (Chống lỗi trên máy ảo & Snapdragon ARM64)

```mermaid
sequenceDiagram
    participant Main as main.rs
    participant Glow as eframe::Glow (OpenGL 2.0+)
    participant WgpuHW as eframe::Wgpu (DX12 FXC / Vulkan)
    participant Warp as eframe::Wgpu (DX12 WARP CPU)
    participant Rep as issue_reporter

    Main->>Glow: run_native(Renderer::Glow)
    alt Có OpenGL 2.0+ (NVIDIA / AMD / Intel)
        Glow-->>Main: Chạy thành công (~31 ms, 5.2 MB RAM)
    else Thiếu OpenGL 2.0+ (Adreno ARM64 / VM)
        Glow-->>Main: Err(glow_err)
        Main->>WgpuHW: run_native(Renderer::Wgpu, DX12 FXC, downlevel limits)
        alt GPU DX12 / Vulkan khả dụng
            WgpuHW-->>Main: Chạy thành công
        else Driver GPU lỗi / không tương thích
            WgpuHW-->>Main: Err(wgpu_err)
            Main->>Warp: run_native(Renderer::Wgpu, prefer_software_warp=true)
            alt Microsoft Basic Render Driver khả dụng
                Warp-->>Main: Chạy thành công bằng phần mềm WARP
            else Mọi backend đều thất bại
                Warp-->>Main: Err(warp_err)
                Main->>Rep: prompt_and_report_issue("GFX", crash.log, GitHub Issue)
            end
        end
    end
```

---

### 4.4. Biểu đồ trạng thái (State Diagram)

#### 4.4.1. Vòng đời của một tác vụ chuyển đổi (`ConversionJob`)

```mermaid
stateDiagram-v2
    [*] --> Queued : Thêm tệp / Kéo thả / IPC
    Queued --> Running : Worker nhận tác vụ
    Queued --> Canceled : Người dùng bấm Hủy tất cả
    Running --> Completed : Engine trả về Ok & hậu xử lý xong
    Running --> Failed : Engine trả về Err (lỗi định dạng/IO)
    Running --> Canceled : Người dùng bấm Hủy (cancel_flag = true)
    Failed --> Queued : Người dùng bấm Thử lại (Retry)
    Completed --> [*] : Xóa khỏi hàng đợi
    Failed --> [*] : Xóa khỏi hàng đợi
    Canceled --> [*] : Xóa khỏi hàng đợi
```

---

### 4.5. Biểu đồ lớp (Class Diagram)

```mermaid
classDiagram
    class AppSettings {
        +String language
        +bool dark_mode
        +usize max_parallel_jobs
        +HardwareAccelerationMode hardware_acceleration
        +InputPostConversionAction default_post_action
        +bool start_with_windows
        +bool start_minimized_to_tray
        +bool enable_ctrl_drag_wheel
        +bool auto_check_updates
        +bool auto_download_ffmpeg
        +bool auto_download_pdfium
        +String custom_ffmpeg_path
        +String custom_pdfium_path
        +Vec~ConversionPreset~ presets
        +RadialWheelConfig radial_wheel
    }

    class ConversionPreset {
        +String id
        +String full_name
        +bool is_starred
        +OutputType output_type
        +Vec~String~ input_types
        +String output_file_name_template
        +u8 quality
        +f32 scale_percent
        +i32 rotation_degrees
        +PdfPageSizeMode pdf_page_size_mode
        +bool pdf_compress_images
        +u32 audio_bitrate_kbps
        +u8 video_crf
        +supports_extension(ext) bool
    }

    class RadialWheelConfig {
        +Vec~DonutFace~ image_faces
        +Vec~DonutFace~ document_faces
        +Vec~DonutFace~ video_faces
        +Vec~DonutFace~ audio_faces
        +sync_from_presets(presets)
        +sync_slice_to_presets(slice, presets)
    }

    class DonutFace {
        +String title
        +Vec~DonutSlice~ slices
    }

    class DonutSlice {
        +String label
        +String subtitle
        +OutputType output_type
        +Option~String~ linked_preset_id
        +ConversionPreset preset
    }

    class ConversionManager {
        +enqueue_batch(files, preset, settings)
        +enqueue_batch_returning_ids(files, preset, settings) Vec~String~
        +snapshot_jobs() Vec~ConversionJob~
        +remove_jobs(ids)
        +cancel_all()
        +get_logs() Vec~String~
    }

    class ConversionJob {
        +String id
        +PathBuf input_path
        +PathBuf output_path
        +ConversionPreset preset
        +JobStatus status
        +f32 progress
        +Option~String~ error_message
        +u64 elapsed_ms
    }

    class ImageEngine {
        +convert(in_path, out_path, preset, on_progress) Result
    }

    class PdfEngine {
        +convert_to_pdf(in_path, out_path, preset, on_progress) Result
        +render_pdf_to_images_with_custom(...) Result
        +find_pdfium_dll_with_custom(custom) Option~PathBuf~
        +download_pdfium_with_progress(cancel, on_progress) Result
    }

    class FfmpegEngine {
        +find_ffmpeg(custom) Option~PathBuf~
        +build_args(in_path, out_path, preset, hw) Vec~String~
        +convert(...) Result
        +download_ffmpeg_with_progress(cancel, on_progress) Result
    }

    class AllConvertApp {
        -AppSettings settings
        -ConversionManager manager
        -GlobalDragWatcher drag_watcher
        -FreezeWatchdog freeze_watchdog
        -SystemTray tray
        -Arc~SingleInstanceGuard~ single_instance
        +update(ctx, frame)
    }

    AppSettings "1" *-- "*" ConversionPreset
    AppSettings "1" *-- "1" RadialWheelConfig
    RadialWheelConfig "1" *-- "*" DonutFace
    DonutFace "1" *-- "*" DonutSlice
    AllConvertApp "1" *-- "1" AppSettings
    AllConvertApp "1" *-- "1" ConversionManager
    ConversionManager "1" *-- "*" ConversionJob
    ConversionManager ..> ImageEngine : calls
    ConversionManager ..> PdfEngine : calls
    ConversionManager ..> FfmpegEngine : calls
```

---

### 4.6. Mô hình lưu trữ dữ liệu và Từ điển dữ liệu

Hệ thống không dùng DBMS máy chủ mà sử dụng mô hình **lưu trữ cục bộ hướng tệp + Windows Registry `HKCU`** để tối ưu tốc độ khởi động và bảo mật dữ liệu tại máy người dùng:

| Thành phần lưu trữ | Đường dẫn / Khóa | Định dạng | Mục đích |
|---|---|---|---|
| **Cấu hình ứng dụng** | `%LOCALAPPDATA%\AllConvertRust\settings.json` | JSON (UTF-8) | Lưu toàn bộ `AppSettings`, danh sách `presets` và `radial_wheel`. |
| **Token IPC phiên** | `%LOCALAPPDATA%\AllConvertRust\ipc.token` | Plain UUID hex | Xác thực gói tin nội bộ gửi đến `127.0.0.1:47921`. |
| **Nhật ký sự cố** | `%LOCALAPPDATA%\AllConvertRust\crash.log` | Plain text | Lưu mã lỗi, cấu hình máy khách (OS/CPU/RAM/GPU) và chi tiết sự cố. |
| **Công cụ bổ trợ** | `%LOCALAPPDATA%\AllConvertRust\tools\` | `ffmpeg.exe`, `pdfium.dll` | Thư mục chứa công cụ tải từ 3 mirror (hoặc người dùng tự thả vào). |
| **Vùng đệm cập nhật** | `%LOCALAPPDATA%\AllConvertRust\updates\` | `AllConvert-Rust-new.exe` | Lưu tạm bản cập nhật tải về để kiểm tra PE trước khi ghi đè. |
| **Context Menu** | `HKCU\Software\Classes\SystemFileAssociations\.<ext>\shell\AllConvertRust` | Windows Registry | Menu chuột phải phân nhánh theo từng phần mở rộng tệp (Zero-Admin). |
| **Khởi động cùng OS** | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\AllConvertRust` | Windows Registry | Chạy `"<path>\AllConvert-Rust.exe" --startup` khi đăng nhập Windows. |

#### Từ điển dữ liệu cốt lõi (`allconvert-core/src/models.rs`)

| Thực thể | Trường dữ liệu | Kiểu dữ liệu | Giá trị mặc định / Miền giá trị | Mô tả |
|---|---|---|---|---|
| `AppSettings` | `language` | `String` | `"vi-VN"` \| `"en-US"` | Ngôn ngữ giao diện hiện tại |
| `AppSettings` | `dark_mode` | `bool` | `false` | `true`: Tối (Xanh đậm), `false`: Sáng (Trắng) |
| `AppSettings` | `max_parallel_jobs` | `usize` | `(cores/2).clamp(2, 8)` | Số worker chuyển đổi chạy đồng thời |
| `AppSettings` | `start_minimized_to_tray` | `bool` | `true` | Ẩn vào System Tray khi khởi động hoặc đóng cửa sổ |
| `AppSettings` | `auto_check_updates` | `bool` | `true` | Tự động kiểm tra GitHub Releases sau khi mở app `1.5s` |
| `AppSettings` | `auto_download_ffmpeg` | `bool` | `true` | Tự động tải FFmpeg nếu thiếu khi mở app |
| `AppSettings` | `auto_download_pdfium` | `bool` | `false` | Tùy chọn tự động tải `pdfium.dll` khi thiếu |
| `AppSettings` | `custom_ffmpeg_path` | `String` | `""` | Đường dẫn tệp/thư mục FFmpeg tải ngoài |
| `AppSettings` | `custom_pdfium_path` | `String` | `""` | Đường dẫn tệp/thư mục `pdfium.dll` tải ngoài |
| `ConversionPreset` | `id` | `String` | UUID v4 | Mã định danh dùng để liên kết 2 chiều với `DonutSlice` |
| `ConversionPreset` | `is_starred` | `bool` | `false` | Khóa bảo vệ chống xóa nhầm preset |
| `ConversionPreset` | `output_type` | `OutputType` | Enum 18 định dạng | Định dạng đầu ra đích (`Png, Jpg, Webp, Pdf, Mp4, Mp3...`) |
| `ConversionPreset` | `quality` | `u8` | `1..=100` (mặc định `88`) | Chất lượng nén JPG/WEBP (`100` là WebP lossless) |
| `ConversionPreset` | `pdf_page_size_mode` | `PdfPageSizeMode` | `Original..ScalePercent` | Chế độ đổi khổ giấy PDF (`A4, A5, A3, Letter, Legal, CustomMm...`) |
| `ConversionJob` | `status` | `JobStatus` | `Queued \| Running \| Completed \| Failed \| Canceled` | Trạng thái thời gian thực của tác vụ |
| `ConversionJob` | `progress` | `f32` | `0.0..=1.0` | Tiến độ hoàn thành để vẽ thanh tiến trình & vòng tròn tâm |

---

## CHƯƠNG 5. THIẾT KẾ GIAO DIỆN, KIỂM THỬ VÀ ĐÁNH GIÁ

### 5.1. Kiến trúc tổng thể của ứng dụng

Workspace `allconvert-rust` được tổ chức thành 2 crate với ranh giới trách nhiệm rõ ràng:
- **`allconvert-core` (Thư viện lõi không phụ thuộc GUI):**
  - `models.rs`: Định nghĩa dữ liệu, enum và 17 preset mặc định.
  - `engines/image_engine.rs`, `pdf_engine.rs`, `ffmpeg_engine.rs`: Ba bộ máy chuyển đổi độc lập + trình tải 3-mirror có hủy tức thì.
  - `queue.rs`, `template.rs`, `donut.rs`, `settings.rs`, `i18n.rs`, `windows_integration.rs`: Quản lý hàng đợi song song, phân giải tên tệp, hình học vòng xoay & đồng bộ 2 chiều, lưu trữ, bản địa hóa và Registry.
- **`allconvert-app` (Ứng dụng desktop Windows `AllConvert-Rust.exe`):**
  - `main.rs`: Phân tích CLI, hậu dọn cập nhật, Single-Instance IPC, khởi tạo đồ họa 3 tầng (`Glow → Wgpu DX12 FXC → WARP`).
  - `app.rs`: Vòng lặp giao diện 4 tab (`Convert`, `Wheel`, `Settings`, `Help`), luồng nền chọn tệp `rfd`, hộp thoại cập nhật.
  - `donut_widget.rs`, `global_drag.rs`, `tray.rs`, `single_instance.rs`, `updater.rs`, `issue_reporter.rs`, `theme.rs`.

### 5.2. Thiết kế các chức năng chính

1. **Vòng xoay nhúng & nổi đồng nhất:** Cả hai dùng chung hàm vẽ `show_donut_wheel_ex`, hỗ trợ nổi lát cắt khi rê tệp, cuộn chuột đổi mặt có debounce `160 ms`, vòng tròn tiến trình dày `4.5 px` ngay tâm và đổi viền đỏ khi vào tâm hủy.
2. **Hộp thoại tệp không chặn UI:** Toàn bộ thao tác mở/lưu tệp (`+ Thêm tệp...`, `Ctrl+O`, Export/Import JSON, Browse FFmpeg/PDFium) chạy trên luồng nền gửi kết quả qua `mpsc` channel kèm cờ `dialog_open`, loại bỏ hoàn toàn nguy cơ deadlock hay báo treo giả.
3. **Ẩn khay hệ thống giữ nguyên `Ctrl + Drag`:** Thay vì ẩn cửa sổ làm dừng vòng lặp sự kiện `winit`, hàm `hide_main_window_to_tray_win32()` đưa cửa sổ ra ngoài vùng hiển thị `(-32000, -32000)` kèm `WS_EX_TOOLWINDOW` và gọi `trim_working_set()`, giúp `Ctrl + Drag` hoạt động tức thì cả khi đang chạy ngầm với `~5.2 MB` RAM.

### 5.3. Thiết kế mô hình dữ liệu và cơ chế lưu trữ cục bộ

Dữ liệu cấu hình sử dụng `#[serde(default)]` trên mọi struct (`AppSettings`, `ConversionPreset`, `RadialWheelConfig`) đảm bảo tương thích ngược tuyệt đối khi người dùng nâng cấp từ phiên bản cũ lên phiên bản mới mà không bị mất cấu hình đã lưu trong `settings.json`.

### 5.4. Thiết kế cơ chế thông báo, chẩn đoán và báo cáo sự cố

- **Nhật ký nội bộ (`Diagnostics` trong `Cài đặt`):** Ghi dấu thời gian mọi sự kiện (khởi tạo, chuyển đổi, tải công cụ, cập nhật) kèm nút Sao chép, Xóa và **Gửi báo cáo lỗi lên GitHub**.
- **Phát hiện sự cố tự động (`issue_reporter.rs`):**
  - Sinh mã sự cố định danh nhất quán theo dạng `AC-<CATEGORY>-<6-HEX>` (ví dụ `AC-CRASH-...`, `AC-FREEZE-...`, `AC-GFX-...`).
  - Tự thu thập thông số máy từ Windows Registry & `GlobalMemoryStatusEx` (phiên bản App, Windows OS & Build, CPU & số luồng, RAM tổng/khả dụng, GPU & phiên bản Driver, trạng thái FFmpeg/PDFium), ghi ra `%LOCALAPPDATA%\AllConvertRust\crash.log` và mở trình duyệt bằng `ShellExecuteW` với tiêu đề, nhãn và nội dung `crash.log` được điền sẵn vào ô Description của GitHub Issues.

### 5.5. Nguyên tắc thiết kế giao diện và tổ chức màn hình

- **Bảng màu chuẩn WCAG AA (`theme.rs`):**
  - *Chế độ Sáng (Trắng):* Nền `#F1F5F9`, thẻ `#FFFFFF`, viền `#CBD5E1`, chữ chính `#0F172A`, nút chính `#2563EB`.
  - *Chế độ Tối (Xanh đậm):* Nền `#0F172A`, thẻ `#192134`, viền `#2D3B55`, chữ chính `#F8FAFC`, nút chính `#3B82F6`.
  - *Màu phân nhóm định dạng:* Ảnh `#7C3AED`, PDF `#EA580C`, Video `#DB2777`, Âm thanh `#0D9488`.
- **Phông chữ & Tối ưu bộ nhớ:** Tắt `default_fonts` thừa của `egui`, chỉ nạp font hệ thống Windows (`Segoe UI` và `Consolas`) để hiển thị dấu tiếng Việt sắc nét và giảm RAM.
- **Không dùng emoji thô:** Toàn bộ giao diện và chuỗi bản địa hóa `vi-VN` / `en-US` đạt 0 emoji, dùng biểu tượng vẽ vector sắc nét (như ngôi sao `paint_star_icon`).

### 5.6. Giao diện Màn hình Chuyển đổi (Convert) & Hàng đợi song song

- Thanh tác vụ trên cùng: Dropdown chọn Preset đích, nút chính **`+ Thêm tệp...`**, nút **Hủy tất cả** (hiện khi có tác vụ đang chạy), cùng thanh tiến trình tải FFmpeg/PDFium có nút **Hủy tải** khi đang tải nền.
- Bố cục 2 cột:
  - *Cột trái:* Vòng xoay nhanh nhúng (có nút chuyển nhóm `IMG/PDF/VID/AUD`, chỉ báo `Face 1/2`, hỗ trợ kéo thả tệp trực tiếp vào lát cắt hoặc vào tâm để hủy).
  - *Cột phải:* Danh sách hàng đợi chuyển đổi với checkbox chọn nhiều mục để xóa, tên tệp dài tự động cắt gọn `...` kèm tooltip đường dẫn đầy đủ, thanh tiến trình trực tiếp và các nút hành động (`Mở thư mục`, `Thử lại`, `Xóa`) ghim cố định bên phải.

### 5.7. Giao diện Vòng xoay nhanh (Radial Wheel) & `Ctrl + Drag` nổi

- Tab **Vòng xoay** cung cấp chế độ xem lớn tập trung cho thao tác chọn nhanh.
- Chế độ **`Ctrl + Drag` nổi** xuất hiện tức thì tại vị trí con trỏ dưới dạng cửa sổ không viền trong suốt (`RGB(0,0,0)` chroma key kết hợp `CreateEllipticRgn` chống nhiễu Bayer dithering trên GPU AMD Radeon 860M), tự nhận diện loại tệp đang kéo và hiển thị vòng tiến trình ngay tâm khi thả tệp.

### 5.8. Giao diện Cài đặt (General, Preset Studio, Radial Wheel Customizer, Diagnostics)

- **Chung (General):** Ngôn ngữ, chế độ Sáng/Tối, số luồng song song, tăng tốc GPU, hành động sau chuyển đổi, khởi động cùng Windows, ẩn xuống System Tray, bật/tắt `Ctrl + Drag`, thẻ **Cập nhật phần mềm (GitHub Releases)**, thẻ **Menu chuột phải Windows Explorer**, và thẻ **Công cụ ngoài (FFmpeg & PDFium)** kèm nút tải mirror, hủy tải, chọn tệp ngoài và mở thư mục `tools`.
- **Preset Studio:** Chia 2 cột (danh sách preset có nút gắn sao bên trái; biểu mẫu chỉnh thông số với thanh kéo slider có rãnh hiển thị rõ bên phải).
- **Tùy biến Vòng xoay (Radial Wheel):** Cho phép thêm/xóa/đổi tên Face, gán lát cắt theo preset và xem trước trực tiếp vòng xoay ở cột phải.
- **Chẩn đoán (Diagnostics):** Xem nhật ký chạy thực tế, sao chép log và gửi báo cáo lỗi 1 chạm lên GitHub.

### 5.9. Giao diện Hướng dẫn (Help), Khay hệ thống & Cập nhật tự động

- **Hướng dẫn (`Help`):** Hiển thị đầy đủ bảng phím tắt (`Ctrl+O`, `Ctrl+Space`, `Ctrl+Drag`, `Tab`, `Delete`, `F2`, `Ctrl+L`, `Esc`) và bảng token mẫu đặt tên tệp, đồng bộ đầy đủ theo ngôn ngữ `VI/EN` và màu chữ theo giao diện Sáng/Tối.
- **Khay hệ thống (`System Tray`):** Sử dụng `NIF_GUID` cố định và xóa đồng bộ khi thoát để luôn giữ duy nhất 1 biểu tượng; hỗ trợ nhấp đôi để mở lại cửa sổ chính và menu chuột phải (Mở ứng dụng, Vòng xoay, Cài đặt, Thoát).
- **Hộp thoại Cập nhật:** Hiển thị phiên bản cũ → mới, dung lượng tệp, khung cuộn ghi chú phát hành, thanh tiến trình tải và hộp thoại xác nhận **Cập nhật hoàn tất** sau khi tự khởi động lại.

### 5.10. Kiểm thử và đánh giá hiệu năng

#### Kết quả Kiểm thử tự động & Chức năng (`TEST_CASES.md`)
- **Cargo Test Suite (`cargo test --workspace`):** **59/59 PASS (100%)** (`1/1` kiểm thử so sánh phiên bản updater, `10/10` unit test lõi, `48/48` integration test chức năng chạy trong `0.76s`).
- **Kiểm tra tĩnh (`cargo clippy --workspace --all-targets -- -D warnings`):** **0 lỗi, 0 cảnh báo**; **0 `.unwrap()`** trong toàn bộ mã production.
- **Bộ 50 Test Cases (`TC-01..TC-50`):** **50/50 PASS (100%)**, bao gồm kiểm thử thực thi trực tiếp tệp `release/AllConvert-Rust.exe` (`TC-49`, `TC-50`).

#### Kết quả Benchmark thực nghiệm (`v1.1.1R` so với C# `.NET 8 WPF` — `BENCHMARK.md`)

Đo trên cùng máy Windows x64 (`Intel Core i7-11800H`, `15.6 GB RAM`) với tệp chuẩn `PNG 2400×1600` (`625.3 KB`):

| Hạng mục đánh giá | AllConvert C# (.NET 8 WPF) | AllConvert Rust (`v1.1.1R`) | Mức cải thiện |
|---|---:|---:|---|
| **Dung lượng tệp `.exe`** | `89.05 MB` | **`11.42 MB`** | **Nhỏ hơn 7.8× (-87.2%)** |
| **Gói đầy đủ kèm PDFium** | `89.05 MB` | **`18.31 MB`** | **Nhỏ hơn 4.9× (-79.4%)** |
| **Khởi động lạnh (Run #1)** | `2,442 ms` | **`331 ms`** | **Nhanh hơn 7.4× (-86.4%)** |
| **Khởi động ấm (Mean)** | `556 ms` | **`31 ms`** | **Nhanh hơn 17.9× (-94.4%)** |
| **RAM vật lý chạy nền (`WorkingSet`)** | `146.1 MB` | **`5.2 MB`** | **Thấp hơn 28.1× (-96.4%)** |
| **E2E `PNG → JPG`** | `1,419 ms` / `231.2 KB` | **`312 ms`** / **`209.9 KB`** | **Nhanh hơn 4.55×** (`-9.2%` dung lượng) |
| **E2E `PNG → PDF` (A4)** | `1,344 ms` / `212.9 KB` | **`314 ms`** / **`192.4 KB`** | **Nhanh hơn 4.28×** (`-9.6%` dung lượng) |
| **E2E `PNG → WEBP` (`Q = 85`)** | `1,270 ms` / `55.6 KB` | **`468 ms`** / **`55.6 KB`** | **Nhanh hơn 2.71×** (tương đương dung lượng) |

---

## CHƯƠNG 6. KẾT LUẬN VÀ HƯỚNG PHÁT TRIỂN

### 6.1. Kết quả đạt được

Dự án đã hoàn thành đầy đủ quá trình phân tích, thiết kế và hiện thực hóa phần mềm **AllConvert Rust (`v1.1.1R`)** với các kết quả nổi bật:
- Xây dựng hoàn chỉnh kiến trúc 2 tầng `allconvert-core` và `allconvert-app` với **0 lỗi biên dịch, 0 cảnh báo Clippy, 0 `.unwrap()` production** và **59/59 test tự động đạt 100%**.
- Đạt bước nhảy vọt rõ rệt về hiệu năng so với phiên bản C#/.NET 8 WPF: nhỏ gọn hơn **7.8×** (`11.42 MB`, không cần cài runtime), khởi động ấm nhanh hơn **17.9×** (`31 ms`), RAM chạy nền thấp hơn **28.1×** (`5.2 MB`) và tốc độ chuyển đổi E2E nhanh hơn **2.7×–4.6×**.
- Hoàn thiện trọn bộ trải nghiệm Windows thực tiễn: Vòng xoay `Ctrl + Drag` thông minh chống kích hoạt nhầm, Menu chuột phải phân nhánh theo loại tệp Zero-Admin, Single-Instance IPC có xác thực token, tự cập nhật GitHub Releases an toàn bằng NTFS live rename, quản lý FFmpeg/PDFium 3 mirror có hủy tải và báo cáo sự cố 1 chạm.
- Xuất bản đầy đủ tài liệu học thuật (`BENCHMARK.md`, `TEST_CASES.md`, `SAD_DOCUMENTATION.md`) và trang giới thiệu sản phẩm trên GitHub Pages (`docs/`).

### 6.2. Hạn chế

- **Độ trong suốt vòng xoay trên backend `wgpu` (máy ảo):** Trên một số máy ảo Windows 10 chạy fallback DirectX 12/WARP, swapchain flip-model không áp dụng `LWA_COLORKEY` nên xuất hiện vành đen mỏng giữa vòng xoay và khung cửa sổ (cần tách riêng đường vẽ `.with_transparent(true)` cho nhánh `wgpu`).
- **Phụ thuộc hệ điều hành Windows:** Lớp tích hợp sâu (`tray.rs`, `global_drag.rs`, `windows_integration.rs`) hiện chỉ hỗ trợ Windows 10/11, chưa hỗ trợ macOS hay Linux desktop.
- **Chưa hỗ trợ ký số (Code Signing) cho tệp `.exe`:** Do chưa có chứng chỉ ký số thương mại EV/OV, Windows SmartScreen có thể hiển thị cảnh báo ở lần chạy đầu tiên trên máy mới.

### 6.3. Hướng phát triển

1. **Hoàn thiện độ trong suốt `wgpu` trên máy ảo & ARM64:** Tự động bật `ViewportBuilder::with_transparent(true)` + nền `Color32::TRANSPARENT` khi `cc.wgpu_render_state.is_some()` để loại bỏ hoàn toàn viền đen trên DX12/WARP, đồng thời biên dịch thêm bản native `aarch64-pc-windows-msvc` cho máy Snapdragon.
2. **Xác thực chữ ký số / SHA-256 trong Auto-Updater:** Bổ sung kiểm tra tệp `.sha256` đính kèm trong GitHub Releases bên cạnh kiểm tra domain HTTPS và header PE `MZ`.
3. **Mở rộng định dạng tài liệu văn phòng & OCR:** Bổ sung chuyển đổi `DOCX/XLSX/PPTX → PDF` và nhận dạng chữ tiếng Việt/Anh (OCR) cho tệp PDF scan.
4. **Đa nền tảng & Kênh phân phối chính thức:** Đóng gói cài đặt `winget` / `Scoop` / MSIX trên Windows và từng bước mở rộng tầng tích hợp cho macOS và Linux.
