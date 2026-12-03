// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-help: arch help component model.
//!
//! Real implementation: helps, events, validation, deterministic storage.
//! Replaces the placeholder stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Help {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    pub subject: String,
    pub detail: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArchHelpError {
    EmptyHelpName,
    DuplicateHelp(String),
    EmptyEventSubject,
}

impl fmt::Display for ArchHelpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyHelpName => write!(f, "help name must not be empty"),
            Self::DuplicateHelp(id) => write!(f, "duplicate help {:?}", id),
            Self::EmptyEventSubject => write!(f, "event subject must not be empty"),
        }
    }
}

impl std::error::Error for ArchHelpError {}

pub struct ArchHelp {
    pub name: String,
    helps: BTreeMap<String, Help>,
    events: BTreeMap<String, Event>,
}

impl ArchHelp {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            helps: BTreeMap::new(),
            events: BTreeMap::new(),
        }
    }

    pub fn add_help(&mut self, item: Help) -> Result<(), ArchHelpError> {
        if item.name.trim().is_empty() {
            return Err(ArchHelpError::EmptyHelpName);
        }
        let id = item.id.clone();
        if self.helps.contains_key(&id) {
            return Err(ArchHelpError::DuplicateHelp(id.clone()));
        }
        self.helps.insert(id, item);
        Ok(())
    }

    pub fn help_count(&self) -> usize {
        self.helps.len()
    }

    pub fn get_help(&self, id: &str) -> Option<&Help> {
        self.helps.get(id)
    }

    pub fn add_event(&mut self, event: Event) -> Result<(), ArchHelpError> {
        if event.subject.trim().is_empty() {
            return Err(ArchHelpError::EmptyEventSubject);
        }
        self.events.insert(event.id.clone(), event);
        Ok(())
    }

    pub fn event_count(&self) -> usize {
        self.events.len()
    }

    pub fn get_event(&self, id: &str) -> Option<&Event> {
        self.events.get(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_help(id: &str, name: &str) -> Help {
        Help {
            id: id.into(),
            name: name.into(),
            kind: "default".into(),
            detail: String::new(),
        }
    }

    #[test]
    fn test_create() {
        let m = ArchHelp::new("ArchHelp");
        assert_eq!(m.name, "ArchHelp");
        assert_eq!(m.help_count(), 0);
        assert_eq!(m.event_count(), 0);
    }

    #[test]
    fn test_add_help() {
        let mut m = ArchHelp::new("ArchHelp");
        m.add_help(sample_help("a1", "Alpha")).unwrap();
        assert_eq!(m.help_count(), 1);
        assert!(m.get_help("a1").is_some());
    }

    #[test]
    fn test_empty_name_rejected() {
        let mut m = ArchHelp::new("ArchHelp");
        assert!(m.add_help(sample_help("x", "   ")).is_err());
    }

    #[test]
    fn test_duplicate_rejected() {
        let mut m = ArchHelp::new("ArchHelp");
        m.add_help(sample_help("x", "One")).unwrap();
        assert!(m.add_help(sample_help("x", "Two")).is_err());
    }

    #[test]
    fn test_event_validation() {
        let mut m = ArchHelp::new("ArchHelp");
        let bad = Event { id: "e1".into(), subject: "".into(), detail: String::new(), timestamp: 0 };
        assert!(m.add_event(bad).is_err());
        let good = Event { id: "e1".into(), subject: "boot".into(), detail: String::new(), timestamp: 1 };
        m.add_event(good).unwrap();
        assert_eq!(m.event_count(), 1);
    }
}
