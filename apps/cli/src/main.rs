//! `NetVision` command-line entry point.
use netvision_identification::{category_from_hostname, mac_address_kind, vendor_from_mac, MacAddressKind};
use netvision_platform::{
    InterfaceProvider, NeighborProvider, SystemInterfaceProvider, SystemNeighborProvider,
    SystemWifiProvider, WifiProvider,
};
use netvision_storage::SqliteObservationStore;
use std::{fmt::Write as FmtWrite, fs, io::{self, Write}, path::PathBuf, process::{Command, ExitCode}, thread, time::{Duration, Instant}};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("interfaces") if args.next().is_none() => list_interfaces(),
        Some("devices") if args.next().is_none() => list_devices(),
        Some("wifi") if args.next().is_none() => show_wifi(),
        Some("status") if args.next().is_none() => show_status(),
        Some("monitor") => { let monitor_args = args.collect::<Vec<_>>(); monitor_traffic(&monitor_args) },
        Some("history") if args.next().is_none() => show_history(),
        Some("export") => {
            let export_args = args.collect::<Vec<_>>();
            export_history(&export_args)
        },
        Some("--help" | "-h") | None => {
            print_help();
            ExitCode::SUCCESS
        }
        Some(command) => {
            eprintln!("Unknown command or invalid arguments: {command}");
            print_help();
            ExitCode::from(2)
        }
    }
}

fn print_help() {
    println!("NetVision {}\n", env!("CARGO_PKG_VERSION"));
    println!("Read-only local network visibility and inventory\n");
    println!("Usage:");
    println!("  netvision interfaces       List local interfaces and IP addresses");
    println!("  netvision devices          Read the OS neighbor cache (no probes)");
    println!("  netvision wifi             Show current Wi-Fi connection metadata");
    println!("  netvision status           Show connection, gateway and DNS details");
    println!("  netvision monitor [--interval SECONDS] [--interface NAME]");
    println!("                              Live local traffic (Ctrl+C to stop)");
    println!("  netvision history          Show locally stored observations");
    println!("  netvision export --format csv|json [--output FILE]");
    println!("  netvision --help           Show this help\n");
    println!("Reads local OS metadata and caches only. No remote hosts are probed.");
}

