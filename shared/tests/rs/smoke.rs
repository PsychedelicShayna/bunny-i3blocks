use std::process::Command;

// Cargo fills these in while compiling, so they follow --release and the target
// directory.
macro_rules! bin {
    ($name:literal) => {
        ($name, env!(concat!("CARGO_BIN_EXE_", $name)))
    };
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
    let block: serde_json::Value = serde_json::from_str(lines[0])
        .unwrap_or_else(|err| panic!("line was not JSON ({err}): {text:?}"));
    assert!(
        block["full_text"].is_string(),
        "full_text was missing or not a string: {text:?}"
    );
}

fn run_once((name, path): (&str, &str)) {
    let output = Command::new("timeout")
        .arg("8s")
        .arg(path)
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
    run_once(bin!("cpu"));
    run_once(bin!("memory"));
    run_once(bin!("disk"));
    run_once(bin!("netip"));
    run_once(bin!("weather"));
    run_once(bin!("datetime"));
    #[cfg(feature = "nvml")]
    run_once(bin!("gpu"));
}

#[test]
fn volume_emits_with_open_stdin() {
    let (_, exe) = bin!("volume");
    let command = format!("sleep 2 | \"{}\"", exe);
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
