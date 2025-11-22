use crate::app::Message;
use crate::state::AppState;
use crate::ui::font_provider::{
    get_chinese_body_font, get_chinese_monospace_font, get_chinese_title_font,
};
use iced::widget::{scrollable, text, text_input, Column, Space};
use iced::{Element, Length};
use std::fs::metadata;

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    if let Some(family) = &state.preview_family {
        // 查找选中字体家族对应的字体文件
        let font_info = state
            .all_fonts
            .iter()
            .find(|font| &font.family == family)
            .map(|font| {
                let path = &font.path;
                let size = match metadata(path) {
                    Ok(meta) => {
                        let size_bytes = meta.len();
                        if size_bytes < 1024 {
                            format!("{} B", size_bytes)
                        } else if size_bytes < 1024 * 1024 {
                            format!("{:.1} KB", size_bytes as f64 / 1024.0)
                        } else {
                            format!("{:.1} MB", size_bytes as f64 / (1024.0 * 1024.0))
                        }
                    }
                    Err(_) => "无法获取大小".to_string(),
                };
                (path.display().to_string(), size)
            });

        let samples = Column::new()
            .push(text(family).size(80).font(get_chinese_body_font()))
            .push(Space::with_height(5))
            // 添加字体文件信息
            .push(match &font_info {
                Some((path, size)) => {
                    // 分析字体特性
                    // 由于path是String类型，直接使用它作为字体名称
                    let font_name = path;
                    let font_name_lower = font_name.to_lowercase();

                    // 推断字重
                    let weight = if font_name_lower.contains("bold") {
                        "Bold (700)"
                    } else if font_name_lower.contains("light") {
                        "Light (300)"
                    } else if font_name_lower.contains("thin") {
                        "Thin (100)"
                    } else if font_name_lower.contains("medium") {
                        "Medium (500)"
                    } else if font_name_lower.contains("extra") && font_name_lower.contains("bold")
                    {
                        "ExtraBold (800)"
                    } else if font_name_lower.contains("black") {
                        "Black (900)"
                    } else {
                        "Regular (400)"
                    };

                    // 推断样式
                    let style = if font_name_lower.contains("italic")
                        || font_name_lower.contains("oblique")
                    {
                        "Italic"
                    } else {
                        "Normal"
                    };

                    // 常见OpenType特性（示例）
                    let features = vec![
                        "liga: 标准连字",
                        "calt: 上下文替代",
                        "kern: 字距调整",
                        "ss01-ss09: 替代样式集",
                    ];

                    Column::new()
                        .push(
                            text(format!("文件路径: {}", path))
                                .size(14)
                                .font(get_chinese_body_font()),
                        )
                        .push(
                            text(format!("文件大小: {}", size))
                                .size(14)
                                .font(get_chinese_body_font()),
                        )
                        .push(Space::with_height(5))
                        .push(text("字体特性:").size(16).font(get_chinese_title_font()))
                        .push(
                            text(format!("  字重: {}", weight))
                                .size(14)
                                .font(get_chinese_monospace_font()),
                        )
                        .push(
                            text(format!("  样式: {}", style))
                                .size(14)
                                .font(get_chinese_monospace_font()),
                        )
                        .push(
                            text("  OpenType特性:")
                                .size(14)
                                .font(get_chinese_monospace_font()),
                        )
                        .push(features.iter().fold(Column::new(), |col, feature| {
                            col.push(
                                text(format!("    {}", feature))
                                    .size(14)
                                    .font(get_chinese_monospace_font()),
                            )
                        }))
                }
                None => Column::new().push(
                    text("字体信息不可用")
                        .size(14)
                        .font(get_chinese_body_font()),
                ),
            })
            .push(Space::with_height(20))
            .push(
                text("The quick brown fox jumps over the lazy dog")
                    .size(40)
                    .font(get_chinese_body_font()),
            )
            .push(Space::with_height(10))
            .push(
                text("ABCDEFGHIJKLMNOPQRSTUVWXYZ")
                    .size(40)
                    .font(get_chinese_body_font()),
            )
            .push(
                text("abcdefghijklmnopqrstuvwxyz")
                    .size(40)
                    .font(get_chinese_body_font()),
            )
            .push(
                text("0123456789 !@#$%^&*()")
                    .size(40)
                    .font(get_chinese_body_font()),
            )
            .push(Space::with_height(30))
            .push(
                text("天地玄黄 宇宙洪荒")
                    .size(56)
                    .font(get_chinese_body_font()),
            )
            .push(
                text("日月盈昃 辰宿列张")
                    .size(56)
                    .font(get_chinese_body_font()),
            )
            .push(Space::with_height(30))
            .push(
                text_input("自定义预览文字...", &state.custom_preview_text)
                    .font(get_chinese_body_font())
                    .on_input(Message::PreviewTextChanged)
                    .padding(12)
                    .size(32),
            )
            .push(
                text(&state.custom_preview_text)
                    .size(64)
                    .font(get_chinese_body_font()),
            )
            .spacing(10)
            .align_x(iced::Alignment::Center);

        Column::new()
            .push(text("字体预览区").size(32).font(get_chinese_title_font()))
            .push(Space::with_height(10))
            .push(scrollable(samples.padding(30)))
            .width(Length::Fill)
            .into()
    } else {
        Column::new()
            .push(text("字体预览区").size(32).font(get_chinese_title_font()))
            .push(Space::with_height(100))
            .push(
                text("← 请从左侧选择一个字体进行预览")
                    .size(16)
                    .font(get_chinese_body_font()),
            )
            .align_x(iced::Alignment::Center)
            .width(Length::Fill)
            .into()
    }
}
