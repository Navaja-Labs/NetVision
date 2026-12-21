//! `NetVision` desktop dashboard.
use eframe::egui;
use netvision_identification::vendor_from_mac;
use netvision_core::InterfaceConnectionType;
use netvision_platform::{
    InterfaceProvider, NeighborProvider, SystemInterfaceProvider, SystemNeighborProvider,
    SystemWifiProvider, WifiProvider,
};
use netvision_storage::SqliteObservationStore;
use std::path::PathBuf;

#[derive(Default)]
struct NetVisionApp {
    interfaces: Vec<netvision_core::NetworkInterface>,
    devices: Vec<netvision_core::DeviceObservation>,
    wifi_status: String,
    status: String,
}

impl NetVisionApp {
    fn refresh(&mut self) {
        let mut messages = Vec::new();
        match SystemInterfaceProvider::new().list_interfaces() {
            Ok(value) => self.interfaces = value,
            Err(error) => messages.push(format!("Interface error: {error:?}")),
        }
        match SystemNeighborProvider::new().list_neighbors() {
            Ok(value) => {
                self.devices = value;
                match open_store() {
                    Ok(mut store) => {
                        for item in &self.devices {
                            if let Err(error) = store.save(item) {
                                messages.push(format!("History write error: {error:?}"));
                                break;
                            }
                        }
                    }
                    Err(error) => messages.push(format!("History unavailable: {error}")),
                }
            }
            Err(error) => messages.push(format!("Neighbor cache error: {error:?}")),
        }
        self.wifi_status = match SystemWifiProvider::new().current_connection() {
            Ok(Some(value)) => format!(
                "{} · {} · {}",
                value.ssid.as_deref().unwrap_or("SSID unavailable"),
                value.band,
                value.signal_dbm.map_or_else(
                    || value
                        .signal_percent
                        .map_or_else(|| "signal unavailable".into(), |v| format!("{v}%")),
                    |v| format!("{v} dBm")
                )
            ),
            Ok(None) => "No active Wi-Fi connection reported".into(),
            Err(error) => format!("Wi-Fi unavailable: {error:?}"),
        };
        self.status = if messages.is_empty() {
            format!(
                "Updated · {} interfaces · {} cached neighbors",
                self.interfaces.len(),
                self.devices.len()
            )
        } else {
            messages.join(" | ")
        };
    }
}

impl eframe::App for NetVisionApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("header").show(context, |ui| {
            ui.heading("NetVision");
            ui.label("Local network visibility · Read-only");
            if ui.button("Refresh local data").clicked() {
                self.refresh();
            }
        });
        egui::CentralPanel::default().show(context, |ui| {
            ui.heading("Connection details");
            ui.label("MAC address, medium and negotiated link rate are shown when available.");
            ui.separator();
            ui.heading("Wi-Fi");
            ui.label(if self.wifi_status.is_empty() {
                "Press refresh to read current connection metadata"
            } else {
                self.wifi_status.as_str()
            });
            ui.separator();
            ui.heading(format!("Interfaces ({})", self.interfaces.len()));
            for interface in &self.interfaces {
                ui.collapsing(&interface.name, |ui| {
                    for address in &interface.addresses {
                        ui.label(address.as_str());
                    }
                    let state = match interface.is_up {
                        Some(true) => "up",
                        Some(false) => "down",
                        None => "unknown",
                    };
                    ui.label(format!("Link state: {state}"));
                    ui.label(format!("MAC: {}", interface.mac_address.as_deref().unwrap_or("not reported")));
                    let medium = match interface.connection_type {
                        InterfaceConnectionType::Wifi => "Wi-Fi",
                        InterfaceConnectionType::Ethernet => "Ethernet",
                        InterfaceConnectionType::Loopback => "Loopback",
                        InterfaceConnectionType::Other => "Other",
                        InterfaceConnectionType::Unknown => "Unknown",
                    };
                    ui.label(format!("Connection: {medium}"));
                    ui.label(interface.link_speed_mbps.map_or_else(
                        || "Link rate: unavailable".to_owned(),
                        |speed| format!("Link rate: {speed} Mbps"),
                    ));
                });
            }
            ui.separator();
            ui.heading(format!("Cached devices ({})", self.devices.len()));
            ui.label("Read from the OS neighbor cache; no probes are sent.");
            egui::Grid::new("devices").striped(true).show(ui, |ui| {
                ui.strong("IP address");
                ui.strong("MAC address");
                ui.strong("Vendor hint");
                ui.end_row();
                for device in &self.devices {
                    ui.label(device.address.as_str());
                    ui.label(device.mac_address.as_deref().unwrap_or("not reported"));
                    let vendor = device
                        .mac_address
                        .as_deref()
                        .and_then(vendor_from_mac)
                        .map_or_else(
                            || "Unknown".to_owned(),
                            |hint| format!("{} ({}%)", hint.label, hint.confidence),
                        );
                    ui.label(vendor);
                    ui.end_row();
                }
            });
            ui.separator();
            ui.label(&self.status);
        });
    }
}

fn open_store() -> Result<SqliteObservationStore, String> {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .ok_or_else(|| "Home directory unavailable".to_owned())?;
    let directory = home.join(".netvision");
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    SqliteObservationStore::open(directory.join("history.sqlite3"))
        .map_err(|error| error.to_string())
}

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "NetVision",
        eframe::NativeOptions::default(),
        Box::new(|_creation_context| {
            let mut app = NetVisionApp::default();
            app.refresh();
            Ok(Box::new(app))
        }),
    )
}
