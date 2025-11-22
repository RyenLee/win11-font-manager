use crate::config::CONFIG_MANAGER;
use crate::state::AppState;
use crate::ui;
use crate::use_case::{FontBackup, FontLoader, FontUninstaller};
use crate::{log_error, log_info, log_warn};
use iced::{Element, Task};

#[derive(Debug, Clone)]
pub enum Message {
    Search(String),
    ToggleSelect(String),
    ToggleSelectAll,
    SelectPreview(Option<String>),
    PreviewTextChanged(String),
    Refresh,
    DeleteSelected,
    PerformedDelete(Result<String, String>),

    Backup,
    OpenBackupFolder,
    OperationComplete(String),
    BackToMain,
    ScrollPreviewToTop,

    // 自定义备份路径相关消息
    BackupPathChanged(String),
    SelectBackupDirectory,
    ValidateBackupPath,
    SetBackupPath(String),
}

pub struct FontManagerApp {
    pub state: AppState,
    font_loader: FontLoader,
    font_uninstaller: FontUninstaller,
    font_backup: FontBackup,
}

impl FontManagerApp {
    pub fn new() -> (Self, Task<Message>) {
        let font_loader = FontLoader;
        let fonts = font_loader.load_all();

        // 加载配置中的备份路径
        let mut state = AppState::new(fonts);
        state.backup_path = CONFIG_MANAGER.get_backup_path();

        // 如果有配置的备份路径，更新状态显示
        if state.backup_path.is_some() {
            state.backup_path_status = "使用自定义备份路径".to_string();
        }

        (
            Self {
                state,
                font_loader,
                font_uninstaller: FontUninstaller,
                font_backup: FontBackup,
            },
            Task::none(),
        )
    }

