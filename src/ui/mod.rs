pub mod font_list;
pub mod font_provider;
pub mod header;
pub mod layout;
pub mod modal;
pub mod operation_completed;
pub mod preview_panel;
pub mod theme;

use crate::app::Message;
use crate::state::AppState;
use iced::widget::vertical_rule;
use iced::widget::{Column, Row};
use iced::{Element, Length};

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    // 如果有操作完成，显示操作完成页面
    if state.operation_completed.is_some() {
        return operation_completed::view(state);
    }

    let header = header::view(state);
    // 使用比例实现左侧约30%，右侧约70%的布局效果
    let left = iced::widget::Container::new(font_list::view(state)).width(Length::FillPortion(3));
    let divider = vertical_rule(1);
    let right =
        iced::widget::Container::new(preview_panel::view(state)).width(Length::FillPortion(7));

    Column::new()
        .push(header)
        .push(
            Row::new()
                .push(left)
                .push(divider)
                .push(right)
                .height(Length::Fill),
        )
        .spacing(10)
        .padding(20)
        .into()
}
