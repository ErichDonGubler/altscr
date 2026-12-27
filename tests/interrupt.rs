#![cfg(unix)]

use std::process::Command;

#[test]
fn interrupt_restores_the_main_screen() {
    // Only the wrapper gets SIGINT. Keep the child alive briefly so that a
    // normal return from the command cannot account for the cleanup.
    let output = Command::new(env!("CARGO_BIN_EXE_altscr"))
        .args([
            "--pause=no",
            "--",
            "sh",
            "-c",
            r#"kill -INT "$PPID"; sleep 1"#,
        ])
        .output()
        .unwrap();

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.starts_with("\x1b[?1049h"), "{stdout:?}");
    assert!(stdout.ends_with("\x1b[?1049l"), "{stdout:?}");
    assert_eq!(output.status.code(), Some(130));
}
