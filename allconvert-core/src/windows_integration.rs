use crate::models::{ConversionPreset, InputPostConversionAction};
use std::path::Path;

#[cfg(windows)]
use winreg::{enums::*, RegKey};

const RUN_VALUE_NAME: &str = "AllConvertRust";
const SHELL_KEY_NAME: &str = "AllConvertRust";

pub struct WindowsIntegration;

impl WindowsIntegration {
    /// Checks whether AllConvertRust is registered to start with Windows (`HKCU\...\Run`).
    pub fn is_start_with_windows_enabled() -> bool {
        #[cfg(windows)]
        {
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            if let Ok(run) = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run") {
                return run.get_value::<String, _>(RUN_VALUE_NAME).is_ok();
            }
        }
        false
    }

    /// Enables or disables starting AllConvertRust with Windows (`--startup`).
    pub fn set_start_with_windows(enabled: bool) -> Result<(), String> {
        #[cfg(windows)]
        {
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            let (run, _) = hkcu
                .create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
                .map_err(|e| e.to_string())?;
            if enabled {
                let exe = std::env::current_exe().map_err(|e| e.to_string())?;
                let cmd = format!("\"{}\" --startup", exe.display());
                run.set_value(RUN_VALUE_NAME, &cmd)
                    .map_err(|e| e.to_string())?;
            } else {
                let _ = run.delete_value(RUN_VALUE_NAME);
            }
            Ok(())
        }
        #[cfg(not(windows))]
        {
            let _ = enabled;
            Ok(())
        }
    }

    /// Installs zero-admin Windows Explorer context menus **per file extension** under
    /// `HKCU\Software\Classes\SystemFileAssociations\.<ext>\shell\AllConvertRust`,
    /// showing ONLY presets that support the right-clicked file type.
    pub fn install_context_menu(presets: &[ConversionPreset]) -> Result<(), String> {
        #[cfg(windows)]
        {
            use std::collections::BTreeSet;

            // Remove any previous registrations (including legacy `*` key) first
            let _ = Self::uninstall_context_menu();

            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let exe_str = exe.display().to_string();
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);

            // Gather all unique, sanitized alphanumeric extensions declared across all presets
            let mut extensions = BTreeSet::new();
            for p in presets {
                for ext in &p.input_types {
                    let clean = ext.trim().trim_start_matches('.').to_ascii_lowercase();
                    if !clean.is_empty() && clean.chars().all(|c| c.is_ascii_alphanumeric()) {
                        extensions.insert(clean);
                    }
                }
            }

            let mut registered_list: Vec<String> = Vec::new();

            for ext in &extensions {
                let matching: Vec<&ConversionPreset> = presets
                    .iter()
                    .filter(|p| p.supports_extension(ext))
                    .collect();
                if matching.is_empty() {
                    continue;
                }

                let base = format!(
                    r"Software\Classes\SystemFileAssociations\.{ext}\shell\{SHELL_KEY_NAME}"
                );
                let (root_key, _) = hkcu.create_subkey(&base).map_err(|e| e.to_string())?;
                root_key
                    .set_value("MUIVerb", &"AllConvert Rust")
                    .map_err(|e| e.to_string())?;
                root_key
                    .set_value("Icon", &exe_str)
                    .map_err(|e| e.to_string())?;
                root_key
                    .set_value("SubCommands", &"")
                    .map_err(|e| e.to_string())?;
                root_key
                    .set_value("MultiSelectModel", &"Player")
                    .map_err(|e| e.to_string())?;

                let (shell_sub, _) = root_key.create_subkey("shell").map_err(|e| e.to_string())?;

                // 1. Radial Wheel entry
                let (wheel_k, _) = shell_sub
                    .create_subkey("00_wheel")
                    .map_err(|e| e.to_string())?;
                wheel_k
                    .set_value("MUIVerb", &"Quick Radial Wheel...")
                    .map_err(|e| e.to_string())?;
                wheel_k
                    .set_value("Icon", &exe_str)
                    .map_err(|e| e.to_string())?;
                let (wheel_cmd, _) = wheel_k.create_subkey("command").map_err(|e| e.to_string())?;
                wheel_cmd
                    .set_value("", &format!("\"{exe_str}\" --wheel \"%1\""))
                    .map_err(|e| e.to_string())?;

                // 2. ONLY presets matching this file extension (up to 14 per Explorer limit)
                for (idx, preset) in matching.iter().take(14).enumerate() {
                    let sub_name = format!("{:02}_preset", idx + 1);
                    let (pk, _) = shell_sub
                        .create_subkey(&sub_name)
                        .map_err(|e| e.to_string())?;
                    pk.set_value("MUIVerb", &preset.full_name)
                        .map_err(|e| e.to_string())?;
                    let (pcmd, _) = pk.create_subkey("command").map_err(|e| e.to_string())?;
                    pcmd.set_value(
                        "",
                        &format!(
                            "\"{exe_str}\" --convert \"{}\" \"%1\"",
                            preset.full_name.replace('"', "")
                        ),
                    )
                    .map_err(|e| e.to_string())?;
                }

                // 3. Settings entry
                let (set_k, _) = shell_sub
                    .create_subkey("99_settings")
                    .map_err(|e| e.to_string())?;
                set_k
                    .set_value("MUIVerb", &"Settings...")
                    .map_err(|e| e.to_string())?;
                let (set_cmd, _) = set_k.create_subkey("command").map_err(|e| e.to_string())?;
                set_cmd
                    .set_value("", &format!("\"{exe_str}\" --settings"))
                    .map_err(|e| e.to_string())?;

                registered_list.push(ext.clone());
            }

            // Record registered extensions so uninstall & status check are fast and exact
            let (meta_key, _) = hkcu
                .create_subkey(r"Software\AllConvertRust")
                .map_err(|e| e.to_string())?;
            meta_key
                .set_value("RegisteredExtensions", &registered_list.join(","))
                .map_err(|e| e.to_string())?;

            Ok(())
        }
        #[cfg(not(windows))]
        {
            let _ = presets;
            Ok(())
        }
    }

    pub fn uninstall_context_menu() -> Result<(), String> {
        #[cfg(windows)]
        {
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            // Clean legacy wildcard `*` key if present
            let _ = hkcu.delete_subkey_all(format!(r"Software\Classes\*\shell\{SHELL_KEY_NAME}"));

            // Clean all recorded per-extension SystemFileAssociations keys
            if let Ok(meta) = hkcu.open_subkey(r"Software\AllConvertRust") {
                if let Ok(csv) = meta.get_value::<String, _>("RegisteredExtensions") {
                    for ext in csv.split(',').filter(|s| !s.is_empty()) {
                        let key = format!(
                            r"Software\Classes\SystemFileAssociations\.{ext}\shell\{SHELL_KEY_NAME}"
                        );
                        let _ = hkcu.delete_subkey_all(&key);
                    }
                }
            }
            // Also scan SystemFileAssociations in case any orphaned key remains
            if let Ok(sfa) = hkcu.open_subkey(r"Software\Classes\SystemFileAssociations") {
                for name in sfa.enum_keys().flatten() {
                    let key = format!(
                        r"Software\Classes\SystemFileAssociations\{name}\shell\{SHELL_KEY_NAME}"
                    );
                    let _ = hkcu.delete_subkey_all(&key);
                }
            }
            let _ = hkcu.delete_subkey_all(r"Software\AllConvertRust");
        }
        Ok(())
    }

    pub fn is_context_menu_installed() -> bool {
        #[cfg(windows)]
        {
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            if let Ok(meta) = hkcu.open_subkey(r"Software\AllConvertRust") {
                if let Ok(csv) = meta.get_value::<String, _>("RegisteredExtensions") {
                    if !csv.trim().is_empty() {
                        return true;
                    }
                }
            }
            let legacy = format!(r"Software\Classes\*\shell\{SHELL_KEY_NAME}");
            hkcu.open_subkey(&legacy).is_ok()
        }
        #[cfg(not(windows))]
        false
    }

    /// Executes post-conversion action on the source file.
    pub fn apply_post_action(
        input_path: &Path,
        action: InputPostConversionAction,
    ) -> Result<(), String> {
        match action {
            InputPostConversionAction::None => Ok(()),
            InputPostConversionAction::MoveInArchiveFolder => {
                let parent = input_path.parent().unwrap_or_else(|| Path::new("."));
                let archive_dir = parent.join("Conversion Archives");
                std::fs::create_dir_all(&archive_dir).map_err(|e| e.to_string())?;
                if let Some(name) = input_path.file_name() {
                    let dest = archive_dir.join(name);
                    std::fs::rename(input_path, dest).map_err(|e| e.to_string())?;
                }
                Ok(())
            }
            InputPostConversionAction::Delete => {
                std::fs::remove_file(input_path).map_err(|e| e.to_string())
            }
            InputPostConversionAction::MoveToRecycleBin => Self::move_to_recycle_bin(input_path),
        }
    }

    fn move_to_recycle_bin(path: &Path) -> Result<(), String> {
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStrExt;
            use windows_sys::Win32::UI::Shell::{
                SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_SILENT, FO_DELETE,
                SHFILEOPSTRUCTW,
            };

            let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
            wide.push(0);
            wide.push(0); // double-null terminated

            let mut op = SHFILEOPSTRUCTW {
                hwnd: std::ptr::null_mut(),
                wFunc: FO_DELETE,
                pFrom: wide.as_ptr(),
                pTo: std::ptr::null(),
                fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT) as u16,
                fAnyOperationsAborted: 0,
                hNameMappings: std::ptr::null_mut(),
                lpszProgressTitle: std::ptr::null(),
            };
            let res = unsafe { SHFileOperationW(&mut op) };
            if res == 0 {
                Ok(())
            } else {
                Err(format!("SHFileOperationW failed with code {res}"))
            }
        }
        #[cfg(not(windows))]
        {
            std::fs::remove_file(path).map_err(|e| e.to_string())
        }
    }

    pub fn open_folder_and_select(path: &Path) {
        #[cfg(windows)]
        {
            let _ = std::process::Command::new("explorer")
                .arg(format!("/select,{}", path.display()))
                .spawn();
        }
    }
}
