use crate::domain::font::Font;
use std::collections::HashSet;

#[derive(Default)]
pub struct AppState {
    pub all_fonts: Vec<Font>,
    pub filtered_fonts: Vec<Font>,
    pub search_query: String,
    pub selected_families: HashSet<String>,
    pub preview_family: Option<String>,
    pub custom_preview_text: String,
    pub status: String,
    pub operation_completed: Option<String>,
    pub(crate) show_delete_confirm: bool,
    pub preview_scroll_to_top: bool,
    
    // 自定义备份路径相关字段
    pub backup_path: Option<String>,
    pub backup_path_status: String,
}

impl AppState {
    pub fn new(fonts: Vec<Font>) -> Self {
        Self {
            all_fonts: fonts.clone(),
            filtered_fonts: fonts.clone(),
            custom_preview_text: "自定义预览文字 ABCabc123 天地玄黄".to_string(),
            status: format!("共加载 {} 种字体", fonts.len()),
            backup_path_status: "请设置备份路径或使用默认路径".to_string(),
            ..Default::default()
        }
    }
}
