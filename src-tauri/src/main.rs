// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, Runtime,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct McpRequest {
    tool: String,
    params: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
struct McpResponse {
    success: bool,
    data: serde_json::Value,
    error: Option<String>,
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome to MCP QuickBar!", name)
}

#[tauri::command]
async fn execute_mcp_tool(tool: String, params: serde_json::Value) -> Result<McpResponse, String> {
    println!("Executing MCP tool: {} with params: {:?}", tool, params);
    
    match tool.as_str() {
        "web_search" => {
            let query = params.get("query")
                .and_then(|v| v.as_str())
                .unwrap_or("default query");
            
            // Get API key from environment
            let api_key = std::env::var("SERPER_API_KEY")
                .unwrap_or_else(|_| "".to_string());
            
            if api_key.is_empty() {
                return Ok(McpResponse {
                    success: false,
                    data: serde_json::json!({}),
                    error: Some("SERPER_API_KEY not found in environment".to_string()),
                });
            }
            
            // Make API call to Serper
            let client = reqwest::Client::new();
            let response = client
                .post("https://google.serper.dev/search")
                .header("X-API-KEY", api_key)
                .header("Content-Type", "application/json")
                .json(&serde_json::json!({ "q": query }))
                .send()
                .await
                .map_err(|e| e.to_string())?;
            
            let result = response.json::<serde_json::Value>()
                .await
                .map_err(|e| e.to_string())?;
            
            Ok(McpResponse {
                success: true,
                data: result,
                error: None,
            })
        }
        "list_github_repos" => {
            // Get API key from environment
            let token = std::env::var("GITHUB_TOKEN")
                .unwrap_or_else(|_| "".to_string());
            
            if token.is_empty() {
                return Ok(McpResponse {
                    success: false,
                    data: serde_json::json!({}),
                    error: Some("GITHUB_TOKEN not found in environment".to_string()),
                });
            }
            
            // Fetch ALL repositories with pagination
            let client = reqwest::Client::new();
            let mut all_repos = Vec::new();
            let mut page = 1;
            let per_page = 100; // GitHub max per page
            
            loop {
                let response = client
                    .get("https://api.github.com/user/repos")
                    .header("Authorization", format!("Bearer {}", token))
                    .header("Accept", "application/vnd.github.v3+json")
                    .header("User-Agent", "MCP-QuickBar")
                    .query(&[("per_page", per_page.to_string()), ("page", page.to_string())])
                    .send()
                    .await
                    .map_err(|e| e.to_string())?;
                
                let repos = response.json::<Vec<serde_json::Value>>()
                    .await
                    .map_err(|e| e.to_string())?;
                
                if repos.is_empty() {
                    break; // No more repos
                }
                
                all_repos.extend(repos);
                page += 1;
            }
            
            Ok(McpResponse {
                success: true,
                data: serde_json::json!({
                    "repos": all_repos,
                    "count": all_repos.len()
                }),
                error: None,
            })
        }
        "take_screenshot" => {
            use screenshots::Screen;
            use base64::{Engine as _, engine::general_purpose};
            
            // Get all screens
            let screens = Screen::all().map_err(|e| e.to_string())?;
            
            if screens.is_empty() {
                return Ok(McpResponse {
                    success: false,
                    data: serde_json::json!({}),
                    error: Some("No screens found".to_string()),
                });
            }
            
            // Capture the primary screen (first one)
            let screen = &screens[0];
            let image = screen.capture().map_err(|e| e.to_string())?;
            
            // Convert to PNG bytes
            let mut png_bytes = Vec::new();
            image.write_to(&mut std::io::Cursor::new(&mut png_bytes), image::ImageFormat::Png)
                .map_err(|e| e.to_string())?;
            
            // Encode to base64
            let base64_image = general_purpose::STANDARD.encode(&png_bytes);
            
            Ok(McpResponse {
                success: true,
                data: serde_json::json!({
                    "message": "Screenshot captured successfully",
                    "format": "png",
                    "base64": base64_image,
                    "size_bytes": png_bytes.len(),
                    "screen_count": screens.len()
                }),
                error: None,
            })
        }
        "list_files" => {
            use std::fs;
            use std::path::Path;
            
            // Get path from params, default to home directory
            let default_path = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
            let path_str = params.get("path")
                .and_then(|v| v.as_str())
                .unwrap_or(&default_path);
            
            let path = Path::new(path_str);
            
            if !path.exists() {
                return Ok(McpResponse {
                    success: false,
                    data: serde_json::json!({}),
                    error: Some(format!("Path does not exist: {}", path_str)),
                });
            }
            
            if !path.is_dir() {
                return Ok(McpResponse {
                    success: false,
                    data: serde_json::json!({}),
                    error: Some(format!("Path is not a directory: {}", path_str)),
                });
            }
            
            // Read directory
            let entries = fs::read_dir(path)
                .map_err(|e| e.to_string())?;
            
            let mut files = Vec::new();
            let mut folders = Vec::new();
            
            for entry in entries {
                if let Ok(entry) = entry {
                    let metadata = entry.metadata().ok();
                    let file_name = entry.file_name().to_string_lossy().to_string();
                    
                    // Skip hidden files (starting with .)
                    if file_name.starts_with('.') {
                        continue;
                    }
                    
                    let is_dir = metadata.as_ref().map(|m| m.is_dir()).unwrap_or(false);
                    let size = metadata.as_ref().and_then(|m| Some(m.len())).unwrap_or(0);
                    let modified = metadata.as_ref()
                        .and_then(|m| m.modified().ok())
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_secs());
                    
                    let item = serde_json::json!({
                        "name": file_name,
                        "path": entry.path().to_string_lossy().to_string(),
                        "is_directory": is_dir,
                        "size": size,
                        "modified": modified
                    });
                    
                    if is_dir {
                        folders.push(item);
                    } else {
                        files.push(item);
                    }
                }
            }
            
            Ok(McpResponse {
                success: true,
                data: serde_json::json!({
                    "current_path": path_str,
                    "folders": folders,
                    "files": files,
                    "total_folders": folders.len(),
                    "total_files": files.len()
                }),
                error: None,
            })
        }
        _ => {
            Ok(McpResponse {
                success: false,
                data: serde_json::json!({}),
                error: Some(format!("Unknown tool: {}", tool)),
            })
        }
    }
}

