# AlgoHelper UI Restructuring Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Restructure algohelper to match algocode's UI architecture with a menu bar on the titlebar and a left sidebar.

**Architecture:** Direct port of algocode's MenuBar, ActivityBar, and Dock components, adapted for algohelper's student management context.

**Tech Stack:** Rust, gpui, gpui-component

---

## File Structure

### New Files
- `src/menu_bar.rs` - Menu bar with File, Students, Help menus
- `src/panels/mod.rs` - Panels module
- `src/panels/activity_bar.rs` - Sidebar with student list and settings

### Modified Files
- `src/workspace.rs` - Integrate menu bar and sidebar
- `src/main.rs` - Add module declarations

---

## Task 1: Create Menu Bar Module

**Files:**
- Create: `src/menu_bar.rs`

- [ ] **Step 1: Create menu_bar.rs with basic structure**

```rust
use gpui::InteractiveElement;
use gpui::*;
use gpui_component::{
    ActiveTheme, WindowExt,
    button::{Button, ButtonVariants},
    dialog::{DialogDescription, DialogFooter, DialogHeader, DialogTitle},
    h_flex,
    menu::{DropdownMenu, PopupMenuItem},
    v_flex,
};
use std::sync::Arc;

use crate::workspace::{Workspace, StudentStatus};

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
                    PopupMenuItem::new("退出").on_click(move |_, window, cx| {
                        ws.update(cx, |ws, cx| {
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
                menu.item({
                    let ws = workspace.clone();
                    PopupMenuItem::new("刷新所有").on_click(move |_, window, cx| {
                        ws.update(cx, |ws, cx| {
                            // Trigger refresh for all students
                            cx.notify();
                        });
                    })
                })
                .item({
                    let ws = workspace.clone();
                    PopupMenuItem::new("清除所有").on_click(move |_, window, cx| {
                        ws.update(cx, |ws, cx| {
                            ws.students.clear();
                            ws.active_index = 0;
                            cx.notify();
                        });
                    })
                })
                .separator()
                .item(PopupMenuItem::new("显示设备ID").on_click(|_, window, cx| {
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
```

- [ ] **Step 2: Verify menu bar compiles**

Run: `cargo check`
Expected: Success

- [ ] **Step 3: Commit**

```bash
git add src/menu_bar.rs
git commit -m "feat: add menu bar module"
```

---

## Task 2: Create Panels Module

**Files:**
- Create: `src/panels/mod.rs`
- Create: `src/panels/activity_bar.rs`

- [ ] **Step 1: Create panels/mod.rs**

```rust
pub mod activity_bar;
```

- [ ] **Step 2: Create panels/activity_bar.rs**

```rust
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_component::{ActiveTheme, Icon, IconName, tooltip::Tooltip, v_flex};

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
                icon: IconName::Users,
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
            .children(students.iter().enumerate().map(move |(i, student)| {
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
                            .child(&student.device_id[..4.min(student.device_id.len())]),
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
```

- [ ] **Step 3: Verify panels compile**

Run: `cargo check`
Expected: Success

- [ ] **Step 4: Commit**

```bash
git add src/panels/mod.rs src/panels/activity_bar.rs
git commit -m "feat: add panels module with activity bar"
```

---

## Task 3: Update Main Module

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Add panels module declaration**

```rust
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod api;
mod http_client;
mod menu_bar;
mod panels;
mod views;
mod workspace;

fn main() {
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info)
        .init();

    let app = gpui_platform::application().with_assets(gpui_component_assets::Assets);
    workspace::run(app);
}
```

- [ ] **Step 2: Verify main compiles**

Run: `cargo check`
Expected: Success

- [ ] **Step 3: Commit**

```bash
git add src/main.rs
git commit -m "feat: add module declarations for menu_bar and panels"
```

---

## Task 4: Update Workspace to Integrate Menu Bar and Sidebar

**Files:**
- Modify: `src/workspace.rs`

- [ ] **Step 1: Add menu_bar and activity_bar fields to Workspace struct**

```rust
use crate::menu_bar::MenuBar;
use crate::panels::activity_bar::{ActivityBar, ActivityBarEvent};

pub struct Workspace {
    pub students: Vec<StudentInfo>,
    pub active_index: usize,
    pub(super) show_dialog: bool,
    pub(super) dialog_editor: Option<Entity<InputState>>,
    menu_bar: AnyView,
    activity_bar: Entity<ActivityBar>,
}
```

- [ ] **Step 2: Update Workspace::new to initialize menu_bar and activity_bar**

```rust
pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
    // ... existing code ...

    let workspace_entity = cx.entity();
    let menu_bar = cx
        .new(|cx| MenuBar::new(workspace_entity.clone(), cx))
        .into();

    let activity_bar = cx.new(|cx| ActivityBar::new(cx));

    // Subscribe to activity bar events
    cx.subscribe_in(
        &activity_bar,
        window,
        move |this: &mut Workspace, _entity, event: &ActivityBarEvent, _window, cx: &mut Context<Workspace>| {
            match event {
                ActivityBarEvent::ItemSelected(item_id) => {
                    // Handle item selection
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
```

- [ ] **Step 3: Update Workspace::add_student to update activity_bar**

```rust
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
    
    // Update activity bar
    self.activity_bar.update(cx, |bar, _| {
        bar.update_students(self.students.clone(), self.active_index);
    });
    
    cx.notify();
}
```

- [ ] **Step 4: Update Workspace::remove_student to update activity_bar**

```rust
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
    
    // Update activity bar
    self.activity_bar.update(cx, |bar, _| {
        bar.update_students(self.students.clone(), self.active_index);
    });
    
    cx.notify();
}
```

- [ ] **Step 5: Update Workspace render to include menu_bar and activity_bar**

```rust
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
```

- [ ] **Step 6: Verify workspace compiles**

Run: `cargo check`
Expected: Success

- [ ] **Step 7: Commit**

```bash
git add src/workspace.rs
git commit -m "feat: integrate menu bar and activity bar into workspace"
```

---

## Task 5: Test and Polish

**Files:**
- No new files

- [ ] **Step 1: Run the application**

Run: `cargo run`
Expected: Application launches with menu bar and sidebar

- [ ] **Step 2: Test menu bar functionality**

- Click "文件" menu → "添加学生" should open dialog
- Click "学生" menu → "清除所有" should clear student list
- Click "帮助" menu → "关于" should show about dialog

- [ ] **Step 3: Test sidebar functionality**

- Sidebar should show student list
- Clicking a student should select it
- Status icons should update correctly

- [ ] **Step 4: Adjust styling if needed**

- Ensure consistent spacing with algocode
- Verify color scheme matches

- [ ] **Step 5: Final commit**

```bash
git add -A
git commit -m "feat: complete UI restructuring with menu bar and sidebar"
```

---

## Self-Review Checklist

- [ ] Spec coverage: All requirements implemented
- [ ] Placeholder scan: No TBD/TODO items
- [ ] Type consistency: All types match across files
- [ ] File paths: All paths correct
- [ ] Code completeness: All code blocks complete
