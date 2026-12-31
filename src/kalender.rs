//! Kalender: Ostern, Feiertage (Bund + Kanton), Werktage, Monatsrechnung, Gerichts- und Betreibungsferien.
//! Kalender und Feiertage. Quellen und Stand: docs/RECHTSGRUNDLAGEN.md.

use crate::datum::{Datum, Ergibt, Fehler, monatslaenge};
use crate::kantone::{kanton as kanton_daten, name_in_auswahl};

pub const WOCHENTAGE: [&str; 7] = ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"];

/// Datum Schweizer Schreibweise mit Wochentag, z. B. «Mo 31.03.2025».
pub fn fmt(d: Datum) -> String {
    let (j, m, t) = d.jmt();
    format!("{} {t:02}.{m:02}.{j}", &WOCHENTAGE[d.wochentag()][..2])
}

/// Ostersonntag (gregorianischer Kalender, Algorithmus nach Meeus/Jones/Butcher).
pub fn ostern(jahr: i64) -> Ergibt<Datum> {
    let a = jahr.rem_euclid(19);
    let (b, c) = (jahr.div_euclid(100), jahr.rem_euclid(100));
    let (d, e) = (b.div_euclid(4), b.rem_euclid(4));
    let f = (b + 8).div_euclid(25);
    let g = (b - f + 1).div_euclid(3);
    let h = (19 * a + b - d - g + 15).rem_euclid(30);
    let (i, k) = (c.div_euclid(4), c.rem_euclid(4));
    let l = (32 + 2 * e + 2 * i - h - k).rem_euclid(7);
    let m = (a + 11 * h + 22 * l).div_euclid(451);
    let n = h + l - 7 * m + 114;
    Datum::neu(i128::from(jahr), n.div_euclid(31) as u32, n.rem_euclid(31) as u32 + 1)
}

pub fn monatsende(d: Datum) -> Ergibt<Datum> {
    let (j, m, _) = d.jmt();
    Datum::neu(i128::from(j), m, monatslaenge(j, m))
}

/// Tag mit derselben Zahl n Monate später (n darf negativ sein). Fehlt dieser Tag im Zielmonat, gilt der letzte Tag
/// des Monats (OR 77 Abs. 1 Ziff. 3, ZPO 142 Abs. 2). Gibt (Datum, gekappt) zurück.
pub fn plus_monate(d: Datum, n: i128) -> Ergibt<(Datum, bool)> {
    let (j, monat, tag) = d.jmt();
    // Gesättigt: jenseits dieser Grösse bleibt die Meldung dieselbe.
    let m = i128::from(monat - 1).saturating_add(n);
    let jahr = i128::from(j).saturating_add(m.div_euclid(12));
    let neuer_monat = m.rem_euclid(12) as u32 + 1;
    // Wie calendar.monthrange: die Monatslänge wiederholt sich alle 400 Jahre.
    let letzter = monatslaenge(2000 + jahr.rem_euclid(400) as i64, neuer_monat);
    Ok((Datum::neu(jahr, neuer_monat, tag.min(letzter))?, tag > letzter))
}

/// n-ter Sonntag im Monat plus `tage` Tage.
fn nach_sonntag(jahr: i64, monat: u32, n: i64, tage: i64) -> Ergibt<Datum> {
    let d = Datum::neu(i128::from(jahr), monat, 1)?;
    let d = d.plus((6 - d.wochentag() as i64).rem_euclid(7))?;
    d.plus(7 * (n - 1) + tage)
}

/// (Name, Datum im Jahr j mit Ostersonntag e) zu einem Schlüssel.
fn tag_regel(key: &str, j: i64, e: Datum) -> Ergibt<(&'static str, Datum)> {
    let fest = |m, t| Datum::neu(i128::from(j), m, t);
    Ok(match key {
        "neujahr" => ("Neujahr", fest(1, 1)?),
        "berchtoldstag" => ("Berchtoldstag (2. Januar)", fest(1, 2)?),
        "heilige_drei_koenige" => ("Dreikönige (6. Januar)", fest(1, 6)?),
        "unabhaengigkeit_ne" => ("1. März (Neuenburg)", fest(3, 1)?),
        "josefstag" => ("Josefstag (19. März)", fest(3, 19)?),
        "karfreitag" => ("Karfreitag", e.plus(-2)?),
        "ostermontag" => ("Ostermontag", e.plus(1)?),
        "tag_der_arbeit" => ("1. Mai", fest(5, 1)?),
        "auffahrt" => ("Auffahrt", e.plus(39)?),
        "freitag_nach_auffahrt" => ("Freitag nach Auffahrt", e.plus(40)?),
        "pfingstmontag" => ("Pfingstmontag", e.plus(50)?),
        "fronleichnam" => ("Fronleichnam", e.plus(60)?),
        "plebiszit_ju" => ("23. Juni (Jura)", fest(6, 23)?),
        "peter_und_paul" => ("Peter und Paul (29. Juni)", fest(6, 29)?),
        "bundesfeiertag" => ("Bundesfeiertag", fest(8, 1)?),
        "mariae_himmelfahrt" => ("Mariä Himmelfahrt", fest(8, 15)?),
        "jeune_genevois" => ("Jeûne genevois", nach_sonntag(j, 9, 1, 4)?),
        "bettagsmontag" => ("Bettagsmontag", nach_sonntag(j, 9, 3, 1)?),
        "bruderklausenfest" => ("Bruderklausenfest (25. September)", fest(9, 25)?),
        "allerheiligen" => ("Allerheiligen", fest(11, 1)?),
        "mariae_empfaengnis" => ("Mariä Empfängnis", fest(12, 8)?),
        "heiligabend" => ("24. Dezember", fest(12, 24)?),
        "weihnachten" => ("Weihnachten", fest(12, 25)?),
        "stefanstag" => ("Stefanstag (26. Dezember)", fest(12, 26)?),
        "restauration_ge" => ("Restauration de la République (31. Dezember)", fest(12, 31)?),
        "silvester" => ("31. Dezember", fest(12, 31)?),
        _ => return Err(Fehler::Kalender(format!("Unbekannter Feiertag: {key}"))),
    })
}