#[tauri::command]
fn show_main_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
        window.unminimize().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn hide_main_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.minimize().map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn setup_tray<R: Runtime>(app: &tauri::App<R>) -> Result<(), Box<dyn std::error::Error>> {
    let show_i = MenuItem::with_id(app, "show", "Show QuickBar", true, None::<&str>)?;
    let hide_i = MenuItem::with_id(app, "hide", "Hide QuickBar", true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    
    let menu = Menu::with_items(app, &[&show_i, &hide_i, &quit_i])?;

    let _tray = TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                    let _ = window.unminimize();
                }
            }
            "hide" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(window) = app.get_webview_window("main") {
                    // Check if window is visible
                    if let Ok(is_visible) = window.is_visible() {
                        if is_visible {
                            // If visible, hide it
                            let _ = window.hide();
                        } else {
                            // If hidden, show and focus it
                            let _ = window.show();
                            let _ = window.set_focus();
                            let _ = window.unminimize();
                        }
                    } else {
                        // Fallback: just show and focus
                        let _ = window.show();
                        let _ = window.set_focus();
                        let _ = window.unminimize();
                    }
                }
            }
        })
        .build(app)?;

    Ok(())
}

fn main() {
    // Load environment variables from .env file
    dotenv::dotenv().ok();
    
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            execute_mcp_tool,
            show_main_window,
            hide_main_window
        ])
        .setup(|app| {
            // Setup system tray
            setup_tray(app)?;
            
            // Get the main window
            if let Some(window) = app.get_webview_window("main") {
                // Show window on startup
                let _ = window.show();
            }
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
