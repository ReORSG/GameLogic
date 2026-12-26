//! Shared player-name and chat moderation rules.

use std::collections::BTreeSet;
use unicode_normalization::UnicodeNormalization;

#[cfg(feature = "forbidden-word-source")]
mod source;
#[cfg(feature = "forbidden-word-source")]
pub use source::{Source, SourceError};

#[cfg_attr(
    feature = "forbidden-word-source",
    derive(serde::Deserialize, serde::Serialize)
)]
#[cfg_attr(feature = "forbidden-word-source", serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Scope {
    PlayerName,
    Chat,
}

impl Scope {
    const ALL: [Self; 2] = [Self::PlayerName, Self::Chat];

    fn index(self) -> usize {
        match self {
            Self::PlayerName => 0,
            Self::Chat => 1,
        }
    }
}

#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(
    feature = "forbidden-word-source",
    derive(serde::Deserialize, serde::Serialize)
)]
#[cfg_attr(feature = "forbidden-word-source", serde(deny_unknown_fields))]
pub struct Rule<Id> {
    pub id: Id,
    pub word: String,
    #[cfg_attr(feature = "forbidden-word-source", serde(rename = "targets"))]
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
    scopes: [bool; Scope::ALL.len()],
}

impl<Id: Clone + Ord> Dictionary<Id> {
    pub fn new(rules: &[Rule<Id>]) -> Result<Self, ValidationError<Id>> {
        let mut ids = BTreeSet::new();
        let mut normalized = Vec::with_capacity(rules.len());
        for rule in rules {
            let word: String = rule.word.nfkc().collect();
            if word.trim().is_empty() {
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
                scopes: Scope::ALL.map(|scope| rule.scopes.contains(&scope)),
            });
        }
        normalized.sort_unstable_by(|left, right| left.id.cmp(&right.id));
        let mut terms = BTreeSet::new();
        for rule in &normalized {
            for scope in Scope::ALL {
                if rule.scopes[scope.index()] && !terms.insert((rule.word.as_str(), scope)) {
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
            .find(|rule| rule.scopes[scope.index()] && normalized.contains(&rule.word))
            .map(|rule| &rule.id)
    }
}
