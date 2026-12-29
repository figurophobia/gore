use std::process::Command;

fn gore(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_gore"))
        .args(args)
        .output()
        .expect("cannot run the gore binary")
}

#[test]
fn info_rejects_a_directory_with_a_clear_message() {
    let out = gore(&["info", env!("CARGO_MANIFEST_DIR")]);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("is a directory"),
        "unexpected error: {stderr}"
    );
    assert!(
        stderr.contains("gore recover"),
        "the message should point at the command that accepts directories: {stderr}"
    );
}

#[test]
fn info_reports_a_missing_file() {
    let out = gore(&["info", "/nonexistent/gore-test.pck"]);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("cannot open"), "unexpected error: {stderr}");
}

#[cfg(target_os = "linux")]
#[test]
fn system_editor_uses_xdg_templates() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let editor = root.join("godot");
    std::fs::write(&editor, "#!/bin/sh\necho 4.6.stable.official\n").unwrap();
    std::fs::set_permissions(&editor, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(
        root.join("project.godot"),
        "[application]\nconfig/features=PackedStringArray(\"4.6\")",
    )
    .unwrap();
    let data = root.join("data");
    let templates = data.join("godot/export_templates/4.6.stable");
    std::fs::create_dir_all(&templates).unwrap();
    std::fs::write(templates.join("version.txt"), "4.6.stable").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_gore"))
        .env("PATH", root)
        .env("XDG_DATA_HOME", data)
        .env("GORE_HOME", root.join("gore"))
        .env("HTTPS_PROXY", "http://127.0.0.1:1")
        .args(["editor", "--templates", "--no-launch"])
        .arg(root)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(stderr.contains(templates.to_str().unwrap()));
    assert!(!root.join("editor_data").exists());
}
