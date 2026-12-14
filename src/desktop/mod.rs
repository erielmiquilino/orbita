mod activation;
mod tray;

use crate::ui::{self, Action, Screen};
use eframe::egui::{self, Context, ViewportCommand};
use orbita_terminal::{
    catalog::Catalog,
    contracts::{CatalogWriter, DispatchError, Dispatcher, HostEvent, TerminalTarget},
    storage::{StorageError, Store},
    terminal::TerminalDispatcher,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    path::PathBuf,
    ptr,
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::Duration,
};
use tray::Tray;
use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::Dwm::{DWMWA_CLOAK, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute},
    UI::WindowsAndMessaging::{
        GetForegroundWindow, IsIconic, IsWindowVisible, MB_ICONERROR, MB_OK, MessageBoxW,
        SW_RESTORE, SetForegroundWindow, ShowWindow,
    },
};

const TITLE: &str = "Órbita";

pub fn run() -> Result<(), String> {
    let directory = data_directory()?;
    let store = match Store::open(&directory) {
        Ok(store) => store,
        Err(StorageError::AlreadyOpen) => return activation::show_existing(&directory),
        Err(error) => {
            return Err(format!(
                "Não foi possível abrir o catálogo em {}.\n\n{error}",
                directory.display()
            ));
        }
    };
    let catalog = store.load().map_err(|error| {
        format!(
            "Não foi possível ler {}.\n\n{error}",
            store.path().display()
        )
    })?;
    let show_at_start = std::env::args_os().skip(1).any(|arg| arg == "--mostrar");
    let logo = ui::theme::icon();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("orbita-terminal")
            .with_title(TITLE)
            .with_visible(show_at_start)
            .with_icon(logo.clone())
            .with_inner_size([800.0, 540.0])
            .with_min_inner_size([570.0, 400.0]),
        centered: true,
        persist_window: false,
        ..Default::default()
    };

    eframe::run_native(
        TITLE,
        options,
        Box::new(move |creation| {
            let hwnd = hwnd(creation).map_err(std::io::Error::other)?;
            if !show_at_start {
                set_dwm_flag(hwnd, DWMWA_CLOAK as u32, true).map_err(std::io::Error::other)?;
            }
            let _ = set_dwm_flag(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE as u32, true);
            ui::theme::configure(&creation.egui_ctx);
            #[cfg(feature = "desktop-qa")]
            if let Some(scale) = std::env::var("ORBITA_QA_ZOOM")
                .ok()
                .and_then(|value| value.parse::<f32>().ok())
                .filter(|scale| (1.0..=1.5).contains(scale))
            {
                creation.egui_ctx.set_zoom_factor(scale);
            }

            let (sender, events) = mpsc::channel();
            let emitter = Emitter {
                sender,
                context: creation.egui_ctx.clone(),
            };
            let logo_texture = ui::load_logo(&creation.egui_ctx, &logo);
            let tray = Tray::new(logo, emitter.clone()).map_err(std::io::Error::other)?;
            let activation = activation::Activation::install(hwnd, &directory, emitter.clone())
                .map_err(std::io::Error::other)?;
            Ok(Box::new(Desktop {
                hwnd,
                logo: logo_texture,
                tray,
                _activation: activation,
                screen: Screen::new(catalog),
                writer: Arc::new(store),
                dispatcher: Arc::new(terminal_dispatcher()),
                emitter,
                events,
                startup: if show_at_start {
                    Startup::Ready
                } else {
                    Startup::FirstFrame
                },
                show_after_startup: false,
                quit_after_save: false,
                quitting: false,
            }))
        }),
    )
    .map_err(|error| format!("Não foi possível iniciar o Órbita.\n\n{error}"))
}

fn terminal_dispatcher() -> TerminalDispatcher {
    #[cfg(feature = "desktop-qa")]
    if let Some(path) = std::env::var_os("ORBITA_QA_WT_EXE") {
        return TerminalDispatcher::with_terminal_executable(
            TerminalTarget::Recent,
            PathBuf::from(path),
        );
    }
    TerminalDispatcher::new(TerminalTarget::Recent)
}

fn data_directory() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("ORBITA_DATA_DIR").filter(|path| !path.is_empty()) {
        return Ok(PathBuf::from(path));
    }
    std::env::var_os("LOCALAPPDATA")
        .filter(|path| !path.is_empty())
        .map(|root| PathBuf::from(root).join("Orbita"))
        .ok_or_else(|| {
            "O Windows não informou a pasta de dados locais do usuário (LOCALAPPDATA).".into()
        })
}

pub fn show_error(message: &str) {
    let message: Vec<u16> = message.encode_utf16().chain([0]).collect();
    let title: Vec<u16> = TITLE.encode_utf16().chain([0]).collect();
    unsafe {
        MessageBoxW(
            ptr::null_mut(),
            message.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        )
    };
}

fn hwnd(creation: &eframe::CreationContext<'_>) -> Result<HWND, String> {
    let window = creation
        .window_handle()
        .map_err(|error| format!("A janela nativa não está disponível. {error}"))?;
    if let RawWindowHandle::Win32(handle) = window.as_raw() {
        Ok(handle.hwnd.get() as HWND)
    } else {
        Err("A janela do Windows não está disponível.".into())
    }
}

fn set_dwm_flag(hwnd: HWND, attribute: u32, enabled: bool) -> Result<(), String> {
    let value = i32::from(enabled);
    let result = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            attribute,
            ptr::from_ref(&value).cast(),
            size_of::<i32>() as u32,
        )
    };
    if result < 0 {
        Err(format!(
            "O Windows não permitiu ajustar a visibilidade da janela (HRESULT {result:#X})."
        ))
    } else {
        Ok(())
    }
}

