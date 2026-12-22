//! Read-only operating-system integration for local network metadata.
use get_if_addrs::get_if_addrs;
use netvision_core::{DeviceObservation, InterfaceConnectionType, IpAddress, NetworkInterface};
#[cfg(target_os = "linux")]
use netvision_wifi::band_from_frequency_mhz;
use netvision_wifi::{WifiBand, WifiObservation};
use std::{
    collections::BTreeMap,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

/// Provides local network-interface metadata.
pub trait InterfaceProvider {
    /// Returns interfaces visible to the current process.
    ///
    /// # Errors
    /// Returns an error if the operating system cannot enumerate interfaces.
    fn list_interfaces(&self) -> Result<Vec<NetworkInterface>, PlatformError>;
}

/// Reads entries already present in the local OS neighbor cache. It never probes hosts.
pub trait NeighborProvider {
    /// Returns cached IPv4/IPv6 neighbor observations.
    ///
    /// # Errors
    /// Returns an error if the local neighbor table cannot be read.
    fn list_neighbors(&self) -> Result<Vec<DeviceObservation>, PlatformError>;
}

/// Reads metadata for the currently connected Wi-Fi network.
pub trait WifiProvider {
    /// Returns the active connection, or None when disconnected/unavailable.
    ///
    /// # Errors
    /// Returns an error if the platform command fails.
    fn current_connection(&self) -> Result<Option<WifiObservation>, PlatformError>;
}

#[derive(Debug, Clone)]
struct LinkMetadata { is_up: bool, mac_address: Option<String>, connection_type: InterfaceConnectionType, link_speed_mbps: Option<u32> }

/// Reads the exact UP flag from the angle-bracketed flags in an `ip link` row.
#[cfg(target_os = "linux")]
fn parse_link_is_up(detail: &str) -> bool {
    detail
        .split_whitespace()
        .next()
        .and_then(|flags| flags.strip_prefix('<')?.strip_suffix('>'))
        .is_some_and(|flags| flags.split(',').any(|flag| flag == "UP"))
}

#[cfg(target_os = "linux")]
fn read_link_metadata() -> BTreeMap<String, LinkMetadata> {
    let mut result = BTreeMap::new();
    let Ok(output) = Command::new("ip").args(["-o", "link", "show"]).output() else { return result; };
    if !output.status.success() { return result; }
    let wifi = Command::new("iw").arg("dev").output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| l.trim().strip_prefix("Interface ").map(str::to_owned)).collect::<std::collections::BTreeSet<_>>()).unwrap_or_default();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let Some((_, rest)) = line.split_once(": ") else { continue; };
        let Some((name, detail)) = rest.split_once(": ") else { continue; };
        let name = name.split('@').next().unwrap_or(name).trim();
        let fields = detail.split_whitespace().collect::<Vec<_>>();
        let mac = fields.windows(2).find(|p| p[0] == "link/ether").map(|p| p[1].to_owned());
        let is_up = parse_link_is_up(detail);
        let kind = if name == "lo" { InterfaceConnectionType::Loopback } else if wifi.contains(name) { InterfaceConnectionType::Wifi } else if mac.is_some() { InterfaceConnectionType::Ethernet } else { InterfaceConnectionType::Other };
        let speed = if kind == InterfaceConnectionType::Wifi {
            Command::new("iw").args(["dev", name, "link"]).output().ok().filter(|o| o.status.success()).and_then(|o| String::from_utf8_lossy(&o.stdout).lines().find_map(|l| l.trim().strip_prefix("tx bitrate:")).and_then(|v| v.split_whitespace().next()?.parse::<f64>().ok())
                .and_then(rounded_speed_mbps))
        } else if kind == InterfaceConnectionType::Ethernet {
            Command::new("ethtool").arg(name).output().ok().filter(|o| o.status.success()).and_then(|o| String::from_utf8_lossy(&o.stdout).lines().find_map(|l| l.trim().strip_prefix("Speed:")).and_then(|v| v.trim().strip_suffix("Mb/s")?.parse::<u32>().ok()))
        } else { None };
        result.insert(name.to_owned(), LinkMetadata { is_up, mac_address: mac, connection_type: kind, link_speed_mbps: speed });
    }
    result
}
#[cfg(target_os = "windows")]
fn read_link_metadata() -> BTreeMap<String, LinkMetadata> {
    // PowerShell reads adapter metadata from Windows' native networking stack.
    // The command is read-only and does not enumerate or contact remote hosts.
    let script = r#"Get-NetAdapter -ErrorAction SilentlyContinue | ForEach-Object { "$($_.Name)|$($_.Status)|$($_.MacAddress)|$($_.LinkSpeed)|$($_.PhysicalMediaType)" }"#;
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output();
    let Ok(output) = output else { return BTreeMap::new(); };
    if !output.status.success() { return BTreeMap::new(); }
    let mut result = BTreeMap::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let fields = line.trim().split('|').collect::<Vec<_>>();
        if fields.len() != 5 || fields[0].is_empty() { continue; }
        let media = fields[4].to_ascii_lowercase();
        let name = fields[0].to_owned();
        let kind = if media.contains("802.11") || media.contains("wireless") {
            InterfaceConnectionType::Wifi
        } else if media.contains("802.3") || media.contains("ethernet") {
            InterfaceConnectionType::Ethernet
        } else {
            InterfaceConnectionType::Other
        };
        let speed = parse_windows_link_speed(fields[3]);
        let mac = fields[2].trim();
        result.insert(name, LinkMetadata {
            is_up: fields[1].eq_ignore_ascii_case("up"),
            mac_address: (!mac.is_empty() && mac != "00-00-00-00-00-00").then(|| mac.to_owned()),
            connection_type: kind,
            link_speed_mbps: speed,
        });
    }
    result
}

