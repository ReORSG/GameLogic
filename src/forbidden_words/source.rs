use super::{Dictionary, Rule, ValidationError};

#[derive(Clone, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub schema_version: u32,
    pub dictionary_version: u32,
    pub last_rule_id: u32,
    pub rules: Vec<Rule<u32>>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum SourceError {
    SchemaVersion,
    DictionaryVersion,
    InvalidId(u32),
    InvalidTargets(u32),
    Rule(ValidationError<u32>),
}

impl Source {
    pub const SCHEMA_VERSION: u32 = 1;

    pub fn empty() -> Self {
        Self {
            schema_version: Self::SCHEMA_VERSION,
            dictionary_version: 1,
            last_rule_id: 0,
            rules: Vec::new(),
        }
    }

    pub fn compile(&self) -> Result<Dictionary<u32>, SourceError> {
        if self.schema_version != Self::SCHEMA_VERSION {
            return Err(SourceError::SchemaVersion);
        }
        if self.dictionary_version == 0 {
            return Err(SourceError::DictionaryVersion);
        }
        for rule in &self.rules {
            if rule.id == 0 || rule.id > self.last_rule_id {
                return Err(SourceError::InvalidId(rule.id));
            }
            if rule.scopes.is_empty()
                || rule.scopes.len() > 2
                || (rule.scopes.len() == 2 && rule.scopes[0] == rule.scopes[1])
            {
                return Err(SourceError::InvalidTargets(rule.id));
            }
        }
        Dictionary::new(&self.rules).map_err(SourceError::Rule)
    }

    pub fn sort(&mut self) {
        self.rules.sort_unstable_by_key(|rule| rule.id);
        for rule in &mut self.rules {
            rule.scopes.sort_unstable();
        }
    }
}
