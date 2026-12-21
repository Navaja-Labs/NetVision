//! Wi-Fi observation models and conservative metadata helpers.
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
    /// Unknown band.
    Unknown,
}

/// Snapshot of the currently connected Wi-Fi network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiObservation {
    /// SSID reported by the operating system.
    pub ssid: Option<String>,
    /// Center frequency in MHz, if reported.
    pub frequency_mhz: Option<u32>,
    /// Band derived only from the reported frequency.
    pub band: WifiBand,
    /// Channel reported by the operating system.
    pub channel: Option<u16>,
    /// Signal in dBm, if reported.
    pub signal_dbm: Option<i16>,
    /// Signal percentage, when dBm is unavailable.
    pub signal_percent: Option<u8>,
    /// Security description reported by the operating system.
    pub security: Option<String>,
    /// Wireless interface name, if reported.
    pub interface_name: Option<String>,
}

/// Classifies a frequency already supplied by a trusted OS API.
#[must_use]
pub fn band_from_frequency_mhz(frequency_mhz: u32) -> WifiBand {
    match frequency_mhz {
        2_400..=2_500 => WifiBand::Ghz2_4,
        5_000..=5_900 => WifiBand::Ghz5,
        5_925..=7_125 => WifiBand::Ghz6,
        _ => WifiBand::Unknown,
    }
}

/// Returns a stable display label for a band.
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
    fn classifies_only_known_frequency_ranges() {
        assert_eq!(band_from_frequency_mhz(2412), WifiBand::Ghz2_4);
        assert_eq!(band_from_frequency_mhz(5180), WifiBand::Ghz5);
        assert_eq!(band_from_frequency_mhz(6105), WifiBand::Ghz6);
        assert_eq!(band_from_frequency_mhz(900), WifiBand::Unknown);
        assert_eq!(band_from_frequency_mhz(7126), WifiBand::Unknown);
    }
}
