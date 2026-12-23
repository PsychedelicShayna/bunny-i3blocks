use std::path::PathBuf;
use std::process::Command;

fn bin(name: &str) -> PathBuf {
    let key = format!("CARGO_BIN_EXE_{name}");
    std::env::var_os(&key)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(format!("target/debug/{name}")))
}

fn assert_one_json_line(stdout: &[u8]) {
    assert!(
        stdout.ends_with(b"\n"),
        "stdout was not newline terminated: {:?}",
        String::from_utf8_lossy(stdout)
    );
    let text = String::from_utf8_lossy(stdout);
    let lines = text.lines().collect::<Vec<_>>();
    assert_eq!(lines.len(), 1, "expected one stdout line: {text:?}");
    assert!(
        lines[0].starts_with('{'),
        "line did not start with object: {text:?}"
    );
    assert!(
        lines[0].ends_with('}'),
        "line did not end with object: {text:?}"
    );
    assert!(
        lines[0].contains("\"full_text\""),
        "line did not contain full_text: {text:?}"
    );
}

fn run_once(name: &str) {
    let output = Command::new("timeout")
        .arg("8s")
        .arg(bin(name))
        .env("RUSTBLOCKS_ONCE", "1")
        .env("RUSTBLOCKS_NO_NET", "1")
        .output()
        .unwrap_or_else(|err| panic!("failed to run {name}: {err}"));
    assert!(
        output.status.success(),
        "{name} failed: status={:?} stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    assert_one_json_line(&output.stdout);
}

#[test]
fn block_binaries_emit_single_json_object() {
    for name in [
        "cpu", "gpu", "memory", "disk", "netip", "weather", "datetime",
    ] {
        run_once(name);
    }
}

#[test]
fn volume_emits_with_open_stdin() {
    let exe = bin("volume");
    let command = format!("sleep 2 | \"{}\"", exe.display());
    let output = Command::new("timeout")
        .args(["4s", "bash", "-c", &command])
        .env("RUSTBLOCKS_ONCE", "1")
        .env("RUSTBLOCKS_NO_NET", "1")
        .output()
        .unwrap_or_else(|err| panic!("failed to run volume: {err}"));
    assert!(
        output.status.success(),
        "volume failed: status={:?} stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    assert_one_json_line(&output.stdout);
}
