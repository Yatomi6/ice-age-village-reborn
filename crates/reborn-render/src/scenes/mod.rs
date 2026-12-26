//! Declarative inspection layouts. Coordinates and input share the same projection.
//! See research/46-scenes-render.md for the distinction between measurements and flow.
use crate::{Effect, Rect, Transition, Viewport};

mod catalog;
mod preview;
#[cfg(test)]
mod tests;
pub use catalog::Screen;

/// Navigation requests and application-defined commands. Commands never run gameplay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Open(Screen),
    Back,
    Command(String),
}

/// A panel stacks children in paint order. Rows and columns divide space equally.
/// A box is relative to its allocated cell in reference pixels, clipped to that cell.
#[derive(Clone, Debug)]
pub enum Node {
    Panel(Vec<Node>),
    Row(Vec<Node>),
    Column(Vec<Node>),
    Boxed(Rect, Box<Node>),
    Text(String),
    Sprite(String),
    Button {
        label: String,
        action: Action,
        enabled: bool,
    },
}

impl Node {
    pub fn button(label: impl Into<String>, action: Action) -> Self {
        Self::Button {
            label: label.into(),
            action,
            enabled: true,
        }
    }

    pub fn at(self, rect: Rect) -> Self {
        Self::Boxed(rect, Box::new(self))
    }

    fn flow(children: Vec<Node>, axis: usize, rect: Rect, output: &mut Vec<Element>) {
        let count = children.len() as f32;
        let edge = |i: usize| rect.size[axis] * (i as f32 / count);
        for (i, child) in children.into_iter().enumerate() {
            let mut cell = rect;
            cell.origin[axis] += edge(i);
            cell.size[axis] = edge(i + 1) - edge(i);
            child.arrange(cell, output);
        }
    }

    fn arrange(self, rect: Rect, output: &mut Vec<Element>) {
        let kind = match self {
            Self::Boxed(local, child) => {
                let mut bounds = rect;
                for i in 0..2 {
                    let start = local.origin[i];
                    let length = local.size[i];
                    if !start.is_finite() || !length.is_finite() {
                        return;
                    }
                    let end = (start + length).min(rect.size[i]);
                    let start = start.max(0.);
                    if end <= start {
                        return;
                    }
                    bounds.origin[i] += start;
                    bounds.size[i] = end - start;
                }
                child.arrange(bounds, output);
                return;
            }
            Self::Panel(children) => {
                output.push(Element {
                    rect,
                    kind: Kind::Panel,
                });
                for child in children {
                    child.arrange(rect, output);
                }
                return;
            }
            Self::Row(children) => return Self::flow(children, 0, rect, output),
            Self::Column(children) => return Self::flow(children, 1, rect, output),
            Self::Text(s) => Kind::Text(s),
            Self::Sprite(key) => Kind::Sprite(key),
            Self::Button {
                label,
                action,
                enabled,
            } => Kind::Button {
                label,
                action,
                enabled,
            },
        };
        output.push(Element { rect, kind });
    }
}

/// Resolved primitives for a client renderer. Sprite strings are caller-owned keys.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Panel,
    Text(String),
    Sprite(String),
    Button {
        label: String,
        action: Action,
        enabled: bool,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    pub rect: Rect,
    pub kind: Kind,
}

impl Element {
    pub fn action(&self) -> Option<&Action> {
        match &self.kind {
            Kind::Button {
                enabled: true,
                action,
                ..
            } => Some(action),
            _ => None,
        }
    }
}

/// Compiled layout with stable indices into the painter's list.
#[derive(Clone, Debug)]
pub struct Scene {
    pub screen: Screen,
    elements: Vec<Element>,
    focus: Option<usize>,
}

impl Scene {
    pub const REFERENCE: [u32; 2] = [938, 522];

    pub fn new(screen: Screen, root: Node) -> Self {
        let mut elements = vec![];
        root.arrange(
            Rect {
                origin: [0.; 2],
                size: Self::REFERENCE.map(|n| n as f32),
            },
            &mut elements,
        );
        let focus = elements.iter().position(|e| e.action().is_some());
        Self {
            screen,
            elements,
            focus,
        }
    }