fn list_interfaces() -> ExitCode {
    match SystemInterfaceProvider::new().list_interfaces() {
        Ok(interfaces) if interfaces.is_empty() => {
            println!("No interfaces with assigned IP addresses were reported.");
            ExitCode::SUCCESS
        }
        Ok(interfaces) => {
            println!("Local network interfaces\n========================");
            for interface in interfaces {
                println!("\n{}", interface.name);
                println!("  Type: {}", connection_type_label(interface.connection_type));
                println!("  MAC: {}", interface.mac_address.as_deref().unwrap_or("not reported"));
                println!("  Link rate: {}", interface.link_speed_mbps.map_or_else(|| "not reported".into(), |rate| format!("{rate} Mbps")));
                println!(
                    "  State: {}",
                    match interface.is_up {
                        Some(true) => "up",
                        Some(false) => "down",
                        None => "unknown",
                    }
                );
                for address in interface.addresses {
                    let family = match address.as_str().parse::<std::net::IpAddr>() {
                        Ok(std::net::IpAddr::V4(_)) => "IPv4",
                        Ok(std::net::IpAddr::V6(_)) => "IPv6",
                        Err(_) => "IP",
                    };
                    println!("  {family}: {}", address.as_str());
                }
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Could not enumerate local interfaces: {error:?}");
            ExitCode::FAILURE
        }
    }
}

fn list_devices() -> ExitCode {
    match SystemNeighborProvider::new().list_neighbors() {
        Ok(devices) => {
            if devices.is_empty() {
                println!("No cached neighbors. This is normal on an idle network.");
            }
            println!("Devices from the OS neighbor cache (passive)\n");
            for device in &devices {
                println!(
                    "{}  MAC: {}",
                    device.address.as_str(),
                    device.mac_address.as_deref().unwrap_or("not reported")
                );
                if let Some(hostname) = device.hostname.as_deref() {
                    println!("  Hostname: {hostname}");
                    if let Some(category) = category_from_hostname(hostname) {
                        println!("  Probable category: {:?} ({}% confidence)", category.category, category.confidence);
                        for evidence in category.evidence {
                            println!("    Evidence: {evidence}");
                        }
                    }
                }
                if let Some(mac) = device.mac_address.as_deref() {
                    match mac_address_kind(mac) {
                        Some(MacAddressKind::GloballyAdministered) => {
                            if let Some(hint) = vendor_from_mac(mac) {
                                println!("  Vendor hint: {} ({}% confidence)", hint.label, hint.confidence);
                                for evidence in hint.evidence {
                                    println!("    Evidence: {evidence}");
                                }
                            } else {
                                println!("  MAC class: globally administered; no match in the small bundled OUI list");
                            }
                        }
                        Some(MacAddressKind::LocallyAdministered) => {
                            println!("  MAC class: locally administered (may be privacy-randomized); vendor lookup skipped");
                        }
                        Some(MacAddressKind::Multicast) => {
                            println!("  MAC class: multicast/group address; not treated as an individual device vendor");
                        }
                        None => println!("  MAC class: unrecognized format"),
                    }
                }
            }
            match open_store().and_then(|mut store| {
                for device in &devices {
                    store.save(device).map_err(|error| error.to_string())?;
                }
                Ok(())
            }) {
                Ok(()) => println!("\nSaved {} observations to local history.", devices.len()),
                Err(error) => eprintln!("Warning: could not save local history: {error}"),
            }
            println!("No packets were sent; entries come from the OS cache.");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Could not read the OS neighbor cache: {error:?}");
            ExitCode::FAILURE
        }
    }
}

fn show_wifi() -> ExitCode {
    match SystemWifiProvider::new().current_connection() {
        Ok(Some(wifi)) => {
            println!("Current Wi-Fi connection");
            println!("  SSID: {}", wifi.ssid.as_deref().unwrap_or("not reported"));
            println!(
                "  Interface: {}",
                wifi.interface_name.as_deref().unwrap_or("not reported")
            );
            println!("  Band: {}", wifi.band);
            println!(
                "  Frequency: {}",
                wifi.frequency_mhz
                    .map_or_else(|| "not reported".into(), |value| format!("{value} MHz"))
            );
            println!(
                "  Channel: {}",
                wifi.channel
                    .map_or_else(|| "not reported".into(), |value| value.to_string())
            );
            println!(
                "  Signal: {}",
                wifi.signal_dbm.map_or_else(
                    || wifi
                        .signal_percent
                        .map_or_else(|| "not reported".into(), |value| format!("{value}%")),
                    |value| format!("{value} dBm")
                )
            );
            println!(
                "  Security: {}",
                wifi.security.as_deref().unwrap_or("not reported")
            );
            ExitCode::SUCCESS
        }
        Ok(None) => {
            println!("No active Wi-Fi connection was reported.");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Could not read Wi-Fi status: {error:?}");
            ExitCode::FAILURE
        }
    }
}

fn connection_type_label(kind: netvision_core::InterfaceConnectionType) -> &'static str {
    match kind {
        netvision_core::InterfaceConnectionType::Wifi => "Wi-Fi",
        netvision_core::InterfaceConnectionType::Ethernet => "Ethernet",
        netvision_core::InterfaceConnectionType::Loopback => "Loopback",
        netvision_core::InterfaceConnectionType::Other => "Other",
        netvision_core::InterfaceConnectionType::Unknown => "Unknown",
    }
}

