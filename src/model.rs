#[derive(Debug, Clone, Copy)]
pub struct IconDef {
    pub glyph: &'static str,
    pub unicode_fallback: &'static str,
    pub color: &'static str, // RGB hex such as "00bfff", or "" for the default color
}

impl IconDef {
    pub const fn new(glyph: &'static str, unicode_fallback: &'static str, color: &'static str) -> Self {
        Self { glyph, unicode_fallback, color }
    }

    /// Icon and name share one color, as in Terminal-Icons.
    pub fn render(&self, use_unicode: bool, name: &str) -> String {
        let sym = if use_unicode { self.unicode_fallback } else { self.glyph };
        let sep = if name.is_empty() { "" } else { "  " };
        match ansi(self.color) {
            Some(color) => format!("{color}{sym}{sep}{name}\x1b[0m"),
            None => format!("{sym}{sep}{name}"),
        }
    }
}

/// 24-bit color where the terminal advertises it, otherwise the closest 256-color cube entry.
fn ansi(hex: &str) -> Option<String> {
    let n = u32::from_str_radix(hex, 16).ok()?;
    let (r, g, b) = ((n >> 16) as u8, (n >> 8) as u8, n as u8);
    let truecolor = std::env::var("COLORTERM")
        .map(|v| v == "truecolor" || v == "24bit")
        .unwrap_or(false);
    Some(if truecolor {
        format!("\x1b[38;2;{r};{g};{b}m")
    } else {
        let cube = |v: u8| (v as u16 * 5 + 127) / 255;
        format!("\x1b[38;5;{}m", 16 + 36 * cube(r) + 6 * cube(g) + cube(b))
    })
}
