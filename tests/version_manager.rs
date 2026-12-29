
use semver::Version;
use rust_changelogs::{Config, VersionManager};
use itertools::Itertools;

#[test]
fn version_weights() {
    let config = Config::new();
    let version_manager = VersionManager::new(config);

    let versions = vec![
        Version::parse("1.90.0").unwrap(),
        Version::parse("1.85.1").unwrap(),
        Version::parse("1.1.0").unwrap(),
        Version::parse("1.0.0").unwrap(),
        Version::parse("1.0.0-alpha.2").unwrap(),
        Version::parse("1.0.0-alpha").unwrap(),
        Version::parse("0.12.0").unwrap(),
    ];

    let weights: Vec<_> = versions.iter()
        .map(|v| (v, version_manager.determine_weight(v)))
        .sorted_by(|a, b| a.1.cmp(&b.1))
        .map(|(v, _)| v)
        .collect();

    for (index, version) in weights.into_iter().enumerate() {
        assert_eq!(version, &versions[index]);
    }
}

#[test]
fn parse_changelogs_keeps_reference_link_definitions() {
    let version_manager = VersionManager::new(Config::new());
    // The older section uses a reference link whose definition only
    // appears in the newer section, as with [platform-support-doc]
    // in rust-lang/rust's RELEASES.md.
    let body = "\
Version 1.74.0 (2025-01-01)
===========================

See the [platform support page][platform-support-doc].

[platform-support-doc]: https://example.com/platform-support

Version 1.73.0 (2024-12-01)
===========================

See the [platform support page][platform-support-doc] and [other][].

[other]: https://example.com/other
";
    let changelogs = version_manager.parse_changelogs(body);

    let older = &changelogs[&Version::parse("1.73.0").unwrap()].0;
    assert_eq!(
        older.matches("[platform-support-doc]: https://example.com/platform-support").count(),
        1,
        "older changelog should carry the missing definition: {older}"
    );
    assert_eq!(older.matches("[other]: https://example.com/other").count(), 1);

    let newer = &changelogs[&Version::parse("1.74.0").unwrap()].0;
    assert_eq!(
        newer.matches("[platform-support-doc]: https://example.com/platform-support").count(),
        1,
        "definition should not be duplicated: {newer}"
    );
}