fn show_status() -> ExitCode {
    println!("NetVision — local connection status\n==================================");
    let interfaces = match SystemInterfaceProvider::new().list_interfaces() {
        Ok(value) => value,
        Err(error) => {
            eprintln!("Could not enumerate interfaces: {error:?}");
            return ExitCode::FAILURE;
        }
    };
    for item in interfaces {
        println!("\n{} [{}]", item.name, connection_type_label(item.connection_type));
        println!("  State: {}", item.is_up.map_or("unknown", |up| if up { "up" } else { "down" }));
        println!("  MAC: {}", item.mac_address.as_deref().unwrap_or("not reported"));
        println!("  Link rate: {}", item.link_speed_mbps.map_or_else(|| "not reported".into(), |v| format!("{v} Mbps")));
        for address in item.addresses {
            println!("  IP: {}", address.as_str());
        }
    }
    println!("\nGateway / DNS");
    match read_route_and_dns() {
        Ok(lines) if !lines.is_empty() => for line in lines { println!("  {line}"); },
        Ok(_) => println!("  Not reported by this system."),
        Err(error) => println!("  Could not read details: {error}"),
    }
    println!("\nLink speed is negotiated adapter rate, not internet throughput.");
    ExitCode::SUCCESS
}

#[cfg(target_os = "linux")]
/// Keeps a consistent fallible interface across supported platforms.
#[allow(clippy::unnecessary_wraps)]
fn read_route_and_dns() -> Result<Vec<String>, String> {
    let mut result = Vec::new();
    if let Ok(output) = Command::new("ip").args(["route", "show", "default"]).output() {
        if output.status.success() {
            for line in String::from_utf8_lossy(&output.stdout).lines() {
                if let Some(gateway) = line.split_whitespace().collect::<Vec<_>>().windows(2)
                    .find(|pair| pair[0] == "via").map(|pair| pair[1]) {
                    result.push(format!("Default gateway: {gateway}"));
                }
                if let Some(device) = line.split_whitespace().collect::<Vec<_>>().windows(2)
                    .find(|pair| pair[0] == "dev").map(|pair| pair[1]) {
                    result.push(format!("Default interface: {device}"));
                }
            }
        }
    }
    if let Ok(content) = fs::read_to_string("/etc/resolv.conf") {
        for server in content.lines().filter_map(|line| {
            let mut parts = line.split_whitespace();
            (parts.next()? == "nameserver").then(|| parts.next()).flatten()
        }) {
            result.push(format!("DNS: {server}"));
        }
    }
    Ok(result)
}

#[cfg(target_os = "windows")]
fn read_route_and_dns() -> Result<Vec<String>, String> {
    let script = r#"Get-NetIPConfiguration | Where-Object { $_.IPv4DefaultGateway -or $_.DNSServer } | ForEach-Object { if ($_.IPv4DefaultGateway) { "Gateway: $($_.IPv4DefaultGateway.NextHop)" }; foreach ($dns in $_.DNSServer.ServerAddresses) { "DNS: $dns" } }"#;
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output().map_err(|error| error.to_string())?;
    if !output.status.success() { return Err("PowerShell network configuration query failed".into()); }
    Ok(String::from_utf8_lossy(&output.stdout).lines().map(str::trim)
        .filter(|line| !line.is_empty()).map(str::to_owned).collect())
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn read_route_and_dns() -> Result<Vec<String>, String> {
    Err("Only Windows and Linux are supported".into())
}

type TrafficCounters = std::collections::BTreeMap<String, (u64, u64)>;

fn parse_monitor_args(args: &[String]) -> Result<(Duration, Option<String>), String> {
    let mut interval = Duration::from_secs(1);
    let mut selected_interface = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--interval" if index + 1 < args.len() => {
                let seconds = args[index + 1]
                    .parse::<u64>()
                    .map_err(|_| "--interval must be an integer from 1 to 60.".to_owned())?;
                if !(1..=60).contains(&seconds) {
                    return Err("--interval must be between 1 and 60 seconds.".to_owned());
                }
                interval = Duration::from_secs(seconds);
                index += 2;
            }
            "--interface"
                if index + 1 < args.len() && !args[index + 1].starts_with("--") =>
            {
                selected_interface = Some(args[index + 1].clone());
                index += 2;
            }
            other => {
                return Err(format!(
                    "Unknown or incomplete monitor argument: {other}\n                     Usage: netvision monitor [--interval 1..60] [--interface NAME]"
                ));
            }
        }
    }

    Ok((interval, selected_interface))
}

