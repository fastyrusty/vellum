//! CommandRegistry and UndoStack with coalescing for drags and NumberField scrubs.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommandId(pub String);

impl CommandId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum CommandPayload {
    None,
    Text(String),
    Number(f64),
    Pair(f64, f64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandEffect {
    Redraw,
    StatusMessage(String),
    SelectionChanged,
    DocumentDirty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandSpec {
    pub id: CommandId,
    pub label: String,
    pub shortcut: Option<String>,
    pub category: String,
}

type CommandHandler<H> = Box<dyn Fn(&mut H, CommandPayload) -> Vec<CommandEffect>>;

pub struct CommandRegistry<H> {
    specs: BTreeMap<CommandId, CommandSpec>,
    handlers: BTreeMap<CommandId, CommandHandler<H>>,
}

impl<H> Default for CommandRegistry<H> {
    fn default() -> Self {
        Self::new()
    }
}

impl<H> CommandRegistry<H> {
    pub fn new() -> Self {
        Self {
            specs: BTreeMap::new(),
            handlers: BTreeMap::new(),
        }
    }

    pub fn register<F>(&mut self, spec: CommandSpec, handler: F)
    where
        F: Fn(&mut H, CommandPayload) -> Vec<CommandEffect> + 'static,
    {
        let id = spec.id.clone();
        self.specs.insert(id.clone(), spec);
        self.handlers.insert(id, Box::new(handler));
    }

    pub fn specs(&self) -> Vec<&CommandSpec> {
        self.specs.values().collect()
    }

    pub fn search(&self, query: &str) -> Vec<&CommandSpec> {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.specs();
        }
        self.specs
            .values()
            .filter(|s| {
                s.label.to_ascii_lowercase().contains(&q)
                    || s.id.0.to_ascii_lowercase().contains(&q)
                    || s.category.to_ascii_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn dispatch(
        &self,
        host: &mut H,
        id: &CommandId,
        payload: CommandPayload,
    ) -> Option<Vec<CommandEffect>> {
        let handler = self.handlers.get(id)?;
        Some(handler(host, payload))
    }
}

pub trait ReversibleAction<H> {
    fn label(&self) -> &str;
    fn coalesce_key(&self) -> Option<&str> {
        None
    }
    fn apply(&self, host: &mut H);
    fn invert(&self, host: &mut H);
    /// Merge a newer action with the same coalesce key into `self`.
    fn merge_with(&mut self, _newer: &dyn ReversibleAction<H>) -> bool {
        false
    }
}

pub struct UndoStack<H> {
    past: Vec<Box<dyn ReversibleAction<H>>>,
    future: Vec<Box<dyn ReversibleAction<H>>>,
    max_depth: usize,
}

impl<H> Default for UndoStack<H> {
    fn default() -> Self {
        Self::new(200)
    }
}

impl<H> UndoStack<H> {
    pub fn new(max_depth: usize) -> Self {
        Self {
            past: Vec::new(),
            future: Vec::new(),
            max_depth: max_depth.max(1),
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    pub fn undo_len(&self) -> usize {
        self.past.len()
    }

    pub fn redo_len(&self) -> usize {
        self.future.len()
    }

    /// Apply an action, coalescing with the top of the stack when keys match.
    pub fn execute(&mut self, host: &mut H, action: Box<dyn ReversibleAction<H>>) {
        action.apply(host);
        self.future.clear();
        if let (Some(prev), Some(new_key)) = (self.past.last_mut(), action.coalesce_key())
            && prev.coalesce_key() == Some(new_key)
            && prev.merge_with(action.as_ref())
        {
            return;
        }
        self.past.push(action);
        if self.past.len() > self.max_depth {
            self.past.remove(0);
        }
    }

    pub fn undo(&mut self, host: &mut H) -> bool {
        let Some(action) = self.past.pop() else {
            return false;
        };
        action.invert(host);
        self.future.push(action);
        true
    }

    pub fn redo(&mut self, host: &mut H) -> bool {
        let Some(action) = self.future.pop() else {
            return false;
        };
        action.apply(host);
        self.past.push(action);
        true
    }
}
