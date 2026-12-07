//! The window's colours, from the desktop's active theme.
//!
//! NIRUKIT reads the theme the way NIRUWM and NIRUBAR do (the theme NIRUWM
//! publishes, its theme file, the `appearance.toml` overrides) and reloads
//! it when it changes; this derives the few shades the window draws with
//! from its five base colours. Nothing here writes a theme.

/// The colours this window draws with, as X11 pixel values.
///
/// These are the five keys a NIRUX theme file defines plus one derived shade
/// for raised surfaces, so a custom theme drives the window without needing a
/// new contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub background: u32,
    pub surface: u32,
    pub foreground: u32,
    pub muted: u32,
    pub border: u32,
    /// Theme files call the highlight colour `focus`.
    pub accent: u32,
}

impl Palette {
    /// A shade just above the background, for the list and the control panel.
    ///
    /// Derived rather than themed so the window keeps working with the five
    /// keys a theme actually defines.
    fn surface_from(background: u32) -> u32 {
        let r = (background >> 16) & 0xff;
        let g = (background >> 8) & 0xff;
        let b = background & 0xff;
        let lift = |v: u32| (v + 10).min(255);
        (lift(r) << 16) | (lift(g) << 8) | lift(b)
    }

    /// Linear blend between two X11 pixels. `amount` is how much of `to` is used.
    pub fn blend(from: u32, to: u32, amount: f32) -> u32 {
        let amount = amount.clamp(0.0, 1.0);
        let channel = |shift: u32| {
            let a = (from >> shift) & 0xff;
            let b = (to >> shift) & 0xff;
            (f32::from(a as u8) * (1.0 - amount) + f32::from(b as u8) * amount)
                .round()
                .clamp(0.0, 255.0) as u32
        };
        (channel(16) << 16) | (channel(8) << 8) | channel(0)
    }

    /// The screen area, deliberately lighter than the canvas behind it.
    pub fn screen(&self) -> u32 {
        Self::blend(self.background, self.foreground, 0.075)
    }

    /// A selected screen, still distinct from the canvas and the frame.
    pub fn screen_selected(&self) -> u32 {
        Self::blend(self.screen(), self.accent, 0.22)
    }

    /// A visible frame for every screen, not just the selected one.
    pub fn frame(&self) -> u32 {
        Self::blend(self.border, self.muted, 0.45)
    }

    pub fn error(&self) -> u32 {
        Self::blend(self.background, 0xe35c5c, 0.82)
    }

    pub fn warning(&self) -> u32 {
        Self::blend(self.background, 0xe0b050, 0.80)
    }
}

impl Palette {
    /// The window's colours from the theme NIRUKIT read.
    pub fn from_kit(p: &nirukit::theme::Palette) -> Self {
        Self {
            background: p.background,
            surface: Self::surface_from(p.background),
            foreground: p.foreground,
            muted: p.muted,
            border: p.border,
            accent: p.accent,
        }
    }

    /// The Noir palette, used when no theme can be read at all. These are the
    /// values in the shipped theme file, not invented ones.
    pub fn fallback() -> Self {
        Self {
            background: 0x0f0f10,
            surface: Self::surface_from(0x0f0f10),
            foreground: 0xe5e5e5,
            muted: 0xa8a8a8,
            border: 0x2a2a2d,
            accent: 0x5a5a60,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screens_and_semantic_colours_are_distinct() {
        let palette = Palette::fallback();
        assert_ne!(palette.screen(), palette.background);
        assert_ne!(palette.screen_selected(), palette.screen());
        assert_ne!(palette.error(), palette.background);
        assert_ne!(palette.warning(), palette.error());
        assert_ne!(palette.frame(), palette.background);
    }

    #[test]
    fn the_fallback_matches_the_shipped_noir_theme() {
        let [bg, fg, muted, border, focus] = nirukit::theme::builtin_colors("niru-noir").unwrap();
        let p = Palette::fallback();
        assert_eq!(p.background, bg);
        assert_eq!(p.foreground, fg);
        assert_eq!((p.muted, p.border), (muted, border));
        assert_eq!(p.accent, focus);
        // NIRUKIT's Noir gives the same colours.
        let kit = nirukit::theme::load_from(std::path::Path::new("/nonexistent"), None);
        assert_eq!(Palette::from_kit(&kit.palette), p);
        // The surface shade is derived from the background, never a fixed
        // colour, so a light theme does not get a dark panel.
        assert_eq!(p.surface, Palette::surface_from(p.background));
    }
}
