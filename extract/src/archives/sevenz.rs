use std::process::Command;

use crate::{archives::Extractor, Error, RunArgs};

pub struct SevenZ;

impl Extractor for SevenZ {
    fn list_entries(&self, src: &str) -> Result<String, Error> {
        // -slt: 技術的(構造化)出力
        // -ba : 余計なヘッダを減らす（7zのバージョン差はあるが -slt が主）
        let output = Command::new("7z").args(["l", "-slt", "-ba", src]).output()?;
        if !output.status.success() {
            return Err(Error::CommandFailed("7z", output.status.code()));
        }

        let text = String::from_utf8(output.stdout)?;
        Ok(extract_7z_paths_from_slt(&text))
    }

    fn extract_unchecked(&self, src: &str, dst: &str, opt: &RunArgs) -> Result<(), Error> {
        let mut cmd = Command::new("7z");
        cmd.arg("x");

        if opt.overwrite {
            cmd.arg("-y");
        }

        let status = cmd.args([src, &format!("-o{dst}")]).status()?;
        if !status.success() {
            return Err(Error::CommandFailed("7z", status.code()));
        }
        Ok(())
    }
}

/// 7z -slt の "Path = ..." だけを1行1パスに整形して返す。
fn extract_7z_paths_from_slt(s: &str) -> String {
    // 例:
    // Path = dir/file.txt
    // Size = ...
    // ...
    const PREFIX: &str = "Path = ";

    let mut out = String::new();
    for line in s.lines() {
        if let Some(rest) = line.strip_prefix(PREFIX) {
            // 7zは必ずしもtrim不要だが、念のためCR除去
            let p = rest.trim_end_matches('\r');
            out.push_str(p);
            out.push('\n');
        }
    }
    out
}
