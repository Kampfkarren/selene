use super::ALL_LINTS;
use std::{fs, path::Path};

#[test]
fn every_lint_is_documented() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/src");
    let summary = fs::read_to_string(docs.join("SUMMARY.md")).unwrap();
    let mut problems = Vec::new();

    for lint in ALL_LINTS.iter() {
        if !docs.join(format!("lints/{lint}.md")).exists() {
            problems.push(format!("docs/src/lints/{lint}.md does not exist"));
        }

        // mdBook does not generate pages that aren't in SUMMARY.md
        if !summary.contains(&format!("[{lint}](./lints/{lint}.md)")) {
            problems.push(format!("{lint} is missing from docs/src/SUMMARY.md"));
        }
    }

    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}
