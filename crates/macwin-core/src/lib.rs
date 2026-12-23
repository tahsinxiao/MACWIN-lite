//! Platform-independent core logic shared by MACWIN Lite desktop components.
//!
//! Everything here is pure and unit-testable on any OS, so CI can verify it
//! without a Windows GUI. Win32-specific code lives in the component crates.

/// A wall-clock time of day, as supplied by the platform layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeOfDay {
    pub hour: u8,   // 0..=23
    pub minute: u8, // 0..=59
    pub second: u8, // 0..=59
}

impl TimeOfDay {
    pub fn new(hour: u8, minute: u8, second: u8) -> Option<Self> {
        if hour < 24 && minute < 60 && second < 60 {
            Some(Self {
                hour,
                minute,
                second,
            })
        } else {
            None
        }
    }

    /// 24-hour `HH:MM` format used by the top bar clock.
    pub fn format_hh_mm(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    /// 24-hour `HH:MM:SS` format, used in diagnostics.
    pub fn format_hh_mm_ss(&self) -> String {
        format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
    }
}

/// Scale a design-unit length (at 96 DPI) to physical pixels for `dpi`.
///
/// Returns at least 1 so thin elements never vanish at low DPI.
pub fn scale_for_dpi(design_px: i32, dpi: u32) -> i32 {
    if dpi == 0 {
        return design_px.max(1);
    }
    ((design_px as i64 * dpi as i64 + 48) / 96).max(1) as i32
}

/// Height of the MACWIN top bar in design units (96 DPI).
pub const TOP_BAR_HEIGHT_DESIGN_PX: i32 = 32;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_clock_with_zero_padding() {
        let t = TimeOfDay::new(9, 5, 3).unwrap();
        assert_eq!(t.format_hh_mm(), "09:05");
        assert_eq!(t.format_hh_mm_ss(), "09:05:03");
    }

    #[test]
    fn rejects_out_of_range_time() {
        assert!(TimeOfDay::new(24, 0, 0).is_none());
        assert!(TimeOfDay::new(0, 60, 0).is_none());
        assert!(TimeOfDay::new(0, 0, 60).is_none());
    }

    #[test]
    fn scales_for_dpi() {
        assert_eq!(scale_for_dpi(32, 96), 32);
        assert_eq!(scale_for_dpi(32, 144), 48);
        assert_eq!(scale_for_dpi(32, 192), 64);
        assert_eq!(scale_for_dpi(1, 48), 1);
        assert_eq!(scale_for_dpi(32, 0), 32);
    }
}

/// Structured diagnostics: one line, stable field order, no dependencies.
/// Format: `HH:MM:SS LEVEL component message`
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
}

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Error => "ERROR",
            LogLevel::Warn => "WARN",
            LogLevel::Info => "INFO",
            LogLevel::Debug => "DEBUG",
        }
    }
}

pub fn format_log_line(time: TimeOfDay, level: LogLevel, component: &str, message: &str) -> String {
    // Keep one physical line per record: strip embedded newlines from fields
    // so log parsing and rotation stay trivial.
    let component: String = component
        .chars()
        .filter(|c| *c != '\n' && *c != '\r')
        .collect();
    let message: String = message
        .chars()
        .filter(|c| *c != '\n' && *c != '\r')
        .collect();
    format!(
        "{} {} {} {}",
        time.format_hh_mm_ss(),
        level.as_str(),
        component,
        message
    )
}

/// Shared desktop configuration interface (values only; file format and
/// location are a maintainer decision — see docs/platform-architecture.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesktopConfig {
    pub top_bar_height_design_px: i32,
    pub clock_show_seconds: bool,
    pub animations_enabled: bool,
}

impl Default for DesktopConfig {
    fn default() -> Self {
        Self {
            top_bar_height_design_px: TOP_BAR_HEIGHT_DESIGN_PX,
            clock_show_seconds: false,
            // Off by default: target tier includes 4 GB / HDD / old iGPU.
            animations_enabled: false,
        }
    }
}

impl DesktopConfig {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !(16..=96).contains(&self.top_bar_height_design_px) {
            return Err("top_bar_height_design_px out of range 16..=96");
        }
        Ok(())
    }
}

