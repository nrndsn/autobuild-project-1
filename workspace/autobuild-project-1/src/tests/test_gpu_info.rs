use std::process::Command;

#[test]
fn test_list_gpu_info() {
    let output = Command::new("./target/release/gpu-info")
        .arg("--list")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    assert!(!output.stdout.is_empty());
}