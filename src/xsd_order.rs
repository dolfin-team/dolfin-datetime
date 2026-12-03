//! XSD 1.1 order of `xsd:date`, `xsd:time` and `xsd:dateTime` lexical forms
//! (a partial order: zoned vs unzoned values may be incomparable). Values are
//! read with [`parse_temporal`]; this module holds only the ordering.

use std::cmp::Ordering;

use crate::context::{TemporalContext, ISO};
use crate::parser::datetime::local_secs;
use crate::parser::parse_temporal;
use crate::types::{Date, Time, TemporalExpr, UtcOffset};

/// XSD timezone window: an unzoned value lies somewhere within ±14h of UTC.
const TZ_WINDOW_SECS: i64 = 14 * 3600;
/// Reference date XSD puts an `xsd:time` on before comparing.
const TIME_REF_DATE: Date = Date { year: 1972, month: 12, day: 31 };
/// The XSD date/time separator, a space in the smart-literal grammar.
const XSD_T: char = 'T';
const LITERAL_SEP: &str = " ";

/// Order of two lexical forms of `xsd:<local>` (`date`, `time`, `dateTime`).
/// `None` when either side does not read as that type, or the pair is
/// incomparable (zoned vs unzoned within 14h). The caller checks the XSD
/// lexical form first (`dolfin_ir::xsd::is_lexical`).
// ponytail: fractional seconds and zoned xsd:date do not parse here, so they
// give None (the gate decides); extend the parser if they must compare client-side.
pub fn xsd_partial_cmp(local: &str, a: &str, b: &str) -> Option<Ordering> {
    let (a, oa) = instant(local, a)?;
    let (b, ob) = instant(local, b)?;
    let utc = |secs: i64, off: UtcOffset| secs - i64::from(off.total_minutes) * 60;
    match (oa, ob) {
        (Some(x), Some(y)) => Some(utc(a, x).cmp(&utc(b, y))),
        (None, None) => Some(a.cmp(&b)),
        _ => {
            let range = |secs: i64, off: Option<UtcOffset>| match off {
                Some(o) => (utc(secs, o), utc(secs, o)),
                None => (secs - TZ_WINDOW_SECS, secs + TZ_WINDOW_SECS),
            };
            let ((alo, ahi), (blo, bhi)) = (range(a, oa), range(b, ob));
            if ahi < blo {
                Some(Ordering::Less)
            } else if alo > bhi {
                Some(Ordering::Greater)
            } else {
                None
            }
        }
    }
}

/// Wall-clock seconds and zone of `s` read as `xsd:<local>`.
fn instant(local: &str, s: &str) -> Option<(i64, Option<UtcOffset>)> {
    let iso = TemporalContext { locale: Some(ISO), timezone: None };
    let text = if local == "dateTime" { s.replacen(XSD_T, LITERAL_SEP, 1) } else { s.to_owned() };
    let midnight = Time { hour: 0, minute: 0, second: 0, offset: None };
    match (local, parse_temporal(&text, &iso).ok()?) {
        ("date", TemporalExpr::Date(d)) => Some((local_secs(d, midnight), None)),
        ("time", TemporalExpr::Time(t)) => Some((local_secs(TIME_REF_DATE, t), t.offset)),
        ("dateTime", TemporalExpr::DateTime(dt)) => Some((local_secs(dt.date, dt.time), dt.time.offset)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TemporalContext;

    /// Pins what the smart-literal parser accepts in strict mode: bare ISO
    /// dates parse; the zoned and `T` wire shapes still do not.
    #[test]
    fn parse_accepts_xsd_shapes() {
        let ctx = TemporalContext::strict();
        assert!(parse_temporal("2024-01-01", &ctx).is_ok());
        for s in [
            "2024-01-01Z",
            "2024-01-01T10:00:00",
            "2024-01-01T10:00:00+02:00",
            "2024-01-01T10:00:00Z",
            "2024-01-01T10:00:00.5Z",
        ] {
            assert!(parse_temporal(s, &ctx).is_err(), "{s}");
        }
        assert!(parse_temporal("10:00:00Z", &ctx).is_ok());
    }

    #[test]
    fn xsd_partial_cmp_date() {
        assert_eq!(xsd_partial_cmp("date", "2024-01-01", "2024-01-02"), Some(Ordering::Less));
        assert_eq!(xsd_partial_cmp("date", "2024-01-02", "2024-01-02"), Some(Ordering::Equal));
        assert_eq!(xsd_partial_cmp("date", "2024-01-03", "2024-01-02"), Some(Ordering::Greater));
        assert_eq!(xsd_partial_cmp("date", "2023-12-31", "2024-01-01"), Some(Ordering::Less));
    }

    #[test]
    fn xsd_partial_cmp_zoned_offsets() {
        assert_eq!(
            xsd_partial_cmp("dateTime", "2024-01-01T10:00:00+02:00", "2024-01-01T08:00:00Z"),
            Some(Ordering::Equal)
        );
        assert_eq!(xsd_partial_cmp("time", "10:00:00+02:00", "09:00:00Z"), Some(Ordering::Less));
    }

    #[test]
    fn xsd_partial_cmp_unzoned() {
        assert_eq!(xsd_partial_cmp("dateTime", "2024-01-01T10:00:00", "2024-01-01T09:59:59"), Some(Ordering::Greater));
        assert_eq!(xsd_partial_cmp("time", "10:00:00", "10:00:01"), Some(Ordering::Less));
    }

    #[test]
    fn xsd_partial_cmp_mixed_zone_window() {
        assert_eq!(xsd_partial_cmp("dateTime", "2024-01-01T10:00:00", "2024-01-01T12:00:00Z"), None);
        assert_eq!(xsd_partial_cmp("dateTime", "2024-01-01T10:00:00", "2024-01-03T12:00:00Z"), Some(Ordering::Less));
        assert_eq!(xsd_partial_cmp("dateTime", "2024-01-03T12:00:00Z", "2024-01-01T10:00:00"), Some(Ordering::Greater));
    }

    #[test]
    fn xsd_partial_cmp_wrong_local_or_garbage() {
        assert_eq!(xsd_partial_cmp("date", "2024-01-01T10:00:00", "2024-01-02"), None);
        assert_eq!(xsd_partial_cmp("date", "nope", "2024-01-02"), None);
        assert_eq!(xsd_partial_cmp("duration", "P1D", "P2D"), None);
    }

    #[test]
    fn xsd_partial_cmp_fraction_is_none() {
        assert_eq!(xsd_partial_cmp("dateTime", "2024-01-01T10:00:00.5Z", "2024-01-01T10:00:01Z"), None);
    }
}
