#[tauri::command]
fn api_base() -> String {
    let config = hestia_core::AppConfig::load().unwrap_or_default();
    format!("http://{}", config.api_bind_addr())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![api_base])
        .run(tauri::generate_context!())
        .expect("error while running Hestia desktop");
}