#[cfg(target_os = "windows")]
fn parse_windows_link_speed(value: &str) -> Option<u32> {
    let normalized = value.trim().to_ascii_lowercase();
    let (number, multiplier) = if let Some(value) = normalized.strip_suffix("gbps") {
        (value.trim(), 1_000.0)
    } else if let Some(value) = normalized.strip_suffix("mbps") {
        (value.trim(), 1.0)
    } else if let Some(value) = normalized.strip_suffix("kbps") {
        (value.trim(), 0.001)
    } else {
        return None;
    };
    let value = number.parse::<f64>().ok()? * multiplier;
    rounded_speed_mbps(value)
}


#[cfg(any(target_os = "linux", target_os = "windows"))]
fn rounded_speed_mbps(value: f64) -> Option<u32> {
    if value.is_finite() && value >= 0.0 && value <= f64::from(u32::MAX) {
        value.round().to_string().parse().ok()
    } else {
        None
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn read_link_metadata() -> BTreeMap<String, LinkMetadata> { BTreeMap::new() }

/// Native provider for local interface metadata.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemInterfaceProvider;
impl SystemInterfaceProvider {
    /// Creates the provider without performing system calls.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}
impl InterfaceProvider for SystemInterfaceProvider {
    fn list_interfaces(&self) -> Result<Vec<NetworkInterface>, PlatformError> {
        let system_interfaces = get_if_addrs().map_err(operation_error)?;
        let mut interfaces: BTreeMap<String, NetworkInterface> = BTreeMap::new();
        let link_metadata = read_link_metadata();
        for interface in system_interfaces {
            let address_text = match interface.addr {
                get_if_addrs::IfAddr::V4(addr) => addr.ip.to_string(),
                get_if_addrs::IfAddr::V6(addr) => addr.ip.to_string(),
            };
            let address = IpAddress::parse(address_text).map_err(operation_error)?;
            let entry =
                interfaces
                    .entry(interface.name.clone())
                    .or_insert_with(|| NetworkInterface {
                        name: interface.name.clone(),
                        addresses: Vec::new(),
                        is_up: link_metadata.get(&interface.name).map(|item| item.is_up),
                        mac_address: link_metadata.get(&interface.name).and_then(|item| item.mac_address.clone()),
                        connection_type: link_metadata.get(&interface.name).map_or(InterfaceConnectionType::Unknown, |item| item.connection_type),
                        link_speed_mbps: link_metadata.get(&interface.name).and_then(|item| item.link_speed_mbps),
                    });
            if !entry.addresses.contains(&address) {
                entry.addresses.push(address);
            }
        }
        Ok(interfaces.into_values().collect())
    }
}

/// Native provider for the operating system's passive neighbor cache.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemNeighborProvider;
impl SystemNeighborProvider {
    /// Creates the provider without reading the cache.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}
impl NeighborProvider for SystemNeighborProvider {
    fn list_neighbors(&self) -> Result<Vec<DeviceObservation>, PlatformError> {
        let output = neighbor_command()?;
        if !output.status.success() {
            return Err(PlatformError::OperationFailed(
                "The OS neighbor-cache command failed".into(),
            ));
        }
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(operation_error)?
            .as_secs();
        let mut observations = Vec::new();
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            if let Some((ip, mac)) = parse_neighbor_line(line) {
                let address = IpAddress::parse(ip).map_err(operation_error)?;
                if observations
                    .iter()
                    .any(|item: &DeviceObservation| item.address == address)
                {
                    continue;
                }
                observations.push(DeviceObservation {
                    address,
                    mac_address: mac,
                    hostname: None,
                    observed_at_unix: timestamp,
                });
            }
        }
        observations.sort_by(|left, right| left.address.as_str().cmp(right.address.as_str()));
        Ok(observations)
    }
}

#[cfg(target_os = "linux")]
fn neighbor_command() -> Result<std::process::Output, PlatformError> {
    Command::new("ip")
        .args(["neigh", "show"])
        .output()
        .map_err(|error| PlatformError::OperationFailed(format!("Could not run ip neigh: {error}")))
}
#[cfg(target_os = "macos")]
fn neighbor_command() -> Result<std::process::Output, PlatformError> {
    let mut output = Command::new("arp")
        .arg("-an")
        .output()
        .map_err(operation_error)?;
    if !output.status.success() {
        return Err(PlatformError::OperationFailed(
            "arp cache query failed".into(),
        ));
    }
    if let Ok(ndp) = Command::new("ndp").arg("-an").output() {
        if ndp.status.success() {
            output.stdout.extend_from_slice(&ndp.stdout);
        }
    }
    Ok(output)
}
#[cfg(target_os = "windows")]
fn neighbor_command() -> Result<std::process::Output, PlatformError> {
    let mut output = Command::new("arp")
        .arg("-a")
        .output()
        .map_err(operation_error)?;
    if !output.status.success() {
        return Err(PlatformError::OperationFailed(
            "arp cache query failed".into(),
        ));
    }
    if let Ok(neighbors) = Command::new("netsh")
        .args(["interface", "ipv6", "show", "neighbors"])
        .output()
    {
        if neighbors.status.success() {
            output.stdout.extend_from_slice(&neighbors.stdout);
        }
    }
    Ok(output)
}
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn neighbor_command() -> Result<std::process::Output, PlatformError> {
    Err(PlatformError::Unsupported)
}

#[cfg(target_os = "linux")]
fn parse_neighbor_line(line: &str) -> Option<(&str, Option<String>)> {
    let mut parts = line.split_whitespace();
    let ip = parts.next()?;
    ip.parse::<std::net::IpAddr>().ok()?;
    if line.contains("FAILED") || line.contains("INCOMPLETE") {
        return None;
    }
    let fields = parts.collect::<Vec<_>>();
    let mac = fields
        .windows(2)
        .find(|pair| pair[0] == "lladdr")
        .map(|pair| pair[1].to_owned());
    Some((ip, mac))
}
#[cfg(target_os = "macos")]
fn parse_neighbor_line(line: &str) -> Option<(&str, Option<String>)> {
    if let Some(start) = line.find('(') {
        let ip_start = start + 1;
        let end = line[ip_start..].find(')')? + ip_start;
        let ip = &line[ip_start..end];
        ip.parse::<std::net::IpAddr>().ok()?;
        let fields = line[end + 1..].split_whitespace().collect::<Vec<_>>();
        let mac = fields
            .windows(2)
            .find(|pair| pair[0] == "at" && pair[1] != "(incomplete)")
            .map(|pair| pair[1].to_owned());
        return Some((ip, mac));
    }
    let mut fields = line.split_whitespace();
    let ip = fields.next()?;
    ip.parse::<std::net::IpAddr>().ok()?;
    let mac = fields
        .next()
        .filter(|value| value.contains(':') && value.len() == 17)
        .map(str::to_owned);
    Some((ip, mac))
}
#[cfg(target_os = "windows")]
fn parse_neighbor_line(line: &str) -> Option<(&str, Option<String>)> {
    let mut fields = line.split_whitespace();
    let ip = fields.next()?;
    ip.parse::<std::net::IpAddr>().ok()?;
    let mac = fields
        .next()
        .filter(|value| value.len() == 17 && (value.contains('-') || value.contains(':')))
        .map(str::to_owned);
    Some((ip, mac))
}
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn parse_neighbor_line(_line: &str) -> Option<(&str, Option<String>)> {
    None
}

/// Native read-only Wi-Fi status provider.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemWifiProvider;
impl SystemWifiProvider {
    /// Creates the provider without performing system calls.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}
impl WifiProvider for SystemWifiProvider {
    fn current_connection(&self) -> Result<Option<WifiObservation>, PlatformError> {
        wifi_connection()
    }
}

#[cfg(target_os = "linux")]
fn wifi_connection() -> Result<Option<WifiObservation>, PlatformError> {
    let interfaces = Command::new("iw").arg("dev").output().map_err(|error| {
        PlatformError::OperationFailed(format!("iw is needed to read Wi-Fi status: {error}"))
    })?;
    if !interfaces.status.success() {
        return Err(PlatformError::OperationFailed("iw dev failed".into()));
    }

    let interface_names = String::from_utf8_lossy(&interfaces.stdout)
        .lines()
        .filter_map(|line| line.trim().strip_prefix("Interface ").map(str::to_owned))
        .collect::<Vec<_>>();

    // Check every wireless interface: the first adapter listed by iw dev
    // is not necessarily the one currently connected.
    for interface in interface_names {
        let link = Command::new("iw")
            .args(["dev", interface.as_str(), "link"])
            .output()
            .map_err(operation_error)?;
        if !link.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&link.stdout);
        if text.contains("Not connected.") || !text.lines().any(|line| line.trim().starts_with("SSID:")) {
            continue;
        }

        let mut ssid = None;
        let mut frequency_mhz = None;
        let mut signal_dbm = None;
        for line in text.lines().map(str::trim) {
            if let Some(value) = line.strip_prefix("SSID:") {
                ssid = Some(value.trim().to_owned());
            } else if let Some(value) = line.strip_prefix("freq:") {
                frequency_mhz = value.trim().parse::<u32>().ok();
            } else if let Some(value) = line.strip_prefix("signal:") {
                signal_dbm = value
                    .split_whitespace()
                    .next()
                    .and_then(|item| item.parse::<i16>().ok());
            }
        }

        return Ok(Some(WifiObservation {
            ssid,
            frequency_mhz,
            band: frequency_mhz.map_or(WifiBand::Unknown, band_from_frequency_mhz),
            channel: frequency_mhz.and_then(channel_from_frequency_mhz),
            signal_dbm,
            signal_percent: None,
            // iw link does not reliably expose negotiated security mode.
            // Do not guess it or inspect saved credentials to fill this field.
            security: None,
            interface_name: Some(interface),
        }));
    }
    Ok(None)
}

/// Converts a frequency reported by iw link to its IEEE channel number.
#[cfg(target_os = "linux")]
fn channel_from_frequency_mhz(frequency_mhz: u32) -> Option<u16> {
    let channel = match frequency_mhz {
        2_412..=2_472 if (frequency_mhz - 2_407) % 5 == 0 => (frequency_mhz - 2_407) / 5,
        2_484 => 14,
        5_000..=5_895 if frequency_mhz % 5 == 0 => (frequency_mhz - 5_000) / 5,
        5_935 => 2,
        5_955..=7_115 if (frequency_mhz - 5_950) % 5 == 0 => (frequency_mhz - 5_950) / 5,
        _ => return None,
    };
    u16::try_from(channel).ok()
}

#[cfg(target_os = "windows")]
fn wifi_connection() -> Result<Option<WifiObservation>, PlatformError> {
    let output = Command::new("netsh")
        .args(["wlan", "show", "interfaces"])
        .output()
        .map_err(operation_error)?;
    if !output.status.success() {
        return Err(PlatformError::OperationFailed(
            "netsh WLAN query failed".into(),
        ));
    }
    let mut values = BTreeMap::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if let Some((key, value)) = line.split_once(':') {
            values.insert(key.trim().to_ascii_lowercase(), value.trim().to_owned());
        }
    }
    let ssid = values
        .get("ssid")
        .filter(|value| !value.is_empty())
        .cloned();
    if ssid.is_none() {
        return Ok(None);
    }
    Ok(Some(WifiObservation {
        ssid,
        frequency_mhz: None,
        band: WifiBand::Unknown,
        channel: values.get("channel").and_then(|value| value.parse().ok()),
        signal_dbm: None,
        signal_percent: values
            .get("signal")
            .and_then(|value| value.trim_end_matches('%').parse().ok()),
        security: values.get("authentication").cloned(),
        interface_name: values.get("name").cloned(),
    }))
}
#[cfg(target_os = "macos")]
fn wifi_connection() -> Result<Option<WifiObservation>, PlatformError> {
    let airport =
        "/System/Library/PrivateFrameworks/Apple80211.framework/Versions/Current/Resources/airport";
    let output = Command::new(airport)
        .arg("-I")
        .output()
        .map_err(operation_error)?;
    if !output.status.success() {
        return Ok(None);
    }
    let mut values = BTreeMap::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if let Some((key, value)) = line.trim().split_once(':') {
            values.insert(key.trim().to_owned(), value.trim().to_owned());
        }
    }
    let ssid = values
        .get("SSID")
        .filter(|value| !value.is_empty())
        .cloned();
    if ssid.is_none() {
        return Ok(None);
    }
    Ok(Some(WifiObservation {
        ssid,
        frequency_mhz: None,
        band: WifiBand::Unknown,
        channel: values
            .get("channel")
            .and_then(|value| value.split(',').next()?.parse().ok()),
        signal_dbm: values
            .get("agrCtlRSSI")
            .and_then(|value| value.parse().ok()),
        signal_percent: None,
        security: None,
        interface_name: values.get("interface").cloned(),
    }))
}
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn wifi_connection() -> Result<Option<WifiObservation>, PlatformError> {
    Err(PlatformError::Unsupported)
}

fn operation_error(error: impl std::fmt::Display) -> PlatformError {
    PlatformError::OperationFailed(error.to_string())
}

/// Errors returned by platform collectors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformError {
    /// Capability is not implemented on this platform.
    Unsupported,
    /// The operating system denied access.
    PermissionDenied,
    /// A platform API or command failed.
    OperationFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_provider_returns_valid_local_addresses() {
        let result = SystemInterfaceProvider::new().list_interfaces();
        assert!(result.is_ok(), "interface enumeration failed: {result:?}");
        for interface in result.unwrap() {
            assert_ne!(interface.name, "");
            for address in interface.addresses {
                assert!(address.as_str().parse::<std::net::IpAddr>().is_ok());
            }
        }
    }
    #[cfg(target_os = "windows")]
    #[test]
    fn parses_windows_link_speeds_without_guessing_units() {
        assert_eq!(parse_windows_link_speed("1 Gbps"), Some(1_000));
        assert_eq!(parse_windows_link_speed("780 Mbps"), Some(780));
        assert_eq!(parse_windows_link_speed("100 Kbps"), Some(0));
        assert_eq!(parse_windows_link_speed("Unknown"), None);
        assert_eq!(parse_windows_link_speed("NaN Mbps"), None);
        assert_eq!(parse_windows_link_speed("-1 Mbps"), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn converts_reported_wifi_frequencies_to_channels() {
        assert_eq!(channel_from_frequency_mhz(2412), Some(1));
        assert_eq!(channel_from_frequency_mhz(2484), Some(14));
        assert_eq!(channel_from_frequency_mhz(5180), Some(36));
        assert_eq!(channel_from_frequency_mhz(5935), Some(2));
        assert_eq!(channel_from_frequency_mhz(5955), Some(1));
        assert_eq!(channel_from_frequency_mhz(900), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn parses_link_up_flag_without_confusing_lower_up() {
        assert!(parse_link_is_up("<BROADCAST,MULTICAST,UP,LOWER_UP> mtu 1500"));
        assert!(parse_link_is_up("<LOOPBACK,UP,LOWER_UP> mtu 65536"));
        assert!(!parse_link_is_up("<BROADCAST,MULTICAST> mtu 1500"));
        assert!(!parse_link_is_up("<BROADCAST,LOWER_UP> mtu 1500"));
        assert!(!parse_link_is_up("malformed link row"));
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn parses_linux_neighbor_cache_entries() {
        let (ip, mac) =
            parse_neighbor_line("192.168.1.1 dev wlan0 lladdr aa:bb:cc:dd:ee:ff REACHABLE")
                .unwrap();
        assert_eq!(ip, "192.168.1.1");
        assert_eq!(mac.as_deref(), Some("aa:bb:cc:dd:ee:ff"));
        assert!(parse_neighbor_line("192.168.1.2 dev wlan0 INCOMPLETE").is_none());
    }
}
