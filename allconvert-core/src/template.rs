use chrono::Local;
use std::path::{Path, PathBuf};

/// Resolves FileConverter-compatible output path templates:
/// `(p)` full parent dir with trailing separator
/// `(p:d)` Desktop, `(p:m)` Music, `(p:v)` Videos, `(p:p)` Pictures
/// `(f)` / `(F)` input filename stem (original / UPPERCASE)
/// `(o)` / `(O)` output extension (lower / UPPER)
/// `(i)` / `(I)` input extension (lower / UPPER)
/// `(d0)` / `(D0)` immediate parent folder name
/// `(d1)` / `(D1)` grandparent folder name
/// `(n:i)` 1-based batch index, `(n:c)` total batch count
/// `(d:fmt)` date/time using chrono strftime (or simple yyyy/MM/dd/HH/mm/ss)
pub struct OutputPathTemplateEngine;

impl OutputPathTemplateEngine {
    pub fn resolve(
        template: &str,
        input_path: &Path,
        output_ext: &str,
        index_1_based: usize,
        total_count: usize,
    ) -> PathBuf {
        let tpl = if template.trim().is_empty() {
            "(p)(f).(o)"
        } else {
            template
        };

        let parent = input_path.parent().unwrap_or_else(|| Path::new("."));
        let mut parent_str = parent.to_string_lossy().to_string();
        if !parent_str.ends_with('\\') && !parent_str.ends_with('/') {
            parent_str.push(std::path::MAIN_SEPARATOR);
        }

        let stem = input_path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "output".to_string());

        let in_ext = input_path
            .extension()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();

        let out_ext = output_ext.trim_start_matches('.').to_ascii_lowercase();

        let d0 = parent
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let d1 = parent
            .parent()
            .and_then(|p| p.file_name())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();

        let mut result = String::with_capacity(tpl.len() + parent_str.len() + stem.len());
        let chars: Vec<char> = tpl.chars().collect();
        let mut idx = 0;

        while idx < chars.len() {
            if chars[idx] == '(' {
                if let Some(close_rel) = chars[idx + 1..].iter().position(|&c| c == ')') {
                    let token: String = chars[idx + 1..idx + 1 + close_rel].iter().collect();
                    if let Some(replaced) = Self::replace_token(
                        &token,
                        &parent_str,
                        &stem,
                        &in_ext,
                        &out_ext,
                        &d0,
                        &d1,
                        index_1_based,
                        total_count,
                    ) {
                        result.push_str(&replaced);
                        idx += close_rel + 2;
                        continue;
                    }
                }
            }
            result.push(chars[idx]);
            idx += 1;
        }

        let path = PathBuf::from(&result);
        if path.is_relative() {
            parent.join(path)
        } else {
            path
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn replace_token(
        token: &str,
        parent_str: &str,
        stem: &str,
        in_ext: &str,
        out_ext: &str,
        d0: &str,
        d1: &str,
        index_1_based: usize,
        total_count: usize,
    ) -> Option<String> {
        match token {
            "p" => Some(parent_str.to_string()),
            "p:d" => Some(Self::user_known_dir("Desktop", parent_str)),
            "p:m" => Some(Self::user_known_dir("Music", parent_str)),
            "p:v" => Some(Self::user_known_dir("Videos", parent_str)),
            "p:p" => Some(Self::user_known_dir("Pictures", parent_str)),
            "f" => Some(stem.to_string()),
            "F" => Some(stem.to_uppercase()),
            "o" => Some(out_ext.to_string()),
            "O" => Some(out_ext.to_uppercase()),
            "i" => Some(in_ext.to_ascii_lowercase()),
            "I" => Some(in_ext.to_ascii_uppercase()),
            "d0" => Some(d0.to_string()),
            "D0" => Some(d0.to_uppercase()),
            "d1" => Some(d1.to_string()),
            "D1" => Some(d1.to_uppercase()),
            "n:i" => Some(index_1_based.to_string()),
            "n:c" => Some(total_count.to_string()),
            _ if token.starts_with("d:") => {
                let raw_fmt = &token[2..];
                let chrono_fmt = raw_fmt
                    .replace("yyyy", "%Y")
                    .replace("MM", "%m")
                    .replace("dd", "%d")
                    .replace("HH", "%H")
                    .replace("mm", "%M")
                    .replace("ss", "%S");
                Some(Local::now().format(&chrono_fmt).to_string())
            }
            _ => None,
        }
    }

    fn user_known_dir(sub: &str, fallback: &str) -> String {
        if let Ok(profile) = std::env::var("USERPROFILE") {
            let mut p = PathBuf::from(profile).join(sub).to_string_lossy().to_string();
            if !p.ends_with('\\') && !p.ends_with('/') {
                p.push(std::path::MAIN_SEPARATOR);
            }
            return p;
        }
        fallback.to_string()
    }

    /// Ensures the output path does not overwrite an existing file (or the input itself).
    pub fn ensure_unique(desired: &Path, input_path: &Path) -> PathBuf {
        let same_as_input = desired == input_path;
        if !desired.exists() && !same_as_input {
            return desired.to_path_buf();
        }

        let parent = desired.parent().unwrap_or_else(|| Path::new("."));
        let stem = desired
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "output".to_string());
        let ext = desired
            .extension()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();

        for i in 1..10_000 {
            let file_name = if ext.is_empty() {
                format!("{stem} ({i})")
            } else {
                format!("{stem} ({i}).{ext}")
            };
            let candidate = parent.join(file_name);
            if !candidate.exists() && candidate != input_path {
                return candidate;
            }
        }

        desired.to_path_buf()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_core_tokens() {
        let input = Path::new(r"C:\Users\Demo\Photos\vacation.JPG");
        let out = OutputPathTemplateEngine::resolve("(p)(f)_(d0)_(n:i)of(n:c).(o)", input, "webp", 2, 5);
        assert_eq!(
            out,
            PathBuf::from(r"C:\Users\Demo\Photos\vacation_Photos_2of5.webp")
        );
    }

    #[test]
    fn resolves_uppercase_tokens() {
        let input = Path::new(r"C:\Work\Docs\report.pdf");
        let out = OutputPathTemplateEngine::resolve("(p)(F)_(I)_to_(O).(o)", input, "png", 1, 1);
        assert_eq!(
            out,
            PathBuf::from(r"C:\Work\Docs\REPORT_PDF_to_PNG.png")
        );
    }

    #[test]
    fn ensures_unique_when_colliding() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("sample.png");
        std::fs::write(&file, b"test").unwrap();
        let unique = OutputPathTemplateEngine::ensure_unique(&file, &file);
        assert_eq!(unique, dir.path().join("sample (1).png"));
    }
}
