use std::path::Path;

use clap::{error::ErrorKind, Parser};
use extract::{
    ArchiveFormat, Error, RunArgs, extract_unchecked, get_extractor, list_entries,
    utils::path_safety::ensure_safe_entries_from_listing,
};

#[derive(Debug, Parser)]
#[command(author, version, about)]
struct Cli {
    #[arg(value_name = "ARCHIVE", help = "Archive file to extract")]
    src: String,

    #[arg(short, long, value_name = "DIR", help = "Destination directory (default: .)")]
    dst: Option<String>,

    #[arg(short = 't', long, value_name = "N", help = "Number of threads (zstd only)")]
    threads: Option<usize>,

    // bool にする。Option<bool> + SetTrue は不要
    #[arg(short = 'p', long, help = "Preserve permissions and timestamps (tar only)")]
    preserve_perm_timestamp: bool,

    #[arg(short = 'o', long, help = "Overwrite existing files")]
    overwrite: bool,
}

fn main() -> Result<(), Error> {
    let cli = match Cli::try_parse() {
        Ok(v) => v,
        Err(e) => match e.kind() {
            // --help / --version は表示して正常終了
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                e.print().ok();
                return Ok(());
            }
            _ => return Err(Error::Cli(e.to_string())),
        },
    };

    let dst = cli.dst.as_deref().unwrap_or(".");
    let opt = RunArgs {
        threads: cli.threads,
        preserve_perm_timestamp: cli.preserve_perm_timestamp,
        overwrite: cli.overwrite,
    };

    extract(&cli.src, dst, &opt)
}

fn extract(src: &str, dst: &str, opt: &RunArgs) -> Result<(), Error> {
    let fmt = ArchiveFormat::detect_from_path(Path::new(src))?;
    let ext = get_extractor(fmt);
    let entries = list_entries(ext.as_ref(), src)?;
    ensure_safe_entries_from_listing(&entries)?;
    extract_unchecked(ext.as_ref(), src, dst, opt)?;
    Ok(())
}
