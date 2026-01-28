use std::{
    ffi::OsStr,
    path::PathBuf,
    process::{Command, Output, Stdio},
};

fn prepare_bwrap_cmd(work: &str, cmd: &[&str]) -> Result<(Command, PathBuf), String> {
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

    let mut c = Command::new("bwrap");
    c.arg("--die-with-parent")
        .arg("--unshare-net") // ネット遮断

        // ルートは全部 ro
        .arg("--ro-bind")
        .arg("/")
        .arg("/")

        // /proc は必要
        .arg("--proc")
        .arg("/proc")

        // /dev は最小構成にする
        // まず /dev を空で用意して、必要なノードだけ dev-bind
        .arg("--tmpfs")
        .arg("/dev")
        // 乱数（多くのクレート/openssl等が必要とする）
        .arg("--dev-bind")
        .arg("/dev/urandom")
        .arg("/dev/urandom")
        .arg("--dev-bind")
        .arg("/dev/random")
        .arg("/dev/random")
        // 最低限
        .arg("--dev-bind")
        .arg("/dev/null")
        .arg("/dev/null")
        .arg("--dev-bind")
        .arg("/dev/zero")
        .arg("/dev/zero")
        // 対話用（bash/fish等で必要になることが多い）
        .arg("--dev-bind")
        .arg("/dev/tty")
        .arg("/dev/tty")
        // /dev/fd を用意（/proc 経由にする）
        .arg("--symlink")
        .arg("/proc/self/fd")
        .arg("/dev/fd")
        .arg("--symlink")
        .arg("/proc/self/fd/0")
        .arg("/dev/stdin")
        .arg("--symlink")
        .arg("/proc/self/fd/1")
        .arg("/dev/stdout")
        .arg("--symlink")
        .arg("/proc/self/fd/2")
        .arg("/dev/stderr")

        // work だけ rw
        .arg("--bind")
        .arg(&work_abs)
        .arg(&work_abs)

        // /tmp は rw（tmpfs）
        .arg("--tmpfs")
        .arg("/tmp")

        // HOME 隔離（ホストの ~/.bashrc 等へ依存しにくくする）
        .arg("--setenv")
        .arg("HOME")
        .arg("/tmp")
        .arg("--setenv")
        .arg("XDG_CONFIG_HOME")
        .arg("/tmp/.config")
        .arg("--setenv")
        .arg("XDG_CACHE_HOME")
        .arg("/tmp/.cache")
        .arg("--setenv")
        .arg("XDG_DATA_HOME")
        .arg("/tmp/.local/share")
        .arg("--setenv")
        .arg("XDG_STATE_HOME")
        .arg("/tmp/.local/state")

        // cwd
        .arg("--chdir")
        .arg(&work_abs)

        // 実行
        .arg("--")
        .arg(OsStr::new(cmd[0]))
        .args(cmd.iter().skip(1).map(OsStr::new));

    Ok((c, work_abs))
}

/// stdout/stderr をキャプチャして返す（非対話向け）
pub fn run_sandbox_capture(work: &str, cmd: &[&str]) -> Result<Output, String> {
    let (mut c, _work_abs) = prepare_bwrap_cmd(work, cmd)?;
    c.output()
        .map_err(|e| format!("failed to execute bwrap: {e}"))
}

/// stdio を継承して対話的に実行（対話・TTY向け）
pub fn run_sandbox_inherit(work: &str, cmd: &[&str]) -> Result<i32, String> {
    let (mut c, _work_abs) = prepare_bwrap_cmd(work, cmd)?;
    let status = c
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("failed to execute bwrap: {e}"))?;

    Ok(status.code().unwrap_or(1))
}
