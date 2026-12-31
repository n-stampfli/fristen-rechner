//! Gemeinsame Helfer der Integrationstests (entsprechen D und unklar in den Python-Tests).
#![allow(dead_code)]

use fristen_rechner::datum::Datum;
use fristen_rechner::rechner::{Ergebnis, Hinweis};

pub fn d(s: &str) -> Datum {
    Datum::iso(s)
}

/// e.ende als erwarteter Wert (Python vergleicht den ISO-Text).
pub fn am(s: &str) -> Option<Datum> {
    Some(Datum::iso(s))
}

pub fn unklar(e: &Ergebnis) -> Vec<&Hinweis> {
    e.hinweise.iter().filter(|h| h.art == "unklar").collect()
}
