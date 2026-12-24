// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use std::process::Command;
use tauri::Manager;


#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            patcher_help,
            install_discord
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}



#[tauri::command]
fn patcher_help(app: tauri::AppHandle) -> Result<String, String> {
    let resource_dir = app
        .path()
        .resource_dir()
        .map_err(|e| format!("Cannot resolve resource directory: {e}"))?;

    let node = resource_dir.join("resources").join("node.exe");

    let script = resource_dir
        .join("resources")
        .join("patcher")
        .join("scripts")
        .join("patchDesktop.ts");

    if !node.exists() {
        return Err(format!("Node.js runtime not found: {}", node.display()));
    }

    if !script.exists() {
        return Err(format!("Patcher script not found: {}", script.display()));
    }

    let output = Command::new(node)
        .arg(script)
        .arg("--help")
        .output()
        .map_err(|e| format!("Failed to execute patcher: {e}"))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}



#[tauri::command]
async fn install_discord(
    app: tauri::AppHandle,
    parent_path: String,
) -> Result<String, String> {
    let resource_dir = app
        .path()
        .resource_dir()
        .map_err(|e| format!("Cannot resolve resource directory: {e}"))?;

    let node = resource_dir.join("resources").join("node.exe");

    let script = resource_dir
        .join("resources")
        .join("patcher")
        .join("scripts")
        .join("patchDesktop.ts");

    let parent_path = std::path::PathBuf::from(parent_path);

    if !parent_path.is_dir() {
        return Err("Selected installation location does not exist.".into());
    }

    let output_path = parent_path.join("Discord Phoenix");

    if !node.exists() {
        return Err(format!("Node.js runtime not found: {}", node.display()));
    }

    if !script.exists() {
        return Err(format!("Patcher script not found: {}", script.display()));
    }

    if output_path.exists() {
        return Err(format!(
            "Discord Phoenix folder already exists: {}",
            output_path.display()
        ));
    }

    let output = std::process::Command::new(node)
        .arg(script)
        .arg("--platform")
        .arg("win")
        .arg("--architecture")
        .arg(if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "x64"
        })
        .arg("--output")
        .arg(&output_path)
        .output()
        .map_err(|e| format!("Failed to execute patcher: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);

        return Err(format!(
            "Patcher exited with code {:?}\n{}\n{}",
            output.status.code(),
            stderr,
            stdout
        ));
    }

    Ok(format!(
        "Discord Phoenix installed at:\n{}",
        output_path.display()
    ))
}

