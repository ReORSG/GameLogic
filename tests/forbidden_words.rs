use game_logic::forbidden_words::{Dictionary, Rule, Scope, ValidationError};

fn rule(id: u32, word: &str, scopes: &[Scope]) -> Rule<u32> {
    Rule {
        id,
        word: word.into(),
        scopes: scopes.to_vec(),
    }
}

#[test]
fn scoped_match_keeps_id_order_and_normalizes_both_sides() {
    use Scope::{Chat, PlayerName};
    let rules = [
        rule(3, "AB", &[PlayerName, PlayerName]),
        rule(1, "Ｂ", &[PlayerName]),
        rule(2, "AB", &[Chat]),
        rule(4, "unscoped", &[]),
    ];
    let dictionary = Dictionary::new(&rules).unwrap();
    assert_eq!(
        dictionary.matching_rule(PlayerName, "preＡＢpost"),
        Some(&1)
    );
    assert_eq!(dictionary.matching_rule(Chat, "preＡＢpost"), Some(&2));
    assert_eq!(dictionary.matching_rule(PlayerName, "unscoped"), None);
    assert_eq!(dictionary.matching_rule(Chat, "unscoped"), None);
}

#[test]
fn duplicate_normalized_terms_report_the_first_scope_in_order() {
    use Scope::{Chat, PlayerName};
    let rules = [
        rule(9, "Ａ", &[Chat, PlayerName]),
        rule(2, "A", &[PlayerName, Chat]),
    ];
    assert!(matches!(
        Dictionary::new(&rules),
        Err(ValidationError::DuplicateWord {
            id: 9,
            scope: PlayerName
        })
    ));
}
