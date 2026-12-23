use crate::{Color, Content, Point, Rect, Scene, Shape};
use std::f32::consts::{PI, TAU};
use std::fmt;

impl<M> Scene<M> {
    /// Render the scene as a standalone SVG document.
    pub fn to_svg(&self) -> String {
        Svg(self).to_string()
    }
}

struct Svg<'a, M>(&'a Scene<M>);

impl<M> fmt::Display for Svg<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (w, h) = (self.0.width, self.0.height);
        writeln!(f, r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#)?;
        for element in &self.0.elements {
            let Rect { x, y, w, h } = element.rect;
            match &element.content {
                Content::Box { bg: None, border: None, .. } => {}
                Content::Box { bg, border, radius } => {
                    write!(f, r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{radius}""#)?;
                    match bg {
                        Some(color) => write!(f, r#" fill="{color}""#)?,
                        None => write!(f, r#" fill="none""#)?,
                    }
                    if let Some(color) = border {
                        write!(f, r#" stroke="{color}""#)?;
                    }
                    writeln!(f, "/>")?;
                }
                Content::Text { text, style } => writeln!(
                    f,
                    r#"<text x="{x:.1}" y="{:.1}" font-family="monospace" font-size="{}" textLength="{w:.1}" fill="{}">{}</text>"#,
                    y + style.size,
                    style.size,
                    style.color,
                    Escaped(text)
                )?,
                Content::Canvas(canvas) => {
                    writeln!(f, r#"<g transform="translate({x:.1} {y:.1})">"#)?;
                    for shape in &canvas.shapes {
                        write_shape(f, shape)?;
                    }
                    writeln!(f, "</g>")?;
                }
            }
        }
        f.write_str("</svg>\n")
    }
}

fn write_shape(f: &mut fmt::Formatter<'_>, shape: &Shape) -> fmt::Result {
    match shape {
        Shape::Line { from, to, width, color } => writeln!(
            f,
            r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{color}" stroke-width="{width:.1}" stroke-linecap="round"/>"#,
            from.x, from.y, to.x, to.y
        ),
        Shape::Arc { center, radius, start, sweep, width, color } => {
            // SVG drops an arc whose ends coincide, so stop just short.
            let sweep = sweep.clamp(0.0, TAU - 0.001);
            let at = |angle: f32| Point {
                x: center.x + angle.cos() * radius,
                y: center.y + angle.sin() * radius,
            };
            let (a, b) = (at(*start), at(start + sweep));
            let large = u8::from(sweep > PI);
            writeln!(
                f,
                r#"<path d="M {:.2} {:.2} A {radius:.1} {radius:.1} 0 {large} 1 {:.2} {:.2}" fill="none" stroke="{color}" stroke-width="{width:.1}" stroke-linecap="round"/>"#,
                a.x, a.y, b.x, b.y
            )
        }
        Shape::Circle { center, radius, fill, stroke } => {
            write!(f, r#"<circle cx="{:.1}" cy="{:.1}" r="{radius:.1}" fill="{fill}""#, center.x, center.y)?;
            if let Some((color, width)) = stroke {
                write!(f, r#" stroke="{color}" stroke-width="{width:.1}""#)?;
            }
            writeln!(f, "/>")
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

struct Escaped<'a>(&'a str);

impl fmt::Display for Escaped<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for c in self.0.chars() {
            match c {
                '<' => f.write_str("&lt;")?,
                '>' => f.write_str("&gt;")?,
                '&' => f.write_str("&amp;")?,
                // Not representable in XML 1.0.
                c if c.is_control() => f.write_str("\u{FFFD}")?,
                c => write!(f, "{c}")?,
            }
        }
        Ok(())
    }
}
