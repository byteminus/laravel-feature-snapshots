//! Capture and compare resolved feature values for a chosen Laravel scope.
#![forbid(unsafe_code)]

use laravel::feature::Feature;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fmt;

/// A flag's captured state. An active rich value can contain any JSON value.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", content = "value", rename_all = "snake_case")]
pub enum FlagState {
    Inactive,
    Enabled,
    Value(Value),
}

/// Converts a resolved Laravel flag value to its snapshot representation.
pub trait SnapshotValue {
    fn into_state(self) -> Result<FlagState, serde_json::Error>;
}

impl SnapshotValue for bool {
    fn into_state(self) -> Result<FlagState, serde_json::Error> {
        Ok(if self {
            FlagState::Enabled
        } else {
            FlagState::Inactive
        })
    }
}

impl<T: Serialize> SnapshotValue for Option<T> {
    fn into_state(self) -> Result<FlagState, serde_json::Error> {
        self.map_or(Ok(FlagState::Inactive), |value| {
            serde_json::to_value(value).map(FlagState::Value)
        })
    }
}

#[derive(Debug)]
pub enum SnapshotError {
    InvalidName,
    Duplicate(String),
    InvalidValue(serde_json::Error),
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName => {
                f.write_str("feature name must be nonempty and contain no whitespace")
            }
            Self::Duplicate(name) => write!(f, "feature {name:?} already exists in this snapshot"),
            Self::InvalidValue(error) => {
                write!(f, "feature value could not be serialized: {error}")
            }
        }
    }
}

impl std::error::Error for SnapshotError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidValue(error) => Some(error),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Entry {
    name: String,
    state: FlagState,
}

/// Feature states stored in feature-name order for stable JSON and diffs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Vec<Entry>")]
pub struct Snapshot(Vec<Entry>);

impl Snapshot {
    pub fn new() -> Self {
        Self::default()
    }

    /// Save the result of resolving a typed Laravel flag.
    pub fn record_flag<F: Feature>(
        &mut self,
        _flag: F,
        value: F::Value,
    ) -> Result<(), SnapshotError>
    where
        F::Value: SnapshotValue,
    {
        self.insert(
            F::NAME,
            value.into_state().map_err(SnapshotError::InvalidValue)?,
        )
    }

    /// Insert a resolved state by name. Inserting a duplicate is an error.
    pub fn insert(
        &mut self,
        name: impl Into<String>,
        mut state: FlagState,
    ) -> Result<(), SnapshotError> {
        let name = name.into();
        if name.is_empty() || name.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
            return Err(SnapshotError::InvalidName);
        }
        match self.0.binary_search_by(|entry| entry.name.cmp(&name)) {
            Ok(_) => Err(SnapshotError::Duplicate(name)),
            Err(index) => {
                if let FlagState::Value(value) = &mut state {
                    value.sort_all_objects();
                }
                self.0.insert(index, Entry { name, state });
                Ok(())
            }
        }
    }

    pub fn get(&self, name: &str) -> Option<&FlagState> {
        self.0
            .binary_search_by(|entry| entry.name.as_str().cmp(name))
            .ok()
            .map(|index| &self.0[index].state)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &FlagState)> {
        self.0
            .iter()
            .map(|entry| (entry.name.as_str(), &entry.state))
    }

    /// Return additions, removals, and changed values in feature-name order.
    pub fn diff<'a>(&'a self, newer: &'a Self) -> Vec<Change<'a>> {
        let names: BTreeSet<_> = self
            .iter()
            .chain(newer.iter())
            .map(|(name, _)| name)
            .collect();
        names
            .into_iter()
            .filter_map(|name| {
                let before = self.get(name);
                let after = newer.get(name);
                (before != after).then_some(Change {
                    name,
                    before,
                    after,
                })
            })
            .collect()
    }
}

impl TryFrom<Vec<Entry>> for Snapshot {
    type Error = SnapshotError;

    fn try_from(entries: Vec<Entry>) -> Result<Self, Self::Error> {
        let mut snapshot = Self::new();
        for Entry { name, state } in entries {
            snapshot.insert(name, state)?;
        }
        Ok(snapshot)
    }
}

/// A missing side represents an addition or removal. The inactive state is explicit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Change<'a> {
    pub name: &'a str,
    pub before: Option<&'a FlagState>,
    pub after: Option<&'a FlagState>,
}
