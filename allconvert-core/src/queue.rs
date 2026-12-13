use crate::engines::ffmpeg_engine::FfmpegEngine;
use crate::engines::image_engine::ImageEngine;
use crate::engines::pdf_engine::PdfEngine;
use crate::models::{
    AppSettings, ConversionJob, ConversionPreset, FileCategory, InputPostConversionAction,
    JobStatus, OutputType,
};
use crate::template::OutputPathTemplateEngine;
use crate::windows_integration::WindowsIntegration;
use chrono::Local;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone)]
pub struct ConversionManager {
    jobs: Arc<Mutex<Vec<ConversionJob>>>,
    logs: Arc<Mutex<Vec<String>>>,
    cancel_all: Arc<AtomicBool>,
    active_workers: Arc<Mutex<usize>>,
}

impl Default for ConversionManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ConversionManager {
    pub fn new() -> Self {
        Self {
            jobs: Arc::new(Mutex::new(Vec::new())),
            logs: Arc::new(Mutex::new(Vec::new())),
            cancel_all: Arc::new(AtomicBool::new(false)),
            active_workers: Arc::new(Mutex::new(0)),
        }
    }

    pub fn log(&self, msg: impl Into<String>) {
        let line = format!("[{}] {}", Local::now().format("%H:%M:%S"), msg.into());
        if let Ok(mut logs) = self.logs.lock() {
            logs.push(line);
            if logs.len() > 500 {
                let overflow = logs.len() - 500;
                logs.drain(0..overflow);
            }
        }
    }

    pub fn get_logs(&self) -> Vec<String> {
        self.logs.lock().map(|l| l.clone()).unwrap_or_default()
    }

    pub fn clear_logs(&self) {
        if let Ok(mut logs) = self.logs.lock() {
            logs.clear();
        }
    }

    pub fn snapshot_jobs(&self) -> Vec<ConversionJob> {
        self.jobs.lock().map(|j| j.clone()).unwrap_or_default()
    }

