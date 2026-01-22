mod zip;

pub enum ArchiveFormat {
    Zip,
}

#[derive(Clone, Copy, Default)]
pub struct RunArgs {
    pub threads: Option<usize>,
}

type RunFn = fn(src: &str, dst: &str, opt: RunArgs);

struct FormatSpec {
    extract: RunFn,
    compress: RunFn,
}

fn format_spec(fmt: ArchiveFormat) -> FormatSpec {
    match fmt {
        ArchiveFormat::Zip => FormatSpec {
            extract: zip::extract,
            compress: zip::compress,
        },
    }
}

pub fn extract_one(fmt: ArchiveFormat, src: &str, dst: &str) {
    (format_spec(fmt).extract)(src, dst, RunArgs::default());
}

pub fn compress_one(fmt: ArchiveFormat, src: &str, dst: &str) {
    (format_spec(fmt).compress)(src, dst, RunArgs::default());
}
