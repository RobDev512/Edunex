use edunex_protocol::{DeviceIdentity, DeviceRole, PROTOCOL_VERSION};

use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};

use std::{
    collections::HashMap,
    io,
    net::{IpAddr, SocketAddr},
    time::{Duration, Instant},
};

use uuid::Uuid;

pub const SERVICE_TYPE: &str = "_edunex._tcp.local.";
pub const MAX_DISCOVERED_DEVICES: usize = 256;

fn invalid_data(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn discovery_error(error: mdns_sd::Error) -> io::Error {
    io::Error::other(error.to_string())
}

/// An advertised device is not an authenticated device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredDevice {
    pub identity: DeviceIdentity,
    pub addresses: Vec<SocketAddr>,
    pub service_name: String,
}

fn role_name(role: DeviceRole) -> &'static str {
    match role {
        DeviceRole::Teacher => "teacher",
        DeviceRole::Student => "student",
    }
}

fn parse_role(value: &str) -> io::Result<DeviceRole> {
    match value {
        "teacher" => Ok(DeviceRole::Teacher),
        "student" => Ok(DeviceRole::Student),
        _ => Err(invalid_data("Unsupported device role")),
    }
}

fn parse_identity(properties: &HashMap<String, String>) -> io::Result<DeviceIdentity> {
    let version = properties
        .get("version")
        .and_then(|value| value.parse::<u16>().ok())
        .ok_or_else(|| invalid_data("Missing protocol version"))?;

    if version != PROTOCOL_VERSION {
        return Err(invalid_data("Unsupported protocol version"));
    }

    let installation_id = properties
        .get("id")
        .and_then(|value| Uuid::parse_str(value).ok())
        .ok_or_else(|| invalid_data("Invalid installation ID"))?;

    let role = parse_role(
        properties
            .get("role")
            .ok_or_else(|| invalid_data("Missing role"))?,
    )?;

    let device_name = properties
        .get("name")
        .ok_or_else(|| invalid_data("Missing device name"))?
        .clone();

    let identity = DeviceIdentity {
        installation_id,
        device_name,
        role,
    };

    if !identity.is_valid() {
        return Err(invalid_data("Invalid device identity"));
    }

    Ok(identity)
}

fn advertisement_properties(identity: &DeviceIdentity) -> io::Result<HashMap<String, String>> {
    if !identity.is_valid() {
        return Err(invalid_data("Invalid device identity"));
    }

    // DNS-SD TXT entries have a 255-byte limit.
    if identity.device_name.len() > 250 {
        return Err(invalid_data("Device name exceeds discovery byte limit"));
    }

    Ok(HashMap::from([
        ("version".to_string(), PROTOCOL_VERSION.to_string()),
        ("id".to_string(), identity.installation_id.to_string()),
        ("role".to_string(), role_name(identity.role).to_string()),
        ("name".to_string(), identity.device_name.clone()),
    ]))
}

fn service_info(identity: &DeviceIdentity, port: u16) -> io::Result<ServiceInfo> {
    if port == 0 {
        return Err(invalid_data("Invalid advertised port"));
    }

    let properties = advertisement_properties(identity)?;

    let instance = format!("Edunex-{}", identity.installation_id.simple());

    let hostname = format!("edunex-{}.local.", identity.installation_id.simple());

    ServiceInfo::new(SERVICE_TYPE, &instance, &hostname, "", port, properties)
        .map(|info| info.enable_addr_auto())
        .map_err(discovery_error)
}

/// Explicitly started discovery advertisement.
///
/// Only advertise a port belonging to an authenticated
/// network listener in production.
pub struct DiscoveryAdvertisement {
    daemon: ServiceDaemon,
    fullname: String,
}

impl DiscoveryAdvertisement {
    pub fn start(identity: &DeviceIdentity, port: u16) -> io::Result<Self> {
        let info = service_info(identity, port)?;
        let fullname = info.get_fullname().to_string();

        let daemon = ServiceDaemon::new().map_err(discovery_error)?;

        if let Err(error) = daemon.register(info) {
            let _ = daemon.shutdown();
            return Err(discovery_error(error));
        }

        Ok(Self { daemon, fullname })
    }

    pub fn service_name(&self) -> &str {
        &self.fullname
    }
}

impl Drop for DiscoveryAdvertisement {
    fn drop(&mut self) {
        if let Ok(receiver) = self.daemon.unregister(&self.fullname) {
            let _ = receiver.recv_timeout(Duration::from_secs(1));
        }

        let _ = self.daemon.shutdown();
    }
}

/// Collects untrusted discovery candidates.
///
/// No connection is established by discovery itself.
pub struct DiscoveryBrowser {
    daemon: ServiceDaemon,
}

