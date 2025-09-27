#[derive(Debug, Clone)]
pub enum Message {
    NewApp(AppEntry),
}

use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct AppEntry {
    pub name: Option<String>,
    pub exec: Option<String>,
    pub icon: Option<String>,
}

pub struct App {
    pub send_channel: tokio::sync::Mutex<tokio::sync::mpsc::Sender<Message>>,
    pub app_names: tokio::sync::RwLock<Vec<AppEntry>>,
    pub dirs: Dirs,
}

use std::path::PathBuf;

pub struct Dirs {
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub watch_dirs: Vec<PathBuf>,
}

impl Dirs {
    pub fn new() -> Self {
        let gwneed_name = "gwneed";
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(gwneed_name);
        let data_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(gwneed_name);
        let cache_dir = dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(gwneed_name);
        let watch_dirs = ["/run/current-system/sw/share/applications"]
            .iter()
            .map(PathBuf::from)
            .collect();

        // Create directories if they don't exist
        std::fs::create_dir_all(&config_dir).ok();
        std::fs::create_dir_all(&data_dir).ok();
        std::fs::create_dir_all(&cache_dir).ok();

        Dirs {
            config_dir,
            data_dir,
            cache_dir,
            watch_dirs,
        }
    }
}

impl App {
    pub fn new(send_channel: tokio::sync::mpsc::Sender<Message>) -> App {
        App {
            dirs: Dirs::new(),
            app_names: tokio::sync::RwLock::new(Vec::new()),
            send_channel: tokio::sync::Mutex::new(send_channel),
        }
    }
}
