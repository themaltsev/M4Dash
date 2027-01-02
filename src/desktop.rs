//! Windows WebView2 application shell for the Nuxt frontend.

use anyhow::{Context, Result};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, TrayIcon, TrayIconAttributes, TrayIconEvent,
};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
    window::{Window, WindowId},
};
use wry::{WebView, WebViewBuilder, WebViewBuilderExtWindows};

const SHOW_ID: &str = "m4dash.show";
const QUIT_ID: &str = "m4dash.quit";

enum UserEvent {
    Tray(TrayIconEvent),
    Menu(MenuEvent),
    Theme(bool),
}

struct DesktopApp {
    address: String,
    visible_at_start: bool,
    proxy: EventLoopProxy<UserEvent>,
    window: Option<Window>,
    webview: Option<WebView>,
    _tray: Option<TrayIcon>,
    show_id: tray_icon::menu::MenuId,
    quit_id: tray_icon::menu::MenuId,
    show_gui_event: windows::Win32::Foundation::HANDLE,
}

impl ApplicationHandler<UserEvent> for DesktopApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let window_icon = winit::window::Icon::from_rgba(
            include_bytes!("../assets/icons/app-64.rgba").to_vec(),
            64,
            64,
        )
        .ok();
        let attrs = Window::default_attributes()
            .with_title("M4Dash")
            .with_window_icon(window_icon)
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
        // Start with a neutral system-theme caption while the web app resolves
        // its saved light/dark mode. The title bar never follows the accent.
        if let Err(error) =
            set_windows_titlebar_theme(&window, crate::config::system_prefers_dark_theme())
        {
            tracing::warn!("Cannot initialize native title bar theme: {error:#}");
        }
        // Give each app release a distinct document URL so WebView2 cannot
        // reuse a cached HTML shell that points at the previous frontend bundle.
        let url = format!(
            "http://{}/?m4dash-version={}",
            self.address,
            env!("CARGO_PKG_VERSION")
        );
        let theme_proxy = self.proxy.clone();
        let webview = match WebViewBuilder::new()
            .with_url(&url)
            .with_default_context_menus(false)
            .with_navigation_handler(|url| url.starts_with("http://127.0.0.1:17856/"))
            .with_ipc_handler(move |request| match request.body().as_str() {
                "theme:dark" => {
                    let _ = theme_proxy.send_event(UserEvent::Theme(true));
                }
                "theme:light" => {
                    let _ = theme_proxy.send_event(UserEvent::Theme(false));
                }
                _ => {}
            })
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
            UserEvent::Theme(dark) => {
                if let Some(window) = &self.window {
                    if let Err(error) = set_windows_titlebar_theme(window, dark) {
                        tracing::warn!("Cannot update native title bar theme: {error:#}");
                    }
                }
            }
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
        use windows::Win32::{
            Foundation::WAIT_EVENT,
            System::Threading::{ResetEvent, WaitForSingleObject},
        };
        const WAIT_OBJECT_0: u32 = 0;
        if unsafe { WaitForSingleObject(self.show_gui_event, 0) } == WAIT_EVENT(WAIT_OBJECT_0) {
            unsafe {
                let _ = ResetEvent(self.show_gui_event);
            }
            self.show_window();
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

fn set_windows_titlebar_theme(window: &Window, dark: bool) -> Result<()> {
    use windows::Win32::{
        Foundation::{COLORREF, HWND},
        Graphics::Dwm::{
            DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
        },
    };

    let handle = window.window_handle().context("get native window handle")?;
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        anyhow::bail!("M4Dash window does not have a Win32 handle");
    };
    let hwnd = HWND(handle.hwnd.get() as *mut std::ffi::c_void);
    // Keep the native caption strictly neutral; the UI accent is not used here.
    let (caption_rgb, text_rgb) = if dark {
        ([16, 16, 20], [244, 244, 245])
    } else {
        ([255, 255, 255], [24, 24, 28])
    };
    let to_colorref =
        |rgb: [u8; 3]| COLORREF(rgb[0] as u32 | ((rgb[1] as u32) << 8) | ((rgb[2] as u32) << 16));
    let dark_mode = i32::from(dark);
    let caption = to_colorref(caption_rgb);
    let text = to_colorref(text_rgb);
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark_mode as *const i32).cast(),
            std::mem::size_of::<i32>() as u32,
        )
        .context("set native title bar theme")?;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            (&caption as *const COLORREF).cast(),
            std::mem::size_of::<COLORREF>() as u32,
        )
        .context("set native title bar color")?;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_TEXT_COLOR,
            (&text as *const COLORREF).cast(),
            std::mem::size_of::<COLORREF>() as u32,
        )
        .context("set native title bar text color")?;
    }
    Ok(())
}

impl DesktopApp {
    fn show_window(&self) {
        if let Some(window) = &self.window {
            // A hidden window may also be minimized. Winit's set_visible(true)
            // does not restore a minimized Win32 window.
            window.set_visible(true);
            if let Ok(handle) = window.window_handle() {
                if let RawWindowHandle::Win32(handle) = handle.as_raw() {
                    use windows::Win32::{
                        Foundation::HWND,
                        UI::WindowsAndMessaging::{IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW},
                    };
                    let hwnd = HWND(handle.hwnd.get() as *mut std::ffi::c_void);
                    unsafe {
                        if IsIconic(hwnd).as_bool() {
                            let _ = ShowWindow(hwnd, SW_RESTORE);
                        } else {
                            let _ = ShowWindow(hwnd, SW_SHOW);
                        }
                        let _ = SetForegroundWindow(hwnd);
                    }
                }
            }
            window.focus_window();
        }
    }
}

pub fn run(
    address: std::net::SocketAddr,
    background: bool,
    shutdown: std::sync::Arc<std::sync::atomic::AtomicBool>,
    show_gui_event: windows::Win32::Foundation::HANDLE,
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
        proxy: proxy.clone(),
        window: None,
        webview: None,
        _tray: Some(tray),
        show_id,
        quit_id,
        show_gui_event,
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
