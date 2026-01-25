pub mod archives;
mod error;
pub mod utils;

use std::path::Path;

pub use error::Error;

use crate::archives::{
    Extractor, sevenz::SevenZ, tar::Tar, tar_bz2::TarBz2, tar_gz::TarGz, tar_xz::TarXz,
    tar_zst::TarZst, zip::Zip,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveFormat {
    // --- tar family ---
    Tar,
    TarGz,  // .tar.gz .tgz
    TarBz2, // .tar.bz2 .tbz2
    TarXz,  // .tar.xz .txz
    TarZst, // .tar.zst

    // --- zip family ---
    Zip,

    // --- 7z ---
    SevenZ, // .7z
}

impl ArchiveFormat {
    pub fn detect_from_path(path: &Path) -> Result<Self, Error> {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| Error::UnknownFormat("<invalid filename>".into()))?
            .to_ascii_lowercase();

        Ok(match name.as_str() {
            n if n.ends_with(".tar.gz") || n.ends_with(".tgz") => Self::TarGz,
            n if n.ends_with(".tar.bz2") || n.ends_with(".tbz2") => Self::TarBz2,
            n if n.ends_with(".tar.xz") || n.ends_with(".txz") => Self::TarXz,
            n if n.ends_with(".tar.zst") => Self::TarZst,
            n if n.ends_with(".tar") => Self::Tar,
            n if n.ends_with(".zip") => Self::Zip,
            n if n.ends_with(".7z") => Self::SevenZ,
            _ => return Err(Error::UnknownFormat(name)),
        })
    }
}

#[derive(Clone, Copy, Default)]
pub struct RunArgs {
    pub threads: Option<usize>,
    pub preserve_perm_timestamp: bool,
    pub overwrite: bool,
}

pub fn get_extractor(fmt: ArchiveFormat) -> Box<dyn Extractor> {
    match fmt {
        ArchiveFormat::Tar => Box::new(Tar),
        ArchiveFormat::TarGz => Box::new(TarGz),
        ArchiveFormat::TarBz2 => Box::new(TarBz2),
        ArchiveFormat::TarXz => Box::new(TarXz),
        ArchiveFormat::TarZst => Box::new(TarZst),
        ArchiveFormat::Zip => Box::new(Zip),
        ArchiveFormat::SevenZ => Box::new(SevenZ),
    }
}

pub fn list_entries(extractor: &dyn Extractor, src: &str) -> Result<String, Error> {
    extractor.list_entries(src)
}

pub fn extract_unchecked(
    extractor: &dyn Extractor,
    src: &str,
    dst: &str,
    opt: &RunArgs,
) -> Result<(), Error> {
    extractor.extract_unchecked(src, dst, opt)
}
