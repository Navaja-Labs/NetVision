//! Wireless observation models. Collection requires OS/adapter support.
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
    /// Network name, if broadcast and available.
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
