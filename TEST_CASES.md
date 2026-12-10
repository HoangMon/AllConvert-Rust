# Báo cáo Kiểm thử Chức năng & Tích hợp (50 Test Cases) — AllConvert Rust

**Phiên bản kiểm thử:** `AllConvert-Rust v1.0.0` (`allconvert-core` + `release/AllConvert-Rust.exe`)  
**Bộ mã kiểm thử tự động:** `allconvert-core/tests/functional_50_suite.rs` (`TC-01..TC-48`) + Kiểm thử thực thi đầu-cuối trên file `.exe` (`TC-49..TC-50`)  
**Ngày thực hiện:** 09/12/2026  

---

## 1. Tổng hợp Kết quả Thực thi (Executive Summary)

| Nhóm chức năng | Phạm vi Test Case | Tổng số | Đạt (PASS) | Lỗi (FAIL) | Tỷ lệ đạt |
|---|---|---:|---:|---:|---:|
| **1. Image Engine & Định dạng ảnh** | `TC-01` → `TC-12` | 12 | 12 | 0 | **100%** |
| **2. PDF Engine (Tạo, Resize, Nén, PDFium)** | `TC-13` → `TC-22` | 10 | 10 | 0 | **100%** |
| **3. FFmpeg Engine (Audio / Video / GIF / HWAccel)** | `TC-23` → `TC-28` | 6 | 6 | 0 | **100%** |
| **4. Output Path Template Engine** | `TC-29` → `TC-34` | 6 | 6 | 0 | **100%** |
| **5. Radial Donut Wheel & Live Sync** | `TC-35` → `TC-40` | 6 | 6 | 0 | **100%** |
| **6. Settings, Star Lock & Queue Management** | `TC-41` → `TC-46` | 6 | 6 | 0 | **100%** |
| **7. Đa ngôn ngữ (VI/EN) & Quy chuẩn UI** | `TC-47` → `TC-48` | 2 | 2 | 0 | **100%** |
| **8. Kiểm thử E2E trên bản Release `.exe`** | `TC-49` → `TC-50` | 2 | 2 | 0 | **100%** |
| **TỔNG CỘNG** | **`TC-01` → `TC-50`** | **50** | **50** | **0** | **100%** |

- **Thời gian chạy 48 integration tests (`cargo test --test functional_50_suite`):** `0.82s` (`48 passed; 0 failed`)
- **Kết quả kiểm thử E2E bản Release `.exe`:** `TC-49` (`Startup = 118 ms`, `WorkingSet = 7.2 MB`, `Alive = True`), `TC-50` (`PNG → WEBP` hoàn tất trong `224 ms`, đầu ra hợp lệ).
- **Đánh giá chung:** **ĐẠT YÊU CẦU (50/50 PASS)** — Ứng dụng sẵn sàng vận hành ổn định trên môi trường Windows x64.

---

## 2. Danh sách chi tiết 50 Test Case & Kết quả Đánh giá

### Nhóm 1: Image Engine & Định dạng ảnh (`TC-01` → `TC-12`)

