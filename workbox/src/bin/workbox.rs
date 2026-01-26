use clap::{error::ErrorKind, Parser};
use workbox::run_sandbox;

#[derive(Debug, Parser)]
#[command(name = "workbox", author, version, about)]
struct Cli {
    #[arg(short = 'w', long, value_name = "DIR", help = "Writable work directory")]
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
    run_sandbox(&cli.work, &cmd)
}
