use crate::domain::font::Font;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

// 用于存储备份状态的结构
#[derive(Serialize, Deserialize, Default)]
struct BackupState {
    last_backup_time: u64,
    font_files: HashMap<String, FileInfo>,
}

#[derive(Serialize, Deserialize, Clone)]
struct FileInfo {
    modified_time: u64,
    size: u64,
}

#[derive(Clone)]
pub struct FontBackup;

impl FontBackup {
    pub async fn backup(
        &self,
        fonts: &[Font],
        dest_dir: PathBuf,
        selected_families: Option<&[String]>,
    ) -> String {
        // 检查目标目录是否存在
        if !dest_dir.exists() {
            return format!("目标目录不存在: {}", dest_dir.display());
        }

        // 计算需要备份的字体总大小
        let fonts_to_backup: Vec<&Font> = if let Some(selected) = selected_families {
            if selected.is_empty() {
                fonts.iter().collect()
            } else {
                fonts
                    .iter()
                    .filter(|font| selected.contains(&font.family))
                    .collect()
            }
        } else {
            fonts.iter().collect()
        };

        // 加载上次备份状态（如果存在）
        let backup_state_path = dest_dir.join("backup_state.json");
        let previous_state = self.load_backup_state(&backup_state_path);

        // 确定需要备份的文件（增量备份逻辑）
        let mut files_to_copy = Vec::new();
        let mut new_state = BackupState {
            last_backup_time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            font_files: HashMap::new(),
        };

        // 计算总大小并确定需要复制的文件
        let total_size: u64 = fonts_to_backup
            .iter()
            .filter_map(|font| {
                let path_str = font.path.to_string_lossy().to_string();

                if let Ok(meta) = font.path.metadata() {
                    let modified_time = meta
                        .modified()
                        .ok()?
                        .duration_since(UNIX_EPOCH)
                        .ok()?
                        .as_secs();

                    let file_info = FileInfo {
                        modified_time,
                        size: meta.len(),
                    };

                    new_state
                        .font_files
                        .insert(path_str.clone(), file_info.clone());

                    // 检查是否需要备份此文件（新增或已修改）
                    let needs_backup = match previous_state.as_ref() {
                        Some(state) => {
                            if let Some(old_info) = state.font_files.get(&path_str) {
                                old_info.modified_time != modified_time
                                    || old_info.size != meta.len()
                            } else {
                                true // 新文件
                            }
                        }
                        None => true, // 首次备份
                    };

                    if needs_backup {
                        files_to_copy.push(font);
                        Some(meta.len())
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
            .sum();

        // 检查磁盘空间
        if let Err(e) = self.check_disk_space(&dest_dir, total_size) {
            return e;
        }

        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let backup_dir = dest_dir.join(format!("FontBackup_{}", ts));
        let font_dir = backup_dir.join("Fonts");
        if let Err(e) = std::fs::create_dir_all(&font_dir) {
            return format!("创建备份目录失败: {}", e);
        }

        // 执行增量备份
        let mut backup_count = 0;
        let mut new_or_modified_count = 0;

        for font in &files_to_copy {
            if let Some(name) = font.path.file_name() {
                if let Err(e) = std::fs::copy(&font.path, font_dir.join(name)) {
                    eprintln!("复制字体文件失败 {}: {}", font.path.display(), e);
                } else {
                    backup_count += 1;
                    new_or_modified_count += 1;
                }
            }
        }

        // 如果是增量备份，复制未修改的文件（如果需要）
        if let Some(ref _prev_state) = previous_state {
            // 查找最近的备份目录
            if let Some(latest_backup) = self.find_latest_backup_dir(&dest_dir) {
                let latest_font_dir = latest_backup.join("Fonts");

                for font in &fonts_to_backup {
                    let _path_str = font.path.to_string_lossy().to_string();
                    let file_name = match font.path.file_name() {
                        Some(name) => name,
                        None => continue,
                    };

                    // 只复制未在本次备份中处理的文件
                    if !files_to_copy.iter().any(|f| f.path == font.path) {
                        let src_path = latest_font_dir.join(file_name);
                        if src_path.exists() {
                            if let Err(e) = std::fs::copy(&src_path, font_dir.join(file_name)) {
                                eprintln!(
                                    "从之前备份复制字体文件失败 {}: {}",
                                    file_name.to_string_lossy(),
                                    e
                                );
                            } else {
                                backup_count += 1;
                            }
                        }
                    }
                }
            }
        }

        let reg_path = backup_dir.join("fonts_registry.reg");
        if let Some(reg_path_str) = reg_path.to_str() {
            if let Err(e) = std::process::Command::new("reg")
                .args([
                    "export",
                    r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts",
                    reg_path_str,
                    "/y",
                ])
                .output()
            {
                eprintln!("导出注册表失败: {}", e);
            }
        }

        // 保存备份状态
        self.save_backup_state(&backup_state_path, &new_state);

        if previous_state.is_some() && new_or_modified_count > 0 {
            format!(
                "增量备份成功 → {} (共备份 {} 个字体文件，其中 {} 个为新增或修改的文件)",
                backup_dir.display(),
                backup_count,
                new_or_modified_count
            )
        } else if previous_state.is_some() {
            format!(
                "增量备份成功 → {} (没有检测到变化，所有 {} 个字体文件从之前的备份复制)",
                backup_dir.display(),
                backup_count
            )
        } else {
            format!(
                "完整备份成功 → {} (共备份 {} 个字体文件)",
                backup_dir.display(),
                backup_count
            )
        }
    }

    // 加载备份状态
    fn load_backup_state(&self, path: &PathBuf) -> Option<BackupState> {
        if !path.exists() {
            return None;
        }

        match std::fs::read_to_string(path) {
            Ok(content) => match serde_json::from_str(&content) {
                Ok(state) => Some(state),
                Err(e) => {
                    eprintln!("解析备份状态文件失败: {}", e);
                    None
                }
            },
            Err(e) => {
                eprintln!("读取备份状态文件失败: {}", e);
                None
            }
        }
    }

    // 保存备份状态
    fn save_backup_state(&self, path: &PathBuf, state: &BackupState) {
        match serde_json::to_string_pretty(state) {
            Ok(content) => {
                if let Err(e) = std::fs::write(path, content) {
                    eprintln!("保存备份状态文件失败: {}", e);
                }
            }
            Err(e) => {
                eprintln!("序列化备份状态失败: {}", e);
            }
        }
    }

    // 查找最新的备份目录
    fn find_latest_backup_dir(&self, base_dir: &PathBuf) -> Option<PathBuf> {
        let mut backup_dirs = Vec::new();

        if let Ok(entries) = std::fs::read_dir(base_dir) {
            for entry in entries {
                if let Ok(entry) = entry {
                    let path = entry.path();
                    if path.is_dir() {
                        if let Some(name) = path.file_name() {
                            if let Some(name_str) = name.to_str() {
                                if name_str.starts_with("FontBackup_") {
                                    backup_dirs.push(path);
                                }
                            }
                        }
                    }
                }
            }
        }

        // 按名称排序，假设名称中包含时间戳
        backup_dirs.sort_by(|a, b| b.cmp(a));

        backup_dirs.first().cloned()
    }

    // 检查磁盘空间是否足够
    fn check_disk_space(&self, _path: &PathBuf, _required_size: u64) -> Result<(), String> {
        #[cfg(windows)]
        {
            // use std::os::windows::fs::space_info;
            // 暂时注释掉磁盘空间检查
            // match space_info(path) {
            //     Ok(info) => {
            //         // 检查可用空间是否足够（预留20%的额外空间）
            //         let required_with_buffer = (required_size as f64 * 1.2) as u64;
            //         if info.available() < required_with_buffer {
            //             let available_gb = info.available() as f64 / (1024.0 * 1024.0 * 1024.0);
            //             let required_gb = required_with_buffer as f64 / (1024.0 * 1024.0 * 1024.0);
            //             return Err(format!(
            //                 "磁盘空间不足！需要 {:.2} GB，可用 {:.2} GB",
            //                 required_gb, available_gb
            //             ));
            //         }
            //         Ok(())
            //     }
            //     Err(e) => Err(format!("无法检查磁盘空间: {}", e)),
            // }
            Ok(()) // 直接返回成功，跳过磁盘空间检查
        }

        #[cfg(not(windows))]
        {
            // 在非Windows平台上使用标准库方法
            match std::fs::space_info(path) {
                Ok(info) => {
                    let required_with_buffer = (required_size as f64 * 1.2) as u64;
                    if info.available_space() < required_with_buffer {
                        let available_gb =
                            info.available_space() as f64 / (1024.0 * 1024.0 * 1024.0);
                        let required_gb = required_with_buffer as f64 / (1024.0 * 1024.0 * 1024.0);
                        return Err(format!(
                            "磁盘空间不足！需要 {:.2} GB，可用 {:.2} GB",
                            required_gb, available_gb
                        ));
                    }
                    Ok(())
                }
                Err(e) => Err(format!("无法检查磁盘空间: {}", e)),
            }
        }
    }


}
