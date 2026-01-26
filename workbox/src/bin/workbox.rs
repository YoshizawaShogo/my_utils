use clap::{Parser, error::ErrorKind};
use workbox::run_sandbox;

#[derive(Debug, Parser)]
#[command(name = "workbox", author, version, about)]
struct Cli {
    #[arg(
        short = 'w',
        long,
        value_name = "DIR",
        help = "Writable work directory"
    )]
    work: String,

    #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
    cmd: Vec<String>,
}

fn main() -> Result<(), String> {
    let cli = match Cli::try_parse() {
        Ok(v) => v,
        Err(e) => match e.kind() {
            // --help / --version は表示して正常終了
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                e.print().ok();
                return Ok(());
            }
            _ => return Err(e.to_string()),
        },
    };

    let cmd: Vec<&str> = cli.cmd.iter().map(|s| s.as_str()).collect();
    let output = run_sandbox(&cli.work, &cmd)?;

    if !output.status.success() {
        let code = output.status.code();
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if stderr.is_empty() {
            return Err(format!("command failed: status={code:?}"));
        }
        return Err(format!("command failed: status={code:?}: {stderr}"));
    }

    // workbox 自体は stdout をそのまま流すだけ
    if !output.stdout.is_empty() {
        print!("{}", String::from_utf8_lossy(&output.stdout));
    }

    Ok(())
}
