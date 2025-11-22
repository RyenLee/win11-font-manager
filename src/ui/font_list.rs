use crate::app::Message;
use crate::state::AppState;
use crate::ui::font_provider::get_chinese_body_font;
use iced::widget::{Button, Checkbox, Container, Scrollable, text, row, Column};
use iced::{Element, Length};

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    let mut list = Column::new().spacing(6);

    for font in &state.filtered_fonts {
        let is_selected = state.selected_families.contains(&font.family);
        let _is_preview = state.preview_family.as_ref() == Some(&font.family); // 重命名未使用的变量

        // 使用适合中文的字体渲染字体名称，并确保文本完整显示
        let name = text(&font.family)
            .size(26)
            .font(get_chinese_body_font())
            .width(Length::Fill); // 允许文本填充可用空间

        let path = text(font.path.file_name().unwrap_or_default().to_string_lossy())
            .size(13)
            .font(get_chinese_body_font())
            .width(Length::Fill) // 允许文本填充可用空间
            .style(|_theme| iced::widget::text::Style { color: Some(iced::Color::from_rgb8(160, 160, 160)), ..Default::default() });

        // 创建一个包含字体名称和路径的垂直布局（两行显示）
        let font_info = Column::new()
            .push(name)
            .push(path)
            .spacing(4);
        
        // 创建主行布局，包含复选框和字体信息（两行显示）
        let row = row![
            Checkbox::new(" ", is_selected)
                .font(get_chinese_body_font())
                .on_toggle({
                    let family = font.family.clone();
                    move |_| Message::ToggleSelect(family.clone())
                }),
            font_info
        ]
        .spacing(12)
        .align_y(iced::Alignment::Center);
        
        // 创建按钮，允许高度自动调整以适应两行内容
        let button = Button::new(row)
            .on_press(Message::SelectPreview(Some(font.family.clone())))
            .height(Length::Shrink); // 允许按钮高度根据内容调整

        // 创建容器，增加垂直内边距以更好地容纳两行内容
        let item = Container::new(button)
            .padding([16, 12]) // 增加上下内边距
            .width(Length::Fill)
            .height(Length::Shrink); // 允许容器高度根据内容调整

        list = list.push(item);
    }

    Scrollable::new(list).height(Length::Fill).into()
}
