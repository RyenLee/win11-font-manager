//! 专为中文环境优化的布局系统
//! 提供符合中文显示习惯的布局组件和工具

use crate::app::Message;
use crate::ui::font_provider::{
    get_chinese_body_font, get_chinese_monospace_font, get_chinese_title_font,
};
use crate::ui::theme::{self, spacing};
use iced::widget::{button, text, Text};
use iced::widget::{container, Column, Row, Space};
use iced::{Alignment, Element};

/// 中文文本包装器，提供字体和样式统一管理
pub struct ChineseText;

impl ChineseText {
    /// 创建主标题文本
    pub fn title(content: String) -> Text<'static> {
        text(content).size(32).font(get_chinese_title_font())
    }

    /// 创建副标题文本
    pub fn subtitle(content: String) -> Text<'static> {
        text(content).size(24).font(get_chinese_body_font())
    }

    /// 创建正文文本
    pub fn body(content: String) -> Text<'static> {
        text(content).size(16).font(get_chinese_body_font())
    }

    /// 创建小号文本
    pub fn small(content: String) -> Text<'static> {
        text(content).size(14).font(get_chinese_body_font())
    }

    /// 创建说明文本
    pub fn caption(content: String) -> Text<'static> {
        text(content).size(12).font(get_chinese_body_font())
    }

    /// 创建代码/技术文本
    pub fn code(content: String) -> Text<'static> {
        text(content).size(14).font(get_chinese_monospace_font())
    }

    /// 创建强调文本
    pub fn accent(content: String) -> Text<'static> {
        text(content).size(16).font(get_chinese_body_font())
    }
}

/// Fluent Design 按钮包装器
pub struct FluentButton;

impl FluentButton {
    /// 创建主要按钮
    pub fn primary(content: String) -> button::Button<'static, Message> {
        button(ChineseText::body(content)).padding([spacing::SM, spacing::MD])
    }

    /// 创建次要按钮
    pub fn secondary(content: String) -> button::Button<'static, Message> {
        button(ChineseText::body(content)).padding([spacing::SM, spacing::MD])
    }

    /// 创建危险按钮
    pub fn danger(content: String) -> button::Button<'static, Message> {
        button(ChineseText::body(content)).padding([spacing::SM, spacing::MD])
    }

    /// 创建文本按钮
    pub fn text(content: String) -> button::Button<'static, Message> {
        button(ChineseText::body(content)).padding(spacing::SM)
    }
}

/// Fluent Design 容器包装器
pub struct FluentContainer;

impl FluentContainer {
    /// 创建主要容器
    pub fn primary(
        content: impl Into<Element<'static, Message>>,
    ) -> container::Container<'static, Message> {
        container(content)
            .padding(spacing::LG)
            .style(|theme: &iced::Theme| container::Style {
                background: Some(iced::Background::Color(theme::colors::SURFACE_LIGHT)),
                text_color: Some(theme::colors::TEXT_PRIMARY_LIGHT),
                ..container::Style::default()
            })
    }

    /// 创建卡片容器
    pub fn card(
        content: impl Into<Element<'static, Message>>,
    ) -> container::Container<'static, Message> {
        container(content)
            .padding(spacing::MD)
            .style(|theme: &iced::Theme| container::Style {
                background: Some(iced::Background::Color(theme::colors::GRAY_50)),
                text_color: Some(theme::colors::TEXT_PRIMARY_LIGHT),
                ..container::Style::default()
            })
    }

    /// 创建表面容器
    pub fn surface(
        content: impl Into<Element<'static, Message>>,
    ) -> container::Container<'static, Message> {
        container(content)
            .padding(spacing::MD)
            .style(|theme: &iced::Theme| container::Style {
                background: Some(iced::Background::Color(theme::colors::SURFACE_LIGHT)),
                text_color: Some(theme::colors::TEXT_PRIMARY_LIGHT),
                ..container::Style::default()
            })
    }

    /// 创建侧边栏容器
    pub fn sidebar(
        content: impl Into<Element<'static, Message>>,
    ) -> container::Container<'static, Message> {
        container(content)
            .padding(spacing::MD)
            .style(|theme: &iced::Theme| container::Style {
                background: Some(iced::Background::Color(theme::colors::GRAY_100)),
                text_color: Some(theme::colors::TEXT_PRIMARY_LIGHT),
                ..container::Style::default()
            })
    }

    /// 创建透明容器
    pub fn transparent(
        content: impl Into<Element<'static, Message>>,
    ) -> container::Container<'static, Message> {
        container(content)
    }
}

/// 专为中文优化的布局工具
pub struct ChineseLayout;

impl ChineseLayout {
    /// 创建垂直布局，包含间距管理
    pub fn vertical() -> Column<'static, Message> {
        Column::new().spacing(spacing::MD).align_x(Alignment::Start)
    }

    /// 创建水平布局，包含间距管理
    pub fn horizontal() -> Row<'static, Message> {
        Row::new().spacing(spacing::MD).align_y(Alignment::Center)
    }

    /// 创建居中的垂直布局
    pub fn vertical_center() -> Column<'static, Message> {
        Column::new()
            .spacing(spacing::MD)
            .align_x(Alignment::Center)
    }

    /// 创建居中的水平布局
    pub fn horizontal_center() -> Row<'static, Message> {
        Row::new().spacing(spacing::MD).align_y(Alignment::Center)
    }

    /// 创建标准间距
    pub fn spacing_xxs() -> Space {
        Space::with_width(spacing::XS)
    }

    pub fn spacing_xs() -> Space {
        Space::with_width(spacing::SM)
    }

    pub fn spacing_sm() -> Space {
        Space::with_width(spacing::MD)
    }

    pub fn spacing_md() -> Space {
        Space::with_width(spacing::LG)
    }

    pub fn spacing_lg() -> Space {
        Space::with_width(spacing::XL)
    }

    pub fn spacing_xl() -> Space {
        Space::with_width(spacing::XXL)
    }

    /// 垂直间距
    pub fn spacing_vertical_xxs() -> Space {
        Space::with_height(spacing::XS)
    }

    pub fn spacing_vertical_xs() -> Space {
        Space::with_height(spacing::SM)
    }

    pub fn spacing_vertical_sm() -> Space {
        Space::with_height(spacing::MD)
    }

    pub fn spacing_vertical_md() -> Space {
        Space::with_height(spacing::LG)
    }

    pub fn spacing_vertical_lg() -> Space {
        Space::with_height(spacing::XL)
    }

    pub fn spacing_vertical_xl() -> Space {
        Space::with_height(spacing::XXL)
    }
}

/// 字体预览专用的布局组件（简化版）
pub struct FontPreviewLayout;

impl FontPreviewLayout {
    /// 创建字体信息显示
    pub fn font_info(font_path: &str, file_size: &str) -> Element<'static, Message> {
        FluentContainer::surface(
            ChineseLayout::vertical()
                .push(ChineseText::subtitle("字体信息".to_string()))
                .push(Space::with_height(spacing::SM))
                .push(ChineseText::body(format!("文件路径: {}", font_path)))
                .push(ChineseText::body(format!("文件大小: {}", file_size))),
        )
        .into()
    }
}
