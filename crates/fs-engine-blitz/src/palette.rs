//! The colours of a theme as the document shows them.
//!
//! Pattern: Adapter - the tokens of a theme (data of the contract) in, CSS colours (`#rrggbb`) out. The engine adds no colour of its own: a
//! token set that lacks a colour token is refused as `look-unsupported`. The lengths and the radius of a theme are read and not drawn yet
//! (declared in the profile, not silently dropped).

use fs_core_engine::{SceneCode, SceneRefusal, Token, TokenSet, TokenValue, refuse};

/// One colour as the text `#rrggbb` (built from three numbers, so it holds no client text).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colour([u8; 3]);

impl Colour {
    /// The CSS text of the colour.
    #[must_use]
    pub fn css(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0[0], self.0[1], self.0[2])
    }
}

/// The colours the builders use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// The page behind everything.
    pub page: Colour,
    /// A surface.
    pub surface: Colour,
    /// A bar.
    pub bar: Colour,
    /// A line.
    pub line: Colour,
    /// The text.
    pub ink: Colour,
    /// The quiet text.
    pub ink_dim: Colour,
    /// The chosen thing.
    pub accent: Colour,
    /// The text on the accent.
    pub accent_ink: Colour,
    /// A problem.
    pub problem: Colour,
    /// The text of a problem.
    pub problem_ink: Colour,
    /// A title.
    pub title: Colour,
}

impl Palette {
    /// The palette of `tokens`.
    ///
    /// # Errors
    /// `look-unsupported` (with `look`) when the theme lacks a colour token.
    pub fn from_tokens(look: &str, tokens: &TokenSet) -> Result<Self, SceneRefusal> {
        let colour = |token: Token| match tokens.get(token) {
            Some(TokenValue::Colour([r, g, b, _])) => Ok(Colour([r, g, b])),
            _ => Err(refuse(SceneCode::LookUnsupported).with_text("look", look)),
        };
        Ok(Self {
            page: colour(Token::Page)?,
            surface: colour(Token::Surface)?,
            bar: colour(Token::Bar)?,
            line: colour(Token::Line)?,
            ink: colour(Token::Ink)?,
            ink_dim: colour(Token::InkDim)?,
            accent: colour(Token::Accent)?,
            accent_ink: colour(Token::AccentInk)?,
            problem: colour(Token::Problem)?,
            problem_ink: colour(Token::ProblemInk)?,
            title: colour(Token::Title)?,
        })
    }
}
