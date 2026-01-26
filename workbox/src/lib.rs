use std::{ffi::OsStr, process::Command};

pub fn run_sandbox(work: &str, cmd: &[&str]) -> Result<(), String> {
    if work.is_empty() {
        return Err("work is empty".into());
    }
    if cmd.is_empty() {
        return Err("cmd is empty".into());
    }

    let work_abs = std::fs::canonicalize(work)
        .map_err(|e| format!("canonicalize work failed: {work}: {e}"))?;
    if !work_abs.is_dir() {
        return Err(format!("work is not a directory: {}", work_abs.display()));
    }

    let status = Command::new("bwrap")
        .arg("--die-with-parent")
        .arg("--unshare-net") // ネット遮断
        // ルートは全部 ro
        .arg("--ro-bind")
        .arg("/")
        .arg("/")
        // /proc と /dev（無いと壊れるコマンドがある）
        .arg("--proc")
        .arg("/proc")
        .arg("--dev")
        .arg("/dev")
        // work だけ rw（ro-bind / を上書き）
        .arg("--bind")
        .arg(&work_abs)
        .arg(&work_abs)
        // /tmp は rw
        .arg("--tmpfs")
        .arg("/tmp")
        // 実行
        .arg("--chdir")
        .arg(&work_abs)
        .arg("--")
        .arg(OsStr::new(cmd[0]))
        .args(cmd.iter().skip(1).map(OsStr::new))
        .status()
        .map_err(|e| format!("failed to execute bwrap: {e}"))?;

    if !status.success() {
        return Err(format!("bwrap failed: {status}"));
    }
    Ok(())
}
