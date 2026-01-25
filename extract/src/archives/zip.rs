use std::process::Command;

use crate::{archives::Extractor, Error, RunArgs};

pub struct Zip;

impl Extractor for Zip {
    fn list_entries(&self, src: &str) -> Result<String, Error> {
        // 1行=1パス（ヘッダ無し）
        let output = Command::new("unzip").args(["-Z1", src]).output()?;
        if !output.status.success() {
            return Err(Error::CommandFailed("unzip", output.status.code()));
        }
        Ok(String::from_utf8(output.stdout)?)
    }

    fn extract_unchecked(&self, src: &str, dst: &str, opt: &RunArgs) -> Result<(), Error> {
        let mut cmd = Command::new("unzip");

        if opt.overwrite {
            cmd.arg("-o");
        } else {
            cmd.arg("-n");
        }

        let status = cmd.args([src, "-d", dst]).status()?;
        if !status.success() {
            return Err(Error::CommandFailed("unzip", status.code()));
        }
        Ok(())
    }
}
