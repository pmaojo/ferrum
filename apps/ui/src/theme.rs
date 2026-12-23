/// An opaque sRGB colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// Semantic colour tokens. Views name a role, never a literal colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub chassis: Color,
    pub surface: Color,
    pub border: Color,
    pub cap_body: Color,
    pub cap_rim: Color,
    pub track_bg: Color,
    pub accent: Color,
    pub accent_dim: Color,
    pub text_primary: Color,
    pub text_muted: Color,
    pub led_on: Color,
    pub led_off: Color,
    pub meter_green: Color,
    pub meter_amber: Color,
    pub meter_red: Color,
}

impl Theme {
    /// Studio Dark: matte charcoal chassis, brushed gunmetal caps, warm amber accent.
    pub const STUDIO_DARK: Theme = Theme {
        chassis: Color::rgb(20, 22, 26),
        surface: Color::rgb(30, 33, 39),
        border: Color::rgb(54, 59, 68),
        cap_body: Color::rgb(44, 48, 56),
        cap_rim: Color::rgb(96, 102, 114),
        track_bg: Color::rgb(16, 18, 22),
        accent: Color::rgb(245, 166, 35),
        accent_dim: Color::rgb(120, 82, 24),
        text_primary: Color::rgb(232, 236, 242),
        text_muted: Color::rgb(142, 150, 164),
        led_on: Color::rgb(255, 92, 48),
        led_off: Color::rgb(52, 28, 24),
        meter_green: Color::rgb(68, 214, 116),
        meter_amber: Color::rgb(245, 188, 48),
        meter_red: Color::rgb(240, 68, 68),
    };

    /// Classic Synth: deep slate aluminum panel, cream silkscreen, vintage cyan/orange indicators.
    pub const CLASSIC_SYNTH: Theme = Theme {
        chassis: Color::rgb(26, 30, 36),
        surface: Color::rgb(38, 44, 52),
        border: Color::rgb(74, 84, 98),
        cap_body: Color::rgb(28, 30, 34),
        cap_rim: Color::rgb(176, 184, 194),
        track_bg: Color::rgb(18, 22, 26),
        accent: Color::rgb(56, 196, 232),
        accent_dim: Color::rgb(30, 96, 118),
        text_primary: Color::rgb(242, 238, 224),
        text_muted: Color::rgb(164, 168, 174),
        led_on: Color::rgb(255, 64, 48),
        led_off: Color::rgb(60, 24, 22),
        meter_green: Color::rgb(78, 220, 130),
        meter_amber: Color::rgb(248, 196, 54),
        meter_red: Color::rgb(242, 62, 56),
    };

    /// West Coast: Buchla-inspired dark anodized bronze chassis, warm ivory silkscreen, red/gold accents.
    pub const WEST_COAST: Theme = Theme {
        chassis: Color::rgb(24, 21, 19),
        surface: Color::rgb(36, 31, 28),
        border: Color::rgb(84, 70, 58),
        cap_body: Color::rgb(48, 42, 38),
        cap_rim: Color::rgb(196, 158, 92),
        track_bg: Color::rgb(18, 15, 14),
        accent: Color::rgb(232, 78, 54),
        accent_dim: Color::rgb(112, 38, 28),
        text_primary: Color::rgb(245, 236, 220),
        text_muted: Color::rgb(168, 154, 136),
        led_on: Color::rgb(255, 184, 48),
        led_off: Color::rgb(56, 40, 18),
        meter_green: Color::rgb(112, 212, 108),
        meter_amber: Color::rgb(242, 184, 56),
        meter_red: Color::rgb(236, 66, 52),
    };

    /// Orbital Poly: deep midnight navy chassis, iridescent teal accent, magenta modulation highlights.
    pub const ORBITAL_POLY: Theme = Theme {
        chassis: Color::rgb(14, 18, 28),
        surface: Color::rgb(22, 28, 44),
        border: Color::rgb(52, 68, 102),
        cap_body: Color::rgb(30, 38, 58),
        cap_rim: Color::rgb(110, 140, 190),
        track_bg: Color::rgb(10, 13, 22),
        accent: Color::rgb(42, 224, 198),
        accent_dim: Color::rgb(22, 104, 96),
        text_primary: Color::rgb(230, 240, 255),
        text_muted: Color::rgb(134, 152, 184),
        led_on: Color::rgb(246, 72, 168),
        led_off: Color::rgb(54, 20, 42),
        meter_green: Color::rgb(48, 228, 178),
        meter_amber: Color::rgb(248, 196, 64),
        meter_red: Color::rgb(246, 72, 128),
    };

    /// Micro Graphite: ultra-crisp matte monochrome graphite with electric ice-white accents.
    pub const MICRO_GRAPHITE: Theme = Theme {
        chassis: Color::rgb(18, 18, 20),
        surface: Color::rgb(28, 28, 31),
        border: Color::rgb(58, 58, 64),
        cap_body: Color::rgb(38, 38, 42),
        cap_rim: Color::rgb(132, 132, 142),
        track_bg: Color::rgb(12, 12, 14),
        accent: Color::rgb(240, 244, 248),
        accent_dim: Color::rgb(108, 112, 120),
        text_primary: Color::rgb(242, 242, 246),
        text_muted: Color::rgb(144, 144, 152),
        led_on: Color::rgb(255, 86, 64),
        led_off: Color::rgb(48, 26, 24),
        meter_green: Color::rgb(96, 218, 142),
        meter_amber: Color::rgb(244, 198, 72),
        meter_red: Color::rgb(240, 78, 72),
    };

    /// Modern Flat: clean high-contrast minimal studio surface with vivid cobalt accent.
    pub const MODERN_FLAT: Theme = Theme {
        chassis: Color::rgb(24, 26, 30),
        surface: Color::rgb(34, 37, 43),
        border: Color::rgb(62, 68, 78),
        cap_body: Color::rgb(46, 50, 58),
        cap_rim: Color::rgb(96, 104, 118),
        track_bg: Color::rgb(20, 22, 26),
        accent: Color::rgb(74, 158, 255),
        accent_dim: Color::rgb(38, 78, 132),
        text_primary: Color::rgb(236, 240, 246),
        text_muted: Color::rgb(148, 156, 170),
        led_on: Color::rgb(74, 158, 255),
        led_off: Color::rgb(28, 42, 62),
        meter_green: Color::rgb(64, 214, 128),
        meter_amber: Color::rgb(248, 192, 52),
        meter_red: Color::rgb(242, 72, 72),
    };

    /// Built-in theme by name, or `None` when there is no such theme.
    pub fn by_name(name: &str) -> Option<Theme> {
        Some(match name {
            "studio_dark" => Self::STUDIO_DARK,
            "classic_synth" => Self::CLASSIC_SYNTH,
            "west_coast" => Self::WEST_COAST,
            "orbital_poly" => Self::ORBITAL_POLY,
            "micro_graphite" => Self::MICRO_GRAPHITE,
            "modern_flat" => Self::MODERN_FLAT,
            _ => return None,
        })
    }
}