    pub fn title(&self) -> String {
        "Win11 字体管家 · 企业级终极版".to_string()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        // 简单的更新逻辑示例，实际应该根据具体功能实现
        match message {
            Message::Search(query) => {
                self.state.search_query = query.clone();
                // 实现多维度过滤逻辑
                if query.is_empty() {
                    self.state.filtered_fonts = self.state.all_fonts.clone();
                } else {
                    let lowercase_query = query.to_lowercase();
                    self.state.filtered_fonts = self
                        .state
                        .all_fonts
                        .iter()
                        .filter(|font| {
                            // 搜索字体家族名称
                            let family_matches =
                                font.family.to_lowercase().contains(&lowercase_query);
                            // 搜索文件名
                            let filename_matches = font
                                .path
                                .file_name()
                                .and_then(|name| name.to_str())
                                .map_or(false, |name| {
                                    name.to_lowercase().contains(&lowercase_query)
                                });
                            // 合并搜索结果
                            family_matches || filename_matches
                        })
                        .cloned()
                        .collect();
                }
                Task::none()
            }
            Message::ToggleSelect(family) => {
                if self.state.selected_families.contains(&family) {
                    self.state.selected_families.remove(&family);
                } else {
                    self.state.selected_families.insert(family);
                }
                Task::none()
            }
            Message::ToggleSelectAll => {
                if self.state.selected_families.len() == self.state.filtered_fonts.len() {
                    self.state.selected_families.clear();
                } else {
                    self.state.selected_families = self
                        .state
                        .filtered_fonts
                        .iter()
                        .map(|f| f.family.clone())
                        .collect();
                }
                Task::none()
            }
            Message::SelectPreview(family) => {
                self.state.preview_family = family;
                Task::none()
            }
            Message::PreviewTextChanged(text) => {
                self.state.custom_preview_text = text;
                Task::none()
            }
            Message::Refresh => {
                let fonts = self.font_loader.load_all();
                // 保留现有的备份路径设置，只更新字体列表
                let backup_path = self.state.backup_path.clone();
                let backup_path_status = self.state.backup_path_status.clone();

                // 创建新的状态但保留备份路径相关设置
                let mut new_state = AppState::new(fonts);
                new_state.backup_path = backup_path;
                new_state.backup_path_status = backup_path_status;

                self.state = new_state;
                log_info!("字体列表已刷新，备份路径设置保持不变");
                Task::none()
            }
            Message::DeleteSelected => {
                // 直接执行删除操作，不显示确认对话框
                let selected_families: Vec<String> =
                    self.state.selected_families.clone().into_iter().collect();
                let uninstaller = self.font_uninstaller.clone();

                // 创建异步任务执行删除操作
                Task::perform(
                    async move {
                        match uninstaller.uninstall(selected_families).await {
                            Ok(count) => {
                                Message::PerformedDelete(Ok(format!("成功卸载 {} 种字体", count)))
                            }
                            Err(e) => Message::PerformedDelete(Err(format!("卸载失败: {}", e))),
                        }
                    },
                    |msg| msg,
                )
            }
            Message::PerformedDelete(result) => {
                // 处理删除操作结果
                match result {
                    Ok(message) => {
                        self.state.status = message;
                        // 重新加载字体列表
                        let fonts = self.font_loader.load_all();
                        self.state.all_fonts = fonts.clone();
                        self.state.filtered_fonts = fonts;
                        // 清空选中状态
                        self.state.selected_families.clear();
                    }
                    Err(error) => {
                        self.state.status = error;
                    }
                }
                Task::none()
            }
            Message::Backup => {
                // 使用用户配置的备份路径，如果不存在则使用当前工作目录
                let dest_dir = match &self.state.backup_path {
                    Some(path) => std::path::PathBuf::from(path),
                    None => std::env::current_dir().unwrap_or_default(),
                };

                log_info!("开始备份操作，目标目录: {}", dest_dir.display());

                // 确保目标目录存在
                if !dest_dir.exists() {
                    if let Err(e) = std::fs::create_dir_all(&dest_dir) {
                        self.state.status = format!("无法创建备份目录: {}", e);
                        log_error!("创建备份目录失败: {}", e);
                        return Task::none();
                    }
                    log_info!("已创建备份目录: {}", dest_dir.display());
                }

                let selected_families: Vec<String> =
                    self.state.selected_families.clone().into_iter().collect();
                let fonts = self.state.all_fonts.clone();
                let backup = self.font_backup.clone();
                let dest_dir_clone = dest_dir.clone();
                log_info!(
                    "备份文件数: {}, 选择的字体族: {}",
                    fonts.len(),
                    selected_families.len()
                );

                // 创建异步任务执行备份操作
                Task::perform(
                    async move {
                        let result = backup
                            .backup(&fonts, dest_dir_clone, Some(&selected_families))
                            .await;
                        log_info!("备份操作完成: {}", result);
                        Message::OperationComplete(result)
                    },
                    |msg| msg,
                )
            }
            Message::OperationComplete(message) => {
                self.state.operation_completed = Some(message.clone());
                log_info!("操作完成状态: {}", message);
                Task::none()
            }
            Message::BackToMain => {
                // 清除操作完成状态，返回到主界面
                self.state.operation_completed = None;
                Task::none()
            }
            Message::ScrollPreviewToTop => {
                // 设置滚动标志，并在滚动完成后重置
                self.state.preview_scroll_to_top = true;
                Task::none()
            }

            // 备份路径输入变化
            Message::BackupPathChanged(path) => {
                // 只更新临时状态，不保存到配置
                self.state.backup_path_status = "请验证路径有效性".to_string();
                log_info!("备份路径输入已更改: {}", path);
                Task::none()
            }

            // 选择备份目录
            Message::SelectBackupDirectory => {
                // 保存当前路径，以便用户取消选择时恢复
                let current_path = self.state.backup_path.clone();

                // 使用rfd库打开目录选择对话框
                let task = async move {
                    if let Some(path) = rfd::AsyncFileDialog::new().pick_folder().await {
                        let path_str = path.path().display().to_string();
                        Message::SetBackupPath(path_str)
                    } else {
                        // 用户取消选择，保留当前路径
                        log_info!("用户取消目录选择，保留当前备份路径");
                        Message::SetBackupPath(current_path.unwrap_or_default())
                    }
                };

                Task::perform(task, |msg| msg)
            }

            // 验证备份路径
            Message::ValidateBackupPath => {
                if let Some(path) = &self.state.backup_path {
                    log_info!("验证备份路径: {}", path);
                    // 使用工具函数进行全面路径验证
                    match crate::utils::path_validation::validate_backup_path(path) {
                        Ok(path_buf) => {
                            self.state.backup_path_status =
                                format!("备份路径有效且可写入: {}", path_buf.display());
                            log_info!("路径验证成功: {}", path_buf.display());
                        }
                        Err(e) => {
                            self.state.backup_path_status = format!("路径验证失败: {}", e);
                            log_warn!("路径验证失败: {}", e);
                        }
                    }
                } else {
                    self.state.backup_path_status = "请先设置备份路径".to_string();
                    log_warn!("尝试验证空路径");
                }
                Task::none()
            }

            // 设置备份路径并保存到配置
            Message::SetBackupPath(path) => {
                if path.is_empty() {
                    // 清除备份路径
                    self.state.backup_path = None;
                    self.state.backup_path_status = "使用默认备份路径".to_string();
                    // 清除配置
                    CONFIG_MANAGER.set_backup_path(None);
                    log_info!("已清除自定义备份路径，使用默认路径");
                } else {
                    log_info!("设置自定义备份路径: {}", path);
                    // 使用工具函数进行全面路径验证
                    match crate::utils::path_validation::validate_backup_path(&path) {
                        Ok(path_buf) => {
                            // 路径有效
                            self.state.backup_path = Some(path.clone());
                            self.state.backup_path_status =
                                format!("备份路径设置成功: {}", path_buf.display());
                            // 保存到配置
                            CONFIG_MANAGER.set_backup_path(Some(path));
                            log_info!("备份路径设置成功并保存: {}", path_buf.display());
                        }
                        Err(e) => {
                            // 路径无效，显示错误信息
                            self.state.backup_path_status = format!("路径验证失败: {}", e);
                            log_error!("设置备份路径失败: {}", e);
                        }
                    }
                }
                Task::none()
            }
            Message::OpenBackupFolder => {
                // 使用用户配置的备份路径，如果不存在则使用当前工作目录
                let base_dir = match &self.state.backup_path {
                    Some(path) => std::path::PathBuf::from(path),
                    None => std::env::current_dir().unwrap_or_default(),
                };

                log_info!("尝试打开备份文件夹，根目录: {}", base_dir.display());

                // 确保目录存在
                if !base_dir.exists() {
                    self.state.status = format!("备份目录不存在: {}", base_dir.display());
                    log_error!("备份目录不存在: {}", base_dir.display());
                    return Task::none();
                }

                // 查找最新的备份文件夹
                if let Ok(entries) = std::fs::read_dir(&base_dir) {
                    let mut backup_dirs = Vec::new();

                    for entry in entries.flatten() {
                        if entry.path().is_dir() {
                            let dir_name = entry.file_name().to_string_lossy().to_string();
                            if dir_name.starts_with("FontBackup_") {
                                backup_dirs.push((entry.path(), dir_name));
                            }
                        }
                    }

                    // 按名称排序（包含时间戳），取最新的
                    backup_dirs.sort_by(|a, b| b.1.cmp(&a.1));

                    // 打开最新的备份文件夹或根目录
                    let target_dir = match backup_dirs.first() {
                        Some((backup_dir, _)) => backup_dir,
                        None => &base_dir, // 找不到备份文件夹时回退到根目录
                    };

                    // 使用Windows资源管理器打开文件夹
                    if let Err(e) = std::process::Command::new("explorer.exe")
                        .arg(target_dir)
                        .spawn()
                    {
                        self.state.status = format!("无法打开文件夹: {}", e);
                        log_error!("打开文件夹失败: {}, 错误: {}", target_dir.display(), e);
                    } else {
                        self.state.status = format!("正在打开文件夹: {}", target_dir.display());
                        log_info!("已打开文件夹: {}", target_dir.display());
                    }
                } else {
                    self.state.status = format!("无法访问备份目录: {}", base_dir.display());
                    log_error!("无法访问备份目录: {}", base_dir.display());
                }
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        ui::view(&self.state)
    }

    pub fn run() -> iced::Result {
        // 使用iced 0.13的正确API启动应用，并配置以支持中文显示
        iced::application(Self::title, Self::update, Self::view)
            .window(iced::window::Settings {
                size: iced::Size::new(1200.0, 800.0),
                min_size: Some(iced::Size::new(800.0, 600.0)),
                ..Default::default()
            })
            .run_with(Self::new)
    }
}
