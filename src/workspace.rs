use gpui::*;
use gpui::actions;
use gpui::prelude::FluentBuilder;
use gpui_component::{
    ActiveTheme, Root, TitleBar,
    highlighter::{LanguageConfig, LanguageRegistry},
    input::InputState,
    theme::{Theme, ThemeMode},
    h_flex, v_flex,
};
use crate::api::code_fetch;
use crate::menu_bar::MenuBar;
use crate::panels::activity_bar::{ActivityBar, ActivityBarEvent};
use crate::views::{tab_bar, student_tab};

actions!(app_actions, [CloseTab, Quit]);

#[derive(Clone)]
pub struct StudentInfo {
    pub device_id: String,
    pub code: String,
    pub file_name: Option<String>,
    pub last_update: String,
    pub status: StudentStatus,
    pub editor: Entity<InputState>,
}

#[derive(Clone, PartialEq)]
pub enum StudentStatus {
    Waiting,
    Connected,
    Error,
}

pub struct Workspace {
    pub students: Vec<StudentInfo>,
    pub active_index: usize,
    pub(super) show_dialog: bool,
    pub(super) dialog_editor: Option<Entity<InputState>>,
    menu_bar: AnyView,
    pub(super) activity_bar: Entity<ActivityBar>,
}

impl Workspace {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut config = LanguageConfig::new(
            "cpp",
            tree_sitter_cpp::LANGUAGE.into(),
            vec![],
            include_str!("../assets/cpp_highlights.scm"),
            "",
            "",
        );
        config = config.with_brackets(
            "(\"(\" @open \")\" @close)\n(\"[\" @open \"]\" @close)\n(\"{\" @open \"}\" @close)\n(\"<\" @open \">\" @close)\n(\"\\\"\" @open \"\\\"\" @close)\n(\"'\" @open \"'\" @close)\n",
        );
        LanguageRegistry::singleton().register("cpp", &config);

        gpui_component::init(cx);
        Theme::change(ThemeMode::Dark, None, cx);

        let workspace_entity = cx.entity();
        let menu_bar = cx
            .new(|cx| MenuBar::new(workspace_entity.clone(), cx))
            .into();

        let activity_bar = cx.new(|cx| ActivityBar::new(cx));

        cx.subscribe_in(
            &activity_bar,
            window,
            move |this: &mut Workspace, _entity, event: &ActivityBarEvent, _window, cx: &mut Context<Workspace>| {
                match event {
                    ActivityBarEvent::ItemSelected(_item_id) => {
                        cx.notify();
                    }
                    ActivityBarEvent::StudentSelected(index) => {
                        this.active_index = *index;
                        cx.notify();
                    }
                }
            },
        )
        .detach();

