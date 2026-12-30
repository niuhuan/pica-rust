//! 在伪终端中检查示例的密码输入是否显示为 `*`。仅支持 Unix。

#![cfg(unix)]

use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[test]
fn example_masks_password_input() {
    let binary = example_path();
    let mut child = Command::new("python3")
        .arg("-c")
        .arg(PTY_SCRIPT)
        .arg(&binary)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("python3 is required for this test");

    let mut output = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut output)
        .unwrap();
    let status = child.wait().unwrap();
    assert!(status.success(), "pty script failed: {output}");
    assert!(
        output.contains("密码: ******"),
        "password was not masked:\n{output}"
    );
    assert!(!output.contains("secret"), "password was echoed:\n{output}");
}

fn example_path() -> PathBuf {
    if let Some(path) = find_example() {
        return path;
    }
    let status = Command::new(env!("CARGO"))
        .args(["build", "--example", "basic"])
        .status()
        .expect("cargo build --example basic");
    assert!(status.success(), "failed to build example basic");
    find_example().expect("example binary not found after cargo build --example basic")
}

fn find_example() -> Option<PathBuf> {
    let mut dir = std::env::current_exe().ok()?;
    while dir.pop() {
        let candidate = dir.join("examples").join("basic");
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

const PTY_SCRIPT: &str = r#"
import os, pty, sys, time, select
pid, fd = pty.fork()
if pid == 0:
    os.execv(sys.argv[1], [sys.argv[1]])
out = b""
sent_user = False
sent_pass = False
deadline = time.time() + 20
while time.time() < deadline:
    r, _, _ = select.select([fd], [], [], 0.5)
    if fd in r:
        try:
            data = os.read(fd, 1024)
        except OSError:
            break
        if not data:
            break
        out += data
        if not sent_user and "账号".encode() in out:
            os.write(fd, b"tester\n")
            sent_user = True
        elif sent_user and not sent_pass and "密码".encode() in out:
            # 等示例关掉回显并进入掩码读取后再输入。
            time.sleep(0.3)
            os.write(fd, b"secret\n")
            sent_pass = True
    if sent_pass and b"******" in out:
        break
try:
    os.kill(pid, 9)
except OSError:
    pass
sys.stdout.write(out.decode("utf-8", "replace"))
"#;
