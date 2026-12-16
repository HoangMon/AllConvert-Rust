(() => {
  const I18N = {
    vi: {
      "nav.features": "Tính năng",
      "nav.wheel": "Vòng xoay",
      "nav.benchmarks": "Hiệu năng",
      "nav.formats": "Định dạng",
      "nav.download": "Tải xuống",
      "nav.cta": "Tải v1.1.1R",
      "hero.eyebrow": "Native Rust • Windows x64 • Không cần cài runtime",
      "hero.title": "Chuyển đổi mọi tệp trong 31ms. Nhẹ, chuẩn xác, tức thì.",
      "hero.desc":
        "AllConvert Rust là công cụ chuyển đổi tệp Ảnh, PDF, Video và Âm thanh viết thuần bằng Rust. Tích hợp vòng xoay nhanh <strong>Ctrl + Drag</strong> toàn hệ thống, menu chuột phải Windows Explorer theo từng loại tệp, tiêu thụ chỉ <strong>5.2 MB RAM</strong> khi chạy ngầm và đóng gói gọn trong <strong>11.42 MB</strong>.",
      "hero.download": "Tải bản Windows x64 (11.42 MB)",
      "hero.github": "Mã nguồn GitHub",
      "stat.size": "Tệp .exe duy nhất",
      "stat.startup": "Khởi động ấm",
      "stat.ram": "RAM chạy nền",
      "stat.tests": "Test đạt 100%",
      "wheel.hint": "Di chuột, cuộn để đổi mặt hoặc bấm lát cắt để thử chuyển đổi",
      "wheel.cancel": "Hủy thao tác (tâm vòng xoay)",
      "wheel.converting": "Đang mô phỏng chuyển đổi sang",
      "wheel.done": "Hoàn tất chuyển đổi mẫu sang",
      "features.kicker": "KIẾN TRÚC NATIVE RUST",
      "features.title": "Thiết kế cho tốc độ và thao tác một chạm",
      "features.subtitle":
        "Mọi thành phần từ nhân xử lý ảnh, PDF, hộp thoại chọn tệp cho đến khay hệ thống đều được tối ưu trực tiếp trên Win32 API.",
      "f1.title": "Vòng xoay nhanh Ctrl + Drag",
      "f1.desc":
        "Giữ Ctrl và kéo tệp từ Windows Explorer hoặc Desktop để mở vòng xoay trong suốt ngay tại con trỏ. Kéo vào tâm để hủy, xem tiến trình trực tiếp ngay trên vòng tròn.",
      "f2.title": "PDF Engine thuần Rust & PDFium",
      "f2.desc":
        "Resize khổ giấy A4/A5/A3/Letter/Custom mm bảo toàn vector, nén ảnh nhúng giảm dung lượng và xuất PDF ra ảnh qua PDFium gốc — không cần cài Ghostscript.",
      "f3.title": "Nén WebP sâu & 400+ định dạng ảnh hiếm",
      "f3.desc":
        "Tích hợp sẵn Google libwebp nén lossy/lossless, giải mã PSD thuần Rust, 400+ định dạng Camera RAW (CR2, NEF, ARW, DNG), HEIC/AVIF, EXR và xuất đa kích cỡ ICO.",
      "f4.title": "Chạy độc lập, Zero-Admin & Bảo mật",
      "f4.desc":
        "Liên kết tĩnh CRT (+crt-static) không cần VC++ Redistributable, tự dự phòng 3 tầng OpenGL → DirectX 12 (FXC) → WARP (chạy mượt cả Snapdragon ARM64 & máy ảo), menu chuột phải HKCU và IPC xác thực token.",
      "f5.title": "Single-Instance IPC & Khay hệ thống",
      "f5.desc":
        "Chọn hàng chục tệp cùng lúc trong Explorer chỉ mở duy nhất 1 cửa sổ hàng đợi song song và tự đóng khi xong. Chạy ngầm System Tray chỉ tốn 5.2 MB RAM.",
      "f6.title": "Tự cập nhật GitHub & Quản lý FFmpeg / PDFium",
      "f6.desc":
        "Tự kiểm tra GitHub Releases (.exe / .zip / .rar), ghi đè an toàn bằng NTFS live rename rồi khởi động lại. Hỗ trợ tự tải FFmpeg & pdfium.dll 3 mirror có nút hủy tải tức thì hoặc trỏ tệp tải ngoài.",
      "bench.kicker": "ĐÁNH GIÁ THỰC NGHIỆM (v1.1.1R)",
      "bench.title": "AllConvert Rust vs. C# / .NET 8 WPF",
      "bench.subtitle":
        "Đo trực tiếp trên cùng máy Windows x64 (Intel Core i7-11800H, 15.6 GB RAM) với cùng tệp chuẩn PNG 2400×1600 (625.3 KB).",
      "bench.sys_title": "Tài nguyên hệ thống & Khởi động",
      "bench.m_size": "Dung lượng tệp .exe",
      "bench.m_warm": "Khởi động ấm (Warm Startup)",
      "bench.m_cold": "Khởi động lạnh (Cold Startup)",
      "bench.m_ram": "RAM vật lý chạy nền (WorkingSet)",
      "bench.e2e_title": "Tốc độ chuyển đổi đầu-cuối (PNG 2400×1600)",
      "bench.read_report": "Đọc báo cáo BENCHMARK.md",
      "bench.read_tests": "Xem 50 Test Cases (100% PASS)",
      "formats.kicker": "ĐA ĐỊNH DẠNG TOÀN DIỆN",
      "formats.title": "Hỗ trợ hàng trăm định dạng phổ biến & chuyên dụng",
      "formats.img": "Hình ảnh & Camera RAW",
      "formats.pdf": "Tài liệu & Công cụ PDF",
      "formats.vid": "Video (FFmpeg HWAccel)",
      "formats.aud": "Âm thanh (Lossy & Lossless)",
      "dl.title": "Sẵn sàng tăng tốc quy trình chuyển đổi tệp của bạn?",
      "dl.desc":
        "Tải về và chạy ngay — không cần cài .NET Runtime, không cần Visual C++ Redistributable, không cần quyền Administrator.",
      "dl.s1": "Tải bản Release v1.1.1R",
      "dl.s2": "Mở AllConvert-Rust.exe",
      "dl.s3": "Nhấn Ctrl + Drag hoặc chuột phải tệp",
      "dl.btn": "Tải xuống từ GitHub Releases",
    },
    en: {
      "nav.features": "Features",
      "nav.wheel": "Radial Wheel",
      "nav.benchmarks": "Benchmarks",
      "nav.formats": "Formats",
      "nav.download": "Download",
      "nav.cta": "Download v1.1.1R",
      "hero.eyebrow": "Native Rust • Windows x64 • Zero Dependencies",
      "hero.title": "Convert Any File in 31ms. Lean, Accurate, Instant.",
      "hero.desc":
        "AllConvert Rust is a pure-Rust Windows x64 converter for Images, PDFs, Video, and Audio. Features a system-wide <strong>Ctrl + Drag</strong> Radial Wheel, per-extension Explorer context menus, just <strong>5.2 MB</strong> idle RAM, and a single <strong>11.42 MB</strong> portable binary.",
      "hero.download": "Download Windows x64 (11.42 MB)",
      "hero.github": "GitHub Repository",
      "stat.size": "Single .exe Binary",
      "stat.startup": "Warm Startup",
      "stat.ram": "Idle Physical RAM",
      "stat.tests": "Tests Passing",
      "wheel.hint": "Hover slices, scroll to flip face, or click any slice to preview conversion",
      "wheel.cancel": "Cancel (center hub)",
      "wheel.converting": "Simulating conversion to",
      "wheel.done": "Sample conversion completed:",
      "features.kicker": "NATIVE RUST ARCHITECTURE",
      "features.title": "Engineered for speed and one-gesture workflows",
      "features.subtitle":
        "Every layer—from native image/PDF engines and async file pickers to Win32 System Tray—runs directly on native machine code.",
      "f1.title": "Global Ctrl + Drag Radial Wheel",
      "f1.desc":
        "Hold Ctrl and drag files from Windows Explorer or Desktop to summon a borderless transparent wheel right under your cursor. Drag into the hub to cancel, with a live progress ring.",
      "f2.title": "Pure-Rust PDF Engine & Native PDFium",
      "f2.desc":
        "Vector-preserving PDF page resizing (A4/A5/A3/Letter/Custom mm), embedded JPEG compression, and crisp PDF-to-Image rendering via PDFium — zero Ghostscript required.",
      "f3.title": "Deep WebP & 400+ Rare Image Formats",
      "f3.desc":
        "Built-in Google libwebp lossy/lossless encoding, pure-Rust PSD decoding, 400+ Camera RAW formats (CR2, NEF, ARW, DNG), HEIC/AVIF, EXR, and multi-size Windows ICO export.",
      "f4.title": "Portable, Zero-Admin & Hardened",
      "f4.desc":
        "Static CRT (+crt-static) with zero VC++ Redistributable dependency, 3-tier OpenGL → DirectX 12 (FXC) → WARP fallback (works on Snapdragon ARM64 & VMs), per-extension HKCU Explorer menu, and token-authenticated local IPC.",
      "f5.title": "Single-Instance IPC & System Tray",
      "f5.desc":
        "Selecting dozens of files in Explorer opens only one parallel batch queue and auto-closes when finished. Runs quietly in the System Tray using just 5.2 MB physical RAM.",
      "f6.title": "GitHub Auto-Updater & FFmpeg / PDFium Manager",
      "f6.desc":
        "Automatically checks GitHub Releases (.exe / .zip / .rar), self-replaces via NTFS live rename, and restarts. Includes cancellable 3-mirror FFmpeg & pdfium.dll downloaders plus external file/folder pickers.",
      "bench.kicker": "EMPIRICAL EVALUATION (v1.1.1R)",
      "bench.title": "AllConvert Rust vs. C# / .NET 8 WPF",
      "bench.subtitle":
        "Measured sequentially on identical Windows x64 hardware (Intel Core i7-11800H, 15.6 GB RAM) using the same 2400×1600 PNG fixture (625.3 KB).",
      "bench.sys_title": "System Footprint & Startup Latency",
      "bench.m_size": "Executable Size (.exe)",
      "bench.m_warm": "Warm Startup Latency",
      "bench.m_cold": "Cold Startup Latency",
      "bench.m_ram": "Background Physical RAM (WorkingSet)",
      "bench.e2e_title": "End-to-End Conversion Latency (PNG 2400×1600)",
      "bench.read_report": "Read full BENCHMARK.md",
      "bench.read_tests": "View 50 Test Cases (100% PASS)",
      "formats.kicker": "COMPREHENSIVE FORMAT SUPPORT",
      "formats.title": "Hundreds of mainstream and pro formats built in",
      "formats.img": "Images & Camera RAW",
      "formats.pdf": "Documents & PDF Tools",
      "formats.vid": "Video (FFmpeg HWAccel)",
      "formats.aud": "Audio (Lossy & Lossless)",
      "dl.title": "Ready to accelerate your daily file conversions?",
      "dl.desc":
        "Download and run immediately — no .NET Runtime, no Visual C++ Redistributable, and no Administrator privileges required.",
      "dl.s1": "Download v1.1.1R Release",
      "dl.s2": "Launch AllConvert-Rust.exe",
      "dl.s3": "Use Ctrl + Drag or Right-Click in Explorer",
      "dl.btn": "Download from GitHub Releases",
    },
  };

  const WHEEL_PROFILES = {
    image: {
      accent: "#3b82f6",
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
      accent: "#f97316",
      badge: "PDF",
      faces: [
        {
          title: "PDF Resize",
          slices: [
            { label: "A4", sub: "Resize" },
            { label: "A5", sub: "Resize" },
            { label: "A3", sub: "Land." },
            { label: "50%", sub: "Scale" },
            { label: "COMPRESS", sub: "JPEG" },
            { label: "PNG", sub: "PDFium" },
            { label: "JPG", sub: "PDFium" },
            { label: "LETTER", sub: "US" },
          ],
        },
        {
          title: "PDF Export",
          slices: [
            { label: "PNG", sub: "300 DPI" },
            { label: "WEBP", sub: "Pages" },
            { label: "LEGAL", sub: "Resize" },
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
      accent: "#ec4899",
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
            { label: "MP4", sub: "No Aud" },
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
      accent: "#10b981",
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
            { label: "M4A", sub: "Apple" },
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
        el.innerHTML = dict[key];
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
    const sliceFill = isDark ? "#1b2844" : "#f1f5f9";
    const sliceStroke = isDark ? "rgba(148,163,184,0.22)" : "rgba(15,23,42,0.14)";
    const textMain = isDark ? "#f1f5f9" : "#0f172a";
    const textMuted = isDark ? "#94a3b8" : "#64748b";
    const hubFill = isDark ? "#0f172a" : "#ffffff";

    const innerR = 62;
    const outerR = 160;
    const step = 360 / face.slices.length;
    const gap = 2.6;

    let markup = "";

    face.slices.forEach((sl, idx) => {
      const start = -90 - step / 2 + idx * step + gap / 2;
      const end = start + step - gap;
      const mid = (start + end) / 2;
      const isHover = idx === hoveredIdx;
      const pop = isHover ? 9 : 0;
      const [dx, dy] = polar(pop, mid);
      const [tx, ty] = polar((innerR + outerR) / 2, mid);

      markup += `
        <g class="wheel-slice" data-idx="${idx}" transform="translate(${dx.toFixed(1)}, ${dy.toFixed(1)})">
          <path d="${sectorPath(innerR, outerR, start, end)}"
                fill="${isHover ? profile.accent : sliceFill}"
                stroke="${isHover ? "#ffffff" : sliceStroke}"
                stroke-width="${isHover ? 1.5 : 1}" />
          <text x="${tx.toFixed(1)}" y="${(ty - 4).toFixed(1)}"
                text-anchor="middle" dominant-baseline="central"
                fill="${isHover ? "#ffffff" : textMain}"
                font-size="13.5" font-weight="800" font-family="Inter, sans-serif">${sl.label}</text>
          <text x="${tx.toFixed(1)}" y="${(ty + 13).toFixed(1)}"
                text-anchor="middle" dominant-baseline="central"
                fill="${isHover ? "rgba(255,255,255,0.88)" : textMuted}"
                font-size="10.5" font-weight="600" font-family="JetBrains Mono, monospace">${sl.sub}</text>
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
                fill="${hoveredHub ? "rgba(239, 68, 68, 0.18)" : hubFill}"
                stroke="${hoveredHub ? "#ef4444" : profile.accent}"
                stroke-width="2.5" />
        ${
          simProgress !== null
            ? `<circle cx="0" cy="0" r="${ringR}" fill="none" stroke="${profile.accent}" stroke-width="4.5"
                       stroke-linecap="round" stroke-dasharray="${circ.toFixed(2)}"
                       stroke-dashoffset="${dashOffset.toFixed(2)}" transform="rotate(-90)" />`
            : ""
        }
        <text x="0" y="-7" text-anchor="middle" dominant-baseline="central"
              fill="${hoveredHub ? "#ef4444" : textMain}"
              font-size="16" font-weight="800" font-family="Inter, sans-serif">${hubTitle}</text>
        <text x="0" y="13" text-anchor="middle" dominant-baseline="central"
              fill="${hoveredHub ? "#ef4444" : textMuted}"
              font-size="10.5" font-weight="600" font-family="Inter, sans-serif">${hubSub}</text>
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
    simProgress = 0.05;
    simTarget = `${slice.label} (${slice.sub})`;
    statusEl.textContent = `${I18N[currentLang]["wheel.converting"]} ${simTarget}...`;
    renderWheel();

    simTimer = setInterval(() => {
      simProgress = Math.min(1, simProgress + 0.12);
      renderWheel();
      if (simProgress >= 1) {
        clearInterval(simTimer);
        simTimer = null;
        statusEl.textContent = `${I18N[currentLang]["wheel.done"]} ${simTarget} (312 ms)`;
        setTimeout(() => {
          simProgress = null;
          renderWheel();
        }, 1100);
      }
    }, 55);
  }

  // Category buttons
  document.querySelectorAll(".cat-pill").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".cat-pill").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      currentCat = btn.getAttribute("data-cat");
      currentFaceIdx = 0;
      hoveredIdx = -1;
      renderWheel();
    });
  });

  // Flip face button & mouse wheel on stage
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

  // Theme & Language toggles
  themeBtn.addEventListener("click", () => {
    applyTheme(currentTheme === "dark" ? "light" : "dark");
  });

  langBtn.addEventListener("click", () => {
    applyLang(currentLang === "vi" ? "en" : "vi");
  });

  // Initialize
  applyTheme(currentTheme);
  applyLang(currentLang);
})();
