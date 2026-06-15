use gpui::*;
use gpui_component::{ActiveTheme, h_flex, v_flex};
use crate::workspace::{StudentInfo, StudentStatus};

pub fn student_tab(
    student: &StudentInfo,
    cx: &App,
) -> impl IntoElement {
    let status_text = match student.status {
        StudentStatus::Waiting => "等待学生推送代码...",
        StudentStatus::Connected => "已连接",
        StudentStatus::Error => "连接失败",
    };

    let status_color = match student.status {
        StudentStatus::Waiting => cx.theme().muted_foreground,
        StudentStatus::Connected => cx.theme().foreground,
        StudentStatus::Error => cx.theme().danger_foreground,
    };

    let muted_fg = cx.theme().muted_foreground;
    let bg = cx.theme().background;
    let border = cx.theme().border;
    let status_icon = match student.status {
        StudentStatus::Waiting => "⏳",
        StudentStatus::Connected => "✓",
        StudentStatus::Error => "✗",
    };

    v_flex()
        .size_full()
        .child(
            v_flex()
                .flex_1()
                .size_full()
                .overflow_hidden()
                .child(student.editor.clone()),
        )
        .child(
            h_flex()
                .w_full()
                .h(px(24.))
                .px_2()
                .items_center()
                .gap_2()
                .bg(bg)
                .border_t_1()
                .border_color(border)
                .child(
                    div()
                        .text_xs()
                        .text_color(muted_fg)
                        .child(format!("设备: {}", student.device_id)),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted_fg)
                        .child(format!(
                            "文件: {}",
                            student.file_name.as_deref().unwrap_or("未知")
                        )),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .text_xs()
                        .text_color(status_color)
                        .child(format!("{} {}  {}", status_icon, status_text, student.last_update)),
                ),
        )
}
