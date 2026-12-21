#![windows_subsystem = "windows"]

mod app;
mod ui;

use std::ffi::c_void;

#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(owner: *mut c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
}

fn main() {
    if let Err(error) = ui::run() {
        show_error(&error.to_string());
    }
}

fn show_error(error: &str) {
    let text = wide(&format!(
        "{error}\n\nYou can close this window and try again."
    ));
    let caption = wide("GIGABYTE RGB Studio");
    // A GUI application must not open a console just to report a startup
    // error. A native message box keeps failures visible without a shell.
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x10);
    }
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}
