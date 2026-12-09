use crate::models::{AppSettings, ConversionPreset};
use std::path::{Path, PathBuf};

pub struct SettingsStore;

impl SettingsStore {
    pub fn app_data_dir() -> PathBuf {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            PathBuf::from(local).join("AllConvertRust")
        } else {
            PathBuf::from(".").join("AllConvertRust")
        }
    }

    pub fn settings_path() -> PathBuf {
        Self::app_data_dir().join("settings.json")
    }

    pub fn tools_dir() -> PathBuf {
        Self::app_data_dir().join("tools")
    }

    pub fn load() -> AppSettings {
        let path = Self::settings_path();
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(mut settings) = serde_json::from_str::<AppSettings>(&text) {
                if settings.presets.is_empty() {
                    settings.presets = crate::models::default_presets();
                }
                return settings;
            }
        }
        AppSettings::default()
    }

    pub fn save(settings: &AppSettings) -> Result<(), String> {
        let path = Self::settings_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn export_presets(presets: &[ConversionPreset], dest: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(presets).map_err(|e| e.to_string())?;
        std::fs::write(dest, json).map_err(|e| e.to_string())
    }

    pub fn import_presets(src: &Path) -> Result<Vec<ConversionPreset>, String> {
        let text = std::fs::read_to_string(src).map_err(|e| e.to_string())?;
        serde_json::from_str::<Vec<ConversionPreset>>(&text).map_err(|e| e.to_string())
    }
}