/// A request to launch an application or open a document, validated before
/// any platform call. The platform layer (ShellExecuteW) lives in the
/// component crate; validation is shared and testable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchRequest {
    pub target: String,
    pub arguments: Option<String>,
}

impl LaunchRequest {
    pub fn new(target: impl Into<String>) -> Result<Self, &'static str> {
        let target = target.into();
        if target.trim().is_empty() {
            return Err("launch target must not be empty");
        }
        if target.contains('\0') {
            return Err("launch target must not contain NUL");
        }
        Ok(Self {
            target,
            arguments: None,
        })
    }
}

/// Component lifecycle error reporting: components report a stable code plus
/// a human message; the shell decides presentation. No component may panic
/// across this boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentError {
    pub component: &'static str,
    pub code: &'static str,
    pub message: String,
}

impl std::fmt::Display for ComponentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} [{}] {}", self.component, self.code, self.message)
    }
}

impl std::error::Error for ComponentError {}

#[cfg(test)]
mod hardening_tests {
    use super::*;

    #[test]
    fn log_line_is_single_line_and_stable() {
        let t = TimeOfDay::new(1, 2, 3).unwrap();
        assert_eq!(
            format_log_line(t, LogLevel::Warn, "desktop", "timer\nfailed"),
            "01:02:03 WARN desktop timerfailed"
        );
    }

    #[test]
    fn default_config_is_valid_and_conservative() {
        let c = DesktopConfig::default();
        assert!(c.validate().is_ok());
        assert!(!c.animations_enabled);
    }

    #[test]
    fn config_validation_rejects_absurd_height() {
        let c = DesktopConfig {
            top_bar_height_design_px: 4,
            ..Default::default()
        };
        assert!(c.validate().is_err());
    }

    #[test]
    fn launch_request_validation() {
        assert!(LaunchRequest::new("notepad.exe").is_ok());
        assert!(LaunchRequest::new("  ").is_err());
        assert!(LaunchRequest::new("a\0b").is_err());
    }
}

/// An installed application entry for the launcher. `target` is a path or
/// shell target validated through LaunchRequest before launching.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppEntry {
    pub name: String,
    pub target: String,
}

/// Case-insensitive substring search over app names. Empty query returns all.
/// Results keep input order (caller sorts once at scan time); no allocation
/// beyond the result vector. Called per keystroke over a cached list — never
/// rescans the filesystem.
pub fn search_apps<'a>(apps: &'a [AppEntry], query: &str) -> Vec<&'a AppEntry> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return apps.iter().collect();
    }
    apps.iter()
        .filter(|a| a.name.to_lowercase().contains(&q))
        .collect()
}

/// Battery indicator text. `percent` is None when Windows reports unknown
/// (255) or no battery (desktop). Never invent a value.
pub fn format_battery(percent: Option<u8>, charging: bool) -> String {
    match percent {
        Some(p) if p <= 100 => {
            if charging {
                format!("Battery {p}% (charging)")
            } else {
                format!("Battery {p}%")
            }
        }
        _ => "Battery —".to_string(),
    }
}

/// Dock layout: total width for `count` items at a given DPI.
pub fn dock_width(count: usize, item_design_px: i32, gap_design_px: i32, dpi: u32) -> i32 {
    if count == 0 {
        return 0;
    }
    let item = scale_for_dpi(item_design_px, dpi);
    let gap = scale_for_dpi(gap_design_px, dpi);
    count as i32 * item + (count as i32 + 1) * gap
}

#[cfg(test)]
mod phase2_tests {
    use super::*;

    fn apps() -> Vec<AppEntry> {
        vec![
            AppEntry {
                name: "Notepad".into(),
                target: "notepad.exe".into(),
            },
            AppEntry {
                name: "Calculator".into(),
                target: "calc.exe".into(),
            },
            AppEntry {
                name: "Notes".into(),
                target: "notes.exe".into(),
            },
        ]
    }

    #[test]
    fn search_filters_case_insensitively() {
        let a = apps();
        assert_eq!(search_apps(&a, "note").len(), 2);
        assert_eq!(search_apps(&a, "CALC").len(), 1);
        assert_eq!(search_apps(&a, "").len(), 3);
        assert_eq!(search_apps(&a, "zzz").len(), 0);
    }