/// Bedingte Feiertage (Wortlaut der Quelle in docs/RECHTSGRUNDLAGEN.md).
fn bedingung_erfuellt(regel: &str, j: i64) -> Ergibt<bool> {
    let wt = |m, t| Datum::neu(i128::from(j), m, t).map(Datum::wochentag);
    Ok(match regel {
        "stefanstag_nicht_nach_mo_fr" => !matches!(wt(12, 25)?, 0 | 4),
        "nur_nach_sonntag_1_1" => wt(1, 1)? == 6,
        "nur_nach_sonntag_25_12" => wt(12, 25)? == 6,
        _ => return Err(Fehler::Kalender(format!("Unbekannte Bedingung: {regel}"))),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Feiertag {
    pub datum: Datum,
    pub name: String,
    pub grundlage: String,
}

fn setzen(t: &mut Vec<Feiertag>, neu: Feiertag) {
    match t.iter_mut().find(|f| f.datum == neu.datum) {
        Some(alt) => *alt = neu,
        None => t.push(neu),
    }
}

/// Feiertage eines Jahres (ohne Samstage und Sonntage als solche). zpo: Liste für ZPO 142 Abs. 3 und SchKG 31.
pub fn feiertage(jahr: i64, kanton: &str, josefstag: bool, zpo: bool) -> Ergibt<Vec<Feiertag>> {
    let mut t = vec![Feiertag {
        datum: Datum::neu(i128::from(jahr), 8, 1)?,
        name: "Bundesfeiertag".into(),
        grundlage: "BV Art. 110 Abs. 3".into(),
    }];
    if kanton.is_empty() {
        return Ok(t);
    }
    let kt = kanton_daten(kanton).ok_or_else(|| Fehler::Kalender(format!("Unbekannter Kanton: {kanton}")))?;
    let k = kt.fuer(zpo);
    let e = ostern(jahr)?;
    for &key in k.tage {
        let (name, datum) = tag_regel(key, jahr, e)?;
        if let Some((_, regel)) = k.bedingt.iter().find(|(s, _)| *s == key)
            && !bedingung_erfuellt(regel, jahr)?
        {
            continue;
        }
        let mut name = name.to_string();
        let mut gl = k.grundlage.to_string();
        if let Some((_, grund)) = k.unsicher.iter().find(|(s, _)| *s == key) {
            gl = format!("{gl}; ungeprüft: {grund}");
        } else if !kt.ungeprueft.is_empty() && key != "bundesfeiertag" {
            gl.push_str("; ungeprüft: kantonale Liste insgesamt nicht gesichert");
        }
        if let Some((aj, am, at)) = k.ab
            && datum < Datum::neu(i128::from(aj), am, at)?
        {
            gl = format!("{gl}; ungeprüft: Quelle gilt erst ab {at}.{am}.{aj}");
        }
        if let Some(alt) = t.iter().find(|f| f.datum == datum) {
            if key == "bundesfeiertag" {
                gl = format!("BV Art. 110 Abs. 3; {gl}");
            } else {
                // Zwei Feiertage am selben Tag (z. B. Auffahrt = 1. Mai): beide nennen.
                name = format!("{} und {name}", alt.name);
            }
        }
        setzen(&mut t, Feiertag { datum, name, grundlage: gl });
    }
    if josefstag && kanton == "LU" && !zpo {
        setzen(&mut t, Feiertag {
            datum: Datum::neu(i128::from(jahr), 3, 19)?,
            name: "Josefstag (Gemeinde-Ruhetag)".into(),
            grundlage: "SRL 855 § 1a Abs. 1 lit. c, Abs. 2 (LU)".into(),
        });
    }
    Ok(t)
}

/// Werktag-Prüfung für einen Ort. samstag: Samstag gilt als Feiertag (SR 173.110.3 bzw. ZPO 142 Abs. 3).
pub struct Kalender {
    pub kanton: String,
    pub josefstag: bool,
    pub samstag: bool,
    pub zpo: bool,
    cache: Vec<(i64, Vec<Feiertag>)>,
    /// Ungeprüfte Feiertage, die eine Frist verschoben haben.
    pub unsicher_benutzt: Vec<Feiertag>,
}

impl Kalender {
    pub fn neu(kanton: &str, josefstag: bool, samstag: bool, zpo: bool) -> Ergibt<Kalender> {
        if name_in_auswahl(kanton).is_none() {
            return Err(Fehler::Kalender(format!("Unbekannter Kanton: {kanton}")));
        }
        Ok(Kalender { kanton: kanton.into(), josefstag, samstag, zpo, cache: Vec::new(), unsicher_benutzt: Vec::new() })
    }

    pub fn feiertag(&mut self, d: Datum) -> Ergibt<Option<Feiertag>> {
        let jahr = d.jahr();
        let i = match self.cache.iter().position(|(j, _)| *j == jahr) {
            Some(i) => i,
            None => {
                let t = feiertage(jahr, &self.kanton, self.josefstag, self.zpo)?;
                self.cache.push((jahr, t));
                self.cache.len() - 1
            }
        };
        Ok(self.cache[i].1.iter().find(|f| f.datum == d).cloned())
    }

    /// (Grund, Rechtsgrundlage), wenn d kein Werktag ist.
    pub fn grund_kein_werktag(
        &mut self,
        d: Datum,
        samstag_grundlage: &str,
        sonntag_grundlage: &str,
    ) -> Ergibt<Option<(String, String)>> {
        if let Some(f) = self.feiertag(d)? {
            let entscheidend = d.wochentag() < 5 || (d.wochentag() == 5 && !self.samstag);
            if f.grundlage.contains("ungeprüft") && entscheidend && !self.unsicher_benutzt.contains(&f) {
                self.unsicher_benutzt.push(f.clone());
            }
            return Ok(Some((format!("{} (Feiertag)", f.name), f.grundlage)));
        }
        if d.wochentag() == 6 {
            return Ok(Some(("Sonntag".into(), sonntag_grundlage.into())));
        }
        if d.wochentag() == 5 && self.samstag {
            return Ok(Some(("Samstag (einem Feiertag gleichgestellt)".into(), samstag_grundlage.into())));
        }
        Ok(None)
    }

    /// Nur Abfrage: zählt nicht als «benutzt» für die Hinweise zu ungeprüften Feiertagen.
    pub fn ist_werktag(&mut self, d: Datum) -> Ergibt<bool> {
        if self.feiertag(d)?.is_some() {
            return Ok(false);
        }
        Ok(!(d.wochentag() == 6 || (d.wochentag() == 5 && self.samstag)))
    }
}

/// Stillstand oder Ferien: (von, bis, Bezeichnung).
pub type Zeit = (Datum, Datum, &'static str);

/// Stillstand der Fristen nach ZPO 145 Abs. 1, falls d hineinfällt.
pub fn gerichtsferien(d: Datum) -> Ergibt<Option<Zeit>> {
    let j = d.jahr();
    for jahr in [j - 1, j] {
        let e = ostern(jahr)?;
        let j = i128::from(jahr);
        let zeiten = [
            (e.plus(-7)?, e.plus(7)?, "Ostern"),
            (Datum::neu(j, 7, 15)?, Datum::neu(j, 8, 15)?, "Sommer"),
            (Datum::neu(j, 12, 18)?, Datum::neu(j + 1, 1, 2)?, "Weihnachten/Neujahr"),
        ];
        if let Some(z) = zeiten.into_iter().find(|z| z.0 <= d && d <= z.1) {
            return Ok(Some(z));
        }
    }
    Ok(None)
}

/// Betreibungsferien nach SchKG 56 Ziff. 2: Ostern ±7, 15.–31.7., Weihnachten ±7.
pub fn betreibungsferien(d: Datum) -> Ergibt<Option<Zeit>> {
    let j = d.jahr();
    for jahr in [j - 1, j] {
        let e = ostern(jahr)?;
        let j = i128::from(jahr);
        let x = Datum::neu(j, 12, 25)?;
        let zeiten = [
            (e.plus(-7)?, e.plus(7)?, "Ostern"),
            (Datum::neu(j, 7, 15)?, Datum::neu(j, 7, 31)?, "Juli"),
            (x.plus(-7)?, x.plus(7)?, "Weihnachten"),
        ];
        if let Some(z) = zeiten.into_iter().find(|z| z.0 <= d && d <= z.1) {
            return Ok(Some(z));
        }
    }
    Ok(None)
}

/// Dienstjahr am Tag d (1 = erstes Dienstjahr), Jahre gerechnet wie OR 77 Abs. 1 Ziff. 3.
pub fn dienstjahr(beginn: Datum, d: Datum) -> Ergibt<i64> {
    // Alle Jahre vor der Differenz der Kalenderjahre liegen sicher vor d: dort anfangen (Python zählt ab 1; gleiches
    // Ergebnis und gleiche Fehler, aber auch bei Daten am Anfang des Kalenders sofort fertig).
    let mut n = (d.jahr() - beginn.jahr() - 1).max(1);
    while plus_monate(beginn, 12 * i128::from(n))?.0 <= d {
        n += 1;
    }
    Ok(n)
}
