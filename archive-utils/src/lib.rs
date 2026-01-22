pub mod archives;
mod error;
pub mod utils;

pub use error::Error;

pub enum ArchiveFormat {
    Tar,
    Zip,
}

#[derive(Clone, Copy, Default)]
pub struct RunArgs {
    pub threads: Option<usize>,
    pub preserve_perm_timestamp: bool,
    pub overwrite: bool,
}

type RunFn = fn(src: &str, dst: &str, opt: RunArgs) -> Result<(), Error>;
type EnsureFn = fn(src: &str) -> Result<(), Error>;

struct FormatSpec {
    extract: RunFn,
    compress: RunFn,
    ensure_safe_entries: EnsureFn,
}

fn format_spec(fmt: ArchiveFormat) -> FormatSpec {
    match fmt {
        ArchiveFormat::Tar => FormatSpec {
            extract: crate::archives::tar::extract,
            compress: crate::archives::tar::compress,
            ensure_safe_entries: crate::archives::tar::ensure_safe_entries,
        },
        ArchiveFormat::Zip => FormatSpec {
            extract: crate::archives::zip::extract,
            compress: crate::archives::zip::compress,
            ensure_safe_entries: crate::archives::zip::ensure_safe_entries,
        },
    }
}

pub fn extract_one(fmt: ArchiveFormat, src: &str, dst: &str) -> Result<(), Error> {
    let spec = format_spec(fmt);
    (spec.ensure_safe_entries)(src)?;
    (spec.extract)(src, dst, RunArgs::default())
}

pub fn compress_one(fmt: ArchiveFormat, src: &str, dst: &str) -> Result<(), Error> {
    (format_spec(fmt).compress)(src, dst, RunArgs::default())
}
