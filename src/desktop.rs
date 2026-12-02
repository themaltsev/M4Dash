//! Windows WebView2 application shell for the Nuxt frontend.

use anyhow::{Context, Result};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, TrayIcon, TrayIconAttributes, TrayIconEvent,
};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
    window::{Window, WindowId},
};
use wry::{WebView, WebViewBuilder};

const SHOW_ID: &str = "m4dash.show";
const QUIT_ID: &str = "m4dash.quit";

enum UserEvent {
    Tray(TrayIconEvent),
    Menu(MenuEvent),
}

struct DesktopApp {
    address: String,
    visible_at_start: bool,
    window: Option<Window>,
    webview: Option<WebView>,
    _tray: Option<TrayIcon>,
    show_id: tray_icon::menu::MenuId,
    quit_id: tray_icon::menu::MenuId,
}

impl ApplicationHandler<UserEvent> for DesktopApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("M4Dash")
            .with_inner_size(LogicalSize::new(1180.0, 800.0))
            .with_min_inner_size(LogicalSize::new(760.0, 560.0))
            .with_visible(self.visible_at_start);
        let window = match event_loop.create_window(attrs) {
            Ok(window) => window,
            Err(error) => {
                tracing::error!("Cannot create M4Dash window: {error}");
                event_loop.exit();
                return;
            }
        };
        let url = format!("http://{}/", self.address);
        let webview = match WebViewBuilder::new()
            .with_url(&url)
            .with_navigation_handler(|url| url.starts_with("http://127.0.0.1:17856/"))
            .build(&window)
        {
            Ok(webview) => webview,
            Err(error) => {
                tracing::error!("Cannot initialize Windows WebView2: {error}");
                event_loop.exit();
                return;
            }
        };
        self.window = Some(window);
        self.webview = Some(webview);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Menu(event) if event.id() == &self.show_id => self.show_window(),
            UserEvent::Menu(event) if event.id() == &self.quit_id => event_loop.exit(),
            UserEvent::Tray(TrayIconEvent::DoubleClick { .. }) => self.show_window(),
            UserEvent::Tray(_) | UserEvent::Menu(_) => {}
        }
    }

    fn window_event(&mut self, _event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if let WindowEvent::CloseRequested = event {
            if let Some(window) = &self.window {
                window.set_visible(false);
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if crate::updater::update_ready() {
            event_loop.exit();
            return;
        }
        match crate::taskbar::take_taskbar_action() {
            1 => self.show_window(),
            2 => event_loop.exit(),
            _ => {}
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            std::time::Instant::now() + std::time::Duration::from_millis(200),
        ));
    }
}

impl DesktopApp {
    fn show_window(&self) {
        if let Some(window) = &self.window {
            window.set_visible(true);
            window.focus_window();
        }
    }
}

pub fn run(
    address: std::net::SocketAddr,
    background: bool,
    shutdown: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> Result<()> {
    let event_loop = EventLoop::<UserEvent>::with_user_event()
        .build()
        .context("create Windows event loop")?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let proxy = event_loop.create_proxy();

    let show_id = tray_icon::menu::MenuId::new(SHOW_ID);
    let quit_id = tray_icon::menu::MenuId::new(QUIT_ID);
    let tray = install_tray(&proxy)?;
    let mut app = DesktopApp {
        address: address.to_string(),
        visible_at_start: !background,
        window: None,
        webview: None,
        _tray: Some(tray),
        show_id,
        quit_id,
    };
    let result = event_loop
        .run_app(&mut app)
        .context("run Windows WebView event loop");
    app._tray.take();
    use std::sync::atomic::Ordering;
    shutdown.store(true, Ordering::SeqCst);
    result
}

fn install_tray(proxy: &EventLoopProxy<UserEvent>) -> Result<TrayIcon> {
    let show = MenuItem::with_id(SHOW_ID, "Открыть M4Dash", true, None);
    let quit = MenuItem::with_id(QUIT_ID, "Выход", true, None);
    let menu = Menu::new();
    menu.append_items(&[&show, &PredefinedMenuItem::separator(), &quit])
        .context("create tray menu")?;

    let icon = Icon::from_rgba(
        include_bytes!("../assets/icons/app-64.rgba").to_vec(),
        64,
        64,
    )
    .context("load tray icon")?;
    let tray = TrayIcon::new(TrayIconAttributes {
        tooltip: Some("M4Dash — мониторинг системы".into()),
        menu: Some(Box::new(menu)),
        icon: Some(icon),
        ..Default::default()
    })
    .context("create system tray icon")?;

    let tray_proxy = proxy.clone();
    TrayIconEvent::set_event_handler(Some(move |event| {
        let _ = tray_proxy.send_event(UserEvent::Tray(event));
    }));
    let menu_proxy = proxy.clone();
    MenuEvent::set_event_handler(Some(move |event| {
        let _ = menu_proxy.send_event(UserEvent::Menu(event));
    }));
    Ok(tray)
}