| Mã TC | Tên kịch bản kiểm thử | Đầu vào / Điều kiện | Kết quả kỳ vọng | Kết quả thực tế | Trạng thái |
|---|---|---|---|---|---|
| `TC-01` | Chuyển đổi `PNG → JPG` (`Q=85`) | Ảnh PNG nhiễu `160×120` | Tạo tệp `.jpg` hợp lệ, đúng kích thước `160×120` | Đọc lại bằng `image::open` đúng `160×120` | **PASS** |
| `TC-02` | Nén `WEBP` lossy (`Q=60`) sâu hơn lossless (`Q=100`) | Ảnh PNG nhiễu `200×200` | Dung lượng `lossy.webp < lossless.webp` | `libwebp` nén lossy nhỏ hơn rõ rệt | **PASS** |
| `TC-03` | Chuyển đổi `PNG → WEBP` lossless (`Q=100`) | Ảnh PNG `96×64` | Bảo toàn đúng kích thước `96×64`, giải mã không lỗi | Đúng `96×64` | **PASS** |
| `TC-04` | Xuất Windows `.ico` đa kích thước (`16..256px`) | Ảnh PNG `256×256` | File `.ico` hợp lệ chứa `>= 5` kích thước chuẩn | `ico::IconDir` đọc thành công `>= 5` entries | **PASS** |
| `TC-05` | Chuyển đổi `PNG → BMP` | Ảnh PNG `80×60` | File `.bmp` hợp lệ, đúng kích thước `80×60` | Đúng `80×60` | **PASS** |
| `TC-06` | Chuyển đổi `PNG → TIFF` | Ảnh PNG `80×60` | File `.tiff` hợp lệ, đúng kích thước `80×60` | Đúng `80×60` | **PASS** |
| `TC-07` | Chuyển đổi `PNG → GIF` | Ảnh PNG `80×60` | File `.gif` hợp lệ, đúng kích thước `80×60` | Đúng `80×60` | **PASS** |
| `TC-08` | Thu nhỏ ảnh theo tỷ lệ `50%` (Lanczos3) | Ảnh PNG `200×100`, `scale=50%` | Ảnh đầu ra đúng `100×50` | Đúng `100×50` | **PASS** |
| `TC-09` | Phóng to ảnh theo tỷ lệ `200%` (Lanczos3) | Ảnh PNG `100×80`, `scale=200%` | Ảnh đầu ra đúng `200×160` | Đúng `200×160` | **PASS** |
| `TC-10` | Xoay ảnh `90°` theo chiều kim đồng hồ | Ảnh PNG `200×100`, `rot=90°` | Đổi chiều kích thước thành `100×200` | Đúng `100×200` | **PASS** |
| `TC-11` | Xoay ảnh `180°` và `270°` | Ảnh PNG `160×90` | `180°` giữ `160×90`; `270°` đổi thành `90×160` | Đúng cả hai góc xoay | **PASS** |
| `TC-12` | Giải mã định dạng ảnh hiếm (`TGA`, `QOI` → `PNG`) | Tệp `.tga` & `.qoi` `64×48` | Giải mã và xuất `.png` chuẩn `64×48` | Đúng `64×48` cho cả 2 định dạng | **PASS** |

### Nhóm 2: PDF Engine — Tạo, Resize, Nén & Render PDFium (`TC-13` → `TC-22`)

| Mã TC | Tên kịch bản kiểm thử | Đầu vào / Điều kiện | Kết quả kỳ vọng | Kết quả thực tế | Trạng thái |
|---|---|---|---|---|---|
| `TC-13` | Chuyển `Ảnh → PDF` khổ `A4` dọc | Ảnh PNG `300×400` | `MediaBox` đạt `595.28 × 841.89 pt` (`±2 pt`) | Đúng chuẩn A4 Portrait | **PASS** |
| `TC-14` | Chuyển tệp văn bản dài `.txt → PDF` nhiều trang | Tệp `.txt` 120 dòng | Tự ngắt trang, sinh `>= 2` trang PDF hợp lệ | `lopdf` xác nhận `>= 2` trang | **PASS** |
| `TC-15` | Chuyển tệp Markdown `.md → PDF` | Tệp `.md` có tiêu đề & đoạn văn | Sinh tệp `.pdf` hợp lệ (`> 100 bytes`) | Tạo thành công, hợp lệ | **PASS** |
| `TC-16` | `PDF → PDF` Resize sang khổ `A4` | PDF khổ `Letter` | `MediaBox` mới `595.28 × 841.89 pt` | Đúng chuẩn A4 | **PASS** |
| `TC-17` | `PDF → PDF` Resize sang khổ `A5` dọc | PDF khổ `A4` | `MediaBox` mới `419.53 × 595.28 pt` | Đúng chuẩn A5 Portrait | **PASS** |
| `TC-18` | `PDF → PDF` Resize sang khổ `A3` ngang | PDF khổ `A4` | `MediaBox` mới `1190.55 × 841.89 pt` | Đúng chuẩn A3 Landscape | **PASS** |
| `TC-19` | `PDF → PDF` Resize sang `Letter` & `Legal` | PDF ảnh | `Legal` đạt `612.0 × 1008.0 pt` | Đúng chuẩn Legal | **PASS** |
| `TC-20` | `PDF → PDF` Resize kích thước tùy chỉnh (`mm`) | `100 × 150 mm` | `MediaBox` đạt `283.46 × 425.20 pt` | Đúng kích thước mm quy đổi | **PASS** |
| `TC-21` | `PDF → PDF` Scale `50%` + Nén ảnh nhúng JPEG | PDF chứa ảnh `600×600` (`Q=95`) | Kích thước trang giảm 50% & dung lượng file giảm rõ | Trang giảm đúng 50%, file nhẹ hơn | **PASS** |
| `TC-22` | `PDF → PNG` bằng `pdfium.dll` (không cần Ghostscript) | Tệp PDF A4, `96 DPI` | Render trực tiếp ra 1 tệp `.png` sắc nét (`> 200×200`) | Render thành công bằng PDFium native | **PASS** |

