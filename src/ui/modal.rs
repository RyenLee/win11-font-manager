use crate::app::Message;
use crate::state::AppState;
use crate::ui::font_provider::{get_chinese_title_font, get_chinese_body_font};
use iced::Element; 
use iced::widget::{row, text, Column, container, button};
use iced_aw::Card;

pub fn overlay<'a>(state: &'a AppState, base: Element<'a, Message>) -> Element<'a, Message> {
    // 操作完成模态框
    if let Some(completed_message) = &state.operation_completed {
        let modal_content: Card<'_, Message, iced::Theme, iced::Renderer> = Card::new(
            text("操作成功完成！").font(get_chinese_title_font()),
            text(completed_message).font(get_chinese_body_font()),
        )
        .foot(
            row![
                button(text("确定").font(get_chinese_body_font())).on_press(Message::BackToMain)
            ]
            .spacing(20)
        );

        // 自定义modal实现
        container(
            Column::new()
                .push(base)
                .push(
                    container(modal_content)
                        .padding(50)
                        .center_x(iced::Length::Fill)
                        .center_y(iced::Length::Fill)
                )
        )
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into()
    } 
    // 删除确认模态框 - 简化版本，只显示基本信息
    else if state.show_delete_confirm {
        let modal_content: Card<'_, Message, iced::Theme, iced::Renderer> = Card::new(
            text(format!(
                "确定要永久卸载 {} 种字体吗？",
                state.selected_families.len()
            )).font(get_chinese_title_font()),
            text("此操作不可撤销！").font(get_chinese_body_font()),
        );

        // 自定义modal实现
        container(
            Column::new()
                .push(base)
                .push(
                    container(modal_content)
                        .padding(50)
                        .center_x(iced::Length::Fill)
                        .center_y(iced::Length::Fill)
                )
        )
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into()
    } else {
        base
    }
}
