#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
mod placement;
#[cfg(windows)]
mod tray;

#[cfg(windows)]
fn main() {
    let verbose = cfg!(debug_assertions) || std::env::args().any(|arg| arg == "--verbose");
    let cursor_mode = std::env::args().any(|arg| arg == "--cursor");
    if let Err(error) = tray::run(verbose, cursor_mode) {
        eprintln!("Screenward could not start: {error}");
        if !cfg!(debug_assertions) && !verbose {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
            let text: Vec<u16> = format!("Screenward could not start.\n\n{error}\0")
                .encode_utf16()
                .collect();
            unsafe {
                MessageBoxW(
                    std::ptr::null_mut(),
                    text.as_ptr(),
                    windows_sys::w!("Screenward"),
                    MB_ICONERROR,
                );
            }
        }
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Screenward runs on Windows 11.");
}
