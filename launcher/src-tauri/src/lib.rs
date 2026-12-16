use std::fs;
use std::path::PathBuf;

#[tauri::command]
fn list_presets(presets_dir: String) -> Result<Vec<String>, String> {
    let dir = PathBuf::from(presets_dir);
    let entries = fs::read_dir(&dir).map_err(|e| format!("Failed to read presets dir: {e}"))?;
    let mut names = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("ini") {
            if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                names.push(name.to_string());
            }
        }
    }
    names.sort();
    Ok(names)
}

#[tauri::command]
fn read_ini(path: String) -> Result<String, String> {
    fs::read_to_string(&path).map_err(|e| format!("Failed to read {path}: {e}"))
}

#[tauri::command]
fn write_ini(path: String, content: String) -> Result<(), String> {
    fs::write(&path, content).map_err(|e| format!("Failed to write {path}: {e}"))
}

#[tauri::command]
fn launch_scarlett(ini_content: String) -> Result<String, String> {
    let target = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("scarlett-active.ini")))
        .unwrap_or_else(|| PathBuf::from("scarlett-active.ini"));
    fs::write(&target, ini_content)
        .map_err(|e| format!("Failed to write active preset: {e}"))?;
    Ok(format!(
        "Preset saved to {}. Engine launch hook ready once scarlett.exe is compiled.",
        target.display()
    ))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            list_presets,
            read_ini,
            write_ini,
            launch_scarlett
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
