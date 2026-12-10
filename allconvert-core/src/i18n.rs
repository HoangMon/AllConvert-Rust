use crate::models::{
    HardwareAccelerationMode, InputPostConversionAction, PdfFitMode, PdfPageOrientation,
    PdfPageSizeMode,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Vi,
    En,
}

impl Lang {
    pub fn from_code(code: &str) -> Self {
        if code.eq_ignore_ascii_case("en-US") || code.eq_ignore_ascii_case("en") {
            Lang::En
        } else {
            Lang::Vi
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Lang::Vi => "vi-VN",
            Lang::En => "en-US",
        }
    }
}

pub fn tr(lang: Lang, key: &str) -> &'static str {
    match lang {
        Lang::Vi => tr_vi(key),
        Lang::En => tr_en(key),
    }
}

pub fn tr_pdf_size(lang: Lang, mode: PdfPageSizeMode) -> &'static str {
    match (lang, mode) {
        (Lang::Vi, PdfPageSizeMode::Original) => "Giữ nguyên kích thước",
        (Lang::Vi, PdfPageSizeMode::A4) => "A4 (210 x 297 mm)",
        (Lang::Vi, PdfPageSizeMode::A5) => "A5 (148 x 210 mm)",
        (Lang::Vi, PdfPageSizeMode::A3) => "A3 (297 x 420 mm)",
        (Lang::Vi, PdfPageSizeMode::Letter) => "Letter (216 x 279 mm)",
        (Lang::Vi, PdfPageSizeMode::Legal) => "Legal (216 x 356 mm)",
        (Lang::Vi, PdfPageSizeMode::CustomMm) => "Tùy chỉnh (mm)",
        (Lang::Vi, PdfPageSizeMode::ScalePercent) => "Tỷ lệ phần trăm (%)",
        (Lang::En, PdfPageSizeMode::Original) => "Keep Original",
        (Lang::En, PdfPageSizeMode::A4) => "A4 (210 x 297 mm)",
        (Lang::En, PdfPageSizeMode::A5) => "A5 (148 x 210 mm)",
        (Lang::En, PdfPageSizeMode::A3) => "A3 (297 x 420 mm)",
        (Lang::En, PdfPageSizeMode::Letter) => "Letter (216 x 279 mm)",
        (Lang::En, PdfPageSizeMode::Legal) => "Legal (216 x 356 mm)",
        (Lang::En, PdfPageSizeMode::CustomMm) => "Custom (mm)",
        (Lang::En, PdfPageSizeMode::ScalePercent) => "Scale Percent (%)",
    }
}

pub fn tr_pdf_orientation(lang: Lang, ori: PdfPageOrientation) -> &'static str {
    match (lang, ori) {
        (Lang::Vi, PdfPageOrientation::Auto) => "Tự động",
        (Lang::Vi, PdfPageOrientation::Portrait) => "Dọc (Portrait)",
        (Lang::Vi, PdfPageOrientation::Landscape) => "Ngang (Landscape)",
        (Lang::En, PdfPageOrientation::Auto) => "Auto",
        (Lang::En, PdfPageOrientation::Portrait) => "Portrait",
        (Lang::En, PdfPageOrientation::Landscape) => "Landscape",
    }
}

pub fn tr_pdf_fit(lang: Lang, fit: PdfFitMode) -> &'static str {
    match (lang, fit) {
        (Lang::Vi, PdfFitMode::Contain) => "Vừa khung (giữ tỷ lệ)",
        (Lang::Vi, PdfFitMode::Cover) => "Phủ kín (cắt thừa)",
        (Lang::Vi, PdfFitMode::Stretch) => "Kéo giãn đầy trang",
        (Lang::En, PdfFitMode::Contain) => "Contain (Keep Ratio)",
        (Lang::En, PdfFitMode::Cover) => "Cover (Crop Excess)",
        (Lang::En, PdfFitMode::Stretch) => "Stretch to Fill",
    }
}

