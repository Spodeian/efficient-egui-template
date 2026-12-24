use shared::{
    AppState, InvalidItem, Item, MAX_TITLE_CHARS, SITE,
    api::{InvalidItems, ItemSummary, MAX_ITEMS, summarize},
};
use spodeian_persist::{StoreState, VersionedSnapshot};

fn item(id: u64, title: &str, done: bool) -> Item {
    Item {
        id,
        title: title.into(),
        done,
    }
}

#[test]
fn adding_trims_the_title_and_never_reuses_a_live_id() {
    let mut state = AppState::default();
    state.add("  first ").unwrap();
    state.add("second").unwrap();
    state.remove(1);
    state.add("third").unwrap();
    assert_eq!(
        state.items,
        [item(2, "second", false), item(3, "third", false)]
    );
}

#[test]
fn a_bad_title_is_refused_and_changes_nothing() {
    let mut state = AppState::default();
    assert_eq!(state.add("   "), Err(InvalidItem::EmptyTitle));
    assert_eq!(
        state.add(&"é".repeat(MAX_TITLE_CHARS + 1)),
        Err(InvalidItem::LongTitle)
    );
    assert!(state.add(&"é".repeat(MAX_TITLE_CHARS)).is_ok());
    assert_eq!(state.items.len(), 1);
}

#[test]
fn saved_data_with_missing_fields_still_loads() {
    let state = AppState::migrate(1, serde_json::json!({})).unwrap();
    assert_eq!(state, AppState::default());
    let snapshot = VersionedSnapshot::new(AppState::SCHEMA, 0.0, state);
    assert!(serde_json::to_string(&snapshot).unwrap().contains("items"));
}

#[test]
fn a_summary_counts_and_validates() {
    let items = [item(1, "a", true), item(2, "b", false)];
    assert_eq!(summarize(&items), Ok(ItemSummary { total: 2, done: 1 }));
    assert_eq!(
        summarize(&[item(1, "a", false), item(1, "b", false)]),
        Err(InvalidItems::DuplicateId { index: 1 })
    );
    assert_eq!(
        summarize(&[item(1, " ", false)]),
        Err(InvalidItems::Item {
            index: 0,
            reason: InvalidItem::EmptyTitle
        })
    );
    let many: Vec<Item> = (0..=MAX_ITEMS as u64)
        .map(|i| item(i, "a", false))
        .collect();
    assert_eq!(summarize(&many), Err(InvalidItems::TooMany));
}

#[test]
fn the_manifest_is_valid() {
    SITE.validate();
}
