use gpui::*;
use gpui::prelude::FluentBuilder;
use gpui_component::{
    ActiveTheme, h_flex, v_flex,
    input::Input,
};

pub fn add_dialog_overlay(
    workspace: Entity<crate::workspace::Workspace>,
    _window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let editor = workspace.read(cx).dialog_editor.clone();

    div()
        .id("dialog-overlay")
        .absolute()
        .size_full()
        .top_0()
        .left_0()
        .bg(gpui::rgba(0x00000088))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, |_, w, cx| {
            w.prevent_default();
            cx.stop_propagation();
        })
        .child(
            v_flex()
                .id("add-dialog")
                .w(px(320.))
                .p_4()
                .gap_3()
                .bg(cx.theme().background)
                .rounded(px(8.))
                .child(
                    div()
                        .child("添加学生")
                        .text_color(cx.theme().foreground),
                )
                .when_some(editor, |this, editor| {
                    this.child(Input::new(&editor).w_full())
                })
                .child(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .justify_end()
                        .child(
                            div()
                                .px_3()
                                .py_1()
                                .cursor_pointer()
                                .child("取消")
                                .on_mouse_down(MouseButton::Left, {
                                    let this = workspace.clone();
                                    move |_, _w, cx| {
                                        this.update(cx, |this, cx| {
                                            this.show_dialog = false;
                                            cx.notify();
                                        });
                                    }
                                }),
                        )
                        .child(
                            div()
                                .px_3()
                                .py_1()
                                .cursor_pointer()
                                .child("添加")
                                .on_mouse_down(MouseButton::Left, {
                                    let this = workspace.clone();
                                    move |_, w, cx| {
                                        let device_id = this.read(cx)
                                            .dialog_editor
                                            .as_ref()
                                            .map(|e| e.read(cx).text().to_string())
                                            .unwrap_or_default()
                                            .trim()
                                            .to_string();
                                        if device_id.len() == 6 {
                                            this.update(cx, |this, cx| {
                                                this.add_student(device_id, w, cx);
                                                this.show_dialog = false;
                                                cx.notify();
                                            });
                                        }
                                    }
                                }),
                        ),
                ),
        )
}
