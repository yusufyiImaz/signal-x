//! # discovery
//! Async paralel ping ile ag uzerindeki aktif cihazlari kesfeder.
//! Her IP icin ayri tokio gorevi olusturur.

use serde::Serialize;
use std::net::IpAddr;
use tokio::process::Command;

/// Ag uzerinde tespit edilen bir cihazi temsil eder.
#[derive(Serialize, Clone)]
pub struct Device {
    /// Cihazin IP adresi
    pub ip: String,
    /// Cihazin aktif olup olmadigi
    pub alive: bool,
}

/// Isletim sistemine uygun ping parametrelerini dondurur.
/// Windows: `-n`/`-w` (ms), Linux: `-c`/`-W` (saniye), macOS: `-c`/`-W` (ms).
pub fn ping_args(ip: IpAddr, timeout_ms: u32) -> Vec<String> {
    let (count_flag, wait_flag, wait) = if cfg!(target_os = "windows") {
        ("-n", "-w", timeout_ms)
    } else if cfg!(target_os = "macos") {
        ("-c", "-W", timeout_ms)
    } else {
        ("-c", "-W", timeout_ms.div_ceil(1000))
    };
    vec![
        count_flag.to_string(),
        "1".to_string(),
        wait_flag.to_string(),
        wait.to_string(),
        ip.to_string(),
    ]
}

/// Verilen IP adresine ping atar, cihazin aktif olup olmadigini dondurur.
///
/// # Parametreler
/// - `ip`: Ping atilacak IP adresi
///
/// # Donus Degeri
/// Cihaz aktifse `true`, degilse `false`
pub async fn ping(ip: IpAddr) -> bool {
    let output = Command::new("ping").args(ping_args(ip, 500)).output().await;
    match output {
        Ok(out) => out.status.success(),
        Err(_) => false,
    }
}

/// Belirtilen IP araligini paralel ping ile tarar, aktif cihazlari dondurur.
///
/// # Parametreler
/// - `base_ip`: IP adresinin ilk uc okteti (ornek: "192.168.1")
/// - `start`: Son oktetin baslangic degeri
/// - `end`: Son oktetin bitis degeri
///
/// # Donus Degeri
/// Aktif cihazlarin listesi (`Vec<Device>`)
pub async fn scan_network(base_ip: &str, start: u8, end: u8) -> Vec<Device> {
    let mut handles = vec![];
    for i in start..=end {
        let ip_str = format!("{}.{}", base_ip, i);
        let handle = tokio::spawn(async move {
            let ip: IpAddr = match ip_str.parse() {
                Ok(ip) => ip,
                Err(_) => return None,
            };
            let alive = ping(ip).await;
            if alive {
                Some(Device { ip: ip_str, alive })
            } else {
                None
            }
        });
        handles.push(handle);
    }
    let mut devices = vec![];
    for handle in handles {
        if let Ok(Some(device)) = handle.await {
            devices.push(device);
        }
    }
    devices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ping_args_isletim_sistemine_uygun() {
        let ip: IpAddr = "127.0.0.1".parse().unwrap();
        let args = ping_args(ip, 500);
        let beklenen = if cfg!(target_os = "windows") {
            "-n"
        } else {
            "-c"
        };
        assert_eq!(args[0], beklenen);
        assert_eq!(args[4], "127.0.0.1");
    }
}
