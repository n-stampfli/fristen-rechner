//! Eigener kleiner Datumstyp statt einer Bibliothek: Grenzen (Jahre 1 bis 9999) und Fehlermeldungen müssen genau
//! denen von Python entsprechen, sonst antworten die beiden Fassungen am Rand des Kalenders verschieden.

use std::fmt;

/// Fehler wie ValueError/OverflowError in Python («Eingabe nicht berechenbar: …») oder ein fachlicher Eingabefehler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fehler {
    Eingabe(String),
    Kalender(String),
}

impl Fehler {
    pub fn detail(&self) -> String {
        match self {
            Fehler::Eingabe(t) => t.clone(),
            Fehler::Kalender(t) => format!("Eingabe nicht berechenbar: {t}"),
        }
    }
}

pub type Ergibt<T> = Result<T, Fehler>;

const AUSSER_BEREICH: &str = "date value out of range";
/// date.max.toordinal()
const MAX: i64 = 3_652_059;
const VOR_MONAT: [i64; 13] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, 365];

/// Tagesnummer wie date.toordinal(): 1 = 1.1.0001.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Datum(i32);

pub fn schaltjahr(j: i64) -> bool {
    j % 4 == 0 && (j % 100 != 0 || j % 400 == 0)
}

/// Tage im Monat (Monat 1 bis 12).
pub fn monatslaenge(j: i64, m: u32) -> u32 {
    let n = (VOR_MONAT[m as usize] - VOR_MONAT[m as usize - 1]) as u32;
    if m == 2 && schaltjahr(j) { n + 1 } else { n }
}

fn tage_vor_jahr(j: i64) -> i64 {
    let y = j - 1;
    y * 365 + y / 4 - y / 100 + y / 400
}

fn tage_vor_monat(j: i64, m: u32) -> i64 {
    VOR_MONAT[m as usize - 1] + i64::from(m > 2 && schaltjahr(j))
}

/// Fehlermeldung von date(jahr, …) für ein Jahr ausserhalb von 1 bis 9999 (CPython 3.13).
fn jahr_fehler(j: i128) -> Fehler {
    let text = if i64::try_from(j).is_err() {
        "Python int too large to convert to C long".to_string()
    } else if j > i128::from(i32::MAX) {
        "signed integer is greater than maximum".to_string()
    } else if j < i128::from(i32::MIN) {
        "signed integer is less than minimum".to_string()
    } else {
        format!("year {j} is out of range")
    };
    Fehler::Kalender(text)
}

impl Datum {
    /// Wie date(j, m, t): Monat und Tag müssen gültig sein, das Jahr wird geprüft.
    pub fn neu(j: i128, m: u32, t: u32) -> Ergibt<Datum> {
        if !(1..=9999).contains(&j) {
            return Err(jahr_fehler(j));
        }
        let j = j as i64;
        if !(1..=12).contains(&m) || t < 1 || t > monatslaenge(j, m) {
            return Err(Fehler::Kalender("day is out of range for month".into()));
        }
        Ok(Datum((tage_vor_jahr(j) + tage_vor_monat(j, m) + i64::from(t)) as i32))
    }

    pub fn aus_nummer(n: i64) -> Ergibt<Datum> {
        if (1..=MAX).contains(&n) { Ok(Datum(n as i32)) } else { Err(Fehler::Kalender(AUSSER_BEREICH.into())) }
    }

    pub fn nummer(self) -> i64 {
        i64::from(self.0)
    }

    /// «2026-03-31»; nur für feste Werte und Tests.
    pub fn iso(s: &str) -> Datum {
        let mut t = s.split('-').map(|x| x.parse::<i32>().expect("ISO-Datum"));
        let (j, m, d) = (t.next().expect("Jahr"), t.next().expect("Monat"), t.next().expect("Tag"));
        Datum::neu(i128::from(j), m as u32, d as u32).expect("gültiges Datum")
    }

    /// (Jahr, Monat, Tag).
    pub fn jmt(self) -> (i64, u32, u32) {
        let n = i64::from(self.0);
        // Schätzung aus der mittleren Jahreslänge, dann höchstens um eins korrigieren.
        let mut j = (n * 400 / 146_097) + 1;
        while tage_vor_jahr(j) >= n {
            j -= 1;
        }
        while tage_vor_jahr(j + 1) < n {
            j += 1;
        }
        let rest = n - tage_vor_jahr(j);
        let mut m = 12;
        while tage_vor_monat(j, m) >= rest {
            m -= 1;
        }
        (j, m, (rest - tage_vor_monat(j, m)) as u32)
    }

    pub fn jahr(self) -> i64 {
        self.jmt().0
    }
    pub fn monat(self) -> u32 {
        self.jmt().1
    }
    pub fn tag(self) -> u32 {
        self.jmt().2
    }

    /// 0 = Montag, wie date.weekday().
    pub fn wochentag(self) -> usize {
        ((self.0 + 6) % 7) as usize
    }

    /// d + n * TAG: Überschreitet das Datum den Kalender, ist das ein Fehler, nie ein Umlauf.
    pub fn plus(self, n: i64) -> Ergibt<Datum> {
        Datum::aus_nummer(i64::from(self.0).saturating_add(n))
    }

    /// d + n * TAG für eine Zahl beliebiger Grösse aus der Eingabe, mit den Meldungen von timedelta.
    pub fn plus_eingabe(self, n: i128) -> Ergibt<Datum> {
        if i32::try_from(n).is_err() {
            return Err(Fehler::Kalender("Python int too large to convert to C int".into()));
        }
        if n.abs() > 999_999_999 {
            return Err(Fehler::Kalender(format!("days={n}; must have magnitude <= 999999999")));
        }
        self.plus(n as i64)
    }

    /// Tage von `andere` bis self.
    pub fn minus(self, andere: Datum) -> i64 {
        i64::from(self.0 - andere.0)
    }
}

/// ISO-Schreibweise wie date.isoformat().
impl fmt::Display for Datum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (j, m, t) = self.jmt();
        write!(f, "{j:04}-{m:02}-{t:02}")
    }
}
