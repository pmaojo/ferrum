use ferrum_ui::*;

#[derive(Clone)]
enum Msg {
    Toggle,
}

struct Panel {
    gate: bool,
    theme: Theme,
    vu: VuBallistics,
}

fn panel_view(s: &Panel, v: &mut View<Msg>) {
    let t = &s.theme;
    let root = BoxStyle { w: Length::Fill, h: Length::Fill, gap: 14.0, pad: 20.0, bg: Some(t.chassis), ..Default::default() };
    let deck = BoxStyle {
        w: Length::Fill, align: Align::Center, gap: 18.0, pad: 14.0,
        bg: Some(t.surface), border: Some(t.border), radius: 8.0, ..Default::default()
    };
    let button = BoxStyle { pad: 8.0, bg: Some(t.cap_body), border: Some(t.cap_rim), radius: 4.0, ..Default::default() };
    v.col("root", root, |v| {
        v.row("header", BoxStyle { w: Length::Fill, align: Align::Center, gap: 12.0, ..Default::default() }, |v| {
            v.text("title", "FERRUM <UI> & CO", TextStyle { color: t.text_primary, size: 15.0 });
            led(v, "gate", "GATE", s.gate, t);
            v.button("toggle", "Toggle", Msg::Toggle, button, TextStyle { color: t.text_primary, size: 12.0 });
        });
        v.row("deck", deck, |v| {
            knob(v, "cutoff", "CUTOFF", 0.62, 60.0, t);
            knob(v, "reso", "RESO", 0.28, 60.0, t);
            fader(v, "gain", "LEVEL", 0.72, (34.0, 112.0), t);
            vu_meter(v, "vu", "OUT", s.vu, (22.0, 112.0), t);
        });
    });
}

fn app(theme: Theme) -> App<Panel, Msg> {
    let mut vu = VuBallistics::new();
    vu.step(0.8, 0.05);
    App::new(Panel { gate: false, theme, vu }, (480.0, 240.0), panel_view, |s, Msg::Toggle| s.gate = !s.gate)
}

#[test]
fn every_theme_passes_the_layout_lint() {
    for name in ["studio_dark", "classic_synth", "west_coast", "orbital_poly", "micro_graphite", "modern_flat"] {
        let findings = lint_layout(&app(Theme::by_name(name).unwrap()).scene());
        assert!(findings.is_empty(), "{name}: {findings:?}");
    }
    assert!(Theme::by_name("nope").is_none());
}

#[test]
fn click_updates_state_only_on_the_button() {
    let mut app = app(Theme::STUDIO_DARK);
    let r = app.scene().find("root/header/toggle").unwrap().rect;
    assert!(app.click(r.x + r.w / 2.0, r.y + r.h / 2.0));
    assert!(app.state.gate);
    assert!(!app.click(1.0, 1.0));
    assert!(app.state.gate);
}

#[test]
fn svg_escapes_text() {
    let svg = app(Theme::STUDIO_DARK).scene().to_svg();
    assert!(svg.contains("FERRUM &lt;UI&gt; &amp; CO"));
    assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>\n"));
    if let Ok(path) = std::env::var("FERRUM_UI_SVG") {
        std::fs::write(path, svg).unwrap();
    }
}

#[test]
fn fill_shares_the_leftover_space() {
    let fill = BoxStyle { w: Length::Fill, h: Length::Fixed(10.0), ..Default::default() };
    let fixed = BoxStyle { w: Length::Fixed(20.0), h: Length::Fixed(10.0), ..Default::default() };
    let scene = Scene::<()>::build(100.0, 50.0, |v| {
        v.row("r", BoxStyle { w: Length::Fill, gap: 5.0, ..Default::default() }, |v| {
            v.row("a", fill, |_| {});
            v.row("b", fixed, |_| {});
            v.row("c", fill, |_| {});
        });
    });
    let x = |p| scene.find(p).map(|e| (e.rect.x, e.rect.w)).unwrap();
    assert_eq!(x("r/a"), (0.0, 35.0));
    assert_eq!(x("r/b"), (40.0, 20.0));
    assert_eq!(x("r/c"), (65.0, 35.0));
}

#[test]
fn lint_reports_each_defect() {
    let dark = Theme::STUDIO_DARK;
    let scene = Scene::build(100.0, 100.0, |v| {
        let small = BoxStyle { w: Length::Fixed(10.0), h: Length::Fixed(10.0), bg: Some(dark.chassis), ..Default::default() };
        v.button("tiny", "wide label", (), small, TextStyle { color: dark.chassis, size: 12.0 });
        v.row("twin", small, |_| {});
        v.row("twin", BoxStyle::default(), |_| {});
    });
    let kinds: Vec<_> = lint_layout(&scene).into_iter().map(|f| (f.path, f.kind)).collect();
    let has = |path: &str, kind: FindingKind| kinds.contains(&(path.to_owned(), kind));
    assert!(has("tiny", FindingKind::SmallTarget));
    assert!(has("tiny/label", FindingKind::Overflow));
    assert!(has("tiny/label", FindingKind::LowContrast { ratio: 1.0 }));
    assert!(has("twin", FindingKind::DuplicateKey));
    assert!(has("twin", FindingKind::Empty));
}

#[test]
fn drag_and_step_clamp_and_scale() {
    let cfg = GestureConfig::default();
    assert_eq!(apply_vertical_drag(0.5, -80.0, DragPrecision::Normal, &cfg), 1.0);
    let fine = apply_vertical_drag(0.5, -80.0, DragPrecision::Fine, &cfg);
    assert!((0.57..0.58).contains(&fine), "{fine}");
    assert_eq!(apply_vertical_drag(0.1, 400.0, DragPrecision::Normal, &cfg), 0.0);
    assert!((apply_step(0.5, 2.0, DragPrecision::Normal, &cfg) - 0.6).abs() < 1e-6);
}

#[test]
fn meter_attacks_fast_and_holds_its_peak() {
    let mut vu = VuBallistics::new();
    for _ in 0..8 {
        vu.step(0.9, 0.016);
    }
    let peak = vu.peak_hold;
    assert!(vu.level > 0.85);
    for _ in 0..10 {
        vu.step(0.0, 0.016);
    }
    assert!(vu.level < 0.6);
    assert_eq!(vu.peak_hold, peak);
}
