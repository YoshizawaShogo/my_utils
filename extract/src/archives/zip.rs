use crate::{
    Error, RunArgs,
    archives::{Extractor, RunFn},
};

pub struct Zip;

fn parse_unzip_extracted_entries(stdout: &[u8]) -> Vec<String> {
    let s = String::from_utf8_lossy(stdout);

    s.lines()
        .filter_map(|line| {
            // 例:
            // "  inflating: path/to/file"
            // " extracting: path/to/file"
            // "   creating: path/to/dir/"
            // "   skipping: ..." は除外
            let l = line.trim_start();

            const KEYS: [&str; 3] = ["inflating:", "extracting:", "creating:"];
            for key in KEYS {
                if let Some(rest) = l.strip_prefix(key) {
                    let p = rest.trim();
                    if !p.is_empty() {
                        return Some(p.to_string());
                    }
                }
            }
            None
        })
        .collect()
}

impl Extractor for Zip {
    fn list_entries(&self, run: RunFn, work: &str, src: &str) -> Result<String, Error> {
        let output = run(work, &["unzip", "-Z1", src])?;
        if !output.status.success() {
            return Err(Error::CommandFailed {
                cmd: "unzip",
                status: output.status.code(),
                stderr: Some(String::from_utf8_lossy(&output.stderr).trim().to_string()),
            });
        }
        Ok(String::from_utf8(output.stdout)?)
    }

    fn extract_unchecked(
        &self,
        run: RunFn,
        work: &str,
        src: &str,
        dst: &str,
        opt: &RunArgs,
    ) -> Result<Vec<String>, Error> {
        let mut cmd: Vec<String> = vec!["unzip".into()];

        // 対話を絶対に出さない（-o / -n を強制）
        cmd.push(if opt.overwrite { "-o" } else { "-n" }.into());

        cmd.push(src.into());
        cmd.push("-d".into());
        cmd.push(dst.into());

        let cmd_ref: Vec<&str> = cmd.iter().map(|s| s.as_str()).collect();
        let output = run(work, &cmd_ref)?;

        if !output.status.success() {
            return Err(Error::CommandFailed {
                cmd: "unzip",
                status: output.status.code(),
                stderr: Some(String::from_utf8_lossy(&output.stderr).trim().to_string()),
            });
        }

        Ok(parse_unzip_extracted_entries(&output.stdout))
    }
}
