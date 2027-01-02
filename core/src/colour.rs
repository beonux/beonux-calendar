//! Eight colours for events.

/// The colour of an event. All events of one colour share a label.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Colour {
    /// The one of an event for which nobody has chosen.
    #[default]
    Indigo,
    /// Blue.
    Blue,
    /// Teal.
    Teal,
    /// Green.
    Green,
    /// Yellow.
    Yellow,
    /// Orange.
    Orange,
    /// Red.
    Red,
    /// Pink.
    Pink,
}

impl Colour {
    /// All of them, in the order in which a person sees them.
    pub const ALL: [Self; 8] = [
        Self::Indigo,
        Self::Blue,
        Self::Teal,
        Self::Green,
        Self::Yellow,
        Self::Orange,
        Self::Red,
        Self::Pink,
    ];

    /// Its name in a file, which other calendars know too: one of those of CSS, as RFC 7986 asks for.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Indigo => "indigo",
            Self::Blue => "blue",
            Self::Teal => "teal",
            Self::Green => "green",
            Self::Yellow => "yellow",
            Self::Orange => "orange",
            Self::Red => "red",
            Self::Pink => "pink",
        }
    }

    /// The colour with this name, in capitals or not.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        let is_it = |colour: &Self| colour.name().eq_ignore_ascii_case(name.trim());
        Self::ALL.into_iter().find(is_it)
    }
}