#[derive(Clone)]
struct Emitter {
    sender: Sender<Event>,
    context: Context,
}

impl Emitter {
    fn emit(&self, event: Event) {
        if self.sender.send(event).is_ok() {
            self.context.request_repaint();
        }
    }
}

enum Event {
    Host(HostEvent),
    Saved(Result<Catalog, String>),
    Executed(u64, Result<(), DispatchError>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Startup {
    FirstFrame,
    AwaitHidden,
    Ready,
}

struct Desktop {
    hwnd: HWND,
    logo: egui::TextureHandle,
    tray: Tray,
    _activation: activation::Activation,
    screen: Screen,
    writer: Arc<dyn CatalogWriter>,
    dispatcher: Arc<dyn Dispatcher>,
    emitter: Emitter,
    events: Receiver<Event>,
    startup: Startup,
    show_after_startup: bool,
    quit_after_save: bool,
    quitting: bool,
}

impl Desktop {
    fn startup(&mut self, ctx: &Context) {
        match self.startup {
            Startup::FirstFrame => {
                // eframe sets its root HWND visible once after the first paint.
                // Keep it cloaked while settling the native visibility.
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                ctx.request_repaint();
                self.startup = Startup::AwaitHidden;
            }
            Startup::AwaitHidden if unsafe { IsWindowVisible(self.hwnd) } != 0 => {
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                ctx.request_repaint_after(Duration::from_millis(16));
            }
            Startup::AwaitHidden => {
                if let Err(error) = set_dwm_flag(self.hwnd, DWMWA_CLOAK as u32, false) {
                    show_error(&error);
                    self.close(ctx);
                    return;
                }
                self.startup = Startup::Ready;
                if std::mem::take(&mut self.show_after_startup) {
                    self.show(ctx);
                }
            }
            Startup::Ready => {}
        }
    }

    fn show(&mut self, ctx: &Context) {
        if self.startup != Startup::Ready {
            self.show_after_startup = true;
            return;
        }
        unsafe {
            if IsIconic(self.hwnd) != 0 {
                ShowWindow(self.hwnd, SW_RESTORE);
            }
        }
        self.screen.focus_on_open();
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        // Showing a previously visible window just changes its stacking order.
        // Winit sends the same foreground request after making a hidden one visible.
        unsafe { SetForegroundWindow(self.hwnd) };
    }

    fn hide(&mut self, ctx: &Context) {
        self.show_after_startup = false;
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
    }

    fn close(&mut self, ctx: &Context) {
        self.quitting = true;
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    fn host_event(&mut self, ctx: &Context, event: HostEvent) {
        match event {
            HostEvent::Show => self.show(ctx),
            HostEvent::Hide => self.hide(ctx),
            HostEvent::Toggle => {
                let active = self.startup == Startup::Ready
                    && unsafe {
                        IsWindowVisible(self.hwnd) != 0
                            && GetForegroundWindow() == self.hwnd
                            && IsIconic(self.hwnd) == 0
                    };
                if active {
                    self.hide(ctx);
                } else {
                    self.show(ctx);
                }
            }
            HostEvent::Quit => {
                if self.screen.is_saving() {
                    self.quit_after_save = true;
                } else {
                    self.close(ctx);
                }
            }
        }
    }

    fn handle_action(&mut self, ctx: &Context, action: Action) {
        let emitter = self.emitter.clone();
        match action {
            Action::Hide => self.hide(ctx),
            Action::Save(request) => {
                let writer = self.writer.clone();
                if let Err(error) =
                    thread::Builder::new()
                        .name("orbita-save".into())
                        .spawn(move || {
                            emitter.emit(Event::Saved(writer.write(request)));
                        })
                {
                    self.screen
                        .saved(Err(format!("Não foi possível iniciar a gravação. {error}")));
                    ctx.request_repaint();
                }
            }
            Action::Execute(request) => {
                let dispatcher = self.dispatcher.clone();
                let id = request.id;
                if let Err(error) =
                    thread::Builder::new()
                        .name("orbita-terminal".into())
                        .spawn(move || {
                            emitter.emit(Event::Executed(id, dispatcher.dispatch(&request)));
                        })
                {
                    self.screen.executed(
                        id,
                        Err(DispatchError::Failed(format!(
                            "Não foi possível iniciar a execução. {error}"
                        ))),
                    );
                    self.hide(ctx);
                }
            }
        }
    }
}

impl eframe::App for Desktop {
    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if self.quitting {
            return;
        }
        self.startup(ctx);

        if ctx.input(|input| input.viewport().close_requested()) && !self.quitting {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.hide(ctx);
        }
        while !self.quitting {
            let Ok(event) = self.events.try_recv() else {
                break;
            };
            match event {
                Event::Host(event) => self.host_event(ctx, event),
                Event::Executed(id, result) => {
                    self.screen.executed(id, result);
                    self.hide(ctx);
                }
                Event::Saved(result) => {
                    let saved = self.screen.saved(result);
                    if std::mem::take(&mut self.quit_after_save) {
                        if saved {
                            self.close(ctx);
                        } else {
                            self.show(ctx);
                        }
                    }
                }
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        if let Some(action) = self
            .screen
            .show(ui, &self.logo, self.tray.hotkey_available())
        {
            let ctx = ui.ctx().clone();
            self.handle_action(&ctx, action);
        }
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        ui::full_background()
    }
}
