use crate::{Content, Rect, Scene};
use std::collections::HashSet;

/// Smallest side of a clickable element, in points.
const MIN_TARGET: f32 = 24.0;
const MIN_CONTRAST: f32 = 4.5;
/// Slack for floating point error in the layout.
const EPSILON: f32 = 0.01;

#[derive(Debug, Clone, PartialEq)]
pub enum FindingKind {
    /// The element is not fully inside its parent (or the window).
    Overflow,
    /// The element has no visible area.
    Empty,
    /// Two siblings share a key, so paths are ambiguous.
    DuplicateKey,
    /// A clickable element is too small to hit comfortably.
    SmallTarget,
    /// Text does not stand out from the nearest background (WCAG AA, 4.5:1).
    LowContrast { ratio: f32 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub path: String,
    pub kind: FindingKind,
}

/// Report layout defects that are visible without rendering.
pub fn lint_layout<M>(scene: &Scene<M>) -> Vec<Finding> {
    let window = Rect { x: 0.0, y: 0.0, w: scene.width, h: scene.height };
    let mut findings = Vec::new();
    let mut seen = HashSet::new();
    for element in &scene.elements {
        let mut report = |kind| findings.push(Finding { path: element.path.clone(), kind });
        let rect = element.rect;
        let outer = element.parent.map_or(window, |p| scene.elements[p].rect);
        if rect.x < outer.x - EPSILON
            || rect.y < outer.y - EPSILON
            || rect.x + rect.w > outer.x + outer.w + EPSILON
            || rect.y + rect.h > outer.y + outer.h + EPSILON
        {
            report(FindingKind::Overflow);
        }
        if rect.w <= 0.0 || rect.h <= 0.0 {
            report(FindingKind::Empty);
        }
        if !seen.insert(&element.path) {
            report(FindingKind::DuplicateKey);
        }
        if element.on_click.is_some() && rect.w.min(rect.h) < MIN_TARGET {
            report(FindingKind::SmallTarget);
        }
        if let Content::Text { style, .. } = &element.content {
            if let Some(bg) = background(scene, element.parent) {
                let ratio = style.color.contrast(bg);
                if ratio < MIN_CONTRAST {
                    report(FindingKind::LowContrast { ratio });
                }
            }
        }
    }
    findings
}

/// Background of the nearest ancestor that paints one.
fn background<M>(scene: &Scene<M>, mut parent: Option<usize>) -> Option<crate::Color> {
    while let Some(index) = parent {
        let element = &scene.elements[index];
        if let Content::Box { bg: Some(color), .. } = element.content {
            return Some(color);
        }
        parent = element.parent;
    }
    None
}

impl crate::Color {
    /// WCAG contrast ratio, from 1 to 21.
    pub fn contrast(self, other: Self) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    fn luminance(self) -> f32 {
        let linear = |channel: u8| {
            let c = f32::from(channel) / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }
}
