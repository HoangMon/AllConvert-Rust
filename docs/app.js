(() => {
  const I18N = {
    vi: {
      "nav.features": "Tính năng",
      "nav.benchmarks": "Hiệu năng",
      "nav.formats": "Định dạng",
      "nav.download": "Tải xuống",
      "nav.cta": "Tải v1.1.0R",
      "hero.meta": "Windows 10 / 11 x64 · 10.91 MB · Không cần runtime",
      "hero.title": "Chuyển đổi tệp trực tiếp từ Windows Explorer trong 30 ms",
      "hero.desc":
        "AllConvert Rust xử lý ảnh, PDF, video và âm thanh bằng mã máy native. Giữ phím tắt trên tệp bất kỳ để gọi vòng xoay chuyển đổi, hoặc dùng menu chuột phải lọc đúng theo đuôi tệp mà không cần quyền quản trị.",
      "sc.drag": "Mở vòng xoay nhanh",
      "sc.tab": "Đổi mặt preset",
      "sc.esc": "Hủy",
      "hero.download": "Tải AllConvert-Rust.exe",
      "hero.github": "Xem mã nguồn GitHub",
      "wheel.hint": "Di chuột vào lát cắt, cuộn để đổi mặt hoặc bấm để mô phỏng",
      "wheel.cancel": "Đã hủy thao tác tại tâm vòng xoay",
      "wheel.converting": "Đang mô phỏng chuyển đổi sang",
      "wheel.done": "Hoàn tất chuyển đổi mẫu sang",
      "stat.size_lbl": "Tệp thực thi",
      "stat.size_cmp": "Nhỏ hơn 8.2× so với bản C#",
      "stat.warm_lbl": "Khởi động ấm",
      "stat.warm_cmp": "Nhanh hơn 18.3× so với 548 ms",
      "stat.ram_lbl": "RAM chạy nền",
      "stat.ram_cmp": "Thấp hơn 29.0× so với 148.1 MB",
      "stat.test_lbl": "Kiểm thử tự động",
      "stat.test_cmp": "50/50 test case · 0 cảnh báo Clippy",
      "cap.title": "Kiến trúc cho thao tác tức thì trên Windows",
      "cap.sub":
        "Tách gọn thành hai crate Rust (allconvert-core và allconvert-app), tối ưu trực tiếp trên Win32 API và giữ bộ nhớ chạy nền ở mức tối thiểu.",
      "f1.title": "Vòng xoay Ctrl + Drag chỉ kích hoạt trên tệp",
      "f1.desc":
        "Chỉ bật khi kéo từ Windows Explorer hoặc Desktop, loại trừ trình duyệt, ô nhập văn bản và hộp thoại mở tệp. Di vào tâm để hủy, theo dõi tiến trình trực tiếp trên vòng tròn.",
      "f2.title": "PDF Engine thuần Rust và PDFium gốc",
      "f2.desc":
        "Đổi khổ giấy A4, A5, A3, Letter, Legal hoặc kích thước mm tùy chỉnh mà giữ nguyên vector, nén ảnh JPEG nhúng và xuất PDF ra ảnh bằng pdfium.dll mà không cần Ghostscript.",
      "f3.title": "Google libwebp, PSD và hơn 400 định dạng RAW",
      "f3.desc":
        "Nén WebP lossy từ chất lượng 1 đến 99 và lossless ở 100, đọc PSD thuần Rust, giải mã RAW máy ảnh (CR2, NEF, ARW, DNG), HEIC, AVIF, EXR và xuất đa kích cỡ ICO.",
      "f4.title": "Chạy độc lập, Zero-Admin và IPC xác thực",
      "f4.desc":
        "Liên kết tĩnh +crt-static không cần VC++ Redistributable, tự chuyển dự phòng OpenGL sang DirectX 12/WARP trên máy ảo, menu chuột phải HKCU lọc đúng đuôi tệp và IPC nội bộ có token.",
      "f5.title": "Một cửa sổ hàng đợi và khay hệ thống",
      "f5.desc":
        "Chọn nhiều tệp trong Explorer chỉ mở duy nhất một hàng đợi chạy song song rồi tự ẩn khi xong. Hộp thoại chọn tệp chạy trên luồng nền nên giao diện không bao giờ bị chặn.",
      "f6.title": "Tự cập nhật GitHub Releases và tự tải FFmpeg",
      "f6.desc":
        "Kiểm tra bản phát hành mới (.exe, .zip, .rar), kiểm tra header PE và tự ghi đè an toàn bằng NTFS live rename rồi khởi động lại. FFmpeg tự luân phiên 3 máy chủ nếu quá tải.",
      "bench.title": "Đo đạc thực nghiệm: Rust v1.1.0R so với C# .NET 8",
      "bench.sub":
        "Chạy tuần tự trên cùng máy Windows x64 (Intel Core i7-11800H, 15.6 GB RAM) với cùng tệp thử nghiệm PNG 2400×1600 (625.3 KB).",
      "bench.m_size": "Dung lượng tệp .exe",
      "bench.m_warm": "Khởi động ấm (N = 3)",
      "bench.m_cold": "Khởi động lạnh (Run #1)",
      "bench.m_ram": "RAM vật lý chạy nền (WorkingSet)",
      "bench.e2e_title": "Chuyển đổi đầu-cuối (PNG 2400×1600)",
      "tbl.task": "Tác vụ",
      "tbl.speed": "Tỉ lệ",
      "bench.note":
        "Dung lượng tệp đầu ra của bản Rust nhỏ hơn 9.2% với JPG (209.9 KB so với 231.2 KB), nhỏ hơn 9.6% với PDF (192.4 KB so với 212.9 KB) và tương đương tuyệt đối với WebP lossy (55.6 KB).",
      "bench.read_report": "Xem báo cáo BENCHMARK.md",
      "bench.read_tests": "Xem 50 Test Cases (100% đạt)",
      "formats.title": "Định dạng hỗ trợ",
      "formats.sub":
        "Xử lý ảnh và PDF trực tiếp không cần cài công cụ ngoài; video và âm thanh sử dụng FFmpeg tự tải một chạm.",
      "formats.img": "Hình ảnh & RAW",
      "formats.pdf": "Tài liệu & PDF",
      "formats.vid": "Video",
      "formats.aud": "Âm thanh",
      "dl.title": "Tải AllConvert Rust v1.1.0R cho Windows x64",
      "dl.desc":
        "Chạy trực tiếp AllConvert-Rust.exe mà không cần cài đặt, không cần .NET Runtime hay Visual C++ Redistributable.",
      "dl.btn": "Tải từ GitHub Releases",
    },
    en: {
      "nav.features": "Features",
      "nav.benchmarks": "Benchmarks",
      "nav.formats": "Formats",
      "nav.download": "Download",
      "nav.cta": "Download v1.1.0R",
      "hero.meta": "Windows 10 / 11 x64 · 10.91 MB · No runtime required",
      "hero.title": "Convert files directly from Windows Explorer in 30 ms",
      "hero.desc":
        "AllConvert Rust processes images, PDFs, video, and audio in native machine code. Hold the shortcut on any file to summon the radial wheel, or use the per-extension Explorer context menu without Administrator privileges.",
      "sc.drag": "Open radial wheel",
      "sc.tab": "Flip preset face",
      "sc.esc": "Cancel",
      "hero.download": "Download AllConvert-Rust.exe",
      "hero.github": "View source on GitHub",
      "wheel.hint": "Hover a slice, scroll to flip face, or click to simulate",
      "wheel.cancel": "Canceled at center hub",
      "wheel.converting": "Simulating conversion to",
      "wheel.done": "Sample conversion finished:",
      "stat.size_lbl": "Executable size",
      "stat.size_cmp": "8.2× smaller vs C# build",
      "stat.warm_lbl": "Warm startup",
      "stat.warm_cmp": "18.3× faster vs 548 ms",
      "stat.ram_lbl": "Idle resident RAM",
      "stat.ram_cmp": "29.0× lower vs 148.1 MB",
      "stat.test_lbl": "Automated tests",
      "stat.test_cmp": "50/50 test cases · 0 Clippy warnings",
      "cap.title": "Engineered for immediate Windows file workflows",
      "cap.sub":
        "Split into two Rust crates (allconvert-core and allconvert-app), tuned directly on Win32 APIs while keeping idle memory minimal.",
      "f1.title": "Explorer-only Ctrl + Drag radial wheel",
      "f1.desc":
        "Triggers only when dragging from Windows Explorer or the Desktop, ignoring browsers, text selections, and file dialogs. Move to the hub to cancel, with a live progress ring inside.",
      "f2.title": "Pure-Rust PDF engine and native PDFium",
      "f2.desc":
        "Resizes pages to A4, A5, A3, Letter, Legal, or custom millimeter dimensions while preserving vectors, compresses embedded JPEGs, and renders PDFs via pdfium.dll without Ghostscript.",
      "f3.title": "Google libwebp, PSD, and 400+ camera RAW formats",
      "f3.desc":
        "Encodes lossy WebP from quality 1 to 99 and lossless at 100, decodes PSD in pure Rust, reads camera RAW (CR2, NEF, ARW, DNG), HEIC, AVIF, EXR, and writes multi-size Windows ICO files.",
      "f4.title": "Portable, zero-admin, and authenticated IPC",
      "f4.desc":
        "Statically linked +crt-static with no VC++ Redistributable required, OpenGL to DirectX 12/WARP fallback for VMs, per-extension HKCU Explorer menu, and token-authenticated local IPC.",
      "f5.title": "Single queue window and System Tray residency",
      "f5.desc":
        "Selecting multiple files in Explorer opens one parallel conversion queue and hides automatically on completion. File pickers run off the UI thread so the interface never stalls.",
      "f6.title": "GitHub Releases self-updater and 3-mirror FFmpeg",
      "f6.desc":
        "Checks GitHub Releases (.exe, .zip, .rar), verifies PE headers, and replaces itself atomically via NTFS live rename before restarting. FFmpeg rotates across three mirrors automatically.",
      "bench.title": "Empirical benchmarks: Rust v1.1.0R vs C# .NET 8",
      "bench.sub":
        "Measured sequentially on identical Windows x64 hardware (Intel Core i7-11800H, 15.6 GB RAM) using the same 2400×1600 PNG fixture (625.3 KB).",
      "bench.m_size": "Executable size (.exe)",
      "bench.m_warm": "Warm startup (N = 3)",
      "bench.m_cold": "Cold startup (Run #1)",
      "bench.m_ram": "Idle physical RAM (WorkingSet)",
      "bench.e2e_title": "End-to-end conversion (PNG 2400×1600)",
      "tbl.task": "Workload",
      "tbl.speed": "Ratio",
      "bench.note":
        "Rust output files are 9.2% smaller for JPG (209.9 KB vs 231.2 KB), 9.6% smaller for PDF (192.4 KB vs 212.9 KB), and byte-identical in size for lossy WebP (55.6 KB).",
      "bench.read_report": "Read full BENCHMARK.md",
      "bench.read_tests": "View 50 Test Cases (100% pass)",
      "formats.title": "Supported formats",
      "formats.sub":
        "Image and PDF engines run natively with zero external dependencies; video and audio use FFmpeg with one-click setup.",
      "formats.img": "Images & RAW",
      "formats.pdf": "Documents & PDF",
      "formats.vid": "Video",
      "formats.aud": "Audio",
      "dl.title": "Download AllConvert Rust v1.1.0R for Windows x64",
      "dl.desc":
        "Run AllConvert-Rust.exe directly with no installer, no .NET Runtime, and no Visual C++ Redistributable.",
      "dl.btn": "Download from GitHub Releases",
    },
  };

  const WHEEL_PROFILES = {
    image: {
      badge: "IMG",
      faces: [
        {
          title: "Image Convert",
          slices: [
            { label: "PNG", sub: "Lossless" },
            { label: "WEBP", sub: "Q 85" },
            { label: "PDF", sub: "A4" },
            { label: "JPG", sub: "Q 88" },
            { label: "ICO", sub: "Multi" },
            { label: "BMP", sub: "Raw" },
            { label: "TIFF", sub: "Print" },
            { label: "GIF", sub: "Web" },
          ],
        },
        {
          title: "Resize & Rotate",
          slices: [
            { label: "JPG", sub: "50%" },
            { label: "PNG", sub: "50%" },
            { label: "WEBP", sub: "25%" },
            { label: "WEBP", sub: "Q 60" },
            { label: "JPG", sub: "90° CW" },
            { label: "PNG", sub: "200%" },
            { label: "JPG", sub: "70%" },
            { label: "ICO", sub: "256px" },
          ],
        },
      ],
    },
    document: {
      badge: "PDF",
      faces: [
        {
          title: "PDF Resize",
          slices: [
            { label: "A4", sub: "Resize" },
            { label: "A5", sub: "Resize" },
            { label: "A3", sub: "Land." },
            { label: "50%", sub: "Scale" },
            { label: "COMP", sub: "JPEG" },
            { label: "PNG", sub: "PDFium" },
            { label: "JPG", sub: "PDFium" },
            { label: "LTR", sub: "Letter" },
          ],
        },
        {
          title: "PDF Export",
          slices: [
            { label: "PNG", sub: "300 DPI" },
            { label: "WEBP", sub: "Pages" },
            { label: "LGL", sub: "Legal" },
            { label: "A4", sub: "Compress" },
            { label: "75%", sub: "Scale" },
            { label: "TIFF", sub: "Archive" },
            { label: "JPG", sub: "Q 80" },
            { label: "A5", sub: "Booklet" },
          ],
        },
      ],
    },
    video: {
      badge: "VID",
      faces: [
        {
          title: "Video & Audio",
          slices: [
            { label: "MP4", sub: "H.264" },
            { label: "MKV", sub: "Copy" },
            { label: "WEBM", sub: "VP9" },
            { label: "GIF", sub: "15 FPS" },
            { label: "MP3", sub: "Audio" },
            { label: "WAV", sub: "Audio" },
            { label: "MP4", sub: "50%" },
            { label: "AVI", sub: "Legacy" },
          ],
        },
        {
          title: "Video Tools",
          slices: [
            { label: "MP4", sub: "25%" },
            { label: "MP4", sub: "90° CW" },
            { label: "MP4", sub: "Mute" },
            { label: "GIF", sub: "10 FPS" },
            { label: "FLAC", sub: "Extract" },
            { label: "OGG", sub: "Extract" },
            { label: "WEBM", sub: "50%" },
            { label: "MP4", sub: "NVENC" },
          ],
        },
      ],
    },
    audio: {
      badge: "AUD",
      faces: [
        {
          title: "Audio Convert",
          slices: [
            { label: "MP3", sub: "320k" },
            { label: "FLAC", sub: "Lossless" },
            { label: "WAV", sub: "PCM" },
            { label: "AAC", sub: "192k" },
            { label: "OGG", sub: "Vorbis" },
            { label: "OPUS", sub: "128k" },
            { label: "MP3", sub: "128k" },
            { label: "M4A", sub: "AAC" },
          ],
        },
        {
          title: "Audio FX",
          slices: [
            { label: "MP3", sub: "1.25x" },
            { label: "MP3", sub: "1.5x" },
            { label: "MP3", sub: "0.75x" },
            { label: "MP3", sub: "-2 st" },
            { label: "MP3", sub: "+2 st" },
            { label: "WAV", sub: "48kHz" },
            { label: "FLAC", sub: "24-bit" },
            { label: "OPUS", sub: "Voice" },
          ],
        },
      ],
    },
  };

  let currentLang = localStorage.getItem("ac_lang") || "vi";
  let currentTheme = localStorage.getItem("ac_theme") || "dark";
  let currentCat = "image";
  let currentFaceIdx = 0;
  let hoveredIdx = -1;
  let hoveredHub = false;
  let simTimer = null;
  let simProgress = null;
  let simTarget = "";
  let lastWheelFlip = 0;

  const svg = document.getElementById("radial-wheel-svg");
  const faceBtn = document.getElementById("flip-face-btn");
  const statusEl = document.getElementById("wheel-status-text");
  const langBtn = document.getElementById("lang-toggle");
  const themeBtn = document.getElementById("theme-toggle");
  const sunIcon = document.getElementById("theme-icon-sun");
  const moonIcon = document.getElementById("theme-icon-moon");

  function applyTheme(theme) {
    currentTheme = theme;
    document.documentElement.setAttribute("data-theme", theme);
    localStorage.setItem("ac_theme", theme);
    if (theme === "dark") {
      sunIcon.classList.remove("hidden");
      moonIcon.classList.add("hidden");
    } else {
      sunIcon.classList.add("hidden");
      moonIcon.classList.remove("hidden");
    }
    renderWheel();
  }

  function applyLang(lang) {
    currentLang = lang;
    document.documentElement.lang = lang;
    localStorage.setItem("ac_lang", lang);
    langBtn.textContent = lang.toUpperCase();
    const dict = I18N[lang];
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (dict[key]) {
        el.textContent = dict[key];
      }
    });
    if (simProgress === null) {
      statusEl.textContent = dict["wheel.hint"];
    }
  }

  function polar(r, deg) {
    const rad = (deg * Math.PI) / 180;
    return [r * Math.cos(rad), r * Math.sin(rad)];
  }

  function sectorPath(innerR, outerR, startDeg, endDeg) {
    const [x1, y1] = polar(outerR, startDeg);
    const [x2, y2] = polar(outerR, endDeg);
    const [x3, y3] = polar(innerR, endDeg);
    const [x4, y4] = polar(innerR, startDeg);
    return `M ${x1.toFixed(2)} ${y1.toFixed(2)} A ${outerR} ${outerR} 0 0 1 ${x2.toFixed(2)} ${y2.toFixed(2)} L ${x3.toFixed(2)} ${y3.toFixed(2)} A ${innerR} ${innerR} 0 0 0 ${x4.toFixed(2)} ${y4.toFixed(2)} Z`;
  }

  function renderWheel() {
    const profile = WHEEL_PROFILES[currentCat];
    const face = profile.faces[currentFaceIdx % profile.faces.length];
    faceBtn.textContent = `Face ${(currentFaceIdx % profile.faces.length) + 1}/${profile.faces.length}`;

    const isDark = currentTheme === "dark";
    const accent = isDark ? "#3b82f6" : "#2563eb";
    const sliceHover = isDark ? "#6366f1" : "#6d63e6";
    const danger = isDark ? "#f87171" : "#dc2626";
    const sliceFill = isDark ? "#1e293b" : "#f6f5f3";
    const sliceStroke = isDark ? "#2d3b55" : "#cbd5e1";
    const textMain = isDark ? "#f8fafc" : "#0f172a";
    const textMuted = isDark ? "#94a3b8" : "#475569";
    const hubFill = isDark ? "#0f172a" : "#ffffff";
    const catColors = {
      image: "#7c3aed",
      document: "#ea580c",
      video: "#db2777",
      audio: "#0d9488",
    };
    const ringAccent = catColors[currentCat] || accent;

    const innerR = 62;
    const outerR = 160;
    const step = 360 / face.slices.length;
    const gap = 2.4;

    let markup = "";

    face.slices.forEach((sl, idx) => {
      const start = -90 - step / 2 + idx * step + gap / 2;
      const end = start + step - gap;
      const mid = (start + end) / 2;
      const isHover = idx === hoveredIdx;
      const pop = isHover ? 6 : 0;
      const [dx, dy] = polar(pop, mid);
      const [tx, ty] = polar((innerR + outerR) / 2, mid);

      markup += `
        <g class="wheel-slice" data-idx="${idx}" transform="translate(${dx.toFixed(1)}, ${dy.toFixed(1)})">
          <path d="${sectorPath(innerR, outerR, start, end)}"
                fill="${isHover ? sliceHover : sliceFill}"
                stroke="${isHover ? sliceHover : sliceStroke}"
                stroke-width="1" />
          <text x="${tx.toFixed(1)}" y="${(ty - 5).toFixed(1)}"
                text-anchor="middle" dominant-baseline="central"
                fill="${isHover ? "#ffffff" : textMain}"
                font-size="13" font-weight="600" font-family="IBM Plex Sans, sans-serif">${sl.label}</text>
          <text x="${tx.toFixed(1)}" y="${(ty + 12).toFixed(1)}"
                text-anchor="middle" dominant-baseline="central"
                fill="${isHover ? "rgba(255,255,255,0.88)" : textMuted}"
                font-size="11" font-weight="400" font-family="IBM Plex Mono, monospace">${sl.sub}</text>
        </g>`;
    });

    const hubR = 54;
    const ringR = 49;
    const circ = 2 * Math.PI * ringR;
    const dashOffset = simProgress !== null ? circ * (1 - simProgress) : circ;

    const hubTitle =
      simProgress !== null
        ? `${Math.round(simProgress * 100)}%`
        : hoveredHub
        ? "ESC"
        : profile.badge;
    const hubSub =
      simProgress !== null
        ? simTarget
        : hoveredHub
        ? currentLang === "vi"
          ? "Hủy"
          : "Cancel"
        : face.title;

    markup += `
      <g class="wheel-hub" id="wheel-hub-group">
        <circle cx="0" cy="0" r="${hubR}"
                fill="${hubFill}"
                stroke="${hoveredHub ? danger : ringAccent}"
                stroke-width="2" />
        ${
          simProgress !== null
            ? `<circle cx="0" cy="0" r="${ringR}" fill="none" stroke="${ringAccent}" stroke-width="3.5"
                       stroke-linecap="round" stroke-dasharray="${circ.toFixed(2)}"
                       stroke-dashoffset="${dashOffset.toFixed(2)}" transform="rotate(-90)" />`
            : ""
        }
        <text x="0" y="-7" text-anchor="middle" dominant-baseline="central"
              fill="${hoveredHub ? danger : textMain}"
              font-size="15" font-weight="600" font-family="IBM Plex Mono, monospace">${hubTitle}</text>
        <text x="0" y="13" text-anchor="middle" dominant-baseline="central"
              fill="${hoveredHub ? danger : textMuted}"
              font-size="11" font-weight="400" font-family="IBM Plex Sans, sans-serif">${hubSub}</text>
      </g>`;

    svg.innerHTML = markup;

    svg.querySelectorAll(".wheel-slice").forEach((el) => {
      const idx = Number(el.getAttribute("data-idx"));
      el.addEventListener("mouseenter", () => {
        hoveredIdx = idx;
        hoveredHub = false;
        renderWheel();
      });
      el.addEventListener("mouseleave", () => {
        if (hoveredIdx === idx) {
          hoveredIdx = -1;
          renderWheel();
        }
      });
      el.addEventListener("click", () => {
        triggerSimConvert(face.slices[idx]);
      });
    });

    const hubGroup = svg.querySelector("#wheel-hub-group");
    if (hubGroup) {
      hubGroup.addEventListener("mouseenter", () => {
        hoveredHub = true;
        hoveredIdx = -1;
        renderWheel();
      });
      hubGroup.addEventListener("mouseleave", () => {
        hoveredHub = false;
        renderWheel();
      });
      hubGroup.addEventListener("click", () => {
        if (simTimer) {
          clearInterval(simTimer);
          simTimer = null;
        }
        simProgress = null;
        statusEl.textContent = I18N[currentLang]["wheel.cancel"];
        renderWheel();
      });
    }
  }

  function triggerSimConvert(slice) {
    if (simTimer) clearInterval(simTimer);
    simProgress = 0.08;
    simTarget = `${slice.label} ${slice.sub}`;
    statusEl.textContent = `${I18N[currentLang]["wheel.converting"]} ${simTarget}`;
    renderWheel();

    simTimer = setInterval(() => {
      simProgress = Math.min(1, simProgress + 0.14);
      renderWheel();
      if (simProgress >= 1) {
        clearInterval(simTimer);
        simTimer = null;
        statusEl.textContent = `${I18N[currentLang]["wheel.done"]} ${simTarget} (315 ms)`;
        setTimeout(() => {
          simProgress = null;
          renderWheel();
        }, 1000);
      }
    }, 50);
  }

  document.querySelectorAll(".cat-tab").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".cat-tab").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      currentCat = btn.getAttribute("data-cat");
      currentFaceIdx = 0;
      hoveredIdx = -1;
      renderWheel();
    });
  });

  faceBtn.addEventListener("click", () => {
    const count = WHEEL_PROFILES[currentCat].faces.length;
    currentFaceIdx = (currentFaceIdx + 1) % count;
    renderWheel();
  });

  document.getElementById("wheel-stage").addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      const now = Date.now();
      if (now - lastWheelFlip < 160) return;
      lastWheelFlip = now;
      const count = WHEEL_PROFILES[currentCat].faces.length;
      currentFaceIdx = (currentFaceIdx + 1) % count;
      renderWheel();
    },
    { passive: false }
  );

  themeBtn.addEventListener("click", () => {
    applyTheme(currentTheme === "dark" ? "light" : "dark");
  });

  langBtn.addEventListener("click", () => {
    applyLang(currentLang === "vi" ? "en" : "vi");
  });

  applyTheme(currentTheme);
  applyLang(currentLang);
})();