    pub fn elements(&self) -> &[Element] {
        &self.elements
    }
    /// Update live availability without resetting the current selection.
    pub fn enable_command(&mut self, command: &str, available: bool) {
        for element in &mut self.elements {
            if let Kind::Button {
                action: Action::Command(id),
                enabled,
                ..
            } = &mut element.kind
            {
                if id == command {
                    *enabled = available;
                }
            }
        }
        if self.activate().is_none() {
            self.focus = self.elements.iter().position(|e| e.action().is_some());
        }
    }

    pub fn focus(&self) -> Option<usize> {
        self.focus
    }
    pub fn activate(&self) -> Option<&Action> {
        self.elements.get(self.focus?)?.action()
    }

    /// Wrap in declaration order, skipping disabled and decorative elements.
    pub fn cycle(&mut self, reverse: bool) {
        let Some(mut i) = self.focus else { return };
        let n = self.elements.len();
        let step = if reverse { n - 1 } else { 1 };
        loop {
            i = (i + step) % n;
            if self.elements[i].action().is_some() {
                self.focus = Some(i);
                return;
            }
        }
    }

    /// Topmost button wins. Disabled buttons block clicks. Misses preserve focus.
    /// Input is in window pixels, with right and bottom edges excluded.
    pub fn click(&mut self, point: [f32; 2], window: [u32; 2]) -> Option<&Action> {
        let view = Viewport::new(Self::REFERENCE, window)?;
        let i = self.elements.iter().rposition(|element| {
            let rect = view.project(element.rect);
            matches!(element.kind, Kind::Button { .. })
                && (0..2)
                    .all(|a| point[a] >= rect.origin[a] && point[a] < rect.origin[a] + rect.size[a])
        })?;
        let action = self.elements[i].action()?;
        self.focus = Some(i);
        Some(action)
    }
}

/// Screen history. The caller supplies elapsed time since the last successful change.
/// Input always targets the destination. Back restores the previous focus.
pub struct Navigation {
    current: Scene,
    history: Vec<Scene>,
    closing: Option<Scene>,
}

impl Navigation {
    pub fn new(scene: Scene) -> Self {
        Self {
            current: scene,
            history: vec![],
            closing: None,
        }
    }

    pub fn current(&self) -> &Scene {
        &self.current
    }
    pub fn current_mut(&mut self) -> &mut Scene {
        &mut self.current
    }

    /// Follow catalog links or return a command to the host. A root Back is a no-op.
    /// For data-bound destinations, match the action and use `open` directly.
    pub fn dispatch(&mut self, action: Action) -> Option<String> {
        match action {
            Action::Open(screen) => self.open(screen.scene()),
            Action::Back => {
                self.back();
            }
            Action::Command(key) => return Some(key),
        }
        None
    }

    pub fn open(&mut self, scene: Scene) {
        self.closing = None;
        self.history
            .push(std::mem::replace(&mut self.current, scene));
    }

    pub fn back(&mut self) -> bool {
        let Some(previous) = self.history.pop() else {
            return false;
        };
        self.closing = Some(std::mem::replace(&mut self.current, previous));
        true
    }

    /// Paint the stable base followed by the moving panel, omitting hidden layers.
    pub fn layers(&self, transition: Transition, elapsed_ms: u64) -> Vec<(&Scene, Effect)> {
        let (base, panel, opening) = if let Some(old) = &self.closing {
            (&self.current, old, false)
        } else if let Some(old) = self.history.last() {
            (old, &self.current, true)
        } else {
            return vec![(&self.current, Effect::VISIBLE)];
        };
        let effect = transition.sample(elapsed_ms, opening);
        let mut layers = vec![];
        if effect.alpha < 1. {
            layers.push((base, Effect::VISIBLE));
        }
        if effect.alpha > 0. {
            layers.push((panel, effect));
        }
        layers
    }
}
