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

// Launches an installed channel by its Roku channel/app ID, e.g. Netflix = "12".
#[tauri::command]
async fn roku_launch_app(ip: String, app_id: String) -> Result<(), String> {
    let url = format!("http://{ip}:8060/launch/{app_id}");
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
// LOCATION header pointing at their ECP base URL, e.g. http://192.168.x.x:8060/.
async fn ssdp_discover() -> Result<Vec<String>, String> {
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
        // Multicast UDP is lossy (esp. Wi-Fi), so a single M-SEARCH is
        // unreliable. Resend every second until the deadline.
        let send = || {
            socket
                .send_to(search.as_bytes(), "239.255.255.250:1900")
                .map_err(|e| e.to_string())
        };
        send()?;

        let mut ips = HashSet::new();
        let start = Instant::now();
        let deadline = start + Duration::from_secs(4);
        let mut next_send = start + Duration::from_secs(1);
        let mut buf = [0u8; 2048];
        while Instant::now() < deadline {
            if Instant::now() >= next_send {
                let _ = send();
                next_send += Duration::from_secs(1);
            }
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

// Fallback when multicast is dropped: probe every host on the local /24 for
// the ECP port (8060) over unicast.
async fn subnet_scan() -> Vec<String> {
    use std::net::{IpAddr, UdpSocket};
    use std::time::Duration;

    // connect() on UDP sends nothing; it just picks the outbound interface.
    let local = UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| s.connect("192.168.255.255:9").map(|_| s))
        .and_then(|s| s.local_addr());
    let Ok(local) = local else { return vec![] };
    let IpAddr::V4(v4) = local.ip() else { return vec![] };
    let [a, b, c, _] = v4.octets();

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_millis(1500))
        .build()
    {
        Ok(c) => c,
        Err(_) => return vec![],
    };

    let handles: Vec<_> = (1..255u8)
        .map(|host| {
            let client = client.clone();
            let ip = format!("{a}.{b}.{c}.{host}");
            tauri::async_runtime::spawn(async move {
                let url = format!("http://{ip}:8060/query/device-info");
                match client.get(&url).send().await {
                    Ok(r) if r.status().is_success() => Some(ip),
                    _ => None,
                }
            })
        })
        .collect();

    let mut found = vec![];
    for h in handles {
        if let Ok(Some(ip)) = h.await {
            found.push(ip);
        }
    }
    found
}

#[tauri::command]
async fn discover_rokus() -> Result<Vec<String>, String> {
    let ips = ssdp_discover().await?;
    if !ips.is_empty() {
        return Ok(ips);
    }
    Ok(subnet_scan().await)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![roku_keypress, roku_launch_app, discover_rokus])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
