use flate2::write::ZlibEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use std::io::{Read, Seek, SeekFrom, Write};
use std::sync::Mutex;
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
pub struct ExecuteResult {
    pub success: bool,
    pub connected_port: Option<u16>,
    pub message: String,
    pub bytes_sent: Option<usize>,
    pub logs: Vec<String>,
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn execute_script(code: String, port: String) -> ExecuteResult {
    let mut logs = Vec::new();
    let is_all = port.eq_ignore_ascii_case("ALL");

    let ports: Vec<u16> = if is_all {
        (8390..=8420).collect()
    } else {
        match port.parse::<u16>() {
            Ok(p) => {
                let mut list = vec![p];
                for extra in 8390..=8420 {
                    if extra != p {
                        list.push(extra);
                    }
                }
                list
            }
            Err(_) => (8390..=8420).collect(),
        }
    };

    let mut stream: Option<TcpStream> = None;
    let mut connected_port: Option<u16> = None;

    for &p in &ports {
        let addr = SocketAddr::from(([127, 0, 0, 1], p));
        match TcpStream::connect_timeout(&addr, Duration::from_millis(150)) {
            Ok(s) => {
                let msg = format!("Successfully connected to Opiumware on port: {}", p);
                println!("{}", msg);
                logs.push(msg);
                stream = Some(s);
                connected_port = Some(p);
                break;
            }
            Err(e) => {
                let msg = format!("Failed to connect to port {}: {}", p, e);
                println!("{}", msg);
                logs.push(msg);
            }
        }
    }

    let mut stream = match stream {
        Some(s) => s,
        None => {
            return ExecuteResult {
                success: false,
                connected_port: None,
                message: "Failed to connect on all ports".to_string(),
                bytes_sent: None,
                logs,
            };
        }
    };

    let cp = connected_port.unwrap();
    let mut bytes_sent = None;

    if code != "NULL" {
        let payload = if code.starts_with("OpiumwareScript ") {
            code
        } else {
            format!("OpiumwareScript {}", code)
        };

        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        if let Err(e) = encoder.write_all(payload.as_bytes()) {
            let msg = format!("Error sending script: {}", e);
            logs.push(msg.clone());
            let _ = stream.shutdown(std::net::Shutdown::Both);
            return ExecuteResult {
                success: false,
                connected_port: Some(cp),
                message: msg,
                bytes_sent: None,
                logs,
            };
        }

        let compressed = match encoder.finish() {
            Ok(c) => c,
            Err(e) => {
                let msg = format!("Error sending script: {}", e);
                logs.push(msg.clone());
                let _ = stream.shutdown(std::net::Shutdown::Both);
                return ExecuteResult {
                    success: false,
                    connected_port: Some(cp),
                    message: msg,
                    bytes_sent: None,
                    logs,
                };
            }
        };

        if let Err(e) = stream.write_all(&compressed) {
            let msg = format!("Error sending script: {}", e);
            logs.push(msg.clone());
            let _ = stream.shutdown(std::net::Shutdown::Both);
            return ExecuteResult {
                success: false,
                connected_port: Some(cp),
                message: msg,
                bytes_sent: None,
                logs,
            };
        }

        let _ = stream.flush();
        bytes_sent = Some(compressed.len());
        let sent_msg = format!("Script sent ({} bytes)", compressed.len());
        println!("{}", sent_msg);
        logs.push(sent_msg);
    }

    let _ = stream.shutdown(std::net::Shutdown::Both);

    let success_msg = format!("Successfully connected to Opiumware on port: {}", cp);
    ExecuteResult {
        success: true,
        connected_port: Some(cp),
        message: success_msg,
        bytes_sent,
        logs,
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OpenedFile {
    pub name: String,
    pub content: String,
}

#[tauri::command]
fn set_always_on_top(window: tauri::Window, always_on_top: bool) -> Result<(), String> {
    window.set_always_on_top(always_on_top).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_file_dialog() -> Result<Option<OpenedFile>, String> {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("Lua Script (*.lua, *.luau, *.txt)", &["lua", "luau", "txt"])
        .pick_file()
    {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "script.lua".to_string());
        let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        Ok(Some(OpenedFile { name, content }))
    } else {
        Ok(None)
    }
}

#[tauri::command]
fn save_file_dialog(filename: String, content: String) -> Result<Option<String>, String> {
    if let Some(path) = rfd::FileDialog::new()
        .set_file_name(&filename)
        .add_filter("Lua Script (*.lua)", &["lua", "luau", "txt"])
        .save_file()
    {
        std::fs::write(&path, content).map_err(|e| e.to_string())?;
        let saved_name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| filename);
        Ok(Some(saved_name))
    } else {
        Ok(None)
    }
}

static LOG_CURSOR: Mutex<Option<(std::path::PathBuf, u64)>> = Mutex::new(None);

#[tauri::command]
fn roblox_output() -> Vec<String> {
    let home = match std::env::var("HOME") {
        Ok(h) => h,
        Err(_) => return Vec::new(),
    };
    let dir = std::path::Path::new(&home).join("Library/Logs/Roblox");
    let entries = match std::fs::read_dir(&dir) {
        Ok(rd) => rd,
        Err(_) => return Vec::new(),
    };
    let mut newest: Option<(std::time::SystemTime, std::path::PathBuf)> = None;
    for e in entries.flatten() {
        let path = e.path();
        if path.extension().and_then(|x| x.to_str()) != Some("log") {
            continue;
        }
        if let Ok(modified) = e.metadata().and_then(|m| m.modified()) {
            if newest.as_ref().map_or(true, |(t, _)| modified > *t) {
                newest = Some((modified, path));
            }
        }
    }
    let path = match newest {
        Some((_, p)) => p,
        None => return Vec::new(),
    };
    let len = match std::fs::metadata(&path) {
        Ok(m) => m.len(),
        Err(_) => return Vec::new(),
    };
    let mut cur = LOG_CURSOR.lock().unwrap_or_else(|e| e.into_inner());
    let start = match &*cur {
        None => len,
        Some((p, pos)) if *p == path => {
            if *pos <= len {
                *pos
            } else {
                0
            }
        }
        Some(_) => 0,
    };
    let mut file = match std::fs::File::open(&path) {
        Ok(f) => f,
        Err(_) => return Vec::new(),
    };
    if file.seek(SeekFrom::Start(start)).is_err() {
        return Vec::new();
    }
    let mut buf = Vec::new();
    if file.read_to_end(&mut buf).is_err() {
        return Vec::new();
    }
    let end = buf.iter().rposition(|&b| b == b'\n').map(|i| i + 1).unwrap_or(0);
    *cur = Some((path, start + end as u64));
    String::from_utf8_lossy(&buf[..end])
        .lines()
        .filter(|l| {
            l.contains("FLog::Output") || l.contains("FLog::Warning") || l.contains("FLog::Error")
        })
        .map(|l| l.to_string())
        .collect()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            execute_script,
            set_always_on_top,
            open_file_dialog,
            save_file_dialog,
            roblox_output
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
