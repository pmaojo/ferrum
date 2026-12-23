use crate::view::{Align, Axis, BoxStyle, Element, Kind, Length, TextStyle, View};
use crate::{Canvas, Color};

/// Advance of one character relative to the font size. Text is monospace so
/// it can be measured without a font file.
const CHAR_ADVANCE: f32 = 0.6;
const LINE_HEIGHT: f32 = 1.25;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    Box { bg: Option<Color>, border: Option<Color>, radius: f32 },
    Text { text: String, style: TextStyle },
    Canvas(Canvas),
}

/// An element with its final position.
#[derive(Debug, Clone)]
pub struct Placed<M> {
    /// Keys from the root, joined with `/`.
    pub path: String,
    pub rect: Rect,
    /// Index of the parent in [`Scene::elements`].
    pub parent: Option<usize>,
    pub content: Content,
    pub on_click: Option<M>,
}

/// A laid-out view. Parents come before their children, which is paint order.
#[derive(Debug, Clone)]
pub struct Scene<M> {
    pub width: f32,
    pub height: f32,
    pub elements: Vec<Placed<M>>,
}

impl<M> Scene<M> {
    /// Build a view and lay it out as a column filling `width` x `height`.
    pub fn build(width: f32, height: f32, view: impl FnOnce(&mut View<M>)) -> Self {
        let mut root = View::new();
        view(&mut root);
        let mut elements = Vec::new();
        let area = Rect { x: 0.0, y: 0.0, w: width, h: height };
        place_children(root.children, Axis::Column, &BoxStyle::default(), area, "", None, &mut elements);
        Self { width, height, elements }
    }

    /// The message of the topmost clickable element at a position.
    pub fn hit(&self, x: f32, y: f32) -> Option<&M> {
        self.elements
            .iter()
            .rev()
            .filter(|e| e.rect.contains(x, y))
            .find_map(|e| e.on_click.as_ref())
    }

    pub fn find(&self, path: &str) -> Option<&Placed<M>> {
        self.elements.iter().find(|e| e.path == path)
    }
}

/// Natural size of an element; `Fill` counts as its content.
fn measure<M>(element: &Element<M>) -> (f32, f32) {
    match &element.kind {
        Kind::Text { text, style } => (
            text.chars().count() as f32 * style.size * CHAR_ADVANCE,
            style.size * LINE_HEIGHT,
        ),
        Kind::Canvas(canvas) => (canvas.width, canvas.height),
        Kind::Box { axis, style, children } => {
            let gaps = style.gap * children.len().saturating_sub(1) as f32;
            let (mut main, mut cross) = (gaps, 0.0_f32);
            for child in children {
                let (m, c) = to_axes(*axis, measure(child));
                main += m;
                cross = cross.max(c);
            }
            let (w, h) = to_axes(*axis, (main, cross));
            let pick = |length, natural: f32| match length {
                Length::Fixed(value) => value,
                Length::Hug | Length::Fill => natural + style.pad * 2.0,
            };
            (pick(style.w, w), pick(style.h, h))
        }
    }
}

/// Swap between (width, height) and (main, cross); it is its own inverse.
fn to_axes(axis: Axis, (a, b): (f32, f32)) -> (f32, f32) {
    match axis {
        Axis::Row => (a, b),
        Axis::Column => (b, a),
    }
}

/// Whether an element fills its parent along (main, cross).
fn fills<M>(element: &Element<M>, axis: Axis) -> (bool, bool) {
    let Kind::Box { style, .. } = &element.kind else {
        return (false, false);
    };
    let (w, h) = (style.w == Length::Fill, style.h == Length::Fill);
    match axis {
        Axis::Row => (w, h),
        Axis::Column => (h, w),
    }
}

fn place_children<M>(
    children: Vec<Element<M>>,
    axis: Axis,
    style: &BoxStyle,
    area: Rect,
    path: &str,
    parent: Option<usize>,
    out: &mut Vec<Placed<M>>,
) {
    let (main_space, cross_space) = to_axes(axis, (area.w, area.h));
    let sizes: Vec<(f32, f32)> = children.iter().map(|c| to_axes(axis, measure(c))).collect();
    let gaps = style.gap * children.len().saturating_sub(1) as f32;
    let fixed: f32 = children
        .iter()
        .zip(&sizes)
        .filter(|(child, _)| !fills(child, axis).0)
        .map(|(_, size)| size.0)
        .sum();
    let fillers = children.iter().filter(|c| fills(c, axis).0).count();
    let share = (main_space - fixed - gaps).max(0.0) / fillers.max(1) as f32;

    let mut cursor = 0.0;
    for (child, (natural_main, natural_cross)) in children.into_iter().zip(sizes) {
        let (fill_main, fill_cross) = fills(&child, axis);
        let main = if fill_main { share } else { natural_main };
        let cross = if fill_cross { cross_space } else { natural_cross };
        let offset = match style.align {
            Align::Start => 0.0,
            Align::Center => (cross_space - cross) / 2.0,
            Align::End => cross_space - cross,
        };
        let (dx, dy) = to_axes(axis, (cursor, offset));
        let (w, h) = to_axes(axis, (main, cross));
        place(child, Rect { x: area.x + dx, y: area.y + dy, w, h }, path, parent, out);
        cursor += main + style.gap;
    }
}

fn place<M>(element: Element<M>, rect: Rect, parent_path: &str, parent: Option<usize>, out: &mut Vec<Placed<M>>) {
    let path = if parent_path.is_empty() {
        element.key
    } else {
        format!("{parent_path}/{}", element.key)
    };
    let on_click = element.on_click;
    match element.kind {
        Kind::Text { text, style } => {
            out.push(Placed { path, rect, parent, content: Content::Text { text, style }, on_click });
        }
        Kind::Canvas(canvas) => {
            out.push(Placed { path, rect, parent, content: Content::Canvas(canvas), on_click });
        }
        Kind::Box { axis, style, children } => {
            let index = out.len();
            let content = Content::Box { bg: style.bg, border: style.border, radius: style.radius };
            out.push(Placed { path: path.clone(), rect, parent, content, on_click });
            let inner = Rect {
                x: rect.x + style.pad,
                y: rect.y + style.pad,
                w: (rect.w - style.pad * 2.0).max(0.0),
                h: (rect.h - style.pad * 2.0).max(0.0),
            };
            place_children(children, axis, &style, inner, &path, Some(index), out);
        }
    }
}
