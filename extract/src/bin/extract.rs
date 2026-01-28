use clap::{Parser, error::ErrorKind};
use extract::{Error, RunArgs, extract};
use workbox::run_sandbox_capture;

#[derive(Debug, Parser)]
#[command(author, version, about)]
struct Cli {
    #[arg(value_name = "ARCHIVE", help = "Archive file to extract")]
    src: String,

    #[arg(
        short,
        long,
        value_name = "DIR",
        help = "Destination directory (default: .)"
    )]
    dst: Option<String>,

    #[arg(
        short = 't',
        long,
        value_name = "N",
        help = "Number of threads (zstd only)"
    )]
    threads: Option<usize>,

    #[arg(
        short = 'p',
        long,
        help = "Preserve permissions and timestamps (tar only)"
    )]
    preserve_perm_timestamp: bool,

    #[arg(short = 'o', long, help = "Overwrite existing files")]
    overwrite: bool,
}

fn main() -> Result<(), Error> {
    let cli = match Cli::try_parse() {
        Ok(v) => v,
        Err(e) => match e.kind() {
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                e.print().ok();
                return Ok(());
            }
            _ => return Err(Error::Sandbox(e.to_string())),
        },
    };

    let dst = cli.dst.as_deref().unwrap_or(".");
    let opt = RunArgs {
        threads: cli.threads,
        preserve_perm_timestamp: cli.preserve_perm_timestamp,
        overwrite: cli.overwrite,
    };

    // bwrap の rw は work のみなので、ここでは dst を work として使う
    let _list = extract(run_sandbox_capture, dst, &cli.src, dst, &opt)?;
    Ok(())
}
