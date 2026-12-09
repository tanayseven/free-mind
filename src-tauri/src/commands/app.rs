use serde::Serialize;
#[derive(Serialize)]
pub struct Environment {
    platform: String,
    arch: String,
}

#[tauri::command]
pub fn environment() -> Environment {
    // Map Rust's OS name onto Go's runtime.GOOS values the frontend expects.
    let platform = match std::env::consts::OS {
        "macos" => "darwin".to_string(),
        other => other.to_string(),
    };
    Environment {
        platform,
        arch: std::env::consts::ARCH.to_string(),
    }
}
