use crate::Color;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

/// A vector primitive, in coordinates local to its canvas.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Line { from: Point, to: Point, width: f32, color: Color },
    /// A stroked arc; `start` and `sweep` are clockwise radians from +x.
    Arc { center: Point, radius: f32, start: f32, sweep: f32, width: f32, color: Color },
    Circle { center: Point, radius: f32, fill: Color, stroke: Option<(Color, f32)> },
}

/// A fixed-size drawing surface.
#[derive(Debug, Clone, PartialEq)]
pub struct Canvas {
    pub width: f32,
    pub height: f32,
    pub shapes: Vec<Shape>,
}

impl Canvas {
    pub fn new(width: f32, height: f32) -> Self {
        Self { width, height, shapes: Vec::new() }
    }

    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), width: f32, color: Color) {
        self.shapes.push(Shape::Line { from: pt(from), to: pt(to), width, color });
    }

    pub fn arc(&mut self, center: (f32, f32), radius: f32, (start, sweep): (f32, f32), width: f32, color: Color) {
        self.shapes.push(Shape::Arc { center: pt(center), radius, start, sweep, width, color });
    }

    pub fn circle(&mut self, center: (f32, f32), radius: f32, fill: Color, stroke: Option<(Color, f32)>) {
        self.shapes.push(Shape::Circle { center: pt(center), radius, fill, stroke });
    }
}

fn pt((x, y): (f32, f32)) -> Point {
    Point { x, y }
}
