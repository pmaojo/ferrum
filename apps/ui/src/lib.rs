//! Declarative UI core using only the standard library.
//!
//! State goes through a plain view function into a tree of keyed elements.
//! Laying the tree out gives a [`Scene`], which can be linted, clicked and
//! exported to SVG without a window, so a UI is testable headlessly.
//!
//! The themes, gesture maths, meter ballistics and hardware controls are
//! ported from Sinter Kit's `sinter_ui` package.

mod canvas;
mod controls;
mod gesture;
mod layout;
mod lint;
mod svg;
mod theme;
mod view;

pub use canvas::{Canvas, Point, Shape};
pub use controls::{fader, knob, led, vu_meter};
pub use gesture::{apply_step, apply_vertical_drag, DragPrecision, GestureConfig, VuBallistics};
pub use layout::{Content, Placed, Rect, Scene};
pub use lint::{lint_layout, Finding, FindingKind};
pub use theme::{Color, Theme};
pub use view::{Align, BoxStyle, Length, TextStyle, View};

/// State, view and update wired together, driven without a window.
pub struct App<S, M> {
    pub state: S,
    pub width: f32,
    pub height: f32,
    view: fn(&S, &mut View<M>),
    update: fn(&mut S, M),
}

impl<S, M: Clone> App<S, M> {
    pub fn new(
        state: S,
        (width, height): (f32, f32),
        view: fn(&S, &mut View<M>),
        update: fn(&mut S, M),
    ) -> Self {
        Self { state, width, height, view, update }
    }

    /// Lay out the current state.
    pub fn scene(&self) -> Scene<M> {
        Scene::build(self.width, self.height, |v| (self.view)(&self.state, v))
    }

    /// Click at a position; returns whether an element handled it.
    pub fn click(&mut self, x: f32, y: f32) -> bool {
        let Some(msg) = self.scene().hit(x, y).cloned() else {
            return false;
        };
        (self.update)(&mut self.state, msg);
        true
    }
}
