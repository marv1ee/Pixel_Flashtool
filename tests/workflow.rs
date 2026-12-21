#![cfg(unix)]
use std::{
    fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    process::{Command, Stdio},
};
fn simulate(case: &str, input: &str) -> (String, String) {
    let dir = std::env::temp_dir().join(format!("pixel-{}-{case}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    for name in ["adb", "fastboot"] {
        let path = dir.join(name);
        fs::write(
            &path,
            r#"#!/bin/sh
if [ "$1" = devices ]; then
  case "$0" in
    */adb) echo "$ADB_ID sideload" ;;
    *) echo 'pixel fastboot' ;;
  esac
  exit 0
fi
printf '<%s>' "$@" >> calls
if [ "$CASE" = fail ]; then exit 1; fi
"#,
        )
        .unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    for file in ["my boot.img", "rom.zip"] {
        fs::write(dir.join(file), "test").unwrap();
    }
    let mut child = Command::new(env!("CARGO_BIN_EXE_pixel-flashtool"))
        .current_dir(&dir)
        .env("ANDROID_PLATFORM_TOOLS", &dir)
        .env("CASE", case)
        .env("ADB_ID", if case == "swap" { "other" } else { "pixel" })
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let calls = fs::read_to_string(dir.join("calls")).unwrap_or_default();
    fs::remove_dir_all(dir).unwrap();
    (calls, String::from_utf8(out.stderr).unwrap())
}
const ROM: &str = "4\n2\nmy boot.img\nYES\nrom.zip\nYES\n0\n";
#[test]
fn same_device() {
    let (calls, err) = simulate("ok", ROM);
    assert!(err.is_empty());
    assert!(calls.starts_with("<-s><pixel><flash><boot><"));
    assert!(calls.contains("my boot.img><-s><pixel><sideload><"));
    assert!(calls.ends_with("rom.zip>"));
}
#[test]
fn stop_on_failure() {
    let (calls, err) = simulate("fail", ROM);
    assert!(err.contains("命令失败"));
    assert!(!calls.contains("sideload"));
}
#[test]
fn stop_on_swap() {
    let (calls, err) = simulate("swap", ROM);
    assert!(err.contains("序列号改变"));
    assert!(!calls.contains("sideload"));
}
#[test]
fn cancel_unlock() {
    let (calls, err) = simulate("cancel", "3\n2\nn\n0\n");
    assert!(err.contains("已取消"));
    assert!(calls.is_empty());
}
