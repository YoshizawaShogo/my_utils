pub mod sevenz;
pub mod tar;
pub mod tar_bz2;
pub mod tar_gz;
pub mod tar_xz;
pub mod tar_zst;
pub mod zip;

use std::process::Output;

use crate::{Error, RunArgs};

pub type RunFn = fn(work: &str, cmd: &[&str]) -> Result<Output, String>;

pub trait Extractor {
    fn list_entries(&self, run: RunFn, work: &str, src: &str) -> Result<String, Error>;

    fn extract_unchecked(
        &self,
        run: RunFn,
        work: &str,
        src: &str,
        dst: &str,
        opt: &RunArgs,
    ) -> Result<Vec<String>, Error>;
}
