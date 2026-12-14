use super::{Emitter, Event};
use orbita_terminal::contracts::HostEvent;
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    path::Path,
    ptr::{self, NonNull},
    thread,
    time::{Duration, Instant},
};
use windows_sys::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        UI::{
            Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
            WindowsAndMessaging::{
                AllowSetForegroundWindow, EnumWindows, GetPropW, GetWindowThreadProcessId,
                RegisterWindowMessageW, RemovePropW, SC_MINIMIZE, SIZE_MINIMIZED, SMTO_ABORTIFHUNG,
                SMTO_BLOCK, SendMessageTimeoutW, SetPropW, WM_NCDESTROY, WM_SIZE, WM_SYSCOMMAND,
            },
        },
    },
    core::w,
};

const SUBCLASS_ID: usize = 1;
const SHOW_SIGNAL: *const u16 = w!("Orbita.Desktop.Show.v1");

struct Listener {
    message: u32,
    property: Vec<u16>,
    emitter: Emitter,
}

pub struct Activation {
    hwnd: HWND,
    listener: Box<Listener>,
}

impl Activation {
    pub fn install(hwnd: HWND, directory: &Path, emitter: Emitter) -> Result<Self, String> {
        let listener = Box::new(Listener {
            message: registered_message()?,
            property: directory_property(directory),
            emitter,
        });
        // The allocation stays live until the subclass is unregistered on the UI thread.
        let listener_ptr = ptr::from_ref(listener.as_ref());
        if unsafe {
            SetWindowSubclass(
                hwnd,
                Some(window_message),
                SUBCLASS_ID,
                listener_ptr as usize,
            )
        } == 0
        {
            return Err(os_error("Não foi possível instalar o receptor de ativação"));
        }
        // An opaque non-null value serves as the marker. The data is never dereferenced.
        let marker = std::ptr::dangling_mut();
        if unsafe { SetPropW(hwnd, listener.property.as_ptr(), marker) } == 0 {
            let error = os_error("Não foi possível identificar a janela do Órbita");
            unsafe { RemoveWindowSubclass(hwnd, Some(window_message), SUBCLASS_ID) };
            return Err(error);
        }
        Ok(Self { hwnd, listener })
    }
}

impl Drop for Activation {
    fn drop(&mut self) {
        // The eframe window can already have handled WM_NCDESTROY. These calls are
        // idempotent for a removed subclass or property.
        unsafe {
            RemovePropW(self.hwnd, self.listener.property.as_ptr());
            RemoveWindowSubclass(self.hwnd, Some(window_message), SUBCLASS_ID);
        }
    }
}

