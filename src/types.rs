//! Public output types and their XSD mapping (§2, §3.2, §3.3).

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// One parsed temporal expression. Type is inferred from the literal content
/// (§5); the author never writes the XSD type explicitly.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TemporalExpr {
    Date(Date),
    Time(Time),
    DateTime(DateTime),
    Duration(Duration),
}

/// Which of the four temporal types an expression is: the one classifier,
/// shared by rowl's `resolve_temporal` and `dolfin-form-ir`'s default resolver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemporalKind {
    Date,
    Time,
    DateTime,
    Duration,
}

impl TemporalKind {
    pub const ALL: [TemporalKind; 4] =
        [TemporalKind::Date, TemporalKind::Time, TemporalKind::DateTime, TemporalKind::Duration];

    /// The Dolfin constructor keyword (`date_time(...)`).
    pub fn keyword(self) -> &'static str {
        match self {
            TemporalKind::Date => "date",
            TemporalKind::Time => "time",
            TemporalKind::DateTime => "date_time",
            TemporalKind::Duration => "duration",
        }
    }

    /// The `xsd:` local name (`dateTime`).
    pub fn xsd_local(self) -> &'static str {
        match self {
            TemporalKind::Date => "date",
            TemporalKind::Time => "time",
            TemporalKind::DateTime => "dateTime",
            TemporalKind::Duration => "duration",
        }
    }

    /// Why a value of kind `got` does not fit a `self(...)` literal.
    pub fn mismatch(self, got: TemporalKind) -> String {
        format!("{}(...) declared but value parses as a {}", self.keyword(), got.keyword())
    }

    /// The compact XSD type name (`xsd:dateTime`).
    pub fn xsd_type(self) -> &'static str {
        match self {
            TemporalKind::Date => "xsd:date",
            TemporalKind::Time => "xsd:time",
            TemporalKind::DateTime => "xsd:dateTime",
            TemporalKind::Duration => "xsd:duration",
        }
    }
}

impl TemporalExpr {
    pub fn kind(&self) -> TemporalKind {
        match self {
            TemporalExpr::Date(_) => TemporalKind::Date,
            TemporalExpr::Time(_) => TemporalKind::Time,
            TemporalExpr::DateTime(_) => TemporalKind::DateTime,
            TemporalExpr::Duration(_) => TemporalKind::Duration,
        }
    }

    /// The XSD type name, e.g. `"xsd:date"`. Handy for Turtle serialisation.
    pub fn xsd_type(&self) -> &'static str {
        self.kind().xsd_type()
    }

    /// The lexical value to embed in a Turtle typed literal.
    pub fn to_xsd(&self) -> String {
        match self {
            TemporalExpr::Date(d) => d.to_xsd(),
            TemporalExpr::Time(t) => t.to_xsd(),
            TemporalExpr::DateTime(dt) => dt.to_xsd(),
            TemporalExpr::Duration(du) => du.to_xsd(),
        }
    }
}

/// A calendar date, always normalised to (year, month, day).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Date {
    /// Negative values for BCE (proleptic Gregorian).
    pub year: i32,
    /// 1–12.
    pub month: u8,
    /// 1–31.
    pub day: u8,
}

/// A wall-clock time with optional timezone offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Time {
    pub hour: u8,
    pub minute: u8,
    /// 0 if not specified.
    pub second: u8,
    pub offset: Option<UtcOffset>,
}

/// A combined date and time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct DateTime {
    pub date: Date,
    pub time: Time,
}

/// An ISO 8601 duration with all components. Negative durations are expressed
/// via the `negative` flag (§9.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Duration {
    pub negative: bool,
    pub years: u32,
    pub months: u32,
    pub weeks: u32,
    pub days: u32,
    pub hours: u32,
    pub minutes: u32,
    pub seconds: u32,
}

/// A timezone offset from UTC, in total minutes (may be negative).
/// E.g. CET = +60, EST = -300.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct UtcOffset {
    pub total_minutes: i32,
}