    #[test]
    fn battery_never_invents_value() {
        assert_eq!(format_battery(Some(80), false), "Battery 80%");
        assert_eq!(format_battery(Some(80), true), "Battery 80% (charging)");
        assert_eq!(format_battery(None, false), "Battery —");
        assert_eq!(format_battery(Some(255), false), "Battery —");
    }

    #[test]
    fn dock_width_scales() {
        assert_eq!(dock_width(0, 48, 8, 96), 0);
        assert_eq!(dock_width(4, 48, 8, 96), 4 * 48 + 5 * 8);
        assert_eq!(dock_width(4, 48, 8, 192), 2 * (4 * 48 + 5 * 8));
    }
}

/// Dock hit-testing: returns the item index only when `x` falls inside an
/// item's bounds. Clicks in gaps, before the first item, or past the last
/// item return None (previously gap clicks mapped to the next item).
pub fn dock_hit_test(x: i32, item_px: i32, gap_px: i32, count: usize) -> Option<usize> {
    if item_px <= 0 || gap_px < 0 || count == 0 {
        return None;
    }
    let stride = item_px + gap_px;
    let rel = x - gap_px;
    if rel < 0 {
        return None;
    }
    let idx = (rel / stride) as usize;
    if idx >= count {
        return None;
    }
    let within = rel % stride;
    if within >= item_px {
        return None; // gap region
    }
    Some(idx)
}

/// Case-insensitive dedup by name, keeping the first entry. Start Menu
/// scanning merges user + common folders where the same app often appears
/// in both with different casing.
pub fn dedup_apps(apps: &mut Vec<AppEntry>) {
    let mut seen = std::collections::HashSet::new();
    apps.retain(|a| seen.insert(a.name.to_lowercase()));
}

#[cfg(test)]
mod review_tests {
    use super::*;

    #[test]
    fn dock_hit_test_gaps_and_bounds() {
        // item 56, gap 8, 5 items: item0 = [8,64), gap [64,72), item1 [72,128)
        assert_eq!(dock_hit_test(0, 56, 8, 5), None);
        assert_eq!(dock_hit_test(8, 56, 8, 5), Some(0));
        assert_eq!(dock_hit_test(63, 56, 8, 5), Some(0));
        assert_eq!(dock_hit_test(64, 56, 8, 5), None); // gap
        assert_eq!(dock_hit_test(71, 56, 8, 5), None); // gap
        assert_eq!(dock_hit_test(72, 56, 8, 5), Some(1));
        assert_eq!(dock_hit_test(10_000, 56, 8, 5), None);
        assert_eq!(dock_hit_test(-5, 56, 8, 5), None);
        assert_eq!(dock_hit_test(10, 56, 8, 0), None);
    }

    #[test]
    fn dedup_is_case_insensitive() {
        let mut apps = vec![
            AppEntry {
                name: "Notepad".into(),
                target: "a.lnk".into(),
            },
            AppEntry {
                name: "notepad".into(),
                target: "b.lnk".into(),
            },
            AppEntry {
                name: "Calc".into(),
                target: "c.lnk".into(),
            },
        ];
        dedup_apps(&mut apps);
        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0].target, "a.lnk");
    }
}

/// Explicit MACWIN app registration (Phase 3.5). No plugin system: apps are
/// listed here, discovered next to the running executable, and launched as
/// ordinary processes. Missing apps fail gracefully.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisteredApp {
    pub id: &'static str,
    pub name: &'static str,
    pub exe_name: &'static str,
}

pub const REGISTERED_APPS: &[RegisteredApp] = &[RegisteredApp {
    id: "macwin-files",
    name: "MACWIN Files",
    exe_name: "macwin-files.exe",
}];

/// Candidate locations for a registered app, in order: same directory as
/// the desktop exe (packaged layout), then sibling app folder (dev layout
/// target/<profile>/). No absolute/developer paths.
pub fn app_candidates(exe_dir: &std::path::Path, app: &RegisteredApp) -> Vec<std::path::PathBuf> {
    vec![
        exe_dir.join(app.exe_name),
        exe_dir.join("apps").join(app.exe_name),
    ]
}

