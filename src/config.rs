use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// 应用配置结构体，用于持久化存储用户设置
#[derive(Serialize, Deserialize, Default, Clone)]
pub struct AppConfig {
    /// 自定义备份路径
    pub backup_path: Option<String>,
    /// 应用设置
    pub app_settings: AppSettings,
    /// UI设置
    pub ui_settings: UiSettings,
    /// 系统设置
    pub system_settings: SystemSettings,
}

/// 应用设置
#[derive(Serialize, Deserialize, Clone)]
pub struct AppSettings {
    pub auto_backup: bool,
    pub backup_on_startup: bool,
    pub max_backup_size_mb: u32,
    pub backup_retention_days: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            auto_backup: true,
            backup_on_startup: false,
            max_backup_size_mb: 1024,
            backup_retention_days: 30,
        }
    }
}

/// UI设置
#[derive(Serialize, Deserialize, Clone)]
pub struct UiSettings {
    pub theme: String,
    pub font_size: u32,
    pub show_font_preview: bool,
    pub confirm_before_uninstall: bool,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            theme: "system".to_string(),
            font_size: 14,
            show_font_preview: true,
            confirm_before_uninstall: true,
        }
    }
}

/// 系统设置
#[derive(Serialize, Deserialize, Clone)]
pub struct SystemSettings {
    pub log_level: String,
    pub max_concurrent_operations: u32,
    pub temp_directory: String,
    pub registry_backup: bool,
}

impl Default for SystemSettings {
    fn default() -> Self {
        Self {
            log_level: "info".to_string(),
            max_concurrent_operations: 3,
            temp_directory: "".to_string(),
            registry_backup: true,
        }
    }
}

/// 配置管理器，负责配置的加载和保存
pub struct ConfigManager {
    config_path: PathBuf,
}

impl ConfigManager {
    /// 创建新的配置管理器实例
    pub fn new() -> Self {
        // 首先尝试项目根目录
        let project_root = Self::get_project_root();
        let config_path = project_root.join("config.json");
        
        // 如果项目根目录存在配置文件，使用它
        if config_path.exists() {
            eprintln!("使用项目根目录配置: {}", config_path.display());
            return Self { config_path };
        }
        
        // 否则使用exe同目录作为备选
        let config_dir = Self::get_exe_directory();
        Self {
            config_path: config_dir.join("config.json"),
        }
    }
    
    /// 获取项目根目录（优先使用）
    fn get_project_root() -> PathBuf {
        // 尝试从当前工作目录开始查找项目根目录
        if let Ok(current_dir) = std::env::current_dir() {
            // 检查当前目录是否包含Cargo.toml
            if current_dir.join("Cargo.toml").exists() {
                return current_dir;
            }
            
            // 检查上级目录是否包含Cargo.toml
            if let Some(parent) = current_dir.parent() {
                if parent.join("Cargo.toml").exists() {
                    return parent.to_path_buf();
                }
            }
        }
        
        // 如果无法确定项目根目录，使用当前工作目录
        std::env::current_dir().unwrap_or_default()
    }
    
    /// 获取exe同目录（备选方案）
    fn get_exe_directory() -> PathBuf {
        // 获取当前可执行文件的路径
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                return exe_dir.to_path_buf();
            }
        }
        // 如果无法获取exe路径，使用当前工作目录作为备选
        std::env::current_dir().unwrap_or_default()
    }
    
    /// 加载配置
    pub fn load(&self) -> AppConfig {
        if self.config_path.exists() {
            match File::open(&self.config_path) {
                Ok(mut file) => {
                    let mut content = String::new();
                    if file.read_to_string(&mut content).is_ok() {
                        match serde_json::from_str(&content) {
                            Ok(config) => {
                                eprintln!("成功加载配置: {}", self.config_path.display());
                                return config;
                            }
                            Err(e) => {
                                eprintln!("解析配置文件失败: {}", e);
                            }
                        }
                    }
                }
                Err(e) => {
                    eprintln!("打开配置文件失败: {}", e);
                }
            }
        }
        
        // 返回默认配置
        AppConfig::default()
    }
    
    /// 保存配置
    pub fn save(&self, config: &AppConfig) -> bool {
        // 确保配置目录存在
        if let Some(parent) = self.config_path.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                eprintln!("创建配置目录失败: {}", e);
                return false;
            }
        }
        
        match serde_json::to_string_pretty(config) {
            Ok(content) => {
                match File::create(&self.config_path) {
                    Ok(mut file) => {
                        if file.write_all(content.as_bytes()).is_ok() {
                            eprintln!("成功保存配置: {}", self.config_path.display());
                            return true;
                        } else {
                            eprintln!("写入配置文件失败");
                        }
                    }
                    Err(e) => {
                        eprintln!("创建配置文件失败: {}", e);
                    }
                }
            }
            Err(e) => {
                eprintln!("序列化配置失败: {}", e);
            }
        }
        
        false
    }
    
    /// 设置并保存备份路径
    pub fn set_backup_path(&self, path: Option<String>) -> bool {
        let mut config = self.load();
        config.backup_path = path;
        self.save(&config)
    }
    
    /// 获取备份路径
    pub fn get_backup_path(&self) -> Option<String> {
        self.load().backup_path
    }
}

// 提供全局配置管理器实例
lazy_static::lazy_static! {
    pub static ref CONFIG_MANAGER: ConfigManager = ConfigManager::new();
}
