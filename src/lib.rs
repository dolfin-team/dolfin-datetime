//! `dolfin-datetime` — date, time, datetime and duration parsing for the Dolfin
//! DSL.
//!
//! The Dolfin parser identifies a parenthesised smart literal `(...)` as
//! temporal and hands its raw content to [`parse_temporal`], which returns a
//! typed [`TemporalExpr`] ready for Turtle serialisation via `to_xsd()`.
//!
//! ```
//! use dolfin_datetime::{parse_temporal, TemporalContext, TemporalExpr};
//!
//! let ctx = TemporalContext::strict();
//! let expr = parse_temporal("June 1st 2026", &ctx).unwrap();
//! assert_eq!(expr.to_xsd(), "2026-06-01");
//! assert!(matches!(expr, TemporalExpr::Date(_)));
//! ```
//!
//! Bare duration terms are parsed by [`parse_duration`]. Temporal arithmetic
//! (§6 of the spec) is not implemented in this crate. Rules get it through
//! retox: a `?m = …` line lowers `date ± duration`, `date - date` and
//! `duration ± duration` (with `now()` as a `date_time`) to the temporal
//! `math:sum` / `math:difference`, which do calendar arithmetic on the
//! `xsd:duration` this crate emits. Still missing: arithmetic in fact values
//! (constant folding of temporal literals), on `time` values, and `*` / `/`
//! on durations.

mod context;
mod error;
mod parser;
mod serial;
mod timezone;
mod types;
mod xsd_order;

pub use context::{parse_locale_order, DateField, DateLocale, TemporalContext, Timezone};
pub use error::TemporalError;
pub use parser::duration::parse_duration;
pub use parser::parse_temporal;
pub use timezone::{resolve_abbrev, resolve_named};
pub use xsd_order::xsd_partial_cmp;
pub use types::{Date, DateTime, Duration, TemporalExpr, TemporalKind, Time, UtcOffset};