pub fn resolve_app(exe_dir: &std::path::Path, app: &RegisteredApp) -> Option<std::path::PathBuf> {
    app_candidates(exe_dir, app)
        .into_iter()
        .find(|p| p.is_file())
}

/// Minimal shared settings (schema v1). Parsed by hand from a tiny TOML
/// subset to avoid a dependency; unknown/invalid values fall back to
/// defaults and never prevent startup. Location (per-user, reversible —
/// delete the file to reset): %APPDATA%\MACWIN\settings.toml
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub version: u32,
    pub animations_enabled: bool,
    pub top_bar_height_design_px: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            animations_enabled: false,
            top_bar_height_design_px: TOP_BAR_HEIGHT_DESIGN_PX,
        }
    }
}

pub fn parse_settings(text: &str) -> Settings {
    // Schema gate: version must be present and exactly 1. Missing,
    // malformed or unsupported version -> full defaults; values from an
    // unknown schema are never applied.
    // Exactly one version key, exactly "1": duplicate keys (e.g.
    // version = 2 followed by version = 1) are malformed -> defaults.
    let versions: Vec<&str> = text
        .lines()
        .filter_map(|line| line.trim().split_once('='))
        .filter(|(k, _)| k.trim() == "version")
        .map(|(_, v)| v.trim().trim_matches('"'))
        .collect();
    let version_ok = versions == ["1"];
    if !version_ok {
        return Settings::default();
    }
    let mut s = Settings::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let (key, value) = (key.trim(), value.trim().trim_matches('"'));
        match key {
            "version" => {
                if let Ok(v) = value.parse() {
                    s.version = v;
                }
            }
            "animations_enabled" => match value {
                "true" => s.animations_enabled = true,
                "false" => s.animations_enabled = false,
                _ => {}
            },
            "top_bar_height_design_px" => {
                if let Ok(v) = value.parse::<i32>() {
                    if (16..=96).contains(&v) {
                        s.top_bar_height_design_px = v;
                    }
                }
            }
            _ => {}
        }
    }
    s
}

#[cfg(test)]
mod phase35_tests {
    use super::*;

    #[test]
    fn settings_defaults_and_invalid_fallback() {
        assert_eq!(parse_settings(""), Settings::default());
        assert_eq!(parse_settings("garbage\n===\n"), Settings::default());
        let s = parse_settings(
            "version = 1\nanimations_enabled = true\ntop_bar_height_design_px = 40\n",
        );
        assert!(s.animations_enabled);
        assert_eq!(s.top_bar_height_design_px, 40);
        // Out-of-range height ignored, default kept.
        let s = parse_settings("top_bar_height_design_px = 9999\n");
        assert_eq!(s.top_bar_height_design_px, TOP_BAR_HEIGHT_DESIGN_PX);
    }

    #[test]
    fn settings_unsupported_or_malformed_version_uses_defaults() {
        // Unsupported future version: values not applied.
        let s = parse_settings(
            "version = 2\nanimations_enabled = true\ntop_bar_height_design_px = 40\n",
        );
        assert_eq!(s, Settings::default());
        // Malformed version.
        let s = parse_settings("version = abc\nanimations_enabled = true\n");
        assert_eq!(s, Settings::default());
        // Missing version.
        let s = parse_settings("animations_enabled = true\ntop_bar_height_design_px = 40\n");
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn settings_duplicate_version_key_uses_defaults() {
        let s = parse_settings("version = 2\nversion = 1\nanimations_enabled = true\n");
        assert_eq!(s, Settings::default());
        let s = parse_settings("version = 1\nversion = 1\nanimations_enabled = true\n");
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn app_discovery_candidates_and_missing() {
        let dir = std::path::Path::new("/nonexistent-macwin");
        let app = &REGISTERED_APPS[0];
        let c = app_candidates(dir, app);
        assert_eq!(c.len(), 2);
        assert!(c[0].ends_with("macwin-files.exe"));
        assert_eq!(resolve_app(dir, app), None);
    }

    #[test]
    fn registered_ids_unique() {
        let mut ids: Vec<_> = REGISTERED_APPS.iter().map(|a| a.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), REGISTERED_APPS.len());
    }
}
