//! Platform-independent logic for MACWIN Files (tested anywhere).

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size_bytes: u64,
}

/// List one directory (non-recursive). Inaccessible entries are skipped,
/// never fatal. Directories first, then case-insensitive name order.
/// Capped to keep HDD folders responsive; cap is reported via `truncated`.
pub fn list_dir(dir: &Path, cap: usize) -> (Vec<DirEntry>, bool) {
    let mut out = Vec::new();
    let mut truncated = false;
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            if out.len() >= cap {
                truncated = true;
                break;
            }
            let path = entry.path();
            let Ok(meta) = entry.metadata() else { continue };
            out.push(DirEntry {
                name: entry.file_name().to_string_lossy().into_owned(),
                is_dir: meta.is_dir(),
                size_bytes: if meta.is_dir() { 0 } else { meta.len() },
                path,
            });
        }
    }
    out.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    (out, truncated)
}

pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{bytes} B")
    } else {
        format!("{v:.1} {}", UNITS[u])
    }
}

pub fn parent_of(dir: &Path) -> Option<PathBuf> {
    dir.parent().map(|p| p.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_format() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(2048), "2.0 KB");
        assert_eq!(format_size(5 * 1024 * 1024), "5.0 MB");
    }

    #[test]
    fn list_dir_sorts_dirs_first_and_caps() {
        let tmp = std::env::temp_dir().join("macwin-files-test");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("zeta")).unwrap();
        std::fs::write(tmp.join("alpha.txt"), b"hi").unwrap();
        std::fs::write(tmp.join("beta.txt"), b"hello").unwrap();
        let (entries, truncated) = list_dir(&tmp, 100);
        assert!(!truncated);
        assert_eq!(entries[0].name, "zeta");
        assert!(entries[0].is_dir);
        assert_eq!(entries[1].name, "alpha.txt");
        let (capped, truncated) = list_dir(&tmp, 2);
        assert_eq!(capped.len(), 2);
        assert!(truncated);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn missing_dir_is_empty_not_panic() {
        let (entries, _) = list_dir(Path::new("/definitely/not/here"), 10);
        assert!(entries.is_empty());
    }
}
