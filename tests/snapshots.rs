use laravel::feature::flag;
use laravel_feature_snapshots::{FlagState, Snapshot, SnapshotError};
use serde_json::json;

#[flag(name = "checkout.enabled")]
fn checkout() -> bool {
    false
}

#[flag]
fn banner() -> Option<String> {
    None
}

#[test]
fn records_typed_flags_under_their_registered_names() {
    let mut snapshot = Snapshot::new();
    snapshot.record_flag(checkout, false).unwrap();
    snapshot
        .record_flag(banner, Some("holiday".to_owned()))
        .unwrap();
    assert_eq!(snapshot.get("checkout.enabled"), Some(&FlagState::Inactive));
    assert_eq!(
        snapshot.get("banner"),
        Some(&FlagState::Value(json!("holiday")))
    );
}

#[test]
fn compares_additions_removals_and_updates_in_name_order() {
    let mut baseline = Snapshot::new();
    baseline.insert("removed", FlagState::Inactive).unwrap();
    baseline.insert("changed", FlagState::Enabled).unwrap();
    baseline.insert("unchanged", FlagState::Inactive).unwrap();
    let mut current = Snapshot::new();
    current.insert("added", FlagState::Inactive).unwrap();
    current.insert("changed", FlagState::Inactive).unwrap();
    current.insert("unchanged", FlagState::Inactive).unwrap();

    let delta = baseline.diff(&current);
    assert_eq!(
        delta.iter().map(|change| change.name).collect::<Vec<_>>(),
        ["added", "changed", "removed"]
    );
    assert_eq!(delta[0].before, None);
    assert_eq!(delta[1].after, Some(&FlagState::Inactive));
    assert_eq!(delta[2].after, None);
}

#[test]
fn serializes_deterministically_and_round_trips() {
    let unsorted = r#"[{"name":"z","state":{"state":"inactive"}},{"name":"a","state":{"state":"value","value":{"z":1,"a":2}}}]"#;
    let snapshot: Snapshot = serde_json::from_str(unsorted).unwrap();
    let sorted = r#"[{"name":"a","state":{"state":"value","value":{"a":2,"z":1}}},{"name":"z","state":{"state":"inactive"}}]"#;
    assert_eq!(serde_json::to_string(&snapshot).unwrap(), sorted);
    assert_eq!(serde_json::from_str::<Snapshot>(sorted).unwrap(), snapshot);
}

#[test]
fn duplicates_and_invalid_names_fail() {
    let mut snapshot = Snapshot::new();
    assert!(matches!(
        snapshot.insert("two words", FlagState::Inactive),
        Err(SnapshotError::InvalidName)
    ));
    snapshot.insert("name", FlagState::Inactive).unwrap();
    assert!(matches!(
        snapshot.insert("name", FlagState::Enabled),
        Err(SnapshotError::Duplicate(_))
    ));
    assert_eq!(snapshot.get("name"), Some(&FlagState::Inactive));
    let duplicates = r#"[{"name":"name","state":{"state":"inactive"}},{"name":"name","state":{"state":"enabled"}}]"#;
    assert!(serde_json::from_str::<Snapshot>(duplicates).is_err());
}
