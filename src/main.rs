#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "windows")]
mod desktop;
#[cfg(target_os = "windows")]
mod ui;

#[cfg(target_os = "windows")]
fn main() {
    if let Err(error) = desktop::run() {
        desktop::show_error(&error);
        std::process::exit(1);
    }
}

#[cfg(not(target_os = "windows"))]
fn main() {
    eprintln!("O Órbita é um aplicativo para Windows.");
    std::process::exit(1);
}