### Nhóm 3: FFmpeg Engine (`TC-23` → `TC-28`)

| Mã TC | Tên kịch bản kiểm thử | Đầu vào / Điều kiện | Kết quả kỳ vọng | Kết quả thực tế | Trạng thái |
|---|---|---|---|---|---|
| `TC-23` | Sinh tham số chuyển âm thanh `MP3` | `bitrate = 256 kbps` | Có `-vn`, `libmp3lame`, `256k` | Đầy đủ tham số chuẩn | **PASS** |
| `TC-24` | Sinh bộ lọc đổi tốc độ & cao độ âm thanh | `speed = 1.5x`, `pitch = +2` | Có `atempo=1.500` và `asetrate=44100` | Bộ lọc `-af` chính xác | **PASS** |
| `TC-25` | Sinh tham số âm thanh lossless (`FLAC` & `WAV`) | Đích `FLAC`, `WAV` | Codec `flac` và `pcm_s16le` | Chính xác cả 2 codec | **PASS** |
| `TC-26` | Sinh tham số tăng tốc GPU & CPU cho `MP4` | `NVENC`, `AMF`, `QSV`, `CPU` | Đúng `h264_nvenc`, `h264_amf`, `h264_qsv`, `libx264` + `CRF 21` | Khớp cả 4 chế độ | **PASS** |
| `TC-27` | Sinh tham số `Video → GIF` bảng màu 2-pass | `fps = 12`, `scale = 50%` | Có `fps=12`, `palettegen`, `paletteuse` | Đúng chuỗi filter GIF | **PASS** |
| `TC-28` | Tham số FFmpeg tùy chỉnh & xoay video `90°` | `rot = 90°`, `-movflags +faststart` | Có `transpose=1` và truyền nguyên tham số tùy chỉnh | Chính xác | **PASS** |

### Nhóm 4: Output Path Template Engine (`TC-29` → `TC-34`)

