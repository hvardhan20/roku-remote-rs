// Roku External Control Protocol (ECP): http://{ip}:8060, plain HTTP, no auth.
#[tauri::command]
async fn roku_keypress(ip: String, key: String) -> Result<(), String> {
    let url = format!("http://{ip}:8060/keypress/{key}");
    reqwest::Client::new()
        .post(&url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;
    Ok(())
}

// SSDP discovery: Roku devices answer M-SEARCH for ST "roku:ecp" with a
// LOCATION header pointing at their ECP base URL, e.g. http://192.168.1.235:8060/.
#[tauri::command]
async fn discover_rokus() -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        use std::collections::HashSet;
        use std::net::UdpSocket;
        use std::time::{Duration, Instant};

        let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
        socket
            .set_read_timeout(Some(Duration::from_millis(500)))
            .map_err(|e| e.to_string())?;

        let search = "M-SEARCH * HTTP/1.1\r\n\
                       HOST: 239.255.255.250:1900\r\n\
                       MAN: \"ssdp:discover\"\r\n\
                       ST: roku:ecp\r\n\
                       MX: 3\r\n\r\n";
        socket
            .send_to(search.as_bytes(), "239.255.255.250:1900")
            .map_err(|e| e.to_string())?;

        let mut ips = HashSet::new();
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut buf = [0u8; 2048];
        while Instant::now() < deadline {
            match socket.recv_from(&mut buf) {
                Ok((n, _)) => {
                    let response = String::from_utf8_lossy(&buf[..n]);
                    let location = response
                        .lines()
                        .find(|line| line.to_lowercase().starts_with("location:"));
                    if let Some(line) = location {
                        if let Some(ip) = line
                            .splitn(2, ':')
                            .nth(1)
                            .map(str::trim)
                            .and_then(|url| url.strip_prefix("http://"))
                            .and_then(|rest| rest.split(':').next())
                        {
                            ips.insert(ip.to_string());
                        }
                    }
                }
                Err(_) => continue, // read timeout, keep polling until deadline
            }
        }
        Ok(ips.into_iter().collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![roku_keypress, discover_rokus])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
