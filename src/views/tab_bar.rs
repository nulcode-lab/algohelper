use std::rc::Rc;
use gpui::*;
use gpui::prelude::FluentBuilder;
use gpui_component::{ActiveTheme, Icon, IconName, Sizable, h_flex};

use crate::workspace::{StudentInfo, StudentStatus};

pub fn tab_bar(
    students: &[StudentInfo],
    active_index: usize,
    on_tab_click: impl Fn(usize, &mut Window, &mut App) + 'static,
    on_close_click: impl Fn(usize, &mut Window, &mut App) + 'static,
    on_add_click: impl Fn(&mut Window, &mut App) + 'static,
    cx: &mut App,
) -> impl IntoElement {
    let on_tab_click = Rc::new(on_tab_click);
    let on_close_click = Rc::new(on_close_click);
    let on_add_click = Rc::new(on_add_click);
    let active_index_local = active_index;

    let bg = cx.theme().background;
    let border = cx.theme().border;
    let primary = cx.theme().primary;
    let primary_fg = cx.theme().primary_foreground;
    let fg = cx.theme().foreground;
    let secondary_hover = cx.theme().secondary_hover;

    h_flex()
        .w_full()
        .h(px(32.))
        .bg(bg)
        .border_b_1()
        .border_color(border)
        .children(
            students.iter().enumerate().map({
                let on_tab_click = on_tab_click.clone();
                let on_close_click = on_close_click.clone();
                move |(i, student)| {
                    let is_active = i == active_index_local;
                    let on_tab = on_tab_click.clone();
                    let on_close = on_close_click.clone();

                    h_flex()
                        .px_2()
                        .h_full()
                        .items_center()
                        .gap_1()
                        .cursor_pointer()
                        .when(is_active, |el| {
                            el.bg(primary).text_color(primary_fg)
                        })
                        .when(!is_active, |el| {
                            el.text_color(fg)
                        })
                        .child(
                            div()
                                .text_xs()
                                .child(match student.status {
                                    StudentStatus::Waiting => "○",
                                    StudentStatus::Connected => "✓",
                                    StudentStatus::Error => "✗",
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .child(format!("{}", &student.device_id[..4.min(student.device_id.len())])),
                        )
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            (on_tab)(i, window, cx);
                        })
                        .child(
                            div()
                                .child("×")
                                .text_xs()
                                .ml_1()
                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    cx.stop_propagation();
                                    (on_close)(i, window, cx);
                                }),
                        )
                }
            }),
        )
        .child(div().flex_1())
        .child(
            div()
                .px_2()
                .h_full()
                .items_center()
                .cursor_pointer()
                .hover(move |el| el.bg(secondary_hover))
                .child(Icon::new(IconName::Plus).small())
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    (on_add_click)(window, cx);
                }),
        )
}