| Mã TC | Tên kịch bản kiểm thử | Đầu vào / Điều kiện | Kết quả kỳ vọng | Kết quả thực tế | Trạng thái |
|---|---|---|---|---|---|
| `TC-29` | Mẫu đường dẫn mặc định `(p)(f).(o)` | `C:\Data\img.png` → `jpg` | `C:\Data\img.jpg` | Khớp chính xác | **PASS** |
| `TC-30` | Biến in hoa `(F)`, `(I)`, `(O)` | `photo.png` → `webp` | `PHOTO_PNG_WEBP.webp` | Khớp chính xác | **PASS** |
| `TC-31` | Biến thư mục cha `(d0)` và thư mục ông `(d1)` | `C:\Root\2026\Trips\pic.jpg` | `2026_Trips_pic.png` | Khớp chính xác | **PASS** |
| `TC-32` | Biến chỉ số lô `(n:i)` và tổng số tệp `(n:c)` | Index `3 / 10` | `a_3_of_10.pdf` | Khớp chính xác | **PASS** |
| `TC-33` | Biến ngày giờ `(d:yyyyMMdd)` | Ngày hệ thống hiện tại | Tiền tố đúng 8 chữ số ngày hợp lệ | Đúng 8 chữ số | **PASS** |
| `TC-34` | Chống ghi đè tên tệp trùng (`ensure_unique`) | Đã có `dup.png`, `dup (1).png` | Tự tăng thành `dup (2).png` | Trả về `dup (2).png` | **PASS** |

### Nhóm 5: Radial Donut Wheel & Live Sync (`TC-35` → `TC-40`)

| Mã TC | Tên kịch bản kiểm thử | Đầu vào / Điều kiện | Kết quả kỳ vọng | Kết quả thực tế | Trạng thái |
|---|---|---|---|---|---|
| `TC-35` | Hit-test 4 hướng chính trên vòng tròn 8 lát cắt | 12h, 3h, 6h, 9h | Trả về đúng lát `0`, `2`, `4`, `6` | Khớp cả 4 góc | **PASS** |
| `TC-36` | Hit-test vùng tâm (hub) và vùng ngoài vòng xoay | `(0,0)` và `(200,0)` | Trả về `None` (không kích hoạt nhầm) | Trả về `None` | **PASS** |
| `TC-37` | Tự động nhận diện nhóm tệp (kể cả định dạng hiếm) | `psd, cr2, heic, exr, pdf, mp4, flac` | Phân loại đúng `Image / Document / Video / Audio` | Chính xác 100% | **PASS** |
| `TC-38` | Cấu trúc mặc định của `RadialWheelConfig` | Khởi tạo mặc định | Mỗi nhóm có 2 Face × 8 lát cắt | Đúng 4 nhóm × 2 × 8 | **PASS** |
| `TC-39` | Thêm / Xóa Face và Khôi phục mặc định theo nhóm | Thêm Face 3 → Xóa → Sửa tên → Reset | Số Face cập nhật đúng, Reset trả lại mặc định | Hoạt động chính xác | **PASS** |
| `TC-40` | Đồng bộ runtime 2 chiều Preset ↔ Radial Wheel | Sửa Preset → đồng bộ sang Slice; sửa Slice → ngược về Preset; xóa Preset → tự Unlink | Cả 2 chiều đồng bộ tức thì, xóa Preset không gây lỗi | Đạt cả 3 pha kiểm thử | **PASS** |

### Nhóm 6: Settings, Preset Star Lock & Queue Management (`TC-41` → `TC-46`)

| Mã TC | Tên kịch bản kiểm thử | Đầu vào / Điều kiện | Kết quả kỳ vọng | Kết quả thực tế | Trạng thái |
|---|---|---|---|---|---|
| `TC-41` | Xuất & Nhập danh sách Preset dạng JSON | 17 preset mặc định | Round-trip bảo toàn đủ số lượng và tên Preset | Khớp 100% | **PASS** |
| `TC-42` | Bảo vệ Preset gắn sao (`is_starred`) | Mặc định `false`, bật `true` rồi serialize JSON | Bảo toàn trạng thái `is_starred = true` sau khi đọc lại | Khớp chính xác | **PASS** |
| `TC-43` | Chạy hàng đợi song song đa luồng (`4 workers`) | 4 tệp PNG đồng thời → JPG | Cả 4 tác vụ chuyển sang `Completed` và tạo đủ 4 file đích | Hoàn tất 4/4 tệp | **PASS** |
| `TC-44` | Chọn nhiều mục trong hàng đợi để xóa (`remove_jobs`) | Hàng đợi 3 mục, chọn xóa mục 0 và 2 | Chỉ còn lại đúng mục 1 | Còn đúng mục 1 | **PASS** |
| `TC-45` | Xóa lẻ từng mục (`remove_job`) và dọn đã xong | Hàng đợi 2 mục | Xóa lẻ còn 1; `clear_finished` về 0 | Chính xác | **PASS** |
| `TC-46` | Hậu xử lý `MoveInArchiveFolder` | Tệp nguồn sau chuyển đổi | Di chuyển tệp gốc vào thư mục `Conversion Archives` | Đã chuyển đúng vị trí | **PASS** |

