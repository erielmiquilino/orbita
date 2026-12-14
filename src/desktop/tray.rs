use super::{Emitter, Event};
use eframe::egui::IconData;
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{Code, HotKey, Modifiers},
};
use orbita_terminal::contracts::HostEvent;
use std::sync::Arc;
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};

pub struct Tray {
    hotkey: Option<GlobalHotKeyManager>,
    _icon: TrayIcon,
}

impl Tray {
    pub fn new(logo: IconData, emitter: Emitter) -> Result<Self, String> {
        let menu = Menu::new();
        let open = MenuItem::with_id("orbita-open", "Abrir Órbita", true, None);
        let quit = MenuItem::with_id("orbita-quit", "Sair do Órbita", true, None);
        menu.append_items(&[&open, &PredefinedMenuItem::separator(), &quit])
            .map_err(|error| format!("Não foi possível criar o menu da bandeja. {error}"))?;
        let icon = Icon::from_rgba(logo.rgba, logo.width, logo.height)
            .map_err(|error| format!("Não foi possível criar o ícone da bandeja. {error}"))?;
        let tray = TrayIconBuilder::new()
            .with_tooltip("Órbita")
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()
            .map_err(|error| format!("Não foi possível abrir o ícone na bandeja. {error}"))?;
        // The Windows constructor can succeed before Explorer accepts the icon. A
        // tooltip update checks that the icon is actually registered with the shell.
        tray.set_tooltip(Some("Órbita")).map_err(|error| {
            format!("O Windows não disponibilizou o Órbita na bandeja. {error}")
        })?;

        let (open_id, quit_id) = (open.id().clone(), quit.id().clone());
        let menu_emitter = emitter.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event| {
            let event = if event.id == open_id {
                HostEvent::Show
            } else if event.id == quit_id {
                HostEvent::Quit
            } else {
                return;
            };
            menu_emitter.emit(Event::Host(event));
        })));

        let tray_id = tray.id().clone();
        let tray_emitter = emitter.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            if let TrayIconEvent::Click {
                id,
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
                && id == tray_id
            {
                tray_emitter.emit(Event::Host(HostEvent::Show));
            }
        }));

        let hotkey = HotKey::new(
            Some(Modifiers::CONTROL | Modifiers::ALT | Modifiers::SHIFT),
            Code::F10,
        );
        let manager = GlobalHotKeyManager::new()
            .and_then(|manager| {
                manager.register(hotkey)?;
                Ok(manager)
            })
            .ok();
        if manager.is_some() {
            GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
                if event.id() == hotkey.id() && event.state() == HotKeyState::Pressed {
                    emitter.emit(Event::Host(HostEvent::Toggle));
                }
            }));
        }

        Ok(Self {
            hotkey: manager,
            _icon: tray,
        })
    }

    pub fn hotkey_available(&self) -> bool {
        self.hotkey.is_some()
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        MenuEvent::set_event_handler(None);
        TrayIconEvent::set_event_handler(None::<fn(TrayIconEvent)>);
        GlobalHotKeyEvent::set_event_handler(None::<fn(GlobalHotKeyEvent)>);
    }
}
