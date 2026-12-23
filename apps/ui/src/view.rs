use crate::{Canvas, Color};

/// How long a box is along one axis.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Length {
    /// As long as its content.
    #[default]
    Hug,
    /// A share of the space left over in the parent.
    Fill,
    Fixed(f32),
}

/// Placement of children across the main axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BoxStyle {
    pub w: Length,
    pub h: Length,
    pub align: Align,
    pub gap: f32,
    pub pad: f32,
    pub bg: Option<Color>,
    pub border: Option<Color>,
    pub radius: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle {
    pub color: Color,
    pub size: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Axis {
    Row,
    Column,
}

pub(crate) enum Kind<M> {
    Box { axis: Axis, style: BoxStyle, children: Vec<Element<M>> },
    Text { text: String, style: TextStyle },
    Canvas(Canvas),
}

pub(crate) struct Element<M> {
    pub key: String,
    pub on_click: Option<M>,
    pub kind: Kind<M>,
}

/// Collects the children of one container.
pub struct View<M> {
    pub(crate) children: Vec<Element<M>>,
}

impl<M> View<M> {
    pub(crate) fn new() -> Self {
        Self { children: Vec::new() }
    }

    pub fn row(&mut self, key: &str, style: BoxStyle, build: impl FnOnce(&mut View<M>)) {
        self.container(key, Axis::Row, style, None, build);
    }

    pub fn col(&mut self, key: &str, style: BoxStyle, build: impl FnOnce(&mut View<M>)) {
        self.container(key, Axis::Column, style, None, build);
    }

    /// A clickable box around a label, sending `msg`.
    pub fn button(&mut self, key: &str, label: &str, msg: M, style: BoxStyle, text: TextStyle) {
        self.container(key, Axis::Row, style, Some(msg), |v| v.text("label", label, text));
    }

    /// A single line of text.
    pub fn text(&mut self, key: &str, text: &str, style: TextStyle) {
        self.push(key, None, Kind::Text { text: text.to_owned(), style });
    }

    pub fn canvas(&mut self, key: &str, (w, h): (f32, f32), draw: impl FnOnce(&mut Canvas)) {
        let mut canvas = Canvas::new(w, h);
        draw(&mut canvas);
        self.push(key, None, Kind::Canvas(canvas));
    }

    fn container(
        &mut self,
        key: &str,
        axis: Axis,
        style: BoxStyle,
        on_click: Option<M>,
        build: impl FnOnce(&mut View<M>),
    ) {
        let mut inner = View::new();
        build(&mut inner);
        self.push(key, on_click, Kind::Box { axis, style, children: inner.children });
    }

    fn push(&mut self, key: &str, on_click: Option<M>, kind: Kind<M>) {
        self.children.push(Element { key: key.to_owned(), on_click, kind });
    }
}