fn write_monitor_header<W: Write>(
    output: &mut W,
    interval: Duration,
    elapsed: f64,
) -> io::Result<()> {
    write!(output, "\x1B[2J\x1B[H")?;
    writeln!(output, "NetVision — live interface traffic")?;
    writeln!(
        output,
        "Refresh: {} s (actual interval {elapsed:.2} s) | Ctrl+C to stop",
        interval.as_secs()
    )?;
    writeln!(
        output,
        "Rates are local interface traffic, not an internet speed test."
    )?;
    writeln!(output)?;
    writeln!(
        output,
        "{:<18} {:<27} {:<27} SESSION RX / TX",
        "INTERFACE", "DOWNLOAD RATE", "UPLOAD RATE"
    )?;
    writeln!(output, "{}", "-".repeat(106))
}

#[allow(clippy::cast_precision_loss)]
fn write_monitor_rows<W: Write>(
    output: &mut W,
    current: &TrafficCounters,
    previous: &TrafficCounters,
    elapsed: f64,
    selected_interface: Option<&str>,
    session_totals: &mut TrafficCounters,
) -> io::Result<()> {
    let mut total_download_rate = 0.0;
    let mut total_upload_rate = 0.0;

    for (name, (received_total, sent_total)) in current {
        if selected_interface.is_some_and(|selected| selected != name) {
            continue;
        }

        let (old_received, old_sent) = previous
            .get(name)
            .copied()
            .unwrap_or((*received_total, *sent_total));
        let received = received_total.saturating_sub(old_received);
        let sent = sent_total.saturating_sub(old_sent);
        let download_bytes_per_second = received as f64 / elapsed;
        let upload_bytes_per_second = sent as f64 / elapsed;

        total_download_rate += download_bytes_per_second;
        total_upload_rate += upload_bytes_per_second;

        let totals = session_totals.entry(name.clone()).or_default();
        totals.0 = totals.0.saturating_add(received);
        totals.1 = totals.1.saturating_add(sent);

        writeln!(
            output,
            "{name:<18} {:<27} {:<27} RX total: {:>10} TX total: {:>10}",
            format_traffic_rate(download_bytes_per_second),
            format_traffic_rate(upload_bytes_per_second),
            format_bytes(totals.0),
            format_bytes(totals.1),
        )?;
    }

    writeln!(output, "{}", "-".repeat(110))?;
    writeln!(
        output,
        "{:<18} {:<27} {:<27}",
        "TOTAL",
        format_traffic_rate(total_download_rate),
        format_traffic_rate(total_upload_rate)
    )
}

fn monitor_traffic(args: &[String]) -> ExitCode {
    let (interval, selected_interface) = match parse_monitor_args(args) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };

    println!("NetVision — live interface traffic");
    println!("Press Ctrl+C to stop | interval: {} s", interval.as_secs());
    println!("Rates are local interface traffic, not an internet speed test.");
    if let Some(name) = selected_interface.as_deref() {
        println!("Filtering interface: {name}");
    }

    let mut previous = match read_traffic_counters() {
        Ok(counters) => counters,
        Err(error) => {
            eprintln!("Could not read interface counters: {error}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(name) = selected_interface.as_deref() {
        if !previous.contains_key(name) {
            eprintln!("Interface '{name}' was not found in the OS traffic counters.");
            return ExitCode::from(2);
        }
    }

    let mut previous_at = Instant::now();
    let mut session_totals = TrafficCounters::new();
    let stdout = io::stdout();
    let mut output = stdout.lock();

    loop {
        thread::sleep(interval);
        let current = match read_traffic_counters() {
            Ok(counters) => counters,
            Err(error) => {
                eprintln!("Could not read interface counters: {error}");
                return ExitCode::FAILURE;
            }
        };
        let now = Instant::now();
        let elapsed = now.duration_since(previous_at).as_secs_f64();
        if elapsed <= 0.0 {
            continue;
        }

        // Redraw one fixed table instead of appending output every interval.
        if write_monitor_header(&mut output, interval, elapsed).is_err()
            || write_monitor_rows(
                &mut output,
                &current,
                &previous,
                elapsed,
                selected_interface.as_deref(),
                &mut session_totals,
            )
            .is_err()
        {
            eprintln!("Could not update terminal output.");
            return ExitCode::FAILURE;
        }
        if output.flush().is_err() {
            eprintln!("Could not flush terminal output.");
            return ExitCode::FAILURE;
        }

        previous = current;
        previous_at = now;
    }
}

/// Formats a byte count using decimal network units.
#[allow(clippy::cast_precision_loss)]
fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1_000.0;
    const MB: f64 = 1_000_000.0;
    const GB: f64 = 1_000_000_000.0;
    let value = bytes as f64;
    if value >= GB {
        format!("{:.2} GB", value / GB)
    } else if value >= MB {
        format!("{:.2} MB", value / MB)
    } else if value >= KB {
        format!("{:.2} KB", value / KB)
    } else {
        format!("{bytes} B")
    }
}

