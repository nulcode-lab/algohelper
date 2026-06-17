use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_component::{ActiveTheme, IconName, tooltip::Tooltip, v_flex};

use crate::workspace::{StudentInfo, StudentStatus};

pub enum ActivityBarEvent {
    ItemSelected(&'static str),
    StudentSelected(usize),
}

impl EventEmitter<ActivityBarEvent> for ActivityBar {}

pub struct ActivityBarItem {
    pub id: &'static str,
    pub icon: IconName,
    pub hint: &'static str,
}

pub struct ActivityBar {
    pub active_item: Option<&'static str>,
    pub students: Vec<StudentInfo>,
    pub active_student_index: usize,
    items: Vec<ActivityBarItem>,
    bottom_items: Vec<ActivityBarItem>,
}

impl ActivityBar {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        let items = vec![
            ActivityBarItem {
                id: "students",
                icon: IconName::User,
                hint: "Students",
            },
        ];
        let bottom_items = vec![ActivityBarItem {
            id: "settings",
            icon: IconName::Settings,
            hint: "Settings",
        }];

        Self {
            active_item: Some("students"),
            students: Vec::new(),
            active_student_index: 0,
            items,
            bottom_items,
        }
    }

    pub fn update_students(&mut self, students: Vec<StudentInfo>, active_index: usize) {
        self.students = students;
        self.active_student_index = active_index;
    }

    fn render_item(&self, item: &ActivityBarItem, cx: &Context<Self>) -> impl IntoElement {
        let is_active = self.active_item == Some(item.id);
        let item_id = item.id;
        let hint = item.hint.to_string();

        div()
            .id(item.id)
            .relative()
            .w_10()
            .h_10()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_color(if is_active {
                cx.theme().colors.foreground
            } else {
                cx.theme().colors.muted_foreground
            })
            .hover(|s: StyleRefinement| s.bg(cx.theme().secondary_hover))
            .tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
            .child(div().size_5().child(item.icon.clone()))
            .when(is_active, |this| {
                this.child(
                    div()
                        .absolute()
                        .left_0()
                        .top_1()
                        .bottom_1()
                        .w(px(2.0))
                        .bg(cx.theme().colors.accent),
                )
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _window, cx| {
                    this.active_item = Some(item_id);
                    cx.emit(ActivityBarEvent::ItemSelected(item_id));
                    cx.notify();
                }),
            )
    }

    fn render_student_list(&self, cx: &Context<Self>) -> impl IntoElement {
        let students = self.students.clone();
        let active_index = self.active_student_index;

        v_flex()
            .w_full()
            .gap_1()
            .children(students.into_iter().enumerate().map(move |(i, student)| {
                let is_active = i == active_index;
                let status_icon = match student.status {
                    StudentStatus::Waiting => "○",
                    StudentStatus::Connected => "✓",
                    StudentStatus::Error => "✗",
                };
                let status_color = match student.status {
                    StudentStatus::Waiting => cx.theme().muted_foreground,
                    StudentStatus::Connected => cx.theme().foreground,
                    StudentStatus::Error => cx.theme().danger_foreground,
                };

                div()
                    .id(format!("student-{}", i))
                    .w_full()
                    .h(px(32.))
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .rounded(px(4.))
                    .when(is_active, |el| {
                        el.bg(cx.theme().secondary_hover)
                    })
                    .hover(|s: StyleRefinement| s.bg(cx.theme().secondary_hover))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _window, cx| {
                            this.active_student_index = i;
                            cx.emit(ActivityBarEvent::StudentSelected(i));
                            cx.notify();
                        }),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(status_color)
                            .child(status_icon),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().foreground)
                            .child(student.device_id[..4.min(student.device_id.len())].to_string()),
                    )
            }))
    }
}

impl Render for ActivityBar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_12()
            .h_full()
            .bg(cx.theme().colors.background)
            .border_r_1()
            .border_color(cx.theme().colors.border)
            .py_2()
            .items_center()
            .gap_2()
            .children(self.items.iter().map(|item| self.render_item(item, cx)))
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .overflow_hidden()
                    .px_1()
                    .child(self.render_student_list(cx)),
            )
            .children(
                self.bottom_items
                    .iter()
                    .map(|item| self.render_item(item, cx)),
            )
    }
}
