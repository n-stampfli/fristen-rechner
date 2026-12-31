//! Kantonale Feiertage: Liste je Kanton (Daten in kantone_daten.rs).

#[path = "kantone_daten.rs"]
mod daten;
pub use daten::{KANTON_DATEN, KANTONE};

pub struct Liste {
    pub grundlage: &'static str,
    pub tage: &'static [&'static str],
    pub quelle: &'static str,
    pub url: &'static str,
    /// Gezählt, aber ungeprüft: (Schlüssel, Grund).
    pub unsicher: &'static [(&'static str, &'static str)],
    /// (Schlüssel, Regel in kalender::bedingung_erfuellt).
    pub bedingt: &'static [(&'static str, &'static str)],
    /// Quelle gilt erst ab diesem Tag (Jahr, Monat, Tag).
    pub ab: Option<(i32, u32, u32)>,
    pub hinweis: &'static str,
}

pub struct Kanton {
    pub code: &'static str,
    pub name: &'static str,
    pub liste: Liste,
    /// Eigene Liste für Fristen nach ZPO 142 Abs. 3 (und SchKG 31).
    pub zpo: Option<Liste>,
    pub hinweis: &'static str,
    pub ungeprueft: &'static str,
    pub fehlt: &'static str,
}

impl Kanton {
    pub fn fuer(&self, zpo: bool) -> &Liste {
        match &self.zpo {
            Some(l) if zpo => l,
            _ => &self.liste,
        }
    }
}

pub fn kanton(code: &str) -> Option<&'static Kanton> {
    KANTON_DATEN.iter().find(|k| k.code == code)
}

/// Name in der Auswahl, auch für «» (kein Kanton).
pub fn name_in_auswahl(code: &str) -> Option<&'static str> {
    KANTONE.iter().find(|(c, _)| *c == code).map(|(_, n)| *n)
}

pub fn status(k: &Kanton, zpo: bool) -> &'static str {
    if !k.ungeprueft.is_empty() {
        "ungeprüft"
    } else if !k.fehlt.is_empty() || !k.fuer(zpo).unsicher.is_empty() {
        "teilweise ungeprüft"
    } else {
        "geprüft"
    }
}
