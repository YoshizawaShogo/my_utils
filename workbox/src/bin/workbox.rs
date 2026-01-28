use clap::{error::ErrorKind, Parser};
use workbox::run_sandbox_inherit;

#[derive(Debug, Parser)]
#[command(name = "workbox", author, version, about)]
struct Cli {
    #[arg(short = 'w', long, value_name = "DIR", help = "Writable work directory (default: .)")]
    work: Option<String>,

    #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
    cmd: Vec<String>,
}

fn main() -> Result<(), String> {
    let cli = match Cli::try_parse() {
        Ok(v) => v,
        Err(e) => match e.kind() {
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                e.print().ok();
                return Ok(());
            }
            _ => return Err(e.to_string()),
        },
    };

    let work = cli.work.as_deref().unwrap_or(".");
    let cmd: Vec<&str> = cli.cmd.iter().map(|s| s.as_str()).collect();

    let code = run_sandbox_inherit(work, &cmd)?;
    if code != 0 {
        return Err(format!("command failed: status={code:?}"));
    }
    Ok(())
}
