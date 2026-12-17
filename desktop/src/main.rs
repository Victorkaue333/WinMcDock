//! `windock` binary: everything lives in the library.

// A dock must not open a console window; debug builds keep it for eprintln output.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    let code = winmcdock::application::run();
    ExitCode::from(u8::try_from(code).unwrap_or(1))
}
