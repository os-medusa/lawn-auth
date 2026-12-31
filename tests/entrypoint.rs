// SPDX-License-Identifier: GPL-3.0-only
use std::process::Command;

#[test]
fn real_modes_fail_closed_before_any_session_connection() {
    for mode in ["--login", "--lock"] {
        let out = Command::new(env!("CARGO_BIN_EXE_lawn-auth"))
            .arg(mode)
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("WAYLAND_SOCKET")
            .env_remove("GREETD_SOCK")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(69));
        assert!(out.stdout.is_empty());
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(error.contains("no authentication attempted"));
    }
}

#[test]
fn fixture_is_not_a_production_command() {
    let out = Command::new(env!("CARGO_BIN_EXE_lawn-auth"))
        .arg("--preview")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(64));
}