pub fn tr_hw_accel(lang: Lang, hw: HardwareAccelerationMode) -> &'static str {
    match (lang, hw) {
        (Lang::Vi, HardwareAccelerationMode::Auto) => "Tự động",
        (Lang::Vi, HardwareAccelerationMode::None) => "CPU (Phần mềm)",
        (Lang::Vi, HardwareAccelerationMode::Nvenc) => "NVIDIA NVENC",
        (Lang::Vi, HardwareAccelerationMode::Amf) => "AMD AMF",
        (Lang::Vi, HardwareAccelerationMode::Qsv) => "Intel QuickSync",
        (Lang::En, HardwareAccelerationMode::Auto) => "Auto",
        (Lang::En, HardwareAccelerationMode::None) => "CPU (Software)",
        (Lang::En, HardwareAccelerationMode::Nvenc) => "NVIDIA NVENC",
        (Lang::En, HardwareAccelerationMode::Amf) => "AMD AMF",
        (Lang::En, HardwareAccelerationMode::Qsv) => "Intel QuickSync",
    }
}

pub fn tr_post_action(lang: Lang, act: InputPostConversionAction) -> &'static str {
    match (lang, act) {
        (Lang::Vi, InputPostConversionAction::None) => "Giữ nguyên tệp gốc",
        (Lang::Vi, InputPostConversionAction::MoveInArchiveFolder) => "Chuyển vào thư mục Archive",
        (Lang::Vi, InputPostConversionAction::MoveToRecycleBin) => "Đưa vào Thùng rác",
        (Lang::Vi, InputPostConversionAction::Delete) => "Xóa vĩnh viễn",
        (Lang::En, InputPostConversionAction::None) => "Keep Original",
        (Lang::En, InputPostConversionAction::MoveInArchiveFolder) => "Move to Archive Folder",
        (Lang::En, InputPostConversionAction::MoveToRecycleBin) => "Move to Recycle Bin",
        (Lang::En, InputPostConversionAction::Delete) => "Delete Permanently",
    }
}