impl DiscoveryBrowser {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            daemon: ServiceDaemon::new().map_err(discovery_error)?,
        })
    }

    pub fn scan(&self, local_id: Uuid, duration: Duration) -> io::Result<Vec<DiscoveredDevice>> {
        let receiver = self.daemon.browse(SERVICE_TYPE).map_err(discovery_error)?;

        let started = Instant::now();

        let mut devices = HashMap::<String, DiscoveredDevice>::new();

        while started.elapsed() < duration {
            let remaining = duration.saturating_sub(started.elapsed());

            let event = match receiver.recv_timeout(remaining) {
                Ok(event) => event,
                Err(_) => break,
            };

            match event {
                ServiceEvent::ServiceResolved(info) => {
                    let mut properties = HashMap::new();

                    for key in ["version", "id", "role", "name"] {
                        if let Some(value) = info.get_property_val_str(key) {
                            properties.insert(key.to_string(), value.to_string());
                        }
                    }

                    let Ok(identity) = parse_identity(&properties) else {
                        continue;
                    };

                    if identity.installation_id == local_id || info.get_port() == 0 {
                        continue;
                    }

                    let mut addresses: Vec<SocketAddr> = info
                        .get_addresses()
                        .iter()
                        .filter_map(|address| {
                            let ip: IpAddr = address.to_string().parse().ok()?;

                            if ip.is_unspecified() || ip.is_multicast() || ip.is_loopback() {
                                return None;
                            }

                            // IPv4 initially. Scoped IPv6 support
                            // requires interface-aware endpoints.
                            if !ip.is_ipv4() {
                                return None;
                            }

                            Some(SocketAddr::new(ip, info.get_port()))
                        })
                        .collect();

                    addresses.sort_unstable();
                    addresses.dedup();

                    if addresses.is_empty() {
                        continue;
                    }

                    let service_name = info.get_fullname().to_string();

                    if devices.len() >= MAX_DISCOVERED_DEVICES
                        && !devices.contains_key(&service_name)
                    {
                        continue;
                    }

                    devices.insert(
                        service_name.clone(),
                        DiscoveredDevice {
                            identity,
                            addresses,
                            service_name,
                        },
                    );
                }
                ServiceEvent::ServiceRemoved(_, fullname) => {
                    devices.remove(&fullname);
                }
                _ => {}
            }
        }

        self.daemon
            .stop_browse(SERVICE_TYPE)
            .map_err(discovery_error)?;

        let mut result: Vec<_> = devices.into_values().collect();

        result.sort_by(|left, right| {
            left.identity
                .device_name
                .cmp(&right.identity.device_name)
                .then_with(|| left.service_name.cmp(&right.service_name))
        });

        Ok(result)
    }
}

impl Drop for DiscoveryBrowser {
    fn drop(&mut self) {
        let _ = self.daemon.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> DeviceIdentity {
        DeviceIdentity {
            installation_id: Uuid::new_v4(),
            device_name: "PC-01".to_string(),
            role: DeviceRole::Student,
        }
    }

    #[test]
    fn advertisement_preserves_identity() {
        let identity = identity();

        let properties = advertisement_properties(&identity).unwrap();

        assert_eq!(parse_identity(&properties).unwrap(), identity);
    }

    #[test]
    fn teacher_role_is_supported() {
        let mut identity = identity();
        identity.role = DeviceRole::Teacher;

        let properties = advertisement_properties(&identity).unwrap();

        assert_eq!(parse_identity(&properties).unwrap(), identity);
    }

    #[test]
    fn unsupported_version_is_rejected() {
        let mut properties = advertisement_properties(&identity()).unwrap();

        properties.insert("version".to_string(), (PROTOCOL_VERSION + 1).to_string());

        assert!(parse_identity(&properties).is_err());
    }

    #[test]
    fn missing_version_is_rejected() {
        let mut properties = advertisement_properties(&identity()).unwrap();

        properties.remove("version");

        assert!(parse_identity(&properties).is_err());
    }

    #[test]
    fn unknown_role_is_rejected() {
        let mut properties = advertisement_properties(&identity()).unwrap();

        properties.insert("role".to_string(), "administrator".to_string());

        assert!(parse_identity(&properties).is_err());
    }

    #[test]
    fn invalid_uuid_is_rejected() {
        let mut properties = advertisement_properties(&identity()).unwrap();

        properties.insert("id".to_string(), "invalid".to_string());

        assert!(parse_identity(&properties).is_err());
    }

    #[test]
    fn nil_uuid_is_rejected() {
        let mut properties = advertisement_properties(&identity()).unwrap();

        properties.insert("id".to_string(), Uuid::nil().to_string());

        assert!(parse_identity(&properties).is_err());
    }

    #[test]
    fn empty_name_is_rejected() {
        let mut identity = identity();
        identity.device_name.clear();

        assert!(advertisement_properties(&identity).is_err());
    }

    #[test]
    fn oversized_txt_entry_is_rejected() {
        let mut identity = identity();
        identity.device_name = "界".repeat(100);

        assert!(advertisement_properties(&identity).is_err());
    }

    #[test]
    fn zero_port_is_rejected() {
        assert!(service_info(&identity(), 0).is_err());
    }

    #[test]
    fn service_uses_persistent_installation_identity() {
        let identity = identity();

        let first = service_info(&identity, 45000).unwrap();
        let second = service_info(&identity, 45001).unwrap();

        assert_eq!(first.get_fullname(), second.get_fullname());
    }

    #[test]
    fn distinct_installations_use_distinct_service_names() {
        let first = service_info(&identity(), 45000).unwrap();
        let second = service_info(&identity(), 45000).unwrap();

        assert_ne!(first.get_fullname(), second.get_fullname());
    }

    #[test]
    fn service_uses_edunex_dns_sd_type() {
        let service = service_info(&identity(), 45000).unwrap();

        assert!(service.get_fullname().ends_with(SERVICE_TYPE));

        assert_eq!(service.get_port(), 45000);
    }

    #[test]
    #[ignore = "requires local multicast networking"]
    fn real_mdns_advertisement_can_be_discovered() {
        let identity = identity();

        let advertisement = DiscoveryAdvertisement::start(&identity, 45000).unwrap();

        let browser = DiscoveryBrowser::new().unwrap();

        let devices = browser
            .scan(Uuid::new_v4(), Duration::from_secs(8))
            .unwrap();

        for device in &devices {
            println!(
                "Discovered: {} | {:?} | {:?}",
                device.identity.device_name, device.identity.role, device.addresses,
            );
        }

        assert!(
            devices.iter().any(|device| {
                device.identity == identity && device.service_name == advertisement.service_name()
            }),
            "The local mDNS advertisement was not discovered"
        );
    }
}