/// Formats one byte-per-second rate in Mbps, decimal KB/s, and MB/s.
fn format_traffic_rate(bytes_per_second: f64) -> String {
    let megabits_per_second = bytes_per_second * 8.0 / 1_000_000.0;
    let kilobytes_per_second = bytes_per_second / 1_000.0;
    let megabytes_per_second = bytes_per_second / 1_000_000.0;
    format!(
        "{megabits_per_second:>7.3} Mbps | {kilobytes_per_second:>7.2} KB/s | {megabytes_per_second:>7.4} MB/s"
    )
}

#[cfg(target_os = "linux")]
fn read_traffic_counters() -> Result<std::collections::BTreeMap<String, (u64, u64)>, String> {
    let content = fs::read_to_string("/proc/net/dev").map_err(|error| error.to_string())?;
    let mut result = std::collections::BTreeMap::new();
    for line in content.lines().skip(2) {
        let Some((name, counters)) = line.split_once(':') else { continue; };
        let values = counters.split_whitespace().filter_map(|value| value.parse::<u64>().ok()).collect::<Vec<_>>();
        if values.len() >= 9 {
            result.insert(name.trim().to_owned(), (values[0], values[8]));
        }
    }
    Ok(result)
}

#[cfg(target_os = "windows")]
fn read_traffic_counters() -> Result<std::collections::BTreeMap<String, (u64, u64)>, String> {
    let script = r#"Get-NetAdapterStatistics | ForEach-Object { "$($_.Name)|$($_.ReceivedBytes)|$($_.SentBytes)" }"#;
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output().map_err(|error| error.to_string())?;
    if !output.status.success() { return Err("Could not query adapter traffic counters".into()); }
    let mut result = std::collections::BTreeMap::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let fields = line.trim().split('|').collect::<Vec<_>>();
        if fields.len() == 3 {
            if let (Ok(rx), Ok(tx)) = (fields[1].parse::<u64>(), fields[2].parse::<u64>()) {
                result.insert(fields[0].to_owned(), (rx, tx));
            }
        }
    }
    Ok(result)
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn read_traffic_counters() -> Result<std::collections::BTreeMap<String, (u64, u64)>, String> {
    Err("Only Windows and Linux are supported".into())
}