unsafe extern "system" fn window_message(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    reference: usize,
) -> LRESULT {
    // The allocation is owned by Activation and exists throughout this callback.
    let listener = unsafe { &*(reference as *const Listener) };
    if message == listener.message && wparam == 0 && lparam == 0 {
        listener.emitter.emit(Event::Host(HostEvent::Show));
        return 1;
    }
    match minimize_request(message, wparam) {
        Some(MinimizeRequest::Replace) => {
            listener.emitter.emit(Event::Host(HostEvent::Hide));
            return 0;
        }
        Some(MinimizeRequest::Follow) => listener.emitter.emit(Event::Host(HostEvent::Hide)),
        None => {}
    }
    if message == WM_NCDESTROY {
        unsafe {
            RemovePropW(hwnd, listener.property.as_ptr());
            RemoveWindowSubclass(hwnd, Some(window_message), SUBCLASS_ID);
        }
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

#[derive(Debug, PartialEq, Eq)]
enum MinimizeRequest {
    Replace,
    Follow,
}

fn minimize_request(message: u32, wparam: WPARAM) -> Option<MinimizeRequest> {
    match message {
        // Windows reserves the low four bits of WM_SYSCOMMAND.
        WM_SYSCOMMAND if wparam & 0xFFF0 == SC_MINIMIZE as WPARAM => Some(MinimizeRequest::Replace),
        WM_SIZE if wparam == SIZE_MINIMIZED as WPARAM => Some(MinimizeRequest::Follow),
        _ => None,
    }
}

pub fn show_existing(directory: &Path) -> Result<(), String> {
    let message = registered_message()?;
    let property = directory_property(directory);
    // The first process already owns the file lock when the second one arrives.
    // Let its native window finish registering before reporting a failed handoff.
    let deadline = Instant::now() + Duration::from_millis(2_500);
    while Instant::now() < deadline {
        if let Some(hwnd) = find_window(&property) {
            let mut process_id = 0;
            let mut response = 0;
            // A launch from Explorer can grant the recipient foreground activation.
            // The window may still open if Windows declines the optional grant.
            unsafe {
                GetWindowThreadProcessId(hwnd.as_ptr(), &mut process_id);
                if process_id != 0 {
                    AllowSetForegroundWindow(process_id);
                }
            }
            let sent = unsafe {
                SendMessageTimeoutW(
                    hwnd.as_ptr(),
                    message,
                    0,
                    0,
                    SMTO_ABORTIFHUNG | SMTO_BLOCK,
                    350,
                    &mut response,
                )
            };
            if sent != 0 && response == 1 {
                return Ok(());
            }
        }
        thread::sleep(Duration::from_millis(40));
    }
    Err("O Órbita já está aberto. Use o ícone do Órbita na bandeja para mostrar o catálogo.".into())
}

fn registered_message() -> Result<u32, String> {
    match unsafe { RegisterWindowMessageW(SHOW_SIGNAL) } {
        0 => Err(os_error(
            "Não foi possível registrar a mensagem de ativação",
        )),
        message => Ok(message),
    }
}

fn directory_property(directory: &Path) -> Vec<u16> {
    let resolved = directory
        .canonicalize()
        .unwrap_or_else(|_| directory.to_owned());
    let mut hasher = DefaultHasher::new();
    resolved.to_string_lossy().to_lowercase().hash(&mut hasher);
    format!("Orbita.Catalog.Window.{:016x}", hasher.finish())
        .encode_utf16()
        .chain([0])
        .collect()
}

fn find_window(property: &[u16]) -> Option<NonNull<std::ffi::c_void>> {
    struct Search<'a> {
        property: &'a [u16],
        found: Option<NonNull<std::ffi::c_void>>,
    }

    unsafe extern "system" fn find(hwnd: HWND, value: LPARAM) -> i32 {
        // EnumWindows calls synchronously while the local Search remains live.
        let state = unsafe { &mut *(value as *mut Search<'_>) };
        if !unsafe { GetPropW(hwnd, state.property.as_ptr()) }.is_null() {
            state.found = NonNull::new(hwnd);
            return 0;
        }
        1
    }

    let mut state = Search {
        property,
        found: None,
    };
    unsafe { EnumWindows(Some(find), ptr::from_mut(&mut state) as LPARAM) };
    state.found
}

fn os_error(context: &str) -> String {
    format!("{context}. {}", std::io::Error::last_os_error())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SC_MAXIMIZE, SC_RESTORE, SIZE_RESTORED};

    #[test]
    fn replaces_only_the_windows_minimize_command() {
        assert_eq!(
            minimize_request(WM_SYSCOMMAND, SC_MINIMIZE as WPARAM | 0xF),
            Some(MinimizeRequest::Replace)
        );
        assert_eq!(minimize_request(WM_SYSCOMMAND, SC_MAXIMIZE as WPARAM), None);
        assert_eq!(minimize_request(WM_SYSCOMMAND, SC_RESTORE as WPARAM), None);
    }

    #[test]
    fn follows_an_os_minimize_and_leaves_ordinary_resize_alone() {
        assert_eq!(
            minimize_request(WM_SIZE, SIZE_MINIMIZED as WPARAM),
            Some(MinimizeRequest::Follow)
        );
        assert_eq!(minimize_request(WM_SIZE, SIZE_RESTORED as WPARAM), None);
    }
}
