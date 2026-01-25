use std::path::Path;

use extract::{
    ArchiveFormat, Error, RunArgs, extract_unchecked, get_extractor, list_entries,
    utils::path_safety::ensure_safe_entries_from_listing,
};

fn main() -> Result<(), Error> {
    extract()
}

fn extract(src: &str, dst: &str, opt: &RunArgs) -> Result<(), Error> {
    let fmt = ArchiveFormat::detect_from_path(Path::new(src))?;
    let ext = get_extractor(fmt);
    let entries = list_entries(ext.as_ref(), src)?;
    ensure_safe_entries_from_listing(&entries)?;
    extract_unchecked(ext.as_ref(), src, dst, opt)?;
    Ok(())
}
