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
        match self {
            Kind::Tracker => "tracker",
            Kind::Change => "change",
            Kind::Ci => "ci",
        }
    }

    /// The kind a word names, where the interface has it.
    pub fn from_name(name: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// Its operations, in the order of the table of the page.
    pub fn operations(self) -> &'static [&'static str] {
        match self {
            Kind::Tracker => &["issue_text", "issue_address"],
            Kind::Change => &["change_text", "change_address", "change_of_branch", "draft_change"],
            Kind::Ci => &["change_checks"],
        }
    }
}

/// The kind whose operation `operation` is, where the interface has it.
pub fn kind_of(operation: &str) -> Option<Kind> {
    Kind::ALL
        .into_iter()
        .find(|kind| kind.operations().contains(&operation))
}

/// The placeholders `wb` gives of its own: an adapter's value has none of these names.
pub const PLACEHOLDERS: [&str; 3] = ["issue", "change", "branch"];

/// The placeholders of its own that `wb` gives `operation`: `issue`, `change` or `branch`.
pub fn gives(operation: &str) -> &'static [&'static str] {
    match operation {
        "issue_text" | "issue_address" => &["issue"],
        "change_text" | "change_address" | "change_checks" => &["change"],
        "change_of_branch" | "draft_change" => &["branch"],
        _ => &[],
    }
}

/// What `wb` gives `operation` on standard input, where it gives something (`description`).
pub fn stdin_of(operation: &str) -> Option<&'static str> {
    match operation {
        "draft_change" => Some("description"),
        _ => None,
    }
}

/// Whether `answer` is in the shape the table of the page gives for `operation`.
pub fn in_shape(operation: &str, answer: &str) -> bool {
    match operation {
        "issue_text" | "change_text" => true,
        "issue_address" | "change_address" => !answer.trim().is_empty(),
        "change_of_branch" => {
            answer.is_empty()
                || (answer.bytes().all(|byte| byte.is_ascii_digit()) && (answer.len() == 1 || !answer.starts_with('0')))
        }
        "draft_change" => !answer.is_empty() && !answer.chars().any(char::is_whitespace),
        "change_checks" => ["green", "red", "pending"].contains(&answer),
        _ => false,
    }
}

/// The shape of `operation`'s answer, in words for a message (`green, red or pending`).
pub fn shape(operation: &str) -> &'static str {
    match operation {
        "issue_text" => "the issue's text, any text",
        "change_text" => "the change's description, any text",
        "issue_address" | "change_address" => "a text for a person, not blank",
        "change_of_branch" => "a whole number without sign or leading zero, or nothing",
        "draft_change" => "the address of the change, one word on one line",
        "change_checks" => "green, red or pending",
        _ => "no answer: the interface has no such operation",
    }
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
        match self {
            ErrorWord::NotFound => "not_found",
            ErrorWord::NoAccess => "no_access",
            ErrorWord::NotSignedIn => "not_signed_in",
            ErrorWord::Unreachable => "unreachable",
            ErrorWord::RateLimited => "rate_limited",
            ErrorWord::Refused => "refused",
        }
    }

    /// The error word `word` is, where it is one.
    pub fn from_word(word: &str) -> Option<ErrorWord> {
        ErrorWord::ALL.into_iter().find(|error| error.word() == word)
    }
}
