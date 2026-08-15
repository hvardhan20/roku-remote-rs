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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![roku_keypress])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