fn tr_vi(key: &str) -> &'static str {
    match key {
        "app.title" => "AllConvert Rust",
        "app.subtitle" => "Chuyển đổi tệp tốc độ cao bằng Rust",
        "nav.convert" => "Chuyển đổi",
        "nav.wheel" => "Vòng xoay",
        "nav.settings" => "Cài đặt",
        "nav.diagnostics" => "Nhật ký",
        "nav.help" => "Hướng dẫn",
        "btn.add_files" => "+ Thêm tệp...",
        "btn.clear_done" => "Dọn đã xong",
        "btn.select_all" => "Chọn tất cả",
        "btn.deselect_all" => "Bỏ chọn",
        "btn.delete_selected" => "Xóa đã chọn",
        "btn.remove_item" => "Xóa",
        "btn.cancel_all" => "Hủy tất cả",
        "btn.open_folder" => "Mở thư mục",
        "btn.retry" => "Thử lại",
        "btn.save" => "Lưu cài đặt",
        "btn.reset_defaults" => "Khôi phục mặc định",
        "btn.new_preset" => "+ Tạo Preset",
        "btn.duplicate" => "Nhân bản",
        "btn.delete" => "Xóa",
        "btn.star" => "Gắn sao",
        "btn.unstar" => "Bỏ sao",
        "btn.import" => "Nhập JSON",
        "btn.export" => "Xuất JSON",
        "btn.install_ctx" => "Cài menu chuột phải Explorer",
        "btn.uninstall_ctx" => "Gỡ menu chuột phải Explorer",
        "btn.download_ffmpeg" => "Tải FFmpeg tự động (1-click)",
        "btn.light_mode" => "Sáng",
        "btn.dark_mode" => "Tối",
        "label.target_preset" => "Cấu hình đích:",
        "label.drop_hint" => "Kéo thả tệp vào đây hoặc bấm vào lát cắt trên vòng xoay nhanh",
        "label.drop_subhint" => "Hỗ trợ Ảnh (PNG/JPG/WEBP/ICO/TIFF/BMP/GIF), PDF (Resize/Nén/Ảnh), Video & Âm thanh",
        "label.pdf_bar_title" => "Tùy chỉnh nhanh PDF Resize & Nén",
        "label.page_size" => "Khổ giấy:",
        "label.orientation" => "Hướng:",
        "label.fit_mode" => "Vừa khung:",
        "label.scale_pct" => "Tỷ lệ (%):",
        "label.width_mm" => "Rộng (mm):",
        "label.height_mm" => "Cao (mm):",
        "label.margin_mm" => "Lề (mm):",
        "label.compress_images" => "Nén ảnh nhúng trong PDF",
        "label.quality" => "Chất lượng:",
        "label.queue_title" => "Hàng đợi chuyển đổi",
        "label.queue_empty" => "Chưa có tác vụ nào. Kéo thả tệp hoặc chọn '+ Thêm tệp...' để bắt đầu.",
        "status.queued" => "Đang chờ",
        "status.running" => "Đang xử lý",
        "status.completed" => "Hoàn tất",
        "status.failed" => "Lỗi",
        "status.canceled" => "Đã hủy",
        "settings.tab_general" => "Cài đặt chung",
        "settings.tab_presets" => "Quản lý Preset",
        "settings.tab_wheel" => "Tùy chỉnh Vòng xoay",
        "wheel.category" => "Nhóm tệp:",
        "wheel.faces" => "Các mặt (Face):",
        "wheel.add_face" => "+ Thêm Face",
        "wheel.delete_face" => "Xóa Face",
        "wheel.face_title" => "Tên Face:",
        "wheel.slices" => "Các lát cắt trên Face",
        "wheel.add_slice" => "+ Thêm lát cắt",
        "wheel.reset_category" => "Khôi phục mặc định",
        "wheel.slice_label" => "Nhãn chính:",
        "wheel.slice_sub" => "Phụ đề:",
        "wheel.pick_preset" => "Áp dụng từ Preset có sẵn:",
        "wheel.live_preview" => "Xem trước trực tiếp (bấm lát cắt để chỉnh)",
        "settings.language" => "Ngôn ngữ giao diện:",
        "settings.theme" => "Giao diện:",
        "settings.max_jobs" => "Số luồng xử lý song song:",
        "settings.hw_accel" => "Tăng tốc phần cứng (FFmpeg):",
        "settings.post_action" => "Sau khi chuyển đổi tệp gốc:",
        "settings.start_windows" => "Khởi động cùng Windows (chạy nền)",
        "settings.ctrl_drag" => "Mở nhanh Vòng xoay ở mọi nơi khi giữ Ctrl + kéo tệp (Explorer / Desktop)",
        "settings.windows_integration" => "Tích hợp Windows & Công cụ",
        "settings.ffmpeg_status" => "Trạng thái FFmpeg:",
        "settings.pdfium_status" => "Trạng thái PDFium (PDF -> Ảnh):",
        "settings.preset_name" => "Tên Preset:",
        "settings.output_format" => "Định dạng đầu ra:",
        "settings.input_exts" => "Định dạng đầu vào (cách nhau bằng dấu phẩy):",
        "settings.template" => "Mẫu tên tệp đầu ra:",
        "settings.template_preview" => "Xem trước đường dẫn:",
        "settings.image_scale" => "Thu phóng ảnh/video (%):",
        "settings.rotation" => "Xoay góc (độ):",
        "settings.audio_bitrate" => "Bitrate âm thanh (kbps):",
        "settings.audio_speed" => "Tốc độ âm thanh (x):",
        "settings.video_crf" => "Chất lượng Video (CRF, thấp = nét):",
        "settings.custom_ffmpeg" => "Tham số FFmpeg tùy chỉnh:",
        "donut.flip_hint" => "Tab hoặc cuộn chuột để đổi mặt",
        "donut.esc_hint" => "Bấm lát cắt để chuyển đổi • Esc để đóng",
        "donut.face.image_formats" => "Định dạng ảnh nhanh",
        "donut.face.image_resize" => "Thu nhỏ & tối ưu ảnh",
        "donut.face.pdf_tools" => "Resize PDF & xuất ảnh",
        "donut.face.pdf_extra" => "Công cụ PDF mở rộng",
        "donut.face.video_formats" => "Chuyển đổi Video & tách âm",
        "donut.face.video_extra" => "Video & âm thanh mở rộng",
        "donut.face.audio_formats" => "Định dạng âm thanh",
        "donut.face.audio_extra" => "Bitrate & tốc độ âm thanh",
        "diag.title" => "Nhật ký hệ thống & Chẩn đoán",
        "diag.clear" => "Xóa nhật ký",
        "diag.copy" => "Sao chép",
        "diag.report_github" => "Báo lỗi lên GitHub",
        "help.title" => "Hướng dẫn nhanh & Phím tắt",
        "help.shortcuts" => "Phím tắt bàn phím",
        "help.templates" => "Biến mẫu tên tệp đầu ra",
        "help.sc.open" => "Thêm tệp để chuyển đổi nhanh",
        "help.sc.wheel" => "Mở hoặc đóng Vòng xoay Radial",
        "help.sc.ctrl_drag" => "Giữ Ctrl + kéo tệp ở Explorer / Desktop để mở ngay Vòng xoay tại con trỏ",
        "help.sc.flip" => "Đổi mặt Vòng xoay Radial (Face 1, 2, ...)",
        "help.sc.delete" => "Xóa các mục đang tích chọn trong hàng đợi",
        "help.sc.settings" => "Mở màn hình Cài đặt",
        "help.sc.logs" => "Mở nhanh tab Nhật ký & Chẩn đoán",
        "help.sc.esc" => "Quay lại màn hình Chuyển đổi / đóng Vòng xoay",
        "help.tpl.p" => "Thư mục chứa tệp gốc",
        "help.tpl.pk" => "Thư mục Desktop, Pictures, Videos, Music của người dùng",
        "help.tpl.f" => "Tên tệp không kèm phần mở rộng (giữ nguyên / IN HOA)",
        "help.tpl.o" => "Đuôi tệp đầu ra (chữ thường / IN HOA)",
        "help.tpl.i" => "Đuôi tệp đầu vào (chữ thường / IN HOA)",
        "help.tpl.d" => "Tên thư mục cha (d0) / thư mục ông (d1)",
        "help.tpl.n" => "Số thứ tự tệp trong lô / tổng số tệp",
        "help.tpl.date" => "Ngày giờ hiện tại theo định dạng tùy chọn",
        "msg.saved" => "Đã lưu cài đặt thành công.",
        "msg.preset_starred_locked" => "Preset đang gắn sao — hãy bỏ gắn sao trước khi xóa.",
        "msg.ctx_installed" => "Đã cài đặt menu chuột phải Windows Explorer.",
        "msg.ctx_uninstalled" => "Đã gỡ menu chuột phải Windows Explorer.",
        "msg.ffmpeg_ready" => "Sẵn sàng",
        "msg.ffmpeg_missing" => "Chưa cài đặt (cần cho Video/Âm thanh)",
        "msg.ffmpeg_downloading" => "Đang tải FFmpeg",
        "msg.ffmpeg_extracting" => "Đang giải nén FFmpeg...",
        "msg.ffmpeg_installing" => "Đang hoàn tất cài đặt FFmpeg...",
        "msg.pdfium_ready" => "Sẵn sàng (Native PDFium)",
        "msg.pdfium_missing" => "Chưa tìm thấy pdfium.dll",
        _ => "???",
    }
}

