//! Collector and process-control traits.
//! Implements: SSS020, SSS023

use crate::error::{ActionError, ActionOutcome, CollectError};
use crate::model::process::{ProcessAction, ProcessKey};
use crate::model::snapshot::{SampleRequest, SystemSnapshot};

pub mod fake;
pub mod linux;

pub trait Collector: Send {
    fn collect(&mut self, request: &SampleRequest) -> Result<SystemSnapshot, CollectError>;
}

pub trait ProcessController: Send {
    fn execute(
        &mut self,
        target: ProcessKey,
        action: ProcessAction,
    ) -> Result<ActionOutcome, ActionError>;
}

pub const ACTION_QUEUE_CAP: usize = 8;

#[derive(Debug, Default)]
pub struct ActionQueue {
    items: std::collections::VecDeque<(ProcessKey, ProcessAction)>,
}

impl ActionQueue {
    pub fn push(&mut self, key: ProcessKey, action: ProcessAction) -> Result<(), ActionError> {
        if self.items.len() >= ACTION_QUEUE_CAP {
            return Err(ActionError::Busy);
        }
        if self
            .items
            .iter()
            .any(|(k, a)| *k == key && *a == action && action.needs_confirmation())
        {
            return Err(ActionError::Busy);
        }
        self.items.push_back((key, action));
        Ok(())
    }

    pub fn pop(&mut self) -> Option<(ProcessKey, ProcessAction)> {
        self.items.pop_front()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod queue_tests {
    use super::*;

    #[test]
    fn saturated_queue_is_explicit() {
        // T-033
        let mut q = ActionQueue::default();
        let key = ProcessKey {
            pid: 3,
            start_ticks: 1,
        };
        for _ in 0..ACTION_QUEUE_CAP {
            q.push(key, ProcessAction::Resume).unwrap();
        }
        assert_eq!(q.push(key, ProcessAction::Resume), Err(ActionError::Busy));
        assert_eq!(q.len(), ACTION_QUEUE_CAP);
        q.pop();
        q.push(key, ProcessAction::Terminate).unwrap();
        assert_eq!(
            q.push(key, ProcessAction::Terminate),
            Err(ActionError::Busy)
        );
    }
}
