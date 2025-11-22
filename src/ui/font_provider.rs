use iced::Font;

/// 中文字体管理模块
/// 提供适合中文环境显示的字体配置（使用本地字体）

pub fn get_chinese_monospace_font() -> Font {
    // 中文等宽字体，用于代码和技术文本显示
    Font::with_name("Microsoft YaHei UI")
}

pub fn get_chinese_title_font() -> Font {
    // 中文字体标题，用于大标题显示
    Font::with_name("Microsoft YaHei UI")
}

pub fn get_chinese_body_font() -> Font {
    // 中文字体正文，用于一般文本显示
    Font::with_name("Microsoft YaHei UI")
}

pub fn get_emoji_font() -> Font {
    // 专门用于emoji显示的字体
    Font::with_name("Segoe UI Emoji")
}