### Nhóm 7: Đa ngôn ngữ (VI/EN) & Quy chuẩn UI (`TC-47` → `TC-48`)

| Mã TC | Tên kịch bản kiểm thử | Đầu vào / Điều kiện | Kết quả kỳ vọng | Kết quả thực tế | Trạng thái |
|---|---|---|---|---|---|
| `TC-47` | Đối chiếu khóa dịch đầy đủ `vi-VN` & `en-US` | 49 khóa UI cốt lõi (Header, Settings, Wheel, Help) | Không có khóa nào trả về `"???"` ở cả 2 ngôn ngữ | 49/49 khóa đầy đủ | **PASS** |
| `TC-48` | Tuân thủ quy tắc UI Pro Max (0 emoji trong UI) | Toàn bộ chuỗi `vi-VN` và `en-US` | Không tồn tại ký tự Unicode emoji `>= U+1F300` | 0 ký tự emoji | **PASS** |

### Nhóm 8: Kiểm thử Thực thi Đầu-Cuối trên Bản Release `.exe` (`TC-49` → `TC-50`)

| Mã TC | Tên kịch bản kiểm thử | Đầu vào / Điều kiện | Kết quả kỳ vọng | Kết quả thực tế | Trạng thái |
|---|---|---|---|---|---|
| `TC-49` | Khởi chạy thực tế `AllConvert-Rust.exe` & tối ưu RAM | Chạy trực tiếp `release/AllConvert-Rust.exe` | Mở cửa sổ `< 200 ms`, không crash, `WorkingSet < 20 MB` | `Alive=True`, `Startup=118 ms`, `WorkingSet=7.2 MB` | **PASS** |
| `TC-50` | Chuyển đổi đầu-cuối qua CLI `--convert "To Webp"` | Ảnh PNG `800×600` qua dòng lệnh `.exe` | Tự tạo tệp `tc50.webp` hợp lệ trên ổ đĩa `< 2s` | Hoàn tất trong `224 ms`, xuất `tc50.webp` (`0.9 KB`) | **PASS** |

---

## 3. Đánh giá Chất lượng Tổng thể & Khuyến nghị

1. **Độ ổn định và bao phủ chức năng:** Toàn bộ **50/50 test case đều PASS (100%)**, bao phủ đầy đủ từ lõi xử lý ảnh/PDF/FFmpeg, mẫu đặt tên tệp, hình học vòng xoay Radial Wheel, đồng bộ 2 chiều Preset Studio, quản lý hàng đợi đa luồng cho tới kiểm thử thực thi trực tiếp trên bản phát hành `AllConvert-Rust.exe`.
2. **Hiệu năng kiểm thử thực tế:** 48 ca kiểm thử tích hợp lõi hoàn tất trong `0.82s`; bản thực thi release khởi động ổn định với mức RAM vật lý chạy ngầm chỉ `7.2 MB` (dưới ngưỡng `20 MB` mục tiêu) và chuyển đổi CLI hoàn tất trong `224 ms`.
3. **Cách chạy lại toàn bộ bộ 48 test tích hợp tự động:**
   ```powershell
   Set-Location d:\Projects\AllConvert\allconvert-rust
   cargo test --test functional_50_suite
   ```
