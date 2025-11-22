use crate::log_info;
use std::path::PathBuf;

/// 验证路径是否有效且可写入
pub fn validate_backup_path(path: &str) -> Result<PathBuf, String> {
    // 检查路径是否为空
    if path.trim().is_empty() {
        return Err("路径不能为空".to_string());
    }

    // 将路径转换为PathBuf
    let path_buf = PathBuf::from(path);

    // 检查路径是否有效且是绝对路径
    if !path_buf.is_absolute() {
        return Err("请提供绝对路径".to_string());
    }

    // 检查路径长度是否超出系统限制
    // Windows 11 支持长路径（最多32,767字符），但建议保持兼容性
    if path.len() > 260 {
        log_info!("警告：路径长度超过260字符，可能在某些旧应用中不兼容");
    }
    if path.len() > 32767 {
        return Err("路径长度超出Windows最大限制（32,767字符）".to_string());
    }

    // 检查路径格式是否正确（Windows路径应该以盘符开始）
    if !path.chars().nth(1).map_or(false, |c| c == ':') {
        return Err("Windows路径必须包含盘符（如 C:\\）".to_string());
    }

    // 检查路径中是否包含Windows非法字符（盘符中的冒号除外）
    // Windows 11 不允许的字符: < > " | ? * \ /
    let invalid_chars = ['<', '>', '"', '|', '?', '*'];

    // 检查路径字符串中除盘符位置外的非法字符
    let path_chars: Vec<char> = path.chars().collect();
    for (i, &ch) in path_chars.iter().enumerate() {
        if invalid_chars.contains(&ch) {
            // 允许盘符位置的冒号（如 C:）
            if ch == ':' && i == 1 && path_chars[0].is_ascii_alphabetic() {
                continue;
            }
            return Err("路径包含Windows非法字符: < > \" | ? *".to_string());
        }
    }

    // 检查路径组件是否以空格或点结尾（Windows不允许）
    for component in path_buf.components() {
        if let Some(os_str) = component.as_os_str().to_str() {
            if os_str.trim_end().ends_with('.') || os_str.trim_end().ends_with(' ') {
                return Err("路径组件不能以空格或点结尾".to_string());
            }
        }
    }

    // 检查是否为Windows保留名称（如 CON, PRN, AUX, NUL 等）
    let reserved_names = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];

    for component in path_buf.components() {
        if let Some(name) = component.as_os_str().to_str() {
            let upper_name = name.to_uppercase();
            for reserved in &reserved_names {
                if upper_name == *reserved || upper_name.starts_with(&format!("{}.", reserved)) {
                    return Err(format!("路径包含Windows保留名称: {}", reserved));
                }
            }
        }
    }

    // 检查路径的父目录是否存在（如果是新目录）
    let parent_dir = if let Some(parent) = path_buf.parent() {
        parent
    } else {
        &path_buf
    };

    // 验证父目录是否存在，添加异常处理
    let parent_exists = std::panic::catch_unwind(|| parent_dir.exists());
    match parent_exists {
        Ok(true) => {}
        Ok(false) => return Err(format!("父目录不存在: {}", parent_dir.display())),
        Err(_) => return Err("检查父目录时发生系统错误".to_string()),
    }

    // 检查是否有权限访问父目录，添加异常处理
    let read_result = std::panic::catch_unwind(|| std::fs::read_dir(parent_dir));
    match read_result {
        Ok(Ok(_)) => {}
        Ok(Err(e)) => return Err(format!("无法访问父目录: {}", e)),
        Err(_) => return Err("访问父目录时发生系统错误".to_string()),
    }

    // 如果路径不存在，尝试创建它来验证权限，添加异常处理
    if !path_buf.exists() {
        let create_result = std::panic::catch_unwind(|| std::fs::create_dir_all(&path_buf));

        match create_result {
            Ok(Ok(_)) => {
                log_info!("成功创建备份目录: {}", path_buf.display());
            }
            Ok(Err(e)) => return Err(format!("无法创建目录: {}", e)),
            Err(_) => return Err("创建目录时发生系统错误".to_string()),
        }
    }

    // 验证目录是否可以写入，添加异常处理
    let test_file = path_buf.join(".permission_test");
    let write_result = std::panic::catch_unwind(|| std::fs::write(&test_file, "test"));

    match write_result {
        Ok(Ok(_)) => {
            // 清理测试文件，添加异常处理
            let _ = std::panic::catch_unwind(|| std::fs::remove_file(&test_file));
        }
        Ok(Err(e)) => return Err(format!("目录没有写入权限: {}", e)),
        Err(_) => return Err("测试写入权限时发生系统错误".to_string()),
    }

    // 最终验证路径是否存在且是目录
    let final_check = std::panic::catch_unwind(|| path_buf.exists() && path_buf.is_dir());

    match final_check {
        Ok(true) => Ok(path_buf),
        Ok(false) => Err("最终验证失败：路径不存在或不是目录".to_string()),
        Err(_) => Err("最终验证时发生系统错误".to_string()),
    }
}
