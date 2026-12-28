#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[tauri::command]
async fn status(host: String, port: u16) -> Result<serde_json::Value, String> {
    let data = tauri::async_runtime::spawn_blocking(move || disiscraft::status(&host, port))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    serde_json::from_str(&data).map_err(|e| e.to_string())
}
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .invoke_handler(tauri::generate_handler![status])
        .run(tauri::generate_context!())
        .expect("เปิด DisIsCraft ไม่สำเร็จ");
}
