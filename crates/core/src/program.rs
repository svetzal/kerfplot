//! Editable operations in one work coordinate system.
use super::*;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Program {
    pub version: u32,
    pub tool_diameter: f64,
    pub clearance: f64,
    pub operations: Vec<Cut>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cut {
    pub x: f64,
    pub y: f64,
    pub operation: Operation,
    pub origin: Origin,
    pub depth: f64,
    pub step_down: f64,
    pub feed: f64,
    pub entry_feed: f64,
    pub plunge_feed: f64,
    #[serde(default)]
    pub entry: Entry,
    #[serde(default)]
    pub plunge_capable: bool,
}

impl From<Job> for Cut {
    fn from(j: Job) -> Self {
        Self {
            x: 0.,
            y: 0.,
            operation: j.operation,
            origin: j.origin,
            depth: j.depth,
            step_down: j.step_down,
            feed: j.feed,
            entry_feed: j.entry_feed,
            plunge_feed: j.plunge_feed,
            entry: j.entry,
            plunge_capable: j.plunge_capable,
        }
    }
}

impl Program {
    pub fn job(&self, c: Cut) -> Job {
        Job {
            operation: c.operation,
            origin: c.origin,
            depth: c.depth,
            step_down: c.step_down,
            feed: c.feed,
            entry_feed: c.entry_feed,
            plunge_feed: c.plunge_feed,
            entry: c.entry,
            plunge_capable: c.plunge_capable,
            tool_diameter: self.tool_diameter,
            clearance: self.clearance,
        }
    }
}

impl From<Job> for Program {
    fn from(j: Job) -> Self {
        Self {
            version: 1,
            tool_diameter: j.tool_diameter,
            clearance: j.clearance,
            operations: vec![j.into()],
        }
    }
}