fn tr_en(key: &str) -> &'static str {
    match key {
        "app.title" => "AllConvert Rust",
        "app.subtitle" => "High-speed native Rust file converter",
        "nav.convert" => "Convert",
        "nav.wheel" => "Radial Wheel",
        "nav.settings" => "Settings",
        "nav.diagnostics" => "Diagnostics",
        "nav.help" => "Help",
        "btn.add_files" => "+ Add Files...",
        "btn.clear_done" => "Clear Finished",
        "btn.select_all" => "Select All",
        "btn.deselect_all" => "Deselect",
        "btn.delete_selected" => "Remove Selected",
        "btn.remove_item" => "Remove",
        "btn.cancel_all" => "Cancel All",
        "btn.open_folder" => "Open Folder",
        "btn.retry" => "Retry",
        "btn.save" => "Save Settings",
        "btn.reset_defaults" => "Reset Defaults",
        "btn.new_preset" => "+ New Preset",
        "btn.duplicate" => "Duplicate",
        "btn.delete" => "Delete",
        "btn.star" => "Star",
        "btn.unstar" => "Unstar",
        "btn.import" => "Import JSON",
        "btn.export" => "Export JSON",
        "btn.install_ctx" => "Install Explorer Context Menu",
        "btn.uninstall_ctx" => "Uninstall Explorer Context Menu",
        "btn.download_ffmpeg" => "Auto-Download FFmpeg (1-click)",
        "btn.light_mode" => "Light",
        "btn.dark_mode" => "Dark",
        "label.target_preset" => "Target Preset:",
        "label.drop_hint" => "Drop files here or click a slice on the quick radial wheel",
        "label.drop_subhint" => "Supports Images (PNG/JPG/WEBP/ICO/TIFF/BMP/GIF), PDF (Resize/Compress/Image), Video & Audio",
        "label.pdf_bar_title" => "Quick PDF Resize & Compress",
        "label.page_size" => "Page Size:",
        "label.orientation" => "Orientation:",
        "label.fit_mode" => "Fit Mode:",
        "label.scale_pct" => "Scale (%):",
        "label.width_mm" => "Width (mm):",
        "label.height_mm" => "Height (mm):",
        "label.margin_mm" => "Margin (mm):",
        "label.compress_images" => "Compress embedded PDF images",
        "label.quality" => "Quality:",
        "label.queue_title" => "Conversion Queue",
        "label.queue_empty" => "No jobs yet. Drop files or click '+ Add Files...' to start.",
        "status.queued" => "Queued",
        "status.running" => "Running",
        "status.completed" => "Done",
        "status.failed" => "Failed",
        "status.canceled" => "Canceled",
        "settings.tab_general" => "General",
        "settings.tab_presets" => "Preset Studio",
        "settings.tab_wheel" => "Radial Wheel",
        "wheel.category" => "File Category:",
        "wheel.faces" => "Faces:",
        "wheel.add_face" => "+ Add Face",
        "wheel.delete_face" => "Delete Face",
        "wheel.face_title" => "Face Title:",
        "wheel.slices" => "Slices on Face",
        "wheel.add_slice" => "+ Add Slice",
        "wheel.reset_category" => "Reset Category",
        "wheel.slice_label" => "Primary Label:",
        "wheel.slice_sub" => "Subtitle:",
        "wheel.pick_preset" => "Load from Preset:",
        "wheel.live_preview" => "Live Preview (click a slice to edit)",
        "settings.language" => "Interface Language:",
        "settings.theme" => "Theme:",
        "settings.max_jobs" => "Max Parallel Workers:",
        "settings.hw_accel" => "Hardware Acceleration (FFmpeg):",
        "settings.post_action" => "After Converting Source File:",
        "settings.start_windows" => "Start with Windows (background)",
        "settings.ctrl_drag" => "Enable Global Radial Wheel on Ctrl + Drag anywhere (Explorer / Desktop)",
        "settings.windows_integration" => "Windows Integration & Tools",
        "settings.ffmpeg_status" => "FFmpeg Status:",
        "settings.pdfium_status" => "PDFium Status (PDF -> Image):",
        "settings.preset_name" => "Preset Name:",
        "settings.output_format" => "Output Format:",
        "settings.input_exts" => "Input Extensions (comma-separated):",
        "settings.template" => "Output Filename Template:",
        "settings.template_preview" => "Path Preview:",
        "settings.image_scale" => "Image/Video Scale (%):",
        "settings.rotation" => "Rotation (deg):",
        "settings.audio_bitrate" => "Audio Bitrate (kbps):",
        "settings.audio_speed" => "Audio Speed (x):",
        "settings.video_crf" => "Video Quality (CRF, lower = sharper):",
        "settings.custom_ffmpeg" => "Custom FFmpeg Args:",
        "donut.flip_hint" => "Tab or Mouse Wheel to flip face",
        "donut.esc_hint" => "Click a slice to convert • Esc to close",
        "donut.face.image_formats" => "Quick Image Formats",
        "donut.face.image_resize" => "Image Resize & Optimize",
        "donut.face.pdf_tools" => "PDF Resize & Export",
        "donut.face.pdf_extra" => "Extended PDF Tools",
        "donut.face.video_formats" => "Video Convert & Extract Audio",
        "donut.face.video_extra" => "Extended Video & Audio",
        "donut.face.audio_formats" => "Audio Formats",
        "donut.face.audio_extra" => "Audio Bitrate & Speed",
        "diag.title" => "System Diagnostics & Logs",
        "diag.clear" => "Clear Logs",
        "diag.copy" => "Copy All",
        "diag.report_github" => "Report Issue on GitHub",
        "help.title" => "Quick Guide & Shortcuts",
        "help.shortcuts" => "Keyboard Shortcuts",
        "help.templates" => "Output Path Template Tokens",
        "help.sc.open" => "Add files for quick conversion",
        "help.sc.wheel" => "Toggle Radial Donut Wheel view",
        "help.sc.ctrl_drag" => "Hold Ctrl + drag files anywhere in Explorer / Desktop to pop up the Radial Wheel at cursor",
        "help.sc.flip" => "Flip Radial Wheel face (Face 1, 2, ...)",
        "help.sc.delete" => "Remove checked items from the conversion queue",
        "help.sc.settings" => "Open Settings",
        "help.sc.logs" => "Jump directly to Diagnostics & Logs tab",
        "help.sc.esc" => "Return to Convert view / close overlay",
        "help.tpl.p" => "Source file parent directory",
        "help.tpl.pk" => "User Desktop, Pictures, Videos, or Music folder",
        "help.tpl.f" => "Filename without extension (original / UPPERCASE)",
        "help.tpl.o" => "Output extension (lowercase / UPPERCASE)",
        "help.tpl.i" => "Input extension (lowercase / UPPERCASE)",
        "help.tpl.d" => "Parent folder name (d0) / grandparent folder name (d1)",
        "help.tpl.n" => "1-based batch index / total file count",
        "help.tpl.date" => "Current date/time using custom format",
        "msg.saved" => "Settings saved successfully.",
        "msg.preset_starred_locked" => "Starred preset is protected — unstar it before deleting.",
        "msg.ctx_installed" => "Windows Explorer context menu installed.",
        "msg.ctx_uninstalled" => "Windows Explorer context menu removed.",
        "msg.ffmpeg_ready" => "Ready",
        "msg.ffmpeg_missing" => "Not installed (required for Video/Audio)",
        "msg.ffmpeg_downloading" => "Downloading FFmpeg",
        "msg.ffmpeg_extracting" => "Extracting FFmpeg...",
        "msg.ffmpeg_installing" => "Finalizing FFmpeg installation...",
        "msg.pdfium_ready" => "Ready (Native PDFium)",
        "msg.pdfium_missing" => "pdfium.dll not found",
        _ => "???",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vi_and_en_have_parity_and_zero_emojis() {
        let keys = [
            "app.title",
            "nav.convert",
            "nav.wheel",
            "nav.settings",
            "btn.add_files",
            "label.pdf_bar_title",
            "settings.start_windows",
            "donut.face.pdf_tools",
            "msg.saved",
        ];
        for k in keys {
            let vi = tr(Lang::Vi, k);
            let en = tr(Lang::En, k);
            assert_ne!(vi, "???", "Missing VI key: {k}");
            assert_ne!(en, "???", "Missing EN key: {k}");
            // Ensure zero emoji codepoints
            assert!(!vi.chars().any(|c| (c as u32) >= 0x1F300));
            assert!(!en.chars().any(|c| (c as u32) >= 0x1F300));
        }
    }
}
