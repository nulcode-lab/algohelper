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
