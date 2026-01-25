use std::process::Command;

use crate::{Error, RunArgs, archives::Extractor};

pub struct TarBz2;

impl Extractor for TarBz2 {
    fn list_entries(&self, src: &str) -> Result<String, Error> {
        let output = Command::new("tar").args(["-tjf", src]).output()?;
        if !output.status.success() {
            return Err(Error::CommandFailed("tar", output.status.code()));
        }
        Ok(String::from_utf8(output.stdout)?)
    }

    fn extract_unchecked(&self, src: &str, dst: &str, opt: &RunArgs) -> Result<(), Error> {
        let mut cmd = Command::new("tar");

        if opt.preserve_perm_timestamp {
            cmd.arg("-p");
        }
        if opt.overwrite {
            cmd.arg("--overwrite");
        }

        let status = cmd.args(["-xjf", src, "-C", dst]).status()?;
        if !status.success() {
            return Err(Error::CommandFailed("tar", status.code()));
        }
        Ok(())
    }
}