    pub fn clear_finished(&self) {
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.retain(|j| matches!(j.status, JobStatus::Queued | JobStatus::Running));
        }
    }

    pub fn remove_jobs(&self, ids: &std::collections::HashSet<String>) {
        if ids.is_empty() {
            return;
        }
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.retain(|j| j.status == JobStatus::Running || !ids.contains(&j.id));
        }
    }

    pub fn remove_job(&self, id: &str) {
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.retain(|j| j.status == JobStatus::Running || j.id != id);
        }
    }

    pub fn cancel_all(&self) {
        self.cancel_all.store(true, Ordering::SeqCst);
        if let Ok(mut jobs) = self.jobs.lock() {
            for j in jobs.iter_mut() {
                if j.status == JobStatus::Queued {
                    j.status = JobStatus::Canceled;
                }
            }
        }
        self.log("Cancellation requested for active/queued jobs.");
    }

    pub fn enqueue_batch(
        &self,
        files: Vec<PathBuf>,
        preset: ConversionPreset,
        settings: AppSettings,
    ) {
        let _ = self.enqueue_batch_returning_ids(files, preset, settings);
    }

    pub fn enqueue_batch_returning_ids(
        &self,
        files: Vec<PathBuf>,
        preset: ConversionPreset,
        settings: AppSettings,
    ) -> Vec<String> {
        if files.is_empty() {
            return Vec::new();
        }
        self.cancel_all.store(false, Ordering::SeqCst);

        let total = files.len();
        let mut new_job_ids = Vec::with_capacity(total);

        if let Ok(mut jobs) = self.jobs.lock() {
            for (idx, input_path) in files.into_iter().enumerate() {
                let desired = OutputPathTemplateEngine::resolve(
                    &preset.output_file_name_template,
                    &input_path,
                    preset.output_type.extension(),
                    idx + 1,
                    total,
                );
                let output_path = OutputPathTemplateEngine::ensure_unique(&desired, &input_path);
                let job = ConversionJob::new(input_path, output_path, preset.clone());
                new_job_ids.push(job.id.clone());
                jobs.push(job);
            }
        }

        self.log(format!(
            "Enqueued {} file(s) with preset '{}'.",
            new_job_ids.len(),
            preset.full_name
        ));

        self.spawn_workers(settings);
        new_job_ids
    }

    pub fn retry_job(&self, job_id: &str, settings: AppSettings) {
        self.cancel_all.store(false, Ordering::SeqCst);
        if let Ok(mut jobs) = self.jobs.lock() {
            if let Some(j) = jobs.iter_mut().find(|j| j.id == job_id) {
                j.status = JobStatus::Queued;
                j.progress = 0.0;
                j.error_message = None;
                j.status_message.clear();
            }
        }
        self.spawn_workers(settings);
    }

    fn spawn_workers(&self, settings: AppSettings) {
        let max_workers = settings.max_parallel_jobs.clamp(1, 16);
        let mut active = self.active_workers.lock().unwrap();
        while *active < max_workers {
            *active += 1;
            let mgr = self.clone();
            let cfg = settings.clone();
            std::thread::spawn(move || {
                mgr.worker_loop(cfg);
                if let Ok(mut a) = mgr.active_workers.lock() {
                    *a = a.saturating_sub(1);
                }
            });
        }
    }

    fn worker_loop(&self, settings: AppSettings) {
        loop {
            let next_job = {
                let mut jobs = self.jobs.lock().unwrap();
                jobs.iter_mut().find(|j| j.status == JobStatus::Queued).map(|j| {
                    j.status = JobStatus::Running;
                    j.progress = 0.02;
                    j.clone()
                })
            };

            let Some(job) = next_job else {
                break;
            };

            if self.cancel_all.load(Ordering::Relaxed) {
                self.update_job(&job.id, |j| {
                    j.status = JobStatus::Canceled;
                });
                continue;
            }

            let start = Instant::now();
            let job_id = job.id.clone();
            let mgr_ref = self.clone();
            let on_progress = move |p: f32| {
                mgr_ref.update_job(&job_id, |j| {
                    j.progress = p.clamp(0.0, 1.0);
                });
            };

            let res = self.execute_job(&job, &settings, &on_progress);
            let elapsed = start.elapsed().as_millis() as u64;

            match res {
                Ok(()) => {
                    let out_bytes = std::fs::metadata(&job.output_path)
                        .map(|m| m.len())
                        .unwrap_or(0);

                    let post_action = if job.preset.input_post_conversion_action
                        != InputPostConversionAction::None
                    {
                        job.preset.input_post_conversion_action
                    } else {
                        settings.default_post_action
                    };

                    if post_action != InputPostConversionAction::None {
                        if let Err(e) =
                            WindowsIntegration::apply_post_action(&job.input_path, post_action)
                        {
                            self.log(format!("Post-action warning: {e}"));
                        }
                    }

                    self.update_job(&job.id, |j| {
                        j.status = JobStatus::Completed;
                        j.progress = 1.0;
                        j.output_bytes = out_bytes;
                        j.elapsed_ms = elapsed;
                        j.error_message = None;
                    });
                    self.log(format!(
                        "Completed '{}' -> '{}' ({} ms)",
                        job.input_path.file_name().unwrap_or_default().to_string_lossy(),
                        job.output_path.file_name().unwrap_or_default().to_string_lossy(),
                        elapsed
                    ));
                }
                Err(err) => {
                    let canceled = self.cancel_all.load(Ordering::Relaxed)
                        || err.contains("Canceled by user");
                    self.update_job(&job.id, |j| {
                        j.status = if canceled {
                            JobStatus::Canceled
                        } else {
                            JobStatus::Failed
                        };
                        j.elapsed_ms = elapsed;
                        j.error_message = Some(err.clone());
                    });
                    self.log(format!(
                        "Failed '{}': {}",
                        job.input_path.display(),
                        err
                    ));
                }
            }
        }
    }

    fn execute_job(
        &self,
        job: &ConversionJob,
        settings: &AppSettings,
        on_progress: &dyn Fn(f32),
    ) -> Result<(), String> {
        let in_ext = job
            .input_path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();

        // 1. Target is PDF -> Image->PDF, Text->PDF, or PDF->PDF Resize & Compress
        if job.preset.output_type == OutputType::Pdf {
            return PdfEngine::convert_to_pdf(
                &job.input_path,
                &job.output_path,
                &job.preset,
                on_progress,
            );
        }

        // 2. Source is PDF & Target is Image -> Native PDFium renderer
        if in_ext == "pdf" && job.preset.output_type.category() == FileCategory::Image {
            PdfEngine::render_pdf_to_images_with_custom(
                &job.input_path,
                &job.output_path,
                &job.preset,
                &settings.custom_pdfium_path,
                on_progress,
            )?;
            return Ok(());
        }

        // 3. Source is Image & Target is Image (except Video->GIF which uses FFmpeg)
        let src_is_video = matches!(
            in_ext.as_str(),
            "mp4" | "mkv" | "webm" | "avi" | "mov" | "wmv" | "flv" | "m4v"
        );
        if job.preset.output_type.category() == FileCategory::Image && !src_is_video {
            return ImageEngine::convert_with_ffmpeg(
                &job.input_path,
                &job.output_path,
                &job.preset,
                &settings.custom_ffmpeg_path,
                on_progress,
            );
        }

        // 4. Audio / Video / Video->GIF -> FFmpeg
        let ffmpeg = FfmpegEngine::find_ffmpeg(&settings.custom_ffmpeg_path).ok_or_else(|| {
            "FFmpeg not found. Open Settings -> Auto-Download FFmpeg (1-click) to install it."
                .to_string()
        })?;
        FfmpegEngine::convert(
            &ffmpeg,
            &job.input_path,
            &job.output_path,
            &job.preset,
            settings.hardware_acceleration,
            &self.cancel_all,
            on_progress,
        )
    }

    fn update_job(&self, id: &str, f: impl FnOnce(&mut ConversionJob)) {
        if let Ok(mut jobs) = self.jobs.lock() {
            if let Some(j) = jobs.iter_mut().find(|j| j.id == id) {
                f(j);
            }
        }
    }
}
