//! NetVision command-line entry point.
use netvision_identification::vendor_from_mac;
use netvision_platform::{
    InterfaceProvider, NeighborProvider, SystemInterfaceProvider, SystemNeighborProvider,
    SystemWifiProvider, WifiProvider,
};
use netvision_storage::SqliteObservationStore;
use std::{fs, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("interfaces") if args.next().is_none() => list_interfaces(),
        Some("devices") if args.next().is_none() => list_devices(),
        Some("wifi") if args.next().is_none() => show_wifi(),
        Some("history") if args.next().is_none() => show_history(),
        Some("export") => export_history(args.collect()),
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
                if let Some(hint) = device.mac_address.as_deref().and_then(vendor_from_mac) {
                    println!(
                        "  Vendor hint: {} ({}% confidence)",
                        hint.label, hint.confidence
                    );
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

fn export_history(args: Vec<String>) -> ExitCode {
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
        output.push_str(&format!(
            "{},{},{},{}\n",
            item.observed_at_unix,
            csv_escape(item.address.as_str()),
            csv_escape(item.mac_address.as_deref().unwrap_or("")),
            csv_escape(item.hostname.as_deref().unwrap_or(""))
        ));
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
                result.push_str(&format!("\\u{:04x}", u32::from(character)))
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
    fn help_documents_all_main_commands() {
        let help = include_str!("main.rs");
        for command in ["interfaces", "devices", "wifi", "history", "export"] {
            assert!(help.contains(command));
        }
    }
}
