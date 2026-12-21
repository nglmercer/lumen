use std::process::Command;

#[test]
fn natural_exit_uses_the_code_set_before_quiescence() {
    let output = Command::new(env!("CARGO_BIN_EXE_lumen-cli"))
        .args([
            "-e",
            "process.on('exit', code => console.log('exit', code)); \
             setTimeout(() => { process.exitCode = 42; console.log('timer'); }, 0);",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(42), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "timer\nexit 42\n");
}

#[test]
fn exit_listeners_can_change_the_final_status_without_restarting_the_loop() {
    let output = Command::new(env!("CARGO_BIN_EXE_lumen-cli"))
        .args([
            "-e",
            "process.on('exit', code => { console.log('exit', code); process.exitCode = 7; \
             setTimeout(() => console.log('must not run'), 0); });",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(7), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "exit 0\n");
}
