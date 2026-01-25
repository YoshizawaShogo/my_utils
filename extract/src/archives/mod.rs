pub mod sevenz;
pub mod tar;
pub mod tar_bz2;
pub mod tar_gz;
pub mod tar_xz;
pub mod tar_zst;
pub mod zip;

use crate::{Error, RunArgs};

pub trait Extractor {
    fn list_entries(&self, src: &str) -> Result<String, Error>;
    fn extract_unchecked(&self, src: &str, dst: &str, opt: &RunArgs) -> Result<(), Error>;
}
