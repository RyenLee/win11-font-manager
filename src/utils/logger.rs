use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// 日志级别
#[derive(Debug, Clone, Copy)]
pub enum LogLevel {
    Info,
    Warning,
    Error,
}

impl LogLevel {
    fn to_string(&self) -> &'static str {
        match self {
            LogLevel::Info => "INFO",
            LogLevel::Warning => "WARNING",
            LogLevel::Error => "ERROR",
        }
    }
}

/// 日志记录器
pub struct Logger {
    log_file: Option<File>,
}

impl Logger {
    /// 创建一个新的日志记录器
    pub fn new(log_dir: Option<&str>) -> Self {
        let log_file = if let Some(dir) = log_dir {
            // 确保日志目录存在
            let log_dir_path = PathBuf::from(dir);
            if let Err(e) = fs::create_dir_all(&log_dir_path) {
                eprintln!("无法创建日志目录: {}", e);
                None
            } else {
                // 创建或打开日志文件
                let timestamp = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                let log_file_path = log_dir_path.join(format!("font_manager_{}.log", timestamp));
                
                match File::create(log_file_path) {
                    Ok(file) => Some(file),
                    Err(e) => {
                        eprintln!("无法创建日志文件: {}", e);
                        None
                    }
                }
            }
        } else {
            None
        };
        
        Logger { log_file }
    }
    
    /// 记录日志
    pub fn log(&mut self, level: LogLevel, message: &str) {
        // 获取当前时间
        let now = SystemTime::now();
        let time_str = format!("{:?}", now);
        
        // 格式化日志消息
        let log_message = format!("[{}] [{}] {}", time_str, level.to_string(), message);
        
        // 打印到控制台
        match level {
            LogLevel::Error => eprintln!("{}", log_message),
            _ => println!("{}", log_message),
        }
        
        // 写入日志文件
        if let Some(file) = &mut self.log_file {
            if let Err(e) = writeln!(file, "{}", log_message) {
                eprintln!("无法写入日志文件: {}", e);
            }
            // 刷新缓冲区，确保日志立即写入
            let _ = file.flush();
        }
    }
    
    /// 记录信息日志
    pub fn info(&mut self, message: &str) {
        self.log(LogLevel::Info, message);
    }
    
    /// 记录警告日志
    pub fn warn(&mut self, message: &str) {
        self.log(LogLevel::Warning, message);
    }
    
    /// 记录错误日志
    pub fn error(&mut self, message: &str) {
        self.log(LogLevel::Error, message);
    }
}

// 创建一个全局静态的日志记录器实例
lazy_static::lazy_static! {
    pub static ref LOGGER: std::sync::Mutex<Logger> = {
        // 尝试在用户的文档目录创建日志文件夹
        let log_dir = dirs::document_dir().map(|path| {
            path.join("FontManager").join("logs").to_string_lossy().to_string()
        });
        
        std::sync::Mutex::new(Logger::new(log_dir.as_deref()))
    };
}

/// 便捷的日志宏
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {
        if let Ok(mut logger) = $crate::utils::logger::LOGGER.lock() {
            logger.info(&format!($($arg)*));
        }
    };
}

#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => {
        if let Ok(mut logger) = $crate::utils::logger::LOGGER.lock() {
            logger.warn(&format!($($arg)*));
        }
    };
}

#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {
        if let Ok(mut logger) = $crate::utils::logger::LOGGER.lock() {
            logger.error(&format!($($arg)*));
        }
    };
}
