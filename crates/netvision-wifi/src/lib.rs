//! Wi-Fi observation models and conservative metadata helpers.
//!
//! Collection is delegated to operating-system APIs; this crate does not capture traffic.
use std::fmt;

/// Wi-Fi frequency band.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WifiBand {
    /// 2.4 GHz band.
    Ghz2_4,
    /// 5 GHz band.
    Ghz5,
    /// 6 GHz band.
    Ghz6,
    /// Band could not be determined.
    Unknown,
}

/// A wireless network observation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiObservation {
    /// Network name, if reported by the operating system.
    pub ssid: Option<String>,
    /// Radio band.
    pub band: WifiBand,
    /// Channel number, if reported by the platform.
    pub channel: Option<u16>,
    /// Signal strength in dBm, if reported.
    pub signal_dbm: Option<i16>,
    /// Security description supplied by the platform.
    pub security: Option<String>,
}

/// Classifies a reported center frequency without guessing outside common bands.
///
/// This helper only classifies a frequency already supplied by a trusted platform
/// API; it does not discover channels or infer radio metadata from IP addresses.
#[must_use]
pub fn band_from_frequency_mhz(frequency_mhz: u32) -> WifiBand {
    match frequency_mhz {
        2_400..=2_500 => WifiBand::Ghz2_4,
        5_000..=5_900 => WifiBand::Ghz5,
        5_925..=7_125 => WifiBand::Ghz6,
        _ => WifiBand::Unknown,
    }
}

/// Returns a concise, stable label for a Wi-Fi band.
#[must_use]
pub fn band_label(band: WifiBand) -> &'static str {
    match band {
        WifiBand::Ghz2_4 => "2.4 GHz",
        WifiBand::Ghz5 => "5 GHz",
        WifiBand::Ghz6 => "6 GHz",
        WifiBand::Unknown => "Unknown",
    }
}

impl fmt::Display for WifiBand {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(band_label(*self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_reported_frequency_ranges() {
        assert_eq!(band_from_frequency_mhz(2_412), WifiBand::Ghz2_4);
        assert_eq!(band_from_frequency_mhz(5_180), WifiBand::Ghz5);
        assert_eq!(band_from_frequency_mhz(6_105), WifiBand::Ghz6);
        assert_eq!(band_from_frequency_mhz(900), WifiBand::Unknown);
        assert_eq!(band_from_frequency_mhz(7_126), WifiBand::Unknown);
    }

    #[test]
    fn unknown_band_is_explicit() {
        assert_eq!(WifiBand::Unknown.to_string(), "Unknown");
    }
}
