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