fn show_history() -> ExitCode {
    match open_store().and_then(|store| store.summary().map_err(|error| error.to_string())) {
        Ok(summaries) => {
            println!("Device history ({} unique IP addresses)", summaries.len());
            for item in summaries {
                println!(
                    "{}  first: {}  last: {}  observations: {}  MAC: {}",
                    item.address.as_str(),
                    item.first_seen_unix,
                    item.last_seen_unix,
                    item.observation_count,
                    item.last_mac_address.as_deref().unwrap_or("not recorded")
                );
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Could not read history: {error}");
            ExitCode::FAILURE
        }
    }
}

fn export_history(args: &[String]) -> ExitCode {
    let mut format = None;
    let mut output = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--format" if index + 1 < args.len() => {
                format = Some(args[index + 1].clone());
                index += 2;
            }
            "--output" if index + 1 < args.len() => {
                output = Some(args[index + 1].clone());
                index += 2;
            }
            other => {
                eprintln!("Unknown or incomplete export argument: {other}");
                return ExitCode::from(2);
            }
        }
    }
    let Some(format) = format else {
        eprintln!("Use --format csv or json.");
        return ExitCode::from(2);
    };
    if format != "csv" && format != "json" {
        eprintln!("Format must be csv or json.");
        return ExitCode::from(2);
    }
    let observations =
        match open_store().and_then(|store| store.list().map_err(|error| error.to_string())) {
            Ok(items) => items,
            Err(error) => {
                eprintln!("Could not read history: {error}");
                return ExitCode::FAILURE;
            }
        };
    let content = if format == "csv" {
        observations_to_csv(&observations)
    } else {
        observations_to_json(&observations)
    };
    if let Some(path) = output {
        match fs::write(&path, content) {
            Ok(()) => {
                println!("Exported {} records to {path}", observations.len());
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("Could not write {path}: {error}");
                ExitCode::FAILURE
            }
        }
    } else {
        print!("{content}");
        ExitCode::SUCCESS
    }
}

fn open_store() -> Result<SqliteObservationStore, String> {
    let path = database_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    SqliteObservationStore::open(path).map_err(|error| error.to_string())
}

fn database_path() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .ok_or_else(|| "Could not determine the user home directory".to_owned())?;
    Ok(home.join(".netvision").join("history.sqlite3"))
}

fn observations_to_csv(items: &[netvision_core::DeviceObservation]) -> String {
    let mut output = String::from("observed_at_unix,ip_address,mac_address,hostname\n");
    for item in items {
        let _ = writeln!(
            output,
            "{},{},{},{}",
            item.observed_at_unix,
            csv_escape(item.address.as_str()),
            csv_escape(item.mac_address.as_deref().unwrap_or("")),
            csv_escape(item.hostname.as_deref().unwrap_or(""))
        );
    }
    output
}

fn csv_escape(value: &str) -> String {
    if value
        .chars()
        .any(|character| [',', '"', '\n', '\r'].contains(&character))
    {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

fn observations_to_json(items: &[netvision_core::DeviceObservation]) -> String {
    let records = items
        .iter()
        .map(|item| {
            format!(
                "{{\"observed_at_unix\":{},\"ip_address\":{},\"mac_address\":{},\"hostname\":{}}}",
                item.observed_at_unix,
                json_string(item.address.as_str()),
                item.mac_address
                    .as_deref()
                    .map_or("null".to_owned(), json_string),
                item.hostname
                    .as_deref()
                    .map_or("null".to_owned(), json_string)
            )
        })
        .collect::<Vec<_>>();
    format!("[\n  {}\n]\n", records.join(",\n  "))
}

fn json_string(value: &str) -> String {
    let mut result = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            character if character.is_control() => {
                let _ = write!(result, "\\u{:04x}", u32::from(character));
            }
            character => result.push(character),
        }
    }
    result.push('"');
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn csv_escapes_commas_and_quotes() {
        assert_eq!(csv_escape("a,\"b\""), "\"a,\"\"b\"\"\"");
    }
    #[test]
    fn json_escapes_control_characters() {
        assert_eq!(json_string("a\nb"), "\"a\\nb\"");
    }
    #[test]
    fn byte_formatter_uses_decimal_units() {
        assert_eq!(format_bytes(999), "999 B");
        assert_eq!(format_bytes(1_500), "1.50 KB");
        assert_eq!(format_bytes(2_500_000), "2.50 MB");
        assert_eq!(format_bytes(3_000_000_000), "3.00 GB");
    }
    #[test]
    fn help_documents_all_main_commands() {
        let help = include_str!("main.rs");
        for command in ["interfaces", "devices", "wifi", "status", "monitor", "history", "export"] {
            assert!(help.contains(command));
        }
    }
}
