use crate::{
    Error, RunArgs,
    archives::{Extractor, RunFn},
};

pub struct SevenZ;

impl Extractor for SevenZ {
    fn list_entries(&self, run: RunFn, work: &str, src: &str) -> Result<String, Error> {
        // -slt: 構造化出力（Path = ...）
        // -ba : 余計なヘッダを減らす（バージョン差あり）
        let output = run(work, &["7z", "l", "-slt", "-ba", src])?;
        if !output.status.success() {
            return Err(Error::CommandFailed {
                cmd: "7z",
                status: output.status.code(),
                stderr: Some(String::from_utf8_lossy(&output.stderr).trim().to_string()),
            });
        }

        let text = String::from_utf8(output.stdout)?;
        Ok(extract_7z_paths_from_slt(&text))
    }

    fn extract_unchecked(
        &self,
        run: RunFn,
        work: &str,
        src: &str,
        dst: &str,
        opt: &RunArgs,
    ) -> Result<Vec<String>, Error> {
        let mut cmd: Vec<String> = vec!["7z".into(), "x".into(), "-bb1".into()];

        // overwrite の意味を「yes to all」に寄せる（7z は上書きの細かい制御が難しい）
        if opt.overwrite {
            cmd.push("-y".into());
        }

        cmd.push(src.into());
        cmd.push(format!("-o{dst}"));

        let cmd_ref: Vec<&str> = cmd.iter().map(|s| s.as_str()).collect();
        let output = run(work, &cmd_ref)?;

        if !output.status.success() {
            return Err(Error::CommandFailed {
                cmd: "7z",
                status: output.status.code(),
                stderr: Some(String::from_utf8_lossy(&output.stderr).trim().to_string()),
            });
        }

        Ok(parse_7z_extracted_entries(&output.stdout))
    }
}

/// 7z -slt の "Path = ..." だけを 1行1パスに整形して返す。
fn extract_7z_paths_from_slt(s: &str) -> String {
    const PREFIX: &str = "Path = ";

    let mut out = String::new();
    for line in s.lines() {
        if let Some(rest) = line.strip_prefix(PREFIX) {
            let p = rest.trim_end_matches('\r');
            out.push_str(p);
            out.push('\n');
        }
    }
    out
}

/// 7z x の stdout から「実際に処理されたパス」を拾う（バージョン差あり）
fn parse_7z_extracted_entries(stdout: &[u8]) -> Vec<String> {
    let s = String::from_utf8_lossy(stdout);

    s.lines()
        .filter_map(|line| {
            let l = line.trim_end_matches('\r').trim_start();

            if let Some(rest) = l.strip_prefix("Extracting") {
                let p = rest.trim();
                if !p.is_empty() {
                    return Some(p.to_string());
                }
            }
            if let Some(rest) = l.strip_prefix("Creating") {
                let p = rest.trim();
                if !p.is_empty() {
                    return Some(p.to_string());
                }
            }
            None
        })
        .collect()
}
