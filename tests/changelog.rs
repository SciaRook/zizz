use std::fs;

#[test]
fn changelog_has_this_version() {
    let changelog = fs::read_to_string("CHANGELOG.md").unwrap();
    let heading = format!("## [{}]", env!("CARGO_PKG_VERSION"));

    assert!(
        changelog.contains(&heading),
        "CHANGELOG.md has no `{heading}` section"
    );
}
