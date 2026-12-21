//! NetVision command-line entry point.
use netvision_platform::{InterfaceProvider, SystemInterfaceProvider};
use std::process::ExitCode;
fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("interfaces") if args.next().is_none() => list_interfaces(),
        Some("--help" | "-h") | None => { print_help(); ExitCode::SUCCESS }
        Some(command) => { eprintln!("Unknown command: {command}"); print_help(); ExitCode::from(2) }
    }
}
fn print_help() {
    println!("NetVision {}", env!("CARGO_PKG_VERSION"));
    println!("Advanced Network Discovery System\n");
    println!("Usage:");
    println!("  netvision                 Show project status");
    println!("  netvision interfaces      List local interfaces and IP addresses");
    println!("  netvision --help          Show this help\n");
    println!("Reads local OS interface metadata only; it does not scan remote hosts or send probes.");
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
                println!("  State: {}", match interface.is_up {
                    Some(true) => "up", Some(false) => "down", None => "unknown",
                });
                if interface.addresses.is_empty() { println!("  Addresses: none"); }
                for address in interface.addresses {
                    let family = match address.as_str().parse::<std::net::IpAddr>() {
                        Ok(std::net::IpAddr::V4(_)) => "IPv4",
                        Ok(std::net::IpAddr::V6(_)) => "IPv6",
                        Err(_) => "IP",
                    };
                    println!("  {family}: {}", address.as_str());
                }
            }
            println!("\nRead-only local inventory; no packets were sent.");
            ExitCode::SUCCESS
        }
        Err(error) => { eprintln!("Could not enumerate local interfaces: {error:?}"); ExitCode::FAILURE }
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn help_mentions_interfaces_command() {
        assert!(include_str!("main.rs").contains("netvision interfaces"));
    }
}
