// SPDX-License-Identifier: GPL-3.0-only

use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let command = args.next();
    if args.next().is_some() {
        eprintln!("Usage: lawn-auth [--login | --lock | --help | --version]");
        return ExitCode::from(64);
    }
    match command.as_deref().and_then(|s| s.to_str()) {
        Some("--help") | Some("-h") => {
            println!(
                "lawn-auth: shared Login/Lock presentation\nUsage: lawn-auth [--login | --lock | --help | --version]\nProduction Login/Lock require an approved secure compositor presentation contract; currently unavailable."
            );
            ExitCode::SUCCESS
        }
        Some("--version") => {
            println!("lawn-auth {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("--login") | Some("login") | Some("--lock") | Some("lock") => {
            eprintln!(
                "lawn-auth: secure presentation transport unavailable; no authentication attempted. The existing compositor-owned screen must remain active."
            );
            ExitCode::from(69)
        }
        _ => {
            eprintln!("Usage: lawn-auth [--login | --lock | --help | --version]");
            ExitCode::from(64)
        }
    }
}