        Self {
            students: Vec::new(),
            active_index: 0,
            show_dialog: false,
            dialog_editor: None,
            menu_bar,
            activity_bar,
        }
    }

    pub fn add_student(&mut self, device_id: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.students.iter().any(|s| s.device_id == device_id) {
            return;
        }
        let editor = cx.new(|cx| {
            InputState::new(window, cx)
                .code_editor("cpp".to_string())
                .line_number(true)
                .soft_wrap(false)
                .placeholder("等待学生推送代码...")
        });
        self.students.push(StudentInfo {
            device_id,
            code: String::new(),
            file_name: None,
            last_update: String::new(),
            status: StudentStatus::Waiting,
            editor,
        });
        self.active_index = self.students.len() - 1;

        self.activity_bar.update(cx, |bar, _| {
            bar.update_students(self.students.clone(), self.active_index);
        });

        cx.notify();
    }

    pub fn remove_student(&mut self, index: usize, cx: &mut Context<Self>) {
        if index >= self.students.len() {
            return;
        }
        self.students.remove(index);
        if !self.students.is_empty() {
            self.active_index = self.active_index.min(self.students.len() - 1);
        } else {
            self.active_index = 0;
        }

        self.activity_bar.update(cx, |bar, _| {
            bar.update_students(self.students.clone(), self.active_index);
        });

        cx.notify();
    }

    pub fn start_polling(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                smol::Timer::after(std::time::Duration::from_secs(2)).await;
                let read = this.read_with(cx, |this, _| {
                    if this.students.is_empty() {
                        return None;
                    }
                    let idx = this.active_index;
                    if idx >= this.students.len() {
                        return None;
                    }
                    Some((idx, this.students[idx].device_id.clone()))
                });
                if let Ok(Some((idx, device_id))) = read {
                    let device_id_clone = device_id.clone();
                    let data =
                        smol::unblock(move || code_fetch::fetch_code(&device_id_clone)).await;
                    let _ = this.update(cx, |this, cx| {
                        if idx < this.students.len()
                            && this.students[idx].device_id == device_id
                        {
                            if let Some(data) = data {
                                this.students[idx].code = data.code.clone();
                                this.students[idx].file_name = data.file_name;
                                if let Some(dt) =
                                    chrono::DateTime::from_timestamp(data.timestamp, 0)
                                {
                                    this.students[idx].last_update =
                                        dt.format("%H:%M:%S").to_string();
                                }
                                this.students[idx].status = StudentStatus::Connected;
                            } else {
                                this.students[idx].status = StudentStatus::Error;
                            }
                            cx.notify();
                        }
                    });
                }
            }
        })
        .detach();
    }

    pub fn sync_current_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(student) = self.students.get_mut(self.active_index) {
            let current = student.editor.read(cx).text().to_string();
            if current != student.code {
                student.editor.update(cx, |state, cx| {
                    state.set_value(&student.code, window, cx);
                });
            }
        }
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_current_editor(window, cx);

        let this = cx.entity();

        div()
            .id("algohelper-workspace")
            .size_full()
            .relative()
            .child(
                v_flex()
                    .size_full()
                    .child(
                        TitleBar::new().child(
                            h_flex()
                                .w_full()
                                .child(
                                    div()
                                        .text_color(cx.theme().foreground)
                                        .child("AlgoHelper"),
                                )
                                .child(self.menu_bar.clone())
                                .child(div().flex_1()),
                        ),
                    )
                    .child(
                        h_flex()
                            .flex_1()
                            .w_full()
                            .overflow_hidden()
                            .child(self.activity_bar.clone())
                            .child(
                                v_flex()
                                    .flex_1()
                                    .size_full()
                                    .overflow_hidden()
                                    .child({
                                        if !self.students.is_empty() {
                                            tab_bar::tab_bar(
                                                &self.students,
                                                self.active_index,
                                                {
                                                    let this = this.clone();
                                                    move |i, _window, cx| {
                                                        this.update(cx, |this, cx| {
                                                            this.active_index = i;
                                                            this.activity_bar.update(cx, |bar, _| {
                                                                bar.update_students(this.students.clone(), this.active_index);
                                                            });
                                                            cx.notify();
                                                        });
                                                    }
                                                },
                                                {
                                                    let this = this.clone();
                                                    move |i, _window, cx| {
                                                        this.update(cx, |this, cx| {
                                                            this.remove_student(i, cx);
                                                        });
                                                    }
                                                },
                                                {
                                                    let this = this.clone();
                                                    move |window, cx| {
                                                        this.update(cx, |this, cx| {
                                                            this.show_dialog = true;
                                                            let editor = cx.new(|cx| {
                                                                InputState::new(window, cx)
                                                                    .placeholder("输入6位设备ID")
                                                                    .line_number(false)
                                                            });
                                                            this.dialog_editor = Some(editor);
                                                            cx.notify();
                                                        });
                                                    }
                                                },
                                                cx,
                                            )
                                            .into_any_element()
                                        } else {
                                            div().into_any_element()
                                        }
                                    })
                                    .child(if self.students.is_empty() {
                                        div()
                                            .id("empty-state")
                                            .size_full()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .justify_center()
                                            .bg(cx.theme().background)
                                            .child(
                                                div()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child("点击 + 添加学生设备ID"),
                                            )
                                            .into_any_element()
                                    } else if self.active_index < self.students.len() {
                                        student_tab::student_tab(&self.students[self.active_index], cx)
                                            .into_any_element()
                                    } else {
                                        div().into_any_element()
                                    }),
                            ),
                    ),
            )
            .when(self.show_dialog, |this| {
                this.child(
                    crate::views::add_dialog::add_dialog_overlay(
                        cx.entity(), window, cx,
                    )
                )
            })
            .on_action(cx.listener(|this: &mut Workspace, _: &CloseTab, _window, cx| {
                if this.show_dialog {
                    this.show_dialog = false;
                    cx.notify();
                } else if !this.students.is_empty() {
                    this.remove_student(this.active_index, cx);
                }
            }))
            .on_action(cx.listener(|_: &mut Workspace, _: &Quit, _window, cx| {
                cx.quit();
            }))
    }
}

pub fn run(mut app: Application) {
    app = app.with_http_client(std::sync::Arc::new(
        crate::http_client::SimpleHttpClient::new(),
    ));
    app.run(|cx| {
        cx.bind_keys(vec![
            KeyBinding::new("ctrl-w", CloseTab, None),
            KeyBinding::new("ctrl-q", Quit, None),
        ]);

        cx.spawn(async move |cx| {
            let window_options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("AlgoHelper")),
                    appears_transparent: false,
                    ..Default::default()
                }),
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    Point::new(px(100.), px(100.)),
                    Size::new(px(900.), px(700.)),
                ))),
                ..Default::default()
            };

            cx.open_window(window_options, |window, cx| {
                let workspace = cx.new(|cx| Workspace::new(window, cx));
                workspace.update(cx, |ws, cx| {
                    ws.start_polling(window, cx);
                });
                cx.new(|cx| Root::new(workspace, window, cx))
            })
            .unwrap_or_else(|e| {
                log::error!("Failed to open window: {}", e);
                std::process::exit(1);
            })
        })
        .detach();
    });
}
