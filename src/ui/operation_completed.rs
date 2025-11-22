use crate::app::Message;
use crate::state::AppState;
use crate::ui::font_provider::{get_chinese_title_font, get_chinese_body_font};
use iced::widget::{button, text, Column};
use iced::{Element, Length, Alignment};

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    if let Some(operation_name) = &state.operation_completed {
        Column::new()
            .padding(40)
            .align_x(Alignment::Center)
            .spacing(20)
            .push(
                text("操作完成！")
                    .size(36)
                    .font(get_chinese_title_font()),
            )
            .push(
                text(format!("{operation_name} 已成功完成"))
                    .size(24)
                    .font(get_chinese_body_font()),
            )
            .push(
                button(text("确定").font(get_chinese_body_font()))
                    .padding(10)
                    .width(Length::Fixed(100.0))
                    .on_press(Message::BackToMain),
            )
            .push(
                text("感谢您使用字体管理器！")
                    .size(16)
                    .font(get_chinese_body_font()),
            )
            .into()
    } else {
        // 如果没有完成的操作，返回空视图
        Column::new().into()
    }
}
