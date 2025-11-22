use crate::app::Message;
use crate::state::AppState;
use crate::ui::font_provider::get_chinese_body_font;
use iced::widget::{button, checkbox, container, text, Column, Row, Space, TextInput};
use iced::{Alignment, Element, Length};

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    let title = text("Win11 字体管家 · 企业级终极版")
        .size(32)
        .font(get_chinese_body_font());

    let search = TextInput::new("🔍 搜索字体（支持拼音/中文）...", &state.search_query)
        .on_input(Message::Search)
        .padding(12)
        .size(20)
        .font(get_chinese_body_font())
        .width(Length::Fill);

    let backup_btn = button(text("备份选中字体").size(16).font(get_chinese_body_font()))
        .on_press(Message::Backup);

    let refresh_btn =
        button(text("刷新列表").size(16).font(get_chinese_body_font())).on_press(Message::Refresh);

    let open_backup_folder_btn = button(text("打开备份文件夹").size(16).font(get_chinese_body_font()))
        .on_press(Message::OpenBackupFolder);

    let select_all = checkbox(
        "全选",
        state.selected_families.len() == state.filtered_fonts.len()
            && !state.filtered_fonts.is_empty(),
    )
    .font(get_chinese_body_font())
    .on_toggle(|_| Message::ToggleSelectAll);

    let delete_btn = if state.selected_families.is_empty() {
        button(text("批量卸载").size(16).font(get_chinese_body_font()))
    } else {
        button(
            text(format!("卸载 {} 种", state.selected_families.len()))
                .size(16)
                .font(get_chinese_body_font()),
        )
        .on_press(Message::DeleteSelected)
    };

    let status = text(state.status.clone())
        .size(16)
        .font(get_chinese_body_font());

    // 获取备份路径，默认为当前目录
    let backup_path = if let Some(path) = &state.backup_path {
        path.clone()
    } else {
        String::new()
    };

    // 备份路径输入框
    let backup_path_input = TextInput::new("备份路径...", &backup_path)
        .on_input(Message::BackupPathChanged)
        .on_submit(Message::ValidateBackupPath)
        .padding(8)
        .size(16)
        .font(get_chinese_body_font())
        .width(Length::FillPortion(2));

    // 选择目录按钮
    let select_dir_btn = button(text("选择目录").size(16).font(get_chinese_body_font()))
        .on_press(Message::SelectBackupDirectory);

    // 验证路径按钮
    let validate_path_btn = button(text("验证路径").size(16).font(get_chinese_body_font()))
        .on_press(Message::ValidateBackupPath);

    // 将界面分成三行：第一行是标题和搜索框，第二行是备份路径设置，第三行是操作按钮
    container(
        Column::new()
            .spacing(15)
            .push(
                Row::new()
                    .spacing(15)
                    .align_y(Alignment::Center)
                    .push(title)
                    .push(search),
            )
            .push(
                Row::new()
                    .spacing(10)
                    .align_y(Alignment::Center)
                    .push(text("备份路径:").size(16).font(get_chinese_body_font()))
                    .push(backup_path_input)
                    .push(select_dir_btn)
                    .push(validate_path_btn)
                    .push(text(&state.backup_path_status).size(16).font(get_chinese_body_font())),
            )
            .push(
                Row::new()
                    .spacing(15)
                    .align_y(Alignment::Center)
                    .push(backup_btn)
                    .push(open_backup_folder_btn)
                    .push(refresh_btn)
                    .push(select_all)
                    .push(delete_btn)
                    .push(Space::with_width(Length::Fill))
                    .push(status),
            ),
    )
    .padding(20)
    .into()
}
