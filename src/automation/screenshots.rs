use crate::platform::InputBackend;
use image::{ImageBuffer, RgbImage};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub struct ScreenshotLogger {
    enabled: bool,
    interval: Duration,
    last_capture: Instant,
    output_dir: PathBuf,
    max_files: usize,
    width: u32,
    height: u32,
}

impl ScreenshotLogger {
    pub fn new(
        enabled: bool,
        interval_s: u64,
        max_files: usize,
        output_dir: PathBuf,
        width: u32,
        height: u32,
    ) -> Self {
        Self {
            enabled,
            interval: Duration::from_secs(interval_s.max(5)),
            last_capture: Instant::now(),
            output_dir,
            max_files,
            width,
            height,
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_config(&mut self, enabled: bool, interval_s: u64, max_files: usize) {
        self.enabled = enabled;
        self.interval = Duration::from_secs(interval_s.max(5));
        self.max_files = max_files;
    }

    pub fn tick(&mut self, backend: &dyn InputBackend) -> Result<Option<PathBuf>, String> {
        if !self.enabled {
            return Ok(None);
        }

        let elapsed = self.last_capture.elapsed();
        if elapsed < self.interval {
            return Ok(None);
        }
        self.last_capture = Instant::now();

        fs::create_dir_all(&self.output_dir)
            .map_err(|e| format!("Failed to create screenshot dir: {}", e))?;

        let pixels = backend.capture_full_screen()?;

        let img: RgbImage = ImageBuffer::from_raw(self.width, self.height, pixels)
            .ok_or("Failed to create image buffer")?;

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let filename = format!("{}.png", timestamp);
        let filepath = self.output_dir.join(&filename);

        img.save(&filepath)
            .map_err(|e| format!("Failed to save PNG: {}", e))?;

        self.cleanup_old_files()?;

        Ok(Some(filepath))
    }

    fn cleanup_old_files(&self) -> Result<(), String> {
        let mut entries: Vec<_> = fs::read_dir(&self.output_dir)
            .map_err(|e| format!("Failed to read screenshot dir: {}", e))?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map_or(false, |ext| ext == "png"))
            .collect();

        if entries.len() <= self.max_files {
            return Ok(());
        }

        entries.sort_by_key(|e| {
            e.metadata()
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH)
        });

        let to_delete = entries.len() - self.max_files;
        for entry in entries.iter().take(to_delete) {
            let _ = fs::remove_file(entry.path());
        }

        Ok(())
    }
}
