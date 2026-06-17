use gpui::*;
use gpui_component::{
    ActiveTheme, WindowExt,
    button::{Button, ButtonVariants},
    dialog::{DialogDescription, DialogFooter, DialogHeader, DialogTitle},
    h_flex,
    menu::{DropdownMenu, PopupMenuItem},
    v_flex,
};

use crate::workspace::Workspace;

pub struct MenuBar {
    workspace: Entity<Workspace>,
}

impl MenuBar {
    pub fn new(workspace: Entity<Workspace>, _cx: &mut Context<Self>) -> Self {
        Self { workspace }
    }

    fn render_file_menu(&self, _cx: &mut Context<Self>) -> AnyElement {
        let workspace = self.workspace.clone();

        Button::new("file-menu-btn")
            .label("文件")
            .ghost()
            .dropdown_menu(move |menu, _window, _cx| {
                menu.item({
                    let ws = workspace.clone();
                    PopupMenuItem::new("添加学生").on_click(move |_, window, cx| {
                        ws.update(cx, |ws, cx| {
                            ws.show_dialog = true;
                            let editor = cx.new(|cx| {
                                gpui_component::input::InputState::new(window, cx)
                                    .placeholder("输入6位设备ID")
                                    .line_number(false)
                            });
                            ws.dialog_editor = Some(editor);
                            cx.notify();
                        });
                    })
                })
                .separator()
                .item({
                    let ws = workspace.clone();
                    PopupMenuItem::new("退出").on_click(move |_, _window, cx| {
                        ws.update(cx, |_ws, cx| {
                            cx.quit();
                        });
                    })
                })
            })
            .into_any_element()
    }

    fn render_students_menu(&self, _cx: &mut Context<Self>) -> AnyElement {
        let workspace = self.workspace.clone();

        Button::new("students-menu-btn")
            .label("学生")
            .ghost()
            .dropdown_menu(move |menu, _window, _cx| {
                menu                .item({
                    let ws = workspace.clone();
                    PopupMenuItem::new("刷新所有").on_click(move |_, _window, cx| {
                        ws.update(cx, |_ws, cx| {
                            // Trigger refresh for all students
                            cx.notify();
                        });
                    })
                })
                .item({
                    let ws = workspace.clone();
                    PopupMenuItem::new("清除所有").on_click(move |_, _window, cx| {
                        ws.update(cx, |ws, cx| {
                            ws.students.clear();
                            ws.active_index = 0;
                            ws.activity_bar.update(cx, |bar, _| {
                                bar.update_students(ws.students.clone(), ws.active_index);
                            });
                            cx.notify();
                        });
                    })
                })
                .separator()
                .item(PopupMenuItem::new("显示设备ID").on_click(|_, _window, _cx| {
                    // Show device IDs in a dialog
                }))
            })
            .into_any_element()
    }

    fn render_help_menu(&self, _cx: &mut Context<Self>) -> AnyElement {
        Button::new("help-menu-btn")
            .label("帮助")
            .ghost()
            .dropdown_menu(move |menu, _window, _cx| {
                menu.item(PopupMenuItem::new("快速入门").on_click(|_, window, cx| {
                    let muted_color = cx.theme().muted_foreground;
                    let text_color = cx.theme().foreground;
                    window.open_dialog(cx, move |dialog, _, _| {
                        dialog
                            .title("快速入门")
                            .max_h(px(500.))
                            .child(
                                v_flex()
                                    .gap_3()
                                    .child(
                                        div()
                                            .text_color(text_color)
                                            .text_size(px(14.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("欢迎使用 AlgoHelper"),
                                    )
                                    .child(
                                        div()
                                            .text_color(muted_color)
                                            .text_size(px(12.))
                                            .child("AlgoHelper 是一款实时课堂代码查看器，用于查看学生推送的代码。"),
                                    )
                                    .child(
                                        div()
                                            .text_color(text_color)
                                            .text_size(px(13.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .child("基本操作"),
                                    )
                                    .child(
                                        div()
                                            .text_color(muted_color)
                                            .text_size(px(12.))
                                            .child("• 添加学生：点击「文件」→「添加学生」"),
                                    )
                                    .child(
                                        div()
                                            .text_color(muted_color)
                                            .text_size(px(12.))
                                            .child("• 刷新学生：点击「学生」→「刷新所有」"),
                                    )
                                    .child(
                                        div()
                                            .text_color(muted_color)
                                            .text_size(px(12.))
                                            .child("• 关闭标签页：使用快捷键 Ctrl+W"),
                                    ),
                            )
                    });
                }))
                .separator()
                .item(PopupMenuItem::new("关于").on_click(|_, window, cx| {
                    let muted_color = cx.theme().muted_foreground;
                    let version = env!("CARGO_PKG_VERSION");
                    window.open_dialog(cx, move |dialog, _, _| {
                        dialog.title("关于").child(
                            v_flex()
                                .w_full()
                                .items_center()
                                .gap_4()
                                .child(
                                    DialogHeader::new()
                                        .child(DialogTitle::new().child("AlgoHelper"))
                                        .child(
                                            DialogDescription::new()
                                                .child(format!("版本 {}", version)),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_color(muted_color)
                                        .child("实时课堂代码查看器"),
                                )
                                .child(DialogFooter::new().child(
                                    Button::new("ok-btn").label("确定").on_click(
                                        |_, window, cx| {
                                            window.close_dialog(cx);
                                        },
                                    ),
                                )),
                        )
                    });
                }))
            })
            .into_any_element()
    }
}

impl Render for MenuBar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .gap_2()
            .child(self.render_file_menu(cx))
            .child(self.render_students_menu(cx))
            .child(self.render_help_menu(cx))
    }
}
