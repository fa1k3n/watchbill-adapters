//! Interface 1.0 of the adapters, from `docs/adapters.md` of fa1k3n/watchbill: the kinds, the
//! operations of each, what `wb` gives each, the shape of each answer, and the error words.

/// The interface the suites read, as major.minor.
pub const INTERFACE: &str = "1.0";

/// A kind of interface 1.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Tracker,
    Change,
    Ci,
}

impl Kind {
    /// The kinds, in the order of the table of the page.
    pub const ALL: [Kind; 3] = [Kind::Tracker, Kind::Change, Kind::Ci];

    /// Its word in a file: `tracker`, `change`, `ci`.
    pub fn name(self) -> &'static str {
        todo!("Kind::name {self:?}")
    }

    /// The kind a word names, where the interface has it.
    pub fn from_name(name: &str) -> Option<Kind> {
        todo!("Kind::from_name {name}")
    }

    /// Its operations, in the order of the table of the page.
    pub fn operations(self) -> &'static [&'static str] {
        todo!("Kind::operations {self:?}")
    }
}

/// The kind whose operation `operation` is, where the interface has it.
pub fn kind_of(operation: &str) -> Option<Kind> {
    todo!("interface::kind_of {operation}")
}

/// The placeholders of its own that `wb` gives `operation`: `issue`, `change` or `branch`.
pub fn gives(operation: &str) -> &'static [&'static str] {
    todo!("interface::gives {operation}")
}

/// What `wb` gives `operation` on standard input, where it gives something (`description`).
pub fn stdin_of(operation: &str) -> Option<&'static str> {
    todo!("interface::stdin_of {operation}")
}

/// Whether `answer` is in the shape the table of the page gives for `operation`.
pub fn in_shape(operation: &str, answer: &str) -> bool {
    todo!("interface::in_shape {operation} {answer}")
}

/// The shape of `operation`'s answer, in words for a message (`green, red or pending`).
pub fn shape(operation: &str) -> &'static str {
    todo!("interface::shape {operation}")
}

/// An error word of interface 1.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ErrorWord {
    NotFound,
    NoAccess,
    NotSignedIn,
    Unreachable,
    RateLimited,
    Refused,
}

impl ErrorWord {
    /// The error words, in the order of the page.
    pub const ALL: [ErrorWord; 6] = [
        ErrorWord::NotFound,
        ErrorWord::NoAccess,
        ErrorWord::NotSignedIn,
        ErrorWord::Unreachable,
        ErrorWord::RateLimited,
        ErrorWord::Refused,
    ];

    /// Its word: `not_found`, `no_access`, `not_signed_in`, `unreachable`, `rate_limited`, `refused`.
    pub fn word(self) -> &'static str {
        todo!("ErrorWord::word {self:?}")
    }

    /// The error word `word` is, where it is one.
    pub fn from_word(word: &str) -> Option<ErrorWord> {
        todo!("ErrorWord::from_word {word}")
    }
}
