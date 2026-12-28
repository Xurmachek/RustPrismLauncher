use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LauncherSettings {
    pub instances_dir: PathBuf,
    pub java_path: String,
    pub min_memory_mb: u32,
    pub max_memory_mb: u32,
    pub jvm_args: String,
    pub window_width: u32,
    pub window_height: u32,
    pub start_maximized: bool,
    pub show_console_on_launch: bool,
    pub close_console_on_exit: bool,
    pub hide_launcher_on_launch: bool,
    pub concurrent_downloads: u32,
    pub language: String,
    pub proxy_type: ProxyType,
    pub proxy_host: String,
    pub proxy_port: u16,
    pub meta_url: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProxyType {
    None,
    Http,
    Socks5,
}

impl Default for LauncherSettings {
    fn default() -> Self {
        let base = data_dir();
        Self {
            instances_dir: base.join("instances"),
            java_path: detect_java(),
            min_memory_mb: 512,
            max_memory_mb: 4096,
            jvm_args: String::new(),
            window_width: 854,
            window_height: 480,
            start_maximized: false,
            show_console_on_launch: true,
            close_console_on_exit: false,
            hide_launcher_on_launch: false,
            concurrent_downloads: 6,
            language: "en_US".to_string(),
            proxy_type: ProxyType::None,
            proxy_host: String::new(),
            proxy_port: 8080,
            meta_url: "https://meta.prismlauncher.org/v1/".to_string(),
        }
    }
}

pub fn data_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("RustPrismLauncher")
}

pub fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

impl LauncherSettings {
    pub fn load() -> Self {
        let path = settings_path();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(parsed) = serde_json::from_str::<Self>(&content) {
                return parsed;
            }
        }
        let defaults = Self::default();
        let _ = defaults.save();
        defaults
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = settings_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::create_dir_all(&self.instances_dir)?;
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(path, json)
    }
}

pub fn detect_java() -> String {
    if let Ok(java_home) = std::env::var("JAVA_HOME") {
        let bin = if cfg!(windows) { "java.exe" } else { "java" };
        let candidate = PathBuf::from(java_home).join("bin").join(bin);
        if candidate.exists() {
            return candidate.to_string_lossy().to_string();
        }
    }
    "java".to_string()
}
