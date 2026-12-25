//! Shared player-name and chat moderation rules.

use std::collections::BTreeSet;
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Scope {
    PlayerName,
    Chat,
}

pub struct Rule<Id> {
    pub id: Id,
    pub word: String,
    pub scopes: Vec<Scope>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum ValidationError<Id> {
    EmptyWord { id: Id },
    DuplicateId { id: Id },
    DuplicateWord { id: Id, scope: Scope },
}

pub struct Dictionary<Id> {
    rules: Vec<NormalizedRule<Id>>,
}

struct NormalizedRule<Id> {
    id: Id,
    word: String,
    scopes: BTreeSet<Scope>,
}

impl<Id: Clone + Ord> Dictionary<Id> {
    pub fn new(rules: &[Rule<Id>]) -> Result<Self, ValidationError<Id>> {
        let mut ids = BTreeSet::new();
        let mut normalized = Vec::with_capacity(rules.len());
        for rule in rules {
            let word: String = rule.word.nfkc().collect();
            if word.is_empty() {
                return Err(ValidationError::EmptyWord {
                    id: rule.id.clone(),
                });
            }
            if !ids.insert(&rule.id) {
                return Err(ValidationError::DuplicateId {
                    id: rule.id.clone(),
                });
            }
            normalized.push(NormalizedRule {
                id: rule.id.clone(),
                word,
                scopes: rule.scopes.iter().copied().collect(),
            });
        }
        normalized.sort_unstable_by(|left, right| left.id.cmp(&right.id));
        let mut terms = BTreeSet::new();
        for rule in &normalized {
            for &scope in &rule.scopes {
                if !terms.insert((rule.word.as_str(), scope)) {
                    return Err(ValidationError::DuplicateWord {
                        id: rule.id.clone(),
                        scope,
                    });
                }
            }
        }
        Ok(Self { rules: normalized })
    }
}

impl<Id> Dictionary<Id> {
    /// Returns the first matching rule ID in ID order. The input is left intact.
    pub fn matching_rule(&self, scope: Scope, input: &str) -> Option<&Id> {
        let normalized: String = input.nfkc().collect();
        self.rules
            .iter()
            .find(|rule| rule.scopes.contains(&scope) && normalized.contains(&rule.word))
            .map(|rule| &rule.id)
    }
}
