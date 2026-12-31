//! Fristberechnung nach Schweizer Recht. Jeder Schritt nennt seine Rechtsgrundlage.

use crate::datum::{Datum, Ergibt, Fehler};
use crate::kalender::{
    Kalender, Zeit, betreibungsferien, dienstjahr, fmt, gerichtsferien, monatsende, plus_monate,
};
use crate::kantone::kanton as kanton_daten;
use crate::tabellen::*;

pub const UNGEPRUEFT: &str = "ungeprüft: keine Rechtsprechung im Volltext gelesen";

#[derive(Clone, Debug)]
pub struct Schritt {
    pub text: String,
    pub grundlage: String,
    pub datum: Option<Datum>,
}

#[derive(Clone, Debug)]
pub struct Hinweis {
    /// «unklar», «achtung» oder «info».
    pub art: &'static str,
    pub text: String,
    pub grundlage: String,
}

#[derive(Clone, Debug)]
pub struct Ergebnis {
    pub art: &'static str,
    pub titel: String,
    pub ende: Option<Datum>,
    pub ende_label: String,
    pub schritte: Vec<Schritt>,
    pub hinweise: Vec<Hinweis>,
}

impl Ergebnis {
    fn neu(art: &'static str, titel: &str) -> Ergebnis {
        Ergebnis {
            art,
            titel: titel.into(),
            ende: None,
            ende_label: "Fristende".into(),
            schritte: Vec::new(),
            hinweise: Vec::new(),
        }
    }

    fn schritt(&mut self, text: impl Into<String>, grundlage: impl Into<String>, datum: Option<Datum>) {
        self.schritte.push(Schritt { text: text.into(), grundlage: grundlage.into(), datum });
    }

    fn hinweis(&mut self, art: &'static str, text: impl Into<String>, grundlage: impl Into<String>) {
        self.hinweise.push(Hinweis { art, text: text.into(), grundlage: grundlage.into() });
    }

    /// Ergebnis als Klartext zum Kopieren.
    pub fn als_text(&self, stand: &[(&str, &str)], ort: &str) -> String {
        let mut z = vec![format!("Fristen-Rechner: {}", self.titel)];
        if !ort.is_empty() {
            z.push(format!("Feiertage: {ort}"));
        }
        z.push(format!("{}: {}", self.ende_label, self.ende.map_or_else(|| "–".to_string(), fmt)));
        z.push(String::new());
        z.push("Rechenschritte".into());
        for (i, s) in self.schritte.iter().enumerate() {
            let datum = s.datum.map_or_else(String::new, |d| format!(" [{}]", fmt(d)));
            z.push(format!("{}.{datum} {}", i + 1, s.text));
            z.push(format!("   Grundlage: {}", s.grundlage));
        }
        if !self.hinweise.is_empty() {
            z.push(String::new());
            z.push("Hinweise".into());
            let mut sortiert: Vec<&Hinweis> = self.hinweise.iter().collect();
            sortiert.sort_by_key(|h| match h.art {
                "unklar" => 0,
                "achtung" => 1,
                _ => 2,
            });
            for h in sortiert {
                let wort = match h.art {
                    "unklar" => "unklar",
                    "achtung" => "Achtung",
                    "info" => "Hinweis",
                    anderes => anderes,
                };
                let gl = if h.grundlage.is_empty() { String::new() } else { format!(" ({})", h.grundlage) };
                z.push(format!("- {wort}: {}{gl}", h.text));
            }
        }
        if !stand.is_empty() {
            z.push(String::new());
            let teile: Vec<String> = stand.iter().map(|(k, v)| format!("{k} {v}")).collect();
            z.push(format!("Rechtsstand: {}", teile.join("; ")));
        }
        z.push(String::new());
        z.push("Keine Rechtsberatung – Prototyp. Berechnung mit festen Regeln, ohne KI.".into());
        z.join("\n")
    }
}

fn eingabe<T>(text: impl Into<String>) -> Ergibt<T> {
    Err(Fehler::Eingabe(text.into()))
}

/// Hinweise zur Feiertagsliste des Kantons und zu ungeprüften Feiertagen, die eine Frist verschoben haben.
fn kanton_hinweis(e: &mut Ergebnis, kanton: &str, kal: Option<&Kalender>) -> Ergibt<()> {
    if kanton.is_empty() {
        e.hinweis(
            "info",
            "Ohne Kanton zählt nur der Bundesfeiertag (1. August) als Feiertag. Kantonale Feiertage am \
             massgebenden Ort fehlen dann.",
            "BV Art. 110 Abs. 3",
        );
        return Ok(());
    }
    let k = kanton_daten(kanton).ok_or_else(|| Fehler::Kalender(format!("Unbekannter Kanton: {kanton}")))?;
    let liste = k.fuer(kal.is_some_and(|k| k.zpo));
    let zusatz = if liste.hinweis.is_empty() { String::new() } else { format!(" {}", liste.hinweis) };
    e.hinweis("info", format!("Feiertage {}: {}.{zusatz}", k.name, liste.quelle), liste.grundlage);
    if !k.hinweis.is_empty() {
        e.hinweis("info", k.hinweis, liste.grundlage);
    }
    if !k.ungeprueft.is_empty() {
        e.hinweis(
            "unklar",
            format!("Feiertagsliste {} ungeprüft: {}", k.name, k.ungeprueft),
            format!("{}; {UNGEPRUEFT}", liste.grundlage),
        );
    }
    if !k.fehlt.is_empty() {
        e.hinweis("unklar", format!("{}: {}", k.name, k.fehlt), format!("{}; {UNGEPRUEFT}", liste.grundlage));
    }
    for f in kal.map_or(&[][..], |k| &k.unsicher_benutzt) {
        let grund = f.grundlage.split_once("ungeprüft: ").map_or("", |(_, g)| g);
        e.hinweis(
            "unklar",
            format!(
                "{} am {d} ist als Feiertag gezählt, aber ungeprüft ({grund}). Zählt der Tag nicht, endet die Frist \
                 früher: sicher ist, spätestens am {d} zu handeln.",
                f.name,
                d = fmt(f.datum)
            ),
            f.grundlage.clone(),
        );
    }
    Ok(())
}

/// Verschiebt d auf den nächsten Werktag und protokolliert jeden übersprungenen Tag.
/// grundlagen: (Samstag, Sonntag).
fn auf_werktag(
    e: &mut Ergebnis,
    kal: &mut Kalender,
    mut d: Datum,
    grundlage_verschiebung: &str,
    grundlagen: (&str, &str),
) -> Ergibt<Datum> {
    while let Some((grund, gl)) = kal.grund_kein_werktag(d, grundlagen.0, grundlagen.1)? {
        let n = d.plus(1)?;
        e.schritt(
            format!("{} ist {grund} → nächster Tag {} prüfen", fmt(d), fmt(n)),
            format!("{grundlage_verschiebung}; {gl}"),
            Some(n),
        );
        d = n;
    }
    Ok(d)
}

const OR_GRUNDLAGEN: (&str, &str) =
    ("Bundesgesetz über den Fristenlauf an Samstagen (SR 173.110.3) Art. 1", "OR 78 Abs. 1");

// ---------------------------------------------------------------------------------------------------------------
// 1. Allgemeine Fristberechnung (OR 77, 78)
// ---------------------------------------------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct Allgemein {
    pub start: Datum,
    pub anzahl: i64,
    pub einheit: String,
    pub halber_monat: bool,
    pub gesetzlich: bool,
    pub kanton: String,
    pub josefstag: bool,
}

impl Allgemein {
    pub fn neu(start: Datum, anzahl: i64, einheit: &str) -> Allgemein {
        Allgemein {
            start,
            anzahl,
            einheit: einheit.into(),
            halber_monat: false,
            gesetzlich: false,
            kanton: String::new(),
            josefstag: false,
        }
    }
}

pub fn allgemein(a: &Allgemein) -> Ergibt<Ergebnis> {
    let (start, anzahl, einheit, halber_monat) = (a.start, a.anzahl, a.einheit.as_str(), a.halber_monat);
    if anzahl < 0 || (anzahl == 0 && !halber_monat) {
        return eingabe("Die Frist muss mindestens 1 betragen.");
    }
    if halber_monat && einheit != "monate" {
        return eingabe("«Halber Monat» gibt es nur bei einer Frist in Monaten.");
    }
    let mut e = Ergebnis::neu("allgemein", "Allgemeine Frist (OR 77/78)");
    e.schritt(
        format!("Fristauslösendes Ereignis am {}; dieser Tag wird nicht mitgezählt", fmt(start)),
        "OR 77 Abs. 1 Ziff. 1, Abs. 2",
        Some(start),
    );
    let ende = match einheit {
        "tage" => {
            let ende = start.plus(anzahl)?;
            e.schritt(
                format!("{anzahl} Tage ab dem Folgetag gezählt: letzter Tag {}", fmt(ende)),
                "OR 77 Abs. 1 Ziff. 1",
                Some(ende),
            );
            if anzahl == 8 || anzahl == 15 {
                let wochen = if anzahl == 8 { 1 } else { 2 };
                e.schritt(
                    format!("{anzahl} Tage gelten als volle {anzahl} Tage, nicht als {wochen} Woche(n)"),
                    "OR 77 Abs. 1 Ziff. 1",
                    None,
                );
            }
            ende
        }
        "wochen" => {
            let ende = start.plus(anzahl.saturating_mul(7))?;
            e.schritt(
                format!("{anzahl} Wochen: Tag der letzten Woche mit demselben Namen ({}) → {}", &fmt(start)[..2], fmt(ende)),
                "OR 77 Abs. 1 Ziff. 2",
                Some(ende),
            );
            ende
        }
        "monate" | "jahre" => {
            let monate = i128::from(anzahl) * if einheit == "jahre" { 12 } else { 1 };
            let mut ende = start;
            if monate != 0 {
                let (neu, gekappt) = plus_monate(start, monate)?;
                ende = neu;
                let wort = if einheit == "jahre" { format!("{anzahl} Jahr(e)") } else { format!("{anzahl} Monat(e)") };
                let kappung = if gekappt { " (diesen Tag gibt es nicht: letzter Tag des Monats)" } else { "" };
                e.schritt(
                    format!("{wort}: Tag mit derselben Zahl ({}.) im letzten Monat → {}{kappung}", start.tag(), fmt(ende)),
                    "OR 77 Abs. 1 Ziff. 3",
                    Some(ende),
                );
            }
            if halber_monat {
                ende = ende.plus(15)?;
                e.schritt(
                    format!("Halber Monat = 15 Tage, zuletzt gezählt → {}", fmt(ende)),
                    "OR 77 Abs. 1 Ziff. 3 Satz 2",
                    Some(ende),
                );
            }
            ende
        }
        _ => return eingabe(format!("Unbekannte Einheit: {einheit}")),
    };

    let mut kal = Kalender::neu(&a.kanton, a.josefstag, a.gesetzlich, false)?;
    let neu = auf_werktag(&mut e, &mut kal, ende, "OR 78 Abs. 1", OR_GRUNDLAGEN)?;
    if neu != ende {
        e.schritt(format!("Letzter Tag der Frist ist der nächste Werktag: {}", fmt(neu)), "OR 78 Abs. 1", Some(neu));
    } else {
        e.schritt(format!("{} ist ein Werktag: keine Verschiebung", fmt(neu)), "OR 78 Abs. 1", Some(neu));
    }
    e.ende = Some(neu);
    e.ende_label = "Letzter Tag der Frist".into();

    if !a.gesetzlich && ende.wochentag() == 5 {
        e.hinweis(
            "info",
            "Samstag zählt bei vertraglichen Fristen als Werktag (OR 78 nennt nur Sonntag und Feiertage). Das \
             Samstagsgesetz gilt nur für gesetzliche Fristen des Bundesrechts und behördlich angesetzte Fristen.",
            "OR 78 Abs. 1; SR 173.110.3 Art. 1",
        );
    }
    e.hinweis(
        "info",
        "Abweichende Vereinbarungen bleiben vorbehalten. Massgebend sind die Feiertage am Erfüllungsort.",
        "OR 78 Abs. 2, Abs. 1",
    );
    e.hinweis(
        "info",
        "Soll innerhalb der Frist erfüllt werden, muss es vor deren Ablauf geschehen, also spätestens am letzten Tag.",
        "OR 77 Abs. 3",
    );
    kanton_hinweis(&mut e, &a.kanton, Some(&kal))?;
    Ok(e)
}

// ---------------------------------------------------------------------------------------------------------------
// 2. Kündigung Wohnraummiete (OR 266a, 266c)
// ---------------------------------------------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct Miete {
    pub zugang: Datum,
    pub frist_monate: i128,
    pub termine: Vec<i128>,
    pub mietbeginn: Option<Datum>,
    pub partei: String,
}

impl Miete {
    pub fn neu(zugang: Datum) -> Miete {
        Miete { zugang, frist_monate: 3, termine: Vec::new(), mietbeginn: None, partei: "mieter".into() }
    }
}

/// Letzter Tag, an dem die Kündigung zugehen muss, damit eine Frist von `monate` Monaten bis `termin` voll läuft.
fn spaetester_zugang(termin: Datum, monate: i128) -> Ergibt<Datum> {
    let (fristbeginn, _) = plus_monate(termin.plus(1)?, -monate)?;
    fristbeginn.plus(-1)
}

const MONATSNAMEN: [&str; 12] = [
    "Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember",
];

pub fn miete(a: &Miete) -> Ergibt<Ergebnis> {
    let (zugang, frist_monate) = (a.zugang, a.frist_monate);
    if frist_monate < 3 {
        return eingabe(
            "Bei Wohnungen beträgt die gesetzliche Kündigungsfrist drei Monate (OR 266c). Eine kürzere Frist rechnet \
             dieser Rechner nicht; vereinbart werden kann nach OR 266a Abs. 1 eine längere.",
        );
    }
    if frist_monate > 60 {
        return eingabe("Kündigungsfrist über 60 Monate: bitte Eingabe prüfen.");
    }
    let mut termine = a.termine.clone();
    termine.sort_unstable();
    termine.dedup();
    if termine.iter().any(|m| !(1..=12).contains(m)) {
        return eingabe("Ortsübliche Termine: Monate 1 bis 12.");
    }
    if termine.is_empty() && a.mietbeginn.is_none() {
        return eingabe("Entweder ortsübliche Kündigungstermine wählen oder (ohne Ortsgebrauch) den Mietbeginn angeben.");
    }
    if a.partei != "mieter" && a.partei != "vermieter" {
        return eingabe("Kündigende Partei: Mieter oder Vermieter.");
    }

    let mut e = Ergebnis::neu("miete", "Kündigung Wohnung (OR 266a, 266c)");
    e.ende_label = "Frühester Kündigungstermin (Ende des Mietverhältnisses)".into();
    e.schritt(
        format!("Kündigung ist dem Empfänger am {} zugegangen (Eingabe)", fmt(zugang)),
        "Eingabe",
        Some(zugang),
    );
    if frist_monate == 3 {
        e.schritt("Kündigungsfrist: drei Monate", "OR 266c", None);
    } else {
        e.schritt(
            format!("Kündigungsfrist: {frist_monate} Monate (vereinbart, länger als die gesetzlichen drei Monate)"),
            "OR 266a Abs. 1; OR 266c",
            None,
        );
    }

    if !termine.is_empty() {
        let namen: Vec<String> = termine.iter().map(|&m| format!("Ende {}", MONATSNAMEN[m as usize - 1])).collect();
        e.schritt(
            format!("Ortsübliche Kündigungstermine (Eingabe): {}", namen.join(", ")),
            "OR 266c; Ortsgebrauch (Eingabe)",
            None,
        );
    } else if let Some(mietbeginn) = a.mietbeginn {
        e.schritt(
            format!("Kein Ortsgebrauch: Termine sind das Ende jeder dreimonatigen Mietdauer ab Mietbeginn {}", fmt(mietbeginn)),
            "OR 266c",
            Some(mietbeginn),
        );
        if mietbeginn.tag() > 28 {
            e.hinweis(
                "unklar",
                "Mietbeginn am 29., 30. oder 31.: Das Ende einer dreimonatigen Mietdauer ist bei kürzeren Monaten nicht \
                 eindeutig. Gerechnet wird mit dem Tag vor derselben Monatszahl (bzw. dem Monatsletzten).",
                format!("OR 266c; {UNGEPRUEFT}"),
            );
        }
    }

    // Kandidaten wie der Generator in Python: Monatsenden ab dem Zugangsmonat bzw. Ende jeder Mietdauer.
    let (mut j, mut m, mut k) = (i128::from(zugang.jahr()), zugang.monat(), 1i128);
    let mut i = 0;
    loop {
        let termin = if !termine.is_empty() {
            while !termine.contains(&i128::from(m)) {
                m += 1;
                if m > 12 {
                    (j, m) = (j + 1, 1);
                }
            }
            let t = monatsende(Datum::neu(j, m, 1)?)?;
            m += 1;
            if m > 12 {
                (j, m) = (j + 1, 1);
            }
            t
        } else {
            let Some(mietbeginn) = a.mietbeginn else { return eingabe("Kein Kündigungstermin gefunden.") };
            let t = plus_monate(mietbeginn, 3 * k)?.0.plus(-1)?;
            k += 1;
            t
        };
        let nummer = i;
        i += 1;
        if termin < zugang {
            continue;
        }
        let spaet = spaetester_zugang(termin, frist_monate)?;
        if spaet >= zugang {
            e.schritt(
                format!(
                    "Termin {t}: Frist läuft vom {} bis {t}; Zugang bis spätestens {} nötig → eingehalten",
                    fmt(spaet.plus(1)?),
                    fmt(spaet),
                    t = fmt(termin)
                ),
                "OR 266c; OR 266a Abs. 1",
                Some(termin),
            );
            e.ende = Some(termin);
            break;
        }
        e.schritt(
            format!(
                "Termin {} verpasst: Zugang hätte bis {} erfolgen müssen → nächstmöglicher Termin",
                fmt(termin),
                fmt(spaet)
            ),
            "OR 266a Abs. 2",
            Some(termin),
        );
        if nummer > 200 {
            return eingabe("Kein Kündigungstermin gefunden.");
        }
    }

    e.hinweis(
        "unklar",
        "Kündigungstermin und spätester Zugang werden nicht auf einen Werktag verschoben. Ob OR 78 auf \
         Kündigungstermine anwendbar ist, belegt dieser Rechner nicht.",
        format!("OR 78; {UNGEPRUEFT}"),
    );
    e.hinweis(
        "unklar",
        "Massgebend ist der Tag, an dem die Kündigung zugeht. Wann eine eingeschriebene Sendung als zugegangen gilt \
         (Abholung oder Abholungseinladung), rechnet der Rechner nicht: das Zugangsdatum selbst bestimmen.",
        UNGEPRUEFT,
    );
    e.hinweis(
        "info",
        "Die ortsüblichen Termine sind eine Eingabe; der Rechner prüft den Ortsgebrauch nicht. Mietvertrag auf \
         abweichende Termine und Fristen prüfen.",
        "OR 266a Abs. 1; OR 266c",
    );
    e.hinweis("achtung", "Die Kündigung muss schriftlich erfolgen.", "OR 266l Abs. 1");
    if a.partei == "vermieter" {
        e.hinweis(
            "achtung",
            "Der Vermieter muss mit dem vom Kanton genehmigten Formular kündigen und dem Mieter und dessen Ehegatten \
             bzw. eingetragenen Partner separat zustellen; sonst ist die Kündigung nichtig.",
            "OR 266l Abs. 2; OR 266n; OR 266o",
        );
    }
    e.hinweis(
        "achtung",
        "Familienwohnung: Kündigung durch einen Ehegatten nur mit ausdrücklicher Zustimmung des anderen.",
        "OR 266m; OR 266o",
    );
    e.hinweis(
        "info",
        "Nicht berechnet: ausserterminliche Kündigung, Kündigung wegen Zahlungsrückstand, Anfechtung und Erstreckung.",
        "",
    );
    Ok(e)
}

// ---------------------------------------------------------------------------------------------------------------
// 3. Kündigung Arbeitsvertrag (OR 335b, 335c, 336c)
// ---------------------------------------------------------------------------------------------------------------
#[derive(Clone, Copy, Debug)]
pub struct Zeitraum {
    pub von: Datum,
    /// None = noch nicht beendet oder unbekannt.
    pub bis: Option<Datum>,
}

#[derive(Clone, Debug)]
pub struct Arbeit {
    pub beginn: Datum,
    pub zugang: Datum,
    pub partei: String,
    pub probezeit_monate: i128,
    pub probezeit_verlaengerung_tage: i128,
    pub frist_probezeit_tage: i128,
    pub frist_monate: Option<i128>,
    pub endtermin_monatsende: bool,
    pub krankheit: Vec<Zeitraum>,
    pub militaer: Vec<Zeitraum>,
    pub schwangerschaft: Option<Zeitraum>,
}

impl Arbeit {
    pub fn neu(beginn: Datum, zugang: Datum) -> Arbeit {
        Arbeit {
            beginn,
            zugang,
            partei: "arbeitgeber".into(),
            probezeit_monate: 1,
            probezeit_verlaengerung_tage: 0,
            frist_probezeit_tage: 7,
            frist_monate: None,
            endtermin_monatsende: true,
            krankheit: Vec::new(),
            militaer: Vec::new(),
            schwangerschaft: None,
        }
    }
}

fn gesetzliche_frist(dj: i64) -> i64 {
    match dj {
        1 => 1,
        ..=9 => 2,
        _ => 3,
    }
}

struct Sperre {
    von: Datum,
    bis: Option<Datum>,
    text: String,
    grundlage: &'static str,
}

/// Wie weit die Kündigungsfrist läuft, wenn gesperrte Tage nicht zählen.
enum Lauf {
    /// (letzter Tag, Zahl der gesperrten Tage).
    Ende(Datum, i64),
    /// Stillstand durch eine offene Sperrfrist: (erster Tag, Nummer der Sperre).
    Offen(Datum, usize),
}

/// Zählt `ziel` ungesperrte Tage nach `zugang`. Python geht Tag für Tag; hier wird von Sperrfrist zu Sperrfrist
/// gesprungen, damit auch sehr lange Fristen mit vielen Zeiträumen sofort fertig sind (gleiches Ergebnis).
fn frist_mit_sperren(zugang: Datum, ziel: i64, sperren: &[Sperre]) -> Ergibt<Lauf> {
    let erster_offener = sperren.iter().filter(|s| s.bis.is_none()).map(|s| s.von.nummer()).min();
    let mut zeiten: Vec<(i64, i64)> =
        sperren.iter().filter_map(|s| Some((s.von.nummer(), s.bis?.nummer()))).filter(|(v, b)| v <= b).collect();
    zeiten.sort_unstable();
    let mut zeiten = zeiten.into_iter().peekable();
    let (mut d, mut rest, mut gesperrt) = (zugang.nummer(), ziel, 0);
    loop {
        // Nächster gesperrte Tag nach d.
        while zeiten.peek().is_some_and(|z| z.1 <= d) {
            zeiten.next();
        }
        let geschlossen = zeiten.peek().map(|z| z.0.max(d + 1));
        let offen = erster_offener.map(|o| o.max(d + 1));
        let Some(naechster) = [geschlossen, offen].into_iter().flatten().min() else {
            return Ok(Lauf::Ende(Datum::aus_nummer(d + rest)?, gesperrt));
        };
        let frei = naechster - d - 1;
        if rest <= frei {
            return Ok(Lauf::Ende(Datum::aus_nummer(d + rest)?, gesperrt));
        }
        rest -= frei;
        // Zusammenhängende Sperrzeit ab `naechster`.
        let mut bis = naechster - 1;
        while let Some(&(v, b)) = zeiten.peek() {
            if v > bis + 1 {
                break;
            }
            bis = bis.max(b);
            zeiten.next();
        }
        if let Some(o) = offen
            && o <= bis.max(naechster)
        {
            let tag = Datum::aus_nummer(o)?;
            let nummer = sperren.iter().position(|s| s.bis.is_none() && s.von <= tag).unwrap_or(0);
            return Ok(Lauf::Offen(tag, nummer));
        }
        gesperrt += bis - naechster + 1;
        d = bis;
    }
}

/// Letzter Tag der Probezeit: beide möglichen Tage nennen (BGE 144 III 152), gerechnet wird mit dem früheren.
fn probezeit_hinweis(e: &mut Ergebnis, ende: Datum, spaeter: Datum, zugang: Datum, frist_tage: i128) {
    let mut text = format!(
        "Letzter Tag der Probezeit: {} oder {}. Wurde der Vertrag am Tag des Stellenantritts geschlossen, zählt dieser \
         Tag nicht mit, die Probezeit dauert also bis {}. Wurde er früher geschlossen, hat das Bundesgericht die Frage \
         offengelassen. Gerechnet ist mit {}.",
        fmt(ende),
        fmt(spaeter),
        fmt(spaeter),
        fmt(ende)
    );
    if zugang == spaeter {
        let bis = zugang.plus_eingabe(frist_tage).map_or_else(|_| String::new(), |d| format!(", bis {}", fmt(d)));
        text += &format!(
            " Die Kündigung ist am {} zugegangen: Gehört dieser Tag noch zur Probezeit, gilt die Frist der Probezeit \
             ({frist_tage} Tage{bis}) und es gelten keine Sperrfristen.",
            fmt(spaeter)
        );
    }
    e.hinweis("unklar", text, "BGE 144 III 152 E. 4.4.3; OR 335b Abs. 1");
}

pub fn arbeit(a: &Arbeit) -> Ergibt<Ergebnis> {
    let (beginn, zugang, partei) = (a.beginn, a.zugang, a.partei.as_str());
    let probezeit_monate = a.probezeit_monate;
    if zugang < beginn {
        return eingabe("Die Kündigung ist vor Beginn des Arbeitsverhältnisses zugegangen: hier nicht berechnet.");
    }
    if !(0..=3).contains(&probezeit_monate) {
        return eingabe("Die Probezeit darf höchstens drei Monate betragen (OR 335b Abs. 2).");
    }
    if a.probezeit_verlaengerung_tage < 0 || a.frist_probezeit_tage < 0 {
        return eingabe("Negative Tage sind nicht möglich.");
    }
    if a.frist_monate.is_some_and(|n| n < 1) {
        return eingabe(
            "Unter einen Monat darf die Kündigungsfrist nur durch Gesamtarbeitsvertrag und nur im ersten Dienstjahr \
             herabgesetzt werden (OR 335c Abs. 2): hier nicht berechnet.",
        );
    }
    if partei != "arbeitgeber" && partei != "arbeitnehmer" {
        return eingabe("Kündigende Partei: Arbeitgeber oder Arbeitnehmer.");
    }
    let (krankheit, militaer, schwangerschaft) = (&a.krankheit, &a.militaer, a.schwangerschaft);
    for z in krankheit.iter().chain(militaer).chain(schwangerschaft.iter()) {
        if let Some(bis) = z.bis
            && bis < z.von
        {
            return eingabe(format!("Zeitraum {} bis {}: Ende liegt vor dem Beginn.", fmt(z.von), fmt(bis)));
        }
    }

    let mut e = Ergebnis::neu("arbeit", "Kündigung Arbeitsvertrag (OR 335b, 335c, 336c)");
    e.ende_label = "Ende des Arbeitsverhältnisses".into();
    e.schritt(
        format!("Beginn des Arbeitsverhältnisses {}; Kündigung zugegangen am {} (Eingaben)", fmt(beginn), fmt(zugang)),
        "Eingabe",
        Some(zugang),
    );

    // Probezeit
    let mut probe_ende = None;
    if probezeit_monate > 0 {
        let mut ende = plus_monate(beginn, probezeit_monate)?.0.plus(-1)?;
        e.schritt(
            format!("Probezeit {probezeit_monate} Monat(e): {} bis {}", fmt(beginn), fmt(ende)),
            if probezeit_monate == 1 { "OR 335b Abs. 1" } else { "OR 335b Abs. 2" },
            Some(ende),
        );
        if probezeit_monate != 1 {
            e.hinweis(
                "achtung",
                "Eine andere Probezeit als ein Monat gilt nur bei schriftlicher Abrede, Normal- oder \
                 Gesamtarbeitsvertrag.",
                "OR 335b Abs. 2",
            );
        }
        if a.probezeit_verlaengerung_tage != 0 {
            ende = ende.plus_eingabe(a.probezeit_verlaengerung_tage)?;
            e.schritt(
                format!(
                    "Probezeit verlängert um {} Tag(e) (Krankheit, Unfall, gesetzliche Pflicht) → bis {}",
                    a.probezeit_verlaengerung_tage,
                    fmt(ende)
                ),
                "OR 335b Abs. 3",
                Some(ende),
            );
            e.hinweis(
                "unklar",
                "Wie die Verlängerung tageweise zu zählen ist (Kalender- oder Arbeitstage), belegt der Rechner nicht; \
                 er zählt Kalendertage.",
                format!("OR 335b Abs. 3; {UNGEPRUEFT}"),
            );
        }
        probe_ende = Some(ende);
    } else {
        e.schritt("Keine Probezeit (wegbedungen)", "OR 335b Abs. 2", None);
    }

    if let Some(p) = probe_ende
        && let Ok(spaeter) = p.plus(1)
    {
        probezeit_hinweis(&mut e, p, spaeter, zugang, a.frist_probezeit_tage);
    }

    e.hinweis(
        "unklar",
        "Das Fristende wird nicht auf einen Werktag verschoben. Ob OR 78 auf Kündigungsfristen im Arbeitsrecht \
         anwendbar ist, belegt dieser Rechner nicht.",
        format!("OR 78; {UNGEPRUEFT}"),
    );

    if probe_ende.is_some_and(|p| zugang <= p) {
        let tage = a.frist_probezeit_tage;
        let ende = zugang.plus_eingabe(tage)?;
        e.schritt(
            format!(
                "Kündigung während der Probezeit: Frist {tage} Tage ab dem Folgetag, jederzeit (kein Endtermin) → {}",
                fmt(ende)
            ),
            "OR 335b Abs. 1; OR 77 Abs. 1 Ziff. 1",
            Some(ende),
        );
        if tage != 7 {
            e.hinweis(
                "achtung",
                "Eine andere Frist als sieben Tage in der Probezeit gilt nur bei schriftlicher Abrede, Normal- oder \
                 Gesamtarbeitsvertrag.",
                "OR 335b Abs. 2",
            );
        }
        e.schritt("In der Probezeit gelten keine Sperrfristen", "OR 336c Abs. 1 («Nach Ablauf der Probezeit»)", None);
        e.ende = Some(ende);
        return Ok(e);
    }

    // Ordentliche Kündigung
    let dj = dienstjahr(beginn, zugang)?;
    let gesetz = gesetzliche_frist(dj);
    let n: i128 = match a.frist_monate {
        None => {
            e.schritt(
                format!("Kündigung im {dj}. Dienstjahr: gesetzliche Kündigungsfrist {gesetz} Monat(e)"),
                "OR 335c Abs. 1",
                None,
            );
            i128::from(gesetz)
        }
        Some(n) => {
            e.schritt(
                format!("Vereinbarte Kündigungsfrist {n} Monat(e) (gesetzlich im {dj}. Dienstjahr: {gesetz})"),
                "OR 335c Abs. 2",
                None,
            );
            e.hinweis(
                "achtung",
                "Eine abweichende Kündigungsfrist gilt nur bei schriftlicher Abrede, Normal- oder \
                 Gesamtarbeitsvertrag; für beide Parteien muss sie gleich lang sein.",
                "OR 335c Abs. 2; OR 335a Abs. 1",
            );
            n
        }
    };
    let nominal = plus_monate(zugang, n)?.0;
    e.schritt(
        format!("Frist läuft vom {} bis {} ({n} Monat(e) ab Zugang)", fmt(zugang.plus(1)?), fmt(nominal)),
        "OR 77 Abs. 1 Ziff. 3, Abs. 2",
        Some(nominal),
    );

    if a.frist_monate.is_none() {
        let spaeter = dienstjahr(beginn, nominal)?;
        if spaeter != dj && i128::from(gesetzliche_frist(spaeter)) != n {
            e.hinweis(
                "unklar",
                format!(
                    "Während der Kündigungsfrist beginnt das {spaeter}. Dienstjahr mit längerer gesetzlicher Frist ({} \
                     Monate). Ob das Dienstjahr bei Zugang oder bei Ende massgebend ist, belegt der Rechner nicht; \
                     gerechnet ist mit dem Dienstjahr bei Zugang.",
                    gesetzliche_frist(spaeter)
                ),
                format!("OR 335c Abs. 1; {UNGEPRUEFT}"),
            );
        }
    }

    // Sperrfristen (nur bei Kündigung durch den Arbeitgeber)
    let mut sperren: Vec<Sperre> = Vec::new();
    if partei == "arbeitnehmer" {
        if !krankheit.is_empty() || !militaer.is_empty() || schwangerschaft.is_some() {
            e.schritt("Kündigung durch den Arbeitnehmer: Sperrfristen nach OR 336c gelten nicht", "OR 336c Abs. 1", None);
        }
        e.hinweis("info", "Nicht berechnet: Sperrfrist für den Arbeitnehmer bei Verhinderung eines Vorgesetzten.", "OR 336d");
    } else {
        for z in krankheit {
            let dj_k = dienstjahr(beginn, z.von)?;
            let tage: i64 = match dj_k {
                1 => 30,
                ..=5 => 90,
                _ => 180,
            };
            let max_bis = z.von.plus(tage - 1)?;
            let bis = match z.bis {
                Some(b) if b <= max_bis => b,
                _ => max_bis,
            };
            sperren.push(Sperre {
                von: z.von,
                bis: Some(bis),
                text: format!("Krankheit/Unfall ab {} ({dj_k}. Dienstjahr: höchstens {tage} Tage)", fmt(z.von)),
                grundlage: "OR 336c Abs. 1 lit. b",
            });
            if z.bis.is_none() {
                e.hinweis(
                    "info",
                    format!("Krankheit/Unfall ab {} ohne Ende: gerechnet mit der vollen Sperrfrist von {tage} Tagen.", fmt(z.von)),
                    "OR 336c Abs. 1 lit. b",
                );
            }
            if dienstjahr(beginn, bis)? != dj_k {
                e.hinweis(
                    "unklar",
                    format!(
                        "Während der Arbeitsunfähigkeit ab {} wechselt das Dienstjahr. Ob dann eine längere Sperrfrist \
                         gilt, belegt der Rechner nicht; gerechnet ist mit dem Dienstjahr bei Beginn.",
                        fmt(z.von)
                    ),
                    format!("OR 336c Abs. 1 lit. b; {UNGEPRUEFT}"),
                );
            }
        }
        if krankheit.len() > 1 {
            e.hinweis(
                "unklar",
                "Mehrere Arbeitsunfähigkeiten sind als je eigene Ursache gerechnet (je eigene Sperrfrist). Bei Rückfall \
                 derselben Krankheit kann das anders sein.",
                format!("OR 336c Abs. 1 lit. b; {UNGEPRUEFT}"),
            );
        }
        for z in militaer {
            let Some(bis) = z.bis else {
                return eingabe("Militär-, Schutz- oder Zivildienst: bitte das Ende des Dienstes angeben.");
            };
            let dauer = bis.minus(z.von) + 1;
            let (von, ende, text) = if dauer > 11 {
                let von = z.von.plus(-28)?;
                let ende = bis.plus(28)?;
                let text = format!(
                    "Dienst {} bis {} ({dauer} Tage > 11: plus je vier Wochen vorher und nachher)",
                    fmt(z.von),
                    fmt(bis)
                );
                (von, ende, text)
            } else {
                (z.von, bis, format!("Dienst {} bis {} ({dauer} Tage)", fmt(z.von), fmt(bis)))
            };
            sperren.push(Sperre { von, bis: Some(ende), text, grundlage: "OR 336c Abs. 1 lit. a" });
        }
        if let Some(s) = schwangerschaft {
            let bis = s.bis.map(|b| b.plus(16 * 7)).transpose()?;
            let offen = if bis.is_some() { "" } else { " (Niederkunft noch offen)" };
            sperren.push(Sperre {
                von: s.von,
                bis,
                text: format!("Schwangerschaft und 16 Wochen nach der Niederkunft{offen}"),
                grundlage: "OR 336c Abs. 1 lit. c",
            });
        }
        e.hinweis(
            "info",
            "Nicht berechnet: Sperrfristen nach OR 336c Abs. 1 lit. cbis bis cquinquies und lit. d (Urlaube nach OR 329f, \
             329g, 329gbis, 329i; Hilfsaktion im Ausland) sowie die Verlängerung nach OR 335c Abs. 3.",
            "OR 336c Abs. 1; OR 335c Abs. 3",
        );
        if let Some(p) = probe_ende {
            e.schritt(
                format!("Zugang nach Ablauf der Probezeit ({}): Sperrfristen anwendbar", fmt(p)),
                "OR 336c Abs. 1",
                None,
            );
        }
    }

    for s in &sperren {
        let bis = s.bis.map_or_else(|| "offen".to_string(), fmt);
        e.schritt(format!("Sperrfrist: {}: {} bis {bis}", s.text, fmt(s.von)), s.grundlage, s.bis);
    }

    if let Some(s) = sperren.iter().find(|s| s.von <= zugang && s.bis.is_none_or(|b| zugang <= b)) {
        e.schritt(
            format!("Die Kündigung ist während einer Sperrfrist zugegangen ({}): sie ist nichtig", s.text),
            format!("OR 336c Abs. 2; {}", s.grundlage),
            None,
        );
        e.ende = None;
        e.ende_label = "Kündigung nichtig".into();
        e.hinweis(
            "achtung",
            "Eine während der Sperrfrist ausgesprochene Kündigung ist nichtig und muss nach Ende der Sperrfrist neu \
             ausgesprochen werden.",
            "OR 336c Abs. 2",
        );
        return Ok(e);
    }

    // Mit Endtermin Monatsende zählen die Sperrtage in den letzten n Monaten davor (BGE 134 III 354 E. 3.3).
    let (mut nach, mut zieltage) = (zugang, nominal.minus(zugang));
    // (Beginn der Frist vor dem Endtermin, Ergebnis der Vorwärtszählung zum Vergleich)
    let mut rueckwaerts = None;
    if a.endtermin_monatsende && !sperren.is_empty() {
        let termin = monatsende(nominal)?;
        let (j, m, _) = termin.jmt();
        let frist_ab = plus_monate(Datum::neu(i128::from(j), m, 1)?, 1 - n)?.0;
        let vorwaerts = match frist_mit_sperren(nach, zieltage, &sperren) {
            Ok(Lauf::Ende(d, _)) => monatsende(d).ok(),
            _ => None,
        };
        (nach, zieltage) = (frist_ab.plus(-1)?, termin.minus(frist_ab) + 1);
        e.schritt(
            format!(
                "Massgebend für die Sperrfristen ist die Kündigungsfrist vor dem Endtermin {}: {} bis {} (rückwärts \
                 gerechnet)",
                fmt(termin),
                fmt(frist_ab),
                fmt(termin)
            ),
            "BGE 134 III 354 E. 3.3",
            Some(frist_ab),
        );
        rueckwaerts = Some((frist_ab, vorwaerts));
    }

    let vergleich = |e: &mut Ergebnis, ende: Option<Datum>| {
        let Some((frist_ab, vorwaerts)) = rueckwaerts else { return };
        if ende == vorwaerts {
            return;
        }
        let wort = |x: Option<Datum>| x.map_or_else(|| "Ende noch nicht bestimmbar".to_string(), fmt);
        let luecke = sperren.iter().any(|s| zugang < s.von && s.bis.is_some_and(|b| b < frist_ab));
        let zusatz = if luecke {
            " Eine Sperrfrist liegt ganz zwischen Zugang und Beginn der rückwärts gerechneten Frist; was dann gilt, \
             sagt der Entscheid nicht."
        } else {
            ""
        };
        e.hinweis(
            "unklar",
            format!(
                "Vom Endtermin her gerechnet (BGE 134 III 354 E. 3.3): {}. Ab Zugang vorwärts gezählt wäre es: {}.{zusatz}",
                wort(ende),
                wort(vorwaerts)
            ),
            "BGE 134 III 354 E. 3.3; OR 336c Abs. 2",
        );
    };

    let (fortgesetzt, gesperrte_tage) = match frist_mit_sperren(nach, zieltage, &sperren)? {
        Lauf::Ende(d, g) => (d, g),
        Lauf::Offen(d, nummer) => {
            let s = &sperren[nummer];
            e.schritt(
                format!(
                    "Die Kündigungsfrist steht ab {} still; die Sperrfrist ({}) hat noch kein Ende",
                    fmt(d),
                    s.text
                ),
                format!("OR 336c Abs. 2; {}", s.grundlage),
                Some(d),
            );
            e.ende = None;
            e.ende_label = "Ende noch nicht bestimmbar".into();
            vergleich(&mut e, None);
            return Ok(e);
        }
    };
    let unterbrochen = gesperrte_tage > 0;
    if unterbrochen {
        e.schritt(
            format!(
                "Kündigungsfrist unterbrochen: {gesperrte_tage} gesperrte Tage werden nicht gezählt; die Frist von \
                 {zieltage} Tagen endet nach Fortsetzung am {}",
                fmt(fortgesetzt)
            ),
            "OR 336c Abs. 2",
            Some(fortgesetzt),
        );
        e.hinweis(
            "unklar",
            "Die Restfrist ist in Kalendertagen gerechnet (Frist in Tagen umgerechnet, gesperrte Tage übersprungen). \
             Diese Methode belegt der Rechner nicht.",
            format!("OR 336c Abs. 2; {UNGEPRUEFT}"),
        );
    } else {
        e.schritt("Keine Sperrfrist fällt in die Kündigungsfrist", "OR 336c Abs. 2", None);
    }

    let ende = if a.endtermin_monatsende {
        let ende = monatsende(fortgesetzt)?;
        let gl = if unterbrochen { "OR 336c Abs. 3" } else { "OR 335c Abs. 1" };
        if ende != fortgesetzt {
            e.schritt(format!("Endtermin Monatsende: verlängert bis {}", fmt(ende)), gl, Some(ende));
        } else {
            e.schritt(format!("{} ist bereits ein Monatsende", fmt(ende)), gl, Some(ende));
        }
        ende
    } else {
        e.schritt("Kein Endtermin (vertraglich wegbedungen, Eingabe)", "OR 335c Abs. 2", None);
        e.hinweis(
            "achtung",
            "Die gesetzliche Kündigung gilt «je auf das Ende eines Monats»; ein anderer Endtermin braucht eine \
             schriftliche Abrede, einen Normal- oder Gesamtarbeitsvertrag.",
            "OR 335c Abs. 1, Abs. 2",
        );
        fortgesetzt
    };
    e.ende = Some(ende);
    vergleich(&mut e, Some(ende));
    e.hinweis("info", "Nicht berechnet: fristlose Kündigung aus wichtigen Gründen.", "OR 337");
    Ok(e)
}

// ---------------------------------------------------------------------------------------------------------------
// 4. Verjährung (OR 127, 128, 60; Berechnung OR 130, 132, 77, 78)
// ---------------------------------------------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct Verjaehrung {
    pub typ: String,
    pub faelligkeit: Option<Datum>,
    pub or128_ziffer: i128,
    pub kenntnis: Option<Datum>,
    pub verhalten: Option<Datum>,
    pub kanton: String,
    pub josefstag: bool,
}

impl Verjaehrung {
    pub fn neu(typ: &str) -> Verjaehrung {
        Verjaehrung {
            typ: typ.into(),
            faelligkeit: None,
            or128_ziffer: 1,
            kenntnis: None,
            verhalten: None,
            kanton: String::new(),
            josefstag: false,
        }
    }
}

const SAMSTAGSZUSATZ: &str = " und dem Samstagsgesetz (Wortlaut: gesetzliche Fristen des Bundesrechts)";

fn verschiebung_text(was: &str, ende: Datum, neu: Datum) -> String {
    let zusatz = if ende.wochentag() == 5 { SAMSTAGSZUSATZ } else { "" };
    format!(
        "{was}: Verschiebung von {} auf {} nach OR 78 (über OR 132 Abs. 2){zusatz}. Sicherer ist, vor dem \
         ursprünglichen Tag zu handeln.",
        fmt(ende),
        fmt(neu)
    )
}

fn eintritt(e: &mut Ergebnis, was: &str, neu: Datum) {
    e.schritt(
        format!("{was}: Verjährung tritt ein, wenn {} unbenützt verstrichen ist", fmt(neu)),
        "OR 132 Abs. 1",
        Some(neu),
    );
}

fn jahre_ab(e: &mut Ergebnis, kal: &mut Kalender, start: Datum, jahre: i64, was: &str, grundlage: &str) -> Ergibt<Datum> {
    e.schritt(format!("{was}: Beginn {}; dieser Tag wird nicht mitgezählt", fmt(start)), "OR 132 Abs. 1", Some(start));
    let (ende, gekappt) = plus_monate(start, 12 * i128::from(jahre))?;
    let kappung = if gekappt { " (29. Februar fehlt: letzter Tag des Monats)" } else { "" };
    e.schritt(
        format!("{jahre} Jahre: Tag mit derselben Zahl → {}{kappung}", fmt(ende)),
        format!("{grundlage}; OR 132 Abs. 2 i. V. m. OR 77 Abs. 1 Ziff. 3"),
        Some(ende),
    );
    let neu = auf_werktag(e, kal, ende, "OR 132 Abs. 2 i. V. m. OR 78 Abs. 1", OR_GRUNDLAGEN)?;
    if neu != ende {
        e.hinweis("unklar", verschiebung_text(was, ende, neu), UNGEPRUEFT);
    }
    eintritt(e, was, neu);
    Ok(neu)
}

pub fn verjaehrung(a: &Verjaehrung) -> Ergibt<Ergebnis> {
    let typ = a.typ.as_str();
    let mut kal = Kalender::neu(&a.kanton, a.josefstag, true, false)?;
    let mut e = Ergebnis::neu("verjaehrung", "Verjährung");
    e.ende_label = "Letzter Tag vor Eintritt der Verjährung".into();
    let ende = match typ {
        "vertrag_10" | "vertrag_5" => {
            let Some(faelligkeit) = a.faelligkeit else {
                return eingabe("Bitte die Fälligkeit der Forderung angeben.");
            };
            e.schritt(
                format!("Verjährung beginnt mit der Fälligkeit am {}", fmt(faelligkeit)),
                "OR 130 Abs. 1",
                Some(faelligkeit),
            );
            let ende = if typ == "vertrag_10" {
                e.titel = "Verjährung Vertrag, allgemein 10 Jahre (OR 127)".into();
                jahre_ab(&mut e, &mut kal, faelligkeit, 10, "Frist 10 Jahre", "OR 127")?
            } else {
                let ziffer = a.or128_ziffer;
                let Some((_, forderung)) = OR128.iter().find(|(z, _)| *z == ziffer) else {
                    return eingabe("OR 128: Ziffer 1, 2 oder 3.");
                };
                e.titel = format!("Verjährung 5 Jahre (OR 128 Ziff. {ziffer})");
                let gl = format!("OR 128 Ziff. {ziffer}");
                e.schritt(format!("Forderung aus: {forderung}"), gl.clone(), None);
                jahre_ab(&mut e, &mut kal, faelligkeit, 5, "Frist 5 Jahre", &gl)?
            };
            e.hinweis(
                "info",
                "Ist die Forderung auf Kündigung gestellt, beginnt die Verjährung mit dem Tag, auf den die Kündigung \
                 zulässig ist: dann diesen Tag als Fälligkeit eingeben.",
                "OR 130 Abs. 2",
            );
            e.hinweis(
                "info",
                "Gilt nur, wenn das Bundeszivilrecht nichts anderes bestimmt (z. B. Sonderfristen im Kauf- oder \
                 Werkvertragsrecht): hier nicht geprüft.",
                "OR 127",
            );
            ende
        }
        "delikt" | "delikt_person" => {
            let (Some(kenntnis), Some(verhalten)) = (a.kenntnis, a.verhalten) else {
                return eingabe(
                    "Bitte Kenntnis von Schaden und Ersatzpflichtigem sowie das Datum des schädigenden Verhaltens angeben.",
                );
            };
            let person = typ == "delikt_person";
            let abs = if person { "OR 60 Abs. 1bis" } else { "OR 60 Abs. 1" };
            let absolut = if person { 20 } else { 10 };
            let zusatz = if person { " (Tötung/Körperverletzung)" } else { "" };
            e.titel = format!("Verjährung Delikt{zusatz} (OR 60)");
            let rel = jahre_ab(&mut e, &mut kal, kenntnis, 3, "Relative Frist 3 Jahre ab Kenntnis", abs)?;
            let was = format!("Absolute Frist {absolut} Jahre ab schädigendem Verhalten");
            let abso = jahre_ab(&mut e, &mut kal, verhalten, absolut, &was, abs)?;
            let ende = rel.min(abso);
            e.schritt(format!("Massgebend ist die zuerst ablaufende Frist: {}", fmt(ende)), abs, Some(ende));
            if kenntnis < verhalten {
                e.hinweis("achtung", "Die Kenntnis liegt vor dem schädigenden Verhalten: Eingaben prüfen.", "");
            }
            e.hinweis(
                "achtung",
                "Bei einer strafbaren Handlung verjährt der Anspruch frühestens mit der strafrechtlichen \
                 Verfolgungsverjährung: hier nicht berechnet.",
                "OR 60 Abs. 2",
            );
            if verhalten < Datum::neu(2020, 1, 1)? {
                e.hinweis(
                    "unklar",
                    "Schädigendes Verhalten vor dem 1.1.2020: Art. 60 gilt in dieser Fassung seit 1.1.2020 (Revision des \
                     Verjährungsrechts). Übergangsrecht hier nicht geprüft.",
                    "OR 60 (Fassung gemäss BG vom 15.6.2018, AS 2018 5343)",
                );
            }
            ende
        }
        _ => return eingabe(format!("Unbekannte Verjährungsart: {typ}")),
    };
    e.ende = Some(ende);
    e.hinweis(
        "achtung",
        "Nicht berechnet: Hinderung und Stillstand, Unterbrechung (z. B. Betreibung, Klage, Schuldanerkennung) und \
         Verzicht. Jede Unterbrechung lässt die Frist neu beginnen.",
        "OR 134–142",
    );
    kanton_hinweis(&mut e, &a.kanton, Some(&kal))?;
    Ok(e)
}

// ---------------------------------------------------------------------------------------------------------------
// 5. Gerichtsfristen mit Gerichtsferien (ZPO 142–146)
// ---------------------------------------------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct Gericht {
    pub zustellung: Datum,
    pub anzahl: i64,
    pub einheit: String,
    pub zustellart: String,
    pub verfahren: String,
    pub kanton: String,
    pub josefstag: bool,
}

impl Gericht {
    pub fn neu(zustellung: Datum, anzahl: i64) -> Gericht {
        Gericht {
            zustellung,
            anzahl,
            einheit: "tage".into(),
            zustellart: "eingeschrieben".into(),
            verfahren: "ordentlich".into(),
            kanton: String::new(),
            josefstag: false,
        }
    }
}

fn ferien_wenn(an: bool, d: Datum) -> Ergibt<Option<Zeit>> {
    if an { gerichtsferien(d) } else { Ok(None) }
}

fn zeitraum_text(f: &Zeit) -> String {
    format!("{} {} bis {}", f.2, fmt(f.0), fmt(f.1))
}

pub fn gericht(a: &Gericht) -> Ergibt<Ergebnis> {
    let (zustellung, anzahl) = (a.zustellung, a.anzahl);
    let (einheit, zustellart, verfahren) = (a.einheit.as_str(), a.zustellart.as_str(), a.verfahren.as_str());
    if anzahl < 1 {
        return eingabe("Die Frist muss mindestens 1 betragen.");
    }
    if !["tage", "monate"].contains(&einheit) {
        return eingabe("Einheit: Tage oder Monate.");
    }
    if !["eingeschrieben", "gewoehnlich", "fiktion"].contains(&zustellart) {
        return eingabe("Unbekannte Zustellart.");
    }
    if !["ordentlich", "summarisch", "schlichtung"].contains(&verfahren) {
        return eingabe("Unbekannte Verfahrensart.");
    }
    let mut kal = Kalender::neu(&a.kanton, a.josefstag, true, true)?;
    let grundlagen = ("ZPO 142 Abs. 3", "ZPO 142 Abs. 3");
    let mut e = Ergebnis::neu("gericht", "Gerichtsfrist (ZPO 142–146)");
    e.ende_label = "Letzter Tag der Frist".into();

    let mitteilung = if zustellart == "fiktion" {
        let mitteilung = zustellung.plus(7)?;
        e.schritt(
            format!(
                "Erfolgloser Zustellversuch am {}; nicht abgeholt: Zustellung gilt am siebten Tag danach als erfolgt → {}",
                fmt(zustellung),
                fmt(mitteilung)
            ),
            "ZPO 138 Abs. 3 lit. a",
            Some(mitteilung),
        );
        e.hinweis(
            "achtung",
            "Die Zustellfiktion gilt nur, wenn die Person mit einer Zustellung rechnen musste.",
            "ZPO 138 Abs. 3 lit. a",
        );
        if !kal.ist_werktag(mitteilung)? {
            e.hinweis(
                "unklar",
                format!(
                    "Der siebte Tag ({}) ist kein Werktag. Ob er sich verschiebt, regelt ZPO 138 nicht ausdrücklich; \
                     der Rechner verschiebt ihn nicht.",
                    fmt(mitteilung)
                ),
                format!("ZPO 138 Abs. 3 lit. a; {UNGEPRUEFT}"),
            );
        }
        mitteilung
    } else {
        let mut mitteilung = zustellung;
        let (wie, gl) = if zustellart == "eingeschrieben" {
            ("eingeschrieben bzw. gegen Empfangsbestätigung", "ZPO 138 Abs. 1, 2")
        } else {
            ("gewöhnliche Post", "ZPO 138 Abs. 4")
        };
        e.schritt(format!("Zustellung am {} ({wie})", fmt(zustellung)), gl, Some(zustellung));
        if zustellart == "gewoehnlich" {
            while let Some((grund, gl)) = kal.grund_kein_werktag(mitteilung, grundlagen.0, grundlagen.1)? {
                mitteilung = mitteilung.plus(1)?;
                let kurz = grund.split(" (").next().unwrap_or("");
                e.schritt(
                    format!(
                        "Zustellung durch gewöhnliche Post an einem {kurz}: gilt am nächsten Werktag als erfolgt → {} prüfen",
                        fmt(mitteilung)
                    ),
                    format!("ZPO 142 Abs. 1bis; {gl}"),
                    Some(mitteilung),
                );
            }
        }
        mitteilung
    };

    let stillstand = verfahren == "ordentlich";
    if !stillstand {
        let (art, lit) =
            if verfahren == "summarisch" { ("summarisches Verfahren", "b") } else { ("Schlichtungsverfahren", "a") };
        e.schritt(format!("Kein Fristenstillstand: {art}"), format!("ZPO 145 Abs. 2 lit. {lit}"), None);
    } else {
        e.schritt("Fristenstillstand anwendbar (ordentliches/vereinfachtes Verfahren, Eingabe)", "ZPO 145 Abs. 1", None);
    }

    // Beginn
    let mut basis = mitteilung; // Tag, nach dem gezählt wird
    if let Some(f) = ferien_wenn(stillstand, mitteilung)? {
        basis = f.1;
        let ab = f.1.plus(1)?;
        e.schritt(
            format!(
                "Mitteilung während des Stillstands {} ({} bis {}): Fristenlauf beginnt am {}",
                f.2,
                fmt(f.0),
                fmt(f.1),
                fmt(ab)
            ),
            "ZPO 146 Abs. 1",
            Some(ab),
        );
    } else {
        let ab = mitteilung.plus(1)?;
        e.schritt(format!("Fristenlauf beginnt am Folgetag {}", fmt(ab)), "ZPO 142 Abs. 1", Some(ab));
    }

    let mut ende;
    if einheit == "tage" {
        let (mut d, mut n, mut uebersprungen) = (basis, 0, Vec::new());
        while n < anzahl {
            d = d.plus(1)?;
            if let Some(f) = ferien_wenn(stillstand, d)? {
                if !uebersprungen.contains(&f) {
                    uebersprungen.push(f);
                }
                continue;
            }
            n += 1;
        }
        for f in &uebersprungen {
            e.schritt(format!("Stillstand {}: diese Tage zählen nicht", zeitraum_text(f)), "ZPO 145 Abs. 1", Some(f.1));
        }
        ende = d;
        let zusatz = if uebersprungen.is_empty() { "" } else { "; ZPO 145 Abs. 1" };
        e.schritt(format!("{anzahl}. Tag der Frist: {}", fmt(ende)), format!("ZPO 142 Abs. 1{zusatz}"), Some(ende));
    } else {
        let monate = i128::from(anzahl);
        if basis == mitteilung {
            let (neu, gekappt) = plus_monate(basis, monate)?;
            ende = neu;
            // BGE 150 III 367 E. 5.6: massgebend ist der Tag des fristauslösenden Ereignisses.
            let kappung = if gekappt { " (Tag fehlt: Monatsletzter)" } else { "" };
            e.schritt(
                format!(
                    "{anzahl} Monat(e): Tag mit derselben Zahl wie der Tag der Mitteilung {} → {}{kappung}",
                    fmt(basis),
                    fmt(ende)
                ),
                "ZPO 142 Abs. 2; BGE 150 III 367 E. 5.6",
                Some(ende),
            );
        } else {
            // Zustellung im Stillstand: BGE 138 III 610 E. 2.8.
            let start = basis.plus(1)?;
            let (neu, gekappt) = plus_monate(start, monate)?;
            ende = neu;
            let kappung = if gekappt { " (Tag fehlt: Monatsletzter)" } else { "" };
            e.schritt(
                format!(
                    "{anzahl} Monat(e): Tag mit derselben Zahl wie der erste Tag nach dem Stillstand {} → {}{kappung}",
                    fmt(start),
                    fmt(ende)
                ),
                "ZPO 142 Abs. 2; ZPO 146 Abs. 1; BGE 138 III 610 E. 2.8",
                Some(ende),
            );
            e.hinweis(
                "info",
                format!(
                    "Zustellung im Stillstand: Die Monatsfrist ist ab dem ersten Tag nach dem Stillstand gerechnet wie \
                     in BGE 138 III 610 E. 2.8. BGE 150 III 367 E. 5.4.3 hält fest, dass sich aus jenem Entscheid \
                     nichts Eindeutiges ableiten lässt; ab dem letzten Stillstandstag gerechnet endete die Frist einen \
                     Tag früher ({}, vor Verschiebung).",
                    fmt(plus_monate(basis, monate)?.0)
                ),
                "ZPO 142 Abs. 2; ZPO 146 Abs. 1; BGE 138 III 610 E. 2.8; BGE 150 III 367 E. 5.4.3",
            );
        }
        if stillstand {
            // Stillstandstage innerhalb der Frist anhängen (wiederholt, bis keine neuen dazukommen)
            let (mut extra, mut d, mut gesehen) = (0, basis, Vec::new());
            let mut ziel = ende;
            while d < ziel {
                d = d.plus(1)?;
                if let Some(f) = gerichtsferien(d)? {
                    extra += 1;
                    ziel = ziel.plus(1)?;
                    if !gesehen.contains(&f) {
                        gesehen.push(f);
                    }
                }
            }
            if extra > 0 {
                for f in &gesehen {
                    e.schritt(format!("Stillstand {} fällt in die Frist", zeitraum_text(f)), "ZPO 145 Abs. 1", Some(f.1));
                }
                e.schritt(format!("{extra} Stillstandstage angehängt → {}", fmt(ziel)), "ZPO 145 Abs. 1", Some(ziel));
                e.hinweis(
                    "unklar",
                    "Monatsfrist mit Stillstand: Die Stillstandstage sind ans Monatsende angehängt. Diese Methode belegt \
                     der Rechner nicht.",
                    format!("ZPO 142 Abs. 2; ZPO 145 Abs. 1; {UNGEPRUEFT}"),
                );
                ende = ziel;
            }
        }
    }

    let neu = auf_werktag(&mut e, &mut kal, ende, "ZPO 142 Abs. 3", grundlagen)?;
    if neu != ende {
        e.schritt(format!("Frist endet am nächsten Werktag: {}", fmt(neu)), "ZPO 142 Abs. 3", Some(neu));
        if ferien_wenn(stillstand, neu)?.is_some() {
            e.hinweis(
                "unklar",
                format!("Der nächste Werktag {} liegt im Fristenstillstand. Wie dann zu rechnen ist, belegt der Rechner nicht.", fmt(neu)),
                format!("ZPO 142 Abs. 3; ZPO 145 Abs. 1; {UNGEPRUEFT}"),
            );
        }
    } else {
        e.schritt(format!("{} ist ein Werktag: keine Verschiebung", fmt(neu)), "ZPO 142 Abs. 3", Some(neu));
    }
    e.ende = Some(neu);

    e.hinweis(
        "info",
        "Eingaben müssen spätestens am letzten Tag beim Gericht eingereicht oder der Schweizerischen Post (bzw. einer \
         schweizerischen Vertretung) übergeben werden; elektronisch zählt die Quittung.",
        "ZPO 143 Abs. 1, 3",
    );
    e.hinweis(
        "info",
        "Gesetzliche Fristen können nicht erstreckt werden; gerichtliche nur auf Gesuch vor Fristablauf.",
        "ZPO 144",
    );
    if stillstand {
        e.hinweis(
            "achtung",
            "Kein Stillstand im Schlichtungs- und im summarischen Verfahren: Verfahrensart prüfen.",
            "ZPO 145 Abs. 2",
        );
    }
    e.hinweis("info", "Feiertage am Gerichtsort: bitte den Kanton des Gerichts wählen.", "ZPO 142 Abs. 3");
    kanton_hinweis(&mut e, &a.kanton, Some(&kal))?;
    Ok(e)
}

// ---------------------------------------------------------------------------------------------------------------
// 6. Betreibungsferien (SchKG 56, 63; Fristberechnung über SchKG 31 nach ZPO)
// ---------------------------------------------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct Betreibung {
    pub zustellung: Datum,
    pub anzahl: i64,
    pub vorlage: String,
    pub wechsel: bool,
    pub kanton: String,
    pub josefstag: bool,
}

impl Betreibung {
    pub fn neu(zustellung: Datum) -> Betreibung {
        Betreibung {
            zustellung,
            anzahl: 10,
            vorlage: "frei".into(),
            wechsel: false,
            kanton: String::new(),
            josefstag: false,
        }
    }
}

const SCHKG_GL: &str = "ZPO 142 Abs. 3 i. V. m. SchKG 31";

/// SchKG 63: Verlängerung um drei Werktage nach dem Ende der Ferien.
fn verlaengern(e: &mut Ergebnis, kal: &mut Kalender, kanton: &str, d: Datum, f: Zeit) -> Ergibt<Datum> {
    e.schritt(
        format!("Fristende fällt in die Betreibungsferien {} ({} bis {})", f.2, fmt(f.0), fmt(f.1)),
        "SchKG 63 Satz 2; SchKG 56 Ziff. 2",
        Some(d),
    );
    if kanton_daten(kanton).is_some_and(|k| k.zpo.is_some()) {
        // Für SchKG 56/63 bleibt die ZPO-Liste des Kantons massgebend (über SchKG 31).
        e.hinweis(
            "info",
            "Für die drei Tage nach SchKG 63 Satz 3 («staatlich anerkannte Feiertage») ist mit der kantonalen \
             Feiertagsliste für Fristen nach ZPO gerechnet (über SchKG 31; Festlegung des Projekts). Rechtsprechung zur \
             Frage, ob die allgemeine Liste des Kantons gilt, ist nicht gelesen.",
            format!("SchKG 31; SchKG 63 Satz 3; {UNGEPRUEFT}"),
        );
    }
    let (mut x, mut k) = (f.1, 0);
    while k < 3 {
        x = x.plus(1)?;
        if let Some((grund, gl)) = kal.grund_kein_werktag(x, SCHKG_GL, SCHKG_GL)? {
            e.schritt(format!("{} ist {grund}: zählt nicht", fmt(x)), format!("SchKG 63 Satz 3; {gl}"), Some(x));
        } else {
            k += 1;
            e.schritt(format!("{k}. Tag nach Ende der Ferien: {}", fmt(x)), "SchKG 63 Satz 2", Some(x));
        }
    }
    Ok(x)
}

pub fn betreibung(a: &Betreibung) -> Ergibt<Ergebnis> {
    let (zustellung, vorlage, wechsel, kanton) = (a.zustellung, a.vorlage.as_str(), a.wechsel, a.kanton.as_str());
    let mut anzahl = a.anzahl;
    let mut vorlage_text = None;
    if vorlage != "frei" {
        let Some(&(_, mut tage, mut text, mut gl)) = VORLAGEN_SCHKG.iter().find(|v| v.0 == vorlage) else {
            return eingabe("Unbekannte Vorlage.");
        };
        if vorlage == "rechtsvorschlag" && wechsel {
            (tage, text, gl) = RV_WECHSEL;
        }
        anzahl = tage;
        vorlage_text = Some((text, gl));
    }
    if anzahl < 1 {
        return eingabe("Die Frist muss mindestens 1 Tag betragen.");
    }
    let mut kal = Kalender::neu(kanton, a.josefstag, true, true)?;
    let mut e = Ergebnis::neu("betreibung", "Frist im Betreibungsverfahren (SchKG 31, 56, 63)");
    e.ende_label = "Letzter Tag der Frist".into();
    match vorlage_text {
        Some((text, gl)) => e.schritt(text, gl, None),
        None => e.schritt(format!("Frist von {anzahl} Tagen (Eingabe)"), "Eingabe", None),
    }
    e.schritt(format!("Fristauslösende Mitteilung am {}", fmt(zustellung)), "SchKG 31", Some(zustellung));

    let ferien = |d| if wechsel { Ok(None) } else { betreibungsferien(d) };
    if wechsel {
        e.schritt("Wechselbetreibung: keine Betreibungsferien", "SchKG 56 Ziff. 2", None);
    }

    let f = ferien(zustellung)?;
    let geschlossen = match kal.feiertag(zustellung)? {
        Some(t) => Some(t.name),
        None => (zustellung.wochentag() == 6).then(|| "Sonntag".to_string()),
    };
    if vorlage == "rechtsvorschlag" && (f.is_some() || geschlossen.is_some()) {
        let grund = match (&f, &geschlossen) {
            (Some(f), _) => format!("Betreibungsferien {} ({} bis {})", f.2, fmt(f.0), fmt(f.1)),
            (None, g) => format!("geschlossener Zeit ({})", g.as_deref().unwrap_or("")),
        };
        e.schritt(
            format!("Zustellung des Zahlungsbefehls während {grund}: in dieser Zeit dürfen keine Betreibungshandlungen vorgenommen werden"),
            format!("SchKG 56 Ziff. {}", if f.is_some() { "2" } else { "1" }),
            Some(zustellung),
        );
        e.hinweis(
            "unklar",
            "Welche Folge eine Zustellung in den Betreibungsferien bzw. an einem Sonn- oder Feiertag für den Fristbeginn \
             hat, berechnet der Rechner nicht. Kein Fristende angegeben.",
            format!("SchKG 56; {UNGEPRUEFT}"),
        );
        e.ende = None;
        e.ende_label = "Nicht berechnet".into();
        return Ok(e);
    }

    let ab = zustellung.plus(1)?;
    e.schritt(format!("Fristenlauf beginnt am Folgetag {}", fmt(ab)), "SchKG 31 i. V. m. ZPO 142 Abs. 1", Some(ab));
    let mut ende = zustellung.plus(anzahl)?;
    e.schritt(
        format!("{anzahl}. Tag: {} (Betreibungsferien hemmen den Fristenlauf nicht)", fmt(ende)),
        "SchKG 63 Satz 1; ZPO 142 Abs. 1",
        Some(ende),
    );

    if let Some(f) = ferien(ende)? {
        ende = verlaengern(&mut e, &mut kal, kanton, ende, f)?;
    } else {
        let mut neu = auf_werktag(&mut e, &mut kal, ende, SCHKG_GL, (SCHKG_GL, SCHKG_GL))?;
        if neu != ende {
            e.schritt(format!("Frist endet am nächsten Werktag: {}", fmt(neu)), SCHKG_GL, Some(neu));
            if let Some(f) = ferien(neu)? {
                e.hinweis(
                    "unklar",
                    format!(
                        "Der nächste Werktag {} liegt in den Betreibungsferien. Ob dann SchKG 63 greift, belegt der \
                         Rechner nicht; gerechnet ist mit der Verlängerung nach SchKG 63.",
                        fmt(neu)
                    ),
                    format!("SchKG 63; ZPO 142 Abs. 3; {UNGEPRUEFT}"),
                );
                neu = verlaengern(&mut e, &mut kal, kanton, neu, f)?;
            }
        } else {
            e.schritt(format!("{} ist ein Werktag: keine Verschiebung", fmt(neu)), SCHKG_GL, Some(neu));
        }
        ende = neu;
    }
    e.ende = Some(ende);

    e.hinweis(
        "achtung",
        "Nicht berechnet: Rechtsstillstand (SchKG 57–62); er verlängert eine Frist wie die Betreibungsferien (SchKG 63).",
        "SchKG 56 Ziff. 3; SchKG 57–63",
    );
    e.hinweis(
        "info",
        "Für Klagen nach SchKG vor Gericht gilt nur der Fristenstillstand der ZPO: dafür die Fristart «Gerichtsfrist» \
         verwenden.",
        "SchKG 56 Abs. 2; ZPO 145 Abs. 4",
    );
    if vorlage == "beschwerde" {
        e.hinweis("info", "Für die Beschwerde an die Aufsichtsbehörde gilt der Fristenstillstand der ZPO nicht.", "ZPO 145 Abs. 4");
    }
    e.hinweis(
        "info",
        "Feiertage: massgebend ist der Ort der Betreibungshandlung; bitte den Kanton wählen.",
        "SchKG 56 Ziff. 1; SchKG 63 Satz 3",
    );
    kanton_hinweis(&mut e, kanton, Some(&kal))?;
    Ok(e)
}

// ---------------------------------------------------------------------------------------------------------------
// 7. Rechtsmittelfristen ZPO (Berufung 311/314, Beschwerde 321), gerechnet wie Gerichtsfristen (ZPO 142–146)
// ---------------------------------------------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct Rechtsmittel {
    pub zustellung: Datum,
    pub fall: String,
    pub zustellart: String,
    pub kanton: String,
    pub josefstag: bool,
}

impl Rechtsmittel {
    pub fn neu(zustellung: Datum) -> Rechtsmittel {
        Rechtsmittel {
            zustellung,
            fall: "berufung".into(),
            zustellart: "eingeschrieben".into(),
            kanton: String::new(),
            josefstag: false,
        }
    }
}

pub fn rechtsmittel(a: &Rechtsmittel) -> Ergibt<Ergebnis> {
    let fall = a.fall.as_str();
    let Some(&(_, tage, verfahren, titel, text, gl)) = RECHTSMITTEL.iter().find(|r| r.0 == fall) else {
        return eingabe("Unbekanntes Rechtsmittel.");
    };
    let mut e = gericht(&Gericht {
        zustellart: a.zustellart.clone(),
        verfahren: verfahren.into(),
        kanton: a.kanton.clone(),
        josefstag: a.josefstag,
        ..Gericht::neu(a.zustellung, tage)
    })?;
    e.art = "rechtsmittel";
    e.titel = titel.into();
    e.schritte.insert(0, Schritt { text: format!("{text} (gesetzliche Frist)"), grundlage: gl.into(), datum: None });
    if verfahren == "summarisch" {
        // Hinweis aus gericht() zur Verfahrensart passt hier nicht: die Verfahrensart folgt aus der Wahl
        e.hinweise.retain(|h| h.grundlage != "ZPO 145 Abs. 2");
    }
    e.hinweise.insert(0, Hinweis {
        art: "achtung",
        text: "Die Frist läuft ab Zustellung des begründeten Entscheides. Wurde nur das Dispositiv eröffnet, muss die \
               Begründung innert zehn Tagen seit der Eröffnung verlangt werden; sonst gilt dies als Verzicht auf \
               Berufung und Beschwerde."
            .into(),
        grundlage: "ZPO 239 Abs. 2".into(),
    });
    if fall.starts_with("berufung") {
        e.hinweis(
            "info",
            "In vermögensrechtlichen Angelegenheiten ist die Berufung nur bei einem Streitwert von mindestens 10 000 \
             Franken zulässig; sonst ist die Beschwerde das Rechtsmittel.",
            "ZPO 308 Abs. 2; ZPO 319 lit. a",
        );
    }
    if fall == "berufung_familie" {
        e.hinweis("info", "Die 30 Tage gelten für Berufung und Berufungsantwort; Anschlussberufung zulässig.", "ZPO 314 Abs. 2");
    }
    e.hinweis(
        "info",
        "Die Rechtsmittelschrift ist schriftlich und begründet bei der Rechtsmittelinstanz einzureichen; der \
         angefochtene Entscheid ist beizulegen.",
        "ZPO 311; ZPO 321 Abs. 1, 3",
    );
    e.hinweis(
        "info",
        "Abweichende Fristen in anderen Gesetzen («sofern das Gesetz nichts anderes bestimmt») sind nicht geprüft.",
        "ZPO 321 Abs. 2",
    );
    Ok(e)
}

// ---------------------------------------------------------------------------------------------------------------
// 8. Rechtsvorschlag (SchKG 74; Wechselbetreibung SchKG 179)
// ---------------------------------------------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct Rechtsvorschlag {
    pub zustellung: Datum,
    pub wechsel: bool,
    pub kanton: String,
    pub josefstag: bool,
}

impl Rechtsvorschlag {
    pub fn neu(zustellung: Datum) -> Rechtsvorschlag {
        Rechtsvorschlag { zustellung, wechsel: false, kanton: String::new(), josefstag: false }
    }
}

pub fn rechtsvorschlag(a: &Rechtsvorschlag) -> Ergibt<Ergebnis> {
    let wechsel = a.wechsel;
    let mut e = betreibung(&Betreibung {
        vorlage: "rechtsvorschlag".into(),
        wechsel,
        kanton: a.kanton.clone(),
        josefstag: a.josefstag,
        ..Betreibung::neu(a.zustellung)
    })?;
    e.art = "rechtsvorschlag";
    e.titel = if wechsel { "Rechtsvorschlag in der Wechselbetreibung (SchKG 179)" } else { "Rechtsvorschlag (SchKG 74)" }.into();
    if wechsel {
        e.hinweise.insert(0, Hinweis {
            art: "achtung",
            text: "Wechselbetreibung: Rechtsvorschlag nur schriftlich beim Betreibungsamt, mit Darlegung, dass eine \
                   Voraussetzung nach SchKG 182 erfüllt ist."
                .into(),
            grundlage: "SchKG 179 Abs. 1".into(),
        });
    } else {
        e.hinweise.insert(0, Hinweis {
            art: "info",
            text: "Rechtsvorschlag sofort dem Überbringer des Zahlungsbefehls oder innert der Frist dem Betreibungsamt, \
                   mündlich oder schriftlich. Eine Begründung ist nicht nötig."
                .into(),
            grundlage: "SchKG 74 Abs. 1; SchKG 75 Abs. 1".into(),
        });
        e.hinweis(
            "achtung",
            "Wird die Forderung nur teilweise bestritten, den bestrittenen Betrag genau angeben; sonst gilt die ganze \
             Forderung als bestritten.",
            "SchKG 74 Abs. 2",
        );
        e.hinweis(
            "achtung",
            "Wer bestreiten will, zu neuem Vermögen gekommen zu sein, muss dies im Rechtsvorschlag ausdrücklich erklären.",
            "SchKG 75 Abs. 2",
        );
    }
    e.hinweis(
        "info",
        "Die Erklärung des Rechtsvorschlags auf Verlangen gebührenfrei bescheinigen lassen.",
        if wechsel { "SchKG 179 Abs. 1" } else { "SchKG 74 Abs. 3" },
    );
    e.hinweis("info", "Nicht berechnet: nachträglicher Rechtsvorschlag.", "SchKG 77");
    Ok(e)
}

// ---------------------------------------------------------------------------------------------------------------
// 9. Mängelrüge beim Kauf (OR 201)
// ---------------------------------------------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct Maengelruege {
    pub ablieferung: Datum,
    pub entdeckung: Option<Datum>,
    pub verdeckt: bool,
    pub integriert: bool,
    pub kanton: String,
    pub josefstag: bool,
}

impl Maengelruege {
    pub fn neu(ablieferung: Datum) -> Maengelruege {
        Maengelruege {
            ablieferung,
            entdeckung: None,
            verdeckt: false,
            integriert: false,
            kanton: String::new(),
            josefstag: false,
        }
    }
}

pub fn maengelruege(a: &Maengelruege) -> Ergibt<Ergebnis> {
    let (ablieferung, entdeckung, verdeckt, integriert) = (a.ablieferung, a.entdeckung, a.verdeckt, a.integriert);
    if entdeckung.is_some_and(|d| d < ablieferung) {
        return eingabe("Die Entdeckung liegt vor der Ablieferung: Eingaben prüfen.");
    }
    const OHNE_DATUM: &str = "Bitte das Datum angeben, an dem der Mangel entdeckt wurde.";
    if (verdeckt || integriert) && entdeckung.is_none() {
        return eingabe(OHNE_DATUM);
    }
    let mut e = Ergebnis::neu("maengelruege", "Mängelrüge Kauf (OR 201)");
    e.schritt(
        format!("Kaufsache empfangen (Ablieferung) am {} (Eingabe)", fmt(ablieferung)),
        "Eingabe; OR 201 Abs. 1",
        Some(ablieferung),
    );
    e.schritt("Der Käufer muss die Sache prüfen, sobald es nach dem üblichen Geschäftsgange tunlich ist", "OR 201 Abs. 1", None);

    if !integriert {
        match entdeckung {
            Some(d) if verdeckt => {
                e.schritt(
                    format!("Mangel bei der übungsgemässen Untersuchung nicht erkennbar; entdeckt am {} (Eingabe)", fmt(d)),
                    "OR 201 Abs. 2, 3",
                    Some(d),
                );
                e.schritt("Die Anzeige an den Verkäufer muss sofort nach der Entdeckung erfolgen", "OR 201 Abs. 3", Some(d));
                e.ende_label = format!("Sofort nach der Entdeckung ({}): kein festes Datum", fmt(d));
            }
            _ => {
                if let Some(d) = entdeckung {
                    e.schritt(format!("Mangel bei der Prüfung festgestellt am {} (Eingabe)", fmt(d)), "OR 201 Abs. 1", Some(d));
                }
                e.schritt("Ergeben sich bei der Prüfung Mängel, muss die Anzeige an den Verkäufer sofort erfolgen", "OR 201 Abs. 1", None);
                e.ende_label = "Sofort nach der Prüfung: kein festes Datum".into();
            }
        }
        e.ende = None;
        e.hinweis(
            "achtung",
            "Das Gesetz verlangt eine sofortige Anzeige und nennt keine Zahl von Tagen. Der Rechner gibt deshalb kein \
             Datum an: so rasch wie möglich rügen und die Mängel genau bezeichnen.",
            "OR 201 Abs. 1, 3",
        );
        e.hinweis(
            "unklar",
            "Wie viele Tage «sofort» und «sobald es nach dem üblichen Geschäftsgange tunlich ist» im Einzelfall bedeuten, \
             belegt der Rechner nicht.",
            format!("OR 201; {UNGEPRUEFT}"),
        );
        e.hinweis(
            "achtung",
            "Versäumt der Käufer die Anzeige, gilt die Sache als genehmigt (bei erkennbaren Mängeln nach Abs. 2, bei \
             später entdeckten nach Abs. 3).",
            "OR 201 Abs. 2, 3",
        );
    } else {
        let Some(entdeckung) = entdeckung else { return eingabe(OHNE_DATUM) };
        e.schritt(
            "Mangel einer Sache, die bestimmungsgemäss in ein unbewegliches Werk integriert worden ist und die \
             Mangelhaftigkeit des Werks verursacht hat: Anzeige innert 60 Tagen",
            "OR 201 Abs. 4 Satz 1",
            None,
        );
        if verdeckt {
            e.schritt(
                format!(
                    "Mangel bei der übungsgemässen Untersuchung nicht erkennbar; entdeckt am {}: 60 Tage ab der \
                     Entdeckung; dieser Tag wird nicht mitgezählt",
                    fmt(entdeckung)
                ),
                "OR 201 Abs. 4 Satz 2; OR 77 Abs. 1 Ziff. 1, Abs. 2",
                Some(entdeckung),
            );
        } else {
            e.schritt(
                format!(
                    "Mangel festgestellt am {} (Eingabe): 60 Tage ab diesem Tag; dieser Tag wird nicht mitgezählt",
                    fmt(entdeckung)
                ),
                "OR 201 Abs. 4 Satz 1; OR 77 Abs. 1 Ziff. 1, Abs. 2",
                Some(entdeckung),
            );
            let alt = ablieferung.plus(60)?;
            e.hinweis(
                "unklar",
                format!(
                    "Für erkennbare Mängel nennt OR 201 Abs. 4 Satz 1 keinen Fristbeginn. Gerechnet ist ab der \
                     Feststellung (Eingabe). Liefe die Frist ab Ablieferung, wäre der 60. Tag {} (vor Verschiebung).",
                    fmt(alt)
                ),
                format!("OR 201 Abs. 4; {UNGEPRUEFT}"),
            );
        }
        let ende = entdeckung.plus(60)?;
        e.schritt(format!("60. Tag: {}", fmt(ende)), "OR 201 Abs. 4; OR 77 Abs. 1 Ziff. 1", Some(ende));
        let mut kal = Kalender::neu(&a.kanton, a.josefstag, true, false)?;
        let neu = auf_werktag(&mut e, &mut kal, ende, "OR 78 Abs. 1", OR_GRUNDLAGEN)?;
        if neu != ende {
            e.schritt(format!("Letzter Tag der Frist ist der nächste Werktag: {}", fmt(neu)), "OR 78 Abs. 1", Some(neu));
            let zusatz = if ende.wochentag() == 5 { SAMSTAGSZUSATZ } else { "" };
            e.hinweis(
                "unklar",
                format!(
                    "Verschiebung von {} auf {} nach OR 78{zusatz}. Sicherer ist, vor dem ursprünglichen Tag zu rügen.",
                    fmt(ende),
                    fmt(neu)
                ),
                format!("OR 78 Abs. 1; {UNGEPRUEFT}"),
            );
        } else {
            e.schritt(format!("{} ist ein Werktag: keine Verschiebung", fmt(neu)), "OR 78 Abs. 1", Some(neu));
        }
        e.ende = Some(neu);
        e.ende_label = "Letzter Tag für die Mängelanzeige".into();
        e.hinweis("info", "Die Vereinbarung kürzerer Fristen ist unwirksam.", "OR 201 Abs. 4 Satz 3");
        e.hinweis(
            "unklar",
            "Ob die Anzeige am letzten Tag abgesandt oder beim Verkäufer eingetroffen sein muss, belegt der Rechner nicht.",
            format!("OR 201 Abs. 4; {UNGEPRUEFT}"),
        );
        kanton_hinweis(&mut e, &a.kanton, Some(&kal))?;
    }
    e.hinweis(
        "info",
        "Unabhängig von der Rüge verjährt die Klage auf Gewährleistung: Fristart «Verjährung Gewährleistung».",
        "OR 210",
    );
    e.hinweis("info", "Nicht berechnet: Viehhandel (neun Tage) und Werkvertrag.", "OR 202");
    Ok(e)
}

// ---------------------------------------------------------------------------------------------------------------
// 10. Verjährung der Gewährleistung beim Kauf (OR 210)
// ---------------------------------------------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct Gewaehrleistung {
    pub ablieferung: Option<Datum>,
    pub typ: String,
    pub vereinbart_monate: Option<i64>,
    pub gebraucht: bool,
    pub konsument: bool,
    pub entdeckung: Option<Datum>,
    pub vertragsabschluss: Option<Datum>,
    pub kanton: String,
    pub josefstag: bool,
}

impl Gewaehrleistung {
    pub fn neu() -> Gewaehrleistung {
        Gewaehrleistung {
            ablieferung: None,
            typ: "kauf".into(),
            vereinbart_monate: None,
            gebraucht: false,
            konsument: false,
            entdeckung: None,
            vertragsabschluss: None,
            kanton: String::new(),
            josefstag: false,
        }
    }
}

impl Default for Gewaehrleistung {
    fn default() -> Self {
        Self::neu()
    }
}

/// Verjährungsfrist in Monaten ab start (OR 132 Abs. 1, 2 i. V. m. OR 77, 78).
fn monate_ab(e: &mut Ergebnis, kal: &mut Kalender, start: Datum, monate: i64, was: &str, grundlage: &str) -> Ergibt<Datum> {
    e.schritt(format!("{was}: Beginn {}; dieser Tag wird nicht mitgezählt", fmt(start)), "OR 132 Abs. 1", Some(start));
    let (ende, gekappt) = plus_monate(start, i128::from(monate))?;
    let dauer = if monate % 12 == 0 { format!("{} Jahr(e)", monate / 12) } else { format!("{monate} Monat(e)") };
    let kappung = if gekappt { " (Tag fehlt: letzter Tag des Monats)" } else { "" };
    e.schritt(
        format!("{dauer}: Tag mit derselben Zahl → {}{kappung}", fmt(ende)),
        format!("{grundlage}; OR 132 Abs. 2 i. V. m. OR 77 Abs. 1 Ziff. 3"),
        Some(ende),
    );
    let neu = auf_werktag(e, kal, ende, "OR 132 Abs. 2 i. V. m. OR 78 Abs. 1", OR_GRUNDLAGEN)?;
    if neu != ende {
        e.hinweis("unklar", verschiebung_text(was, ende, neu), UNGEPRUEFT);
    }
    eintritt(e, was, neu);
    Ok(neu)
}

pub fn gewaehrleistung(a: &Gewaehrleistung) -> Ergibt<Ergebnis> {
    let (typ, vereinbart, gebraucht, konsument) = (a.typ.as_str(), a.vereinbart_monate, a.gebraucht, a.konsument);
    let mut kal = Kalender::neu(&a.kanton, a.josefstag, true, false)?;
    let mut e = Ergebnis::neu("gewaehrleistung", "Verjährung der Gewährleistung beim Kauf (OR 210)");
    e.ende_label = "Letzter Tag vor Eintritt der Verjährung".into();
    let ende = if typ == "kulturgut" {
        let (Some(entdeckung), Some(vertragsabschluss)) = (a.entdeckung, a.vertragsabschluss) else {
            return eingabe("Kulturgut: bitte Entdeckung des Mangels und Vertragsabschluss angeben.");
        };
        if entdeckung < vertragsabschluss {
            return eingabe("Die Entdeckung liegt vor dem Vertragsabschluss: Eingaben prüfen.");
        }
        e.titel = "Verjährung der Gewährleistung, Kulturgut (OR 210 Abs. 3)".into();
        e.schritt(
            "Kulturgut im Sinne von Art. 2 Abs. 1 KGTG: ein Jahr nach Entdeckung des Mangels, jedenfalls 30 Jahre nach \
             dem Vertragsabschluss",
            "OR 210 Abs. 3",
            None,
        );
        let rel = monate_ab(&mut e, &mut kal, entdeckung, 12, "Ein Jahr ab Entdeckung", "OR 210 Abs. 3")?;
        let abso = monate_ab(&mut e, &mut kal, vertragsabschluss, 360, "30 Jahre ab Vertragsabschluss", "OR 210 Abs. 3")?;
        let ende = rel.min(abso);
        e.schritt(format!("Massgebend ist die zuerst ablaufende Frist: {}", fmt(ende)), "OR 210 Abs. 3", Some(ende));
        e.hinweis("info", "Bei absichtlicher Täuschung bleibt die 30-jährige Frist massgebend.", "OR 210 Abs. 6 Satz 2");
        ende
    } else if typ == "kauf" || typ == "integriert" {
        let Some(ablieferung) = a.ablieferung else {
            return eingabe("Bitte das Datum der Ablieferung an den Käufer angeben.");
        };
        if vereinbart.is_some_and(|m| !(1..=600).contains(&m)) {
            return eingabe("Vereinbarte Frist: 1 bis 600 Monate.");
        }
        let gesetz = if typ == "kauf" { 24 } else { 60 };
        let gl = if typ == "kauf" { "OR 210 Abs. 1" } else { "OR 210 Abs. 2" };
        if typ == "kauf" {
            e.schritt(
                "Gesetzliche Frist: zwei Jahre nach der Ablieferung an den Käufer, auch wenn er die Mängel erst später \
                 entdeckt",
                gl,
                None,
            );
        } else {
            e.titel = "Verjährung der Gewährleistung, in ein unbewegliches Werk integrierte Sache (OR 210 Abs. 2)".into();
            e.schritt(
                "Gesetzliche Frist: fünf Jahre, soweit Mängel einer bestimmungsgemäss in ein unbewegliches Werk \
                 integrierten Sache die Mangelhaftigkeit des Werkes verursacht haben",
                gl,
                None,
            );
        }
        let mut monate = gesetz;
        match vereinbart {
            Some(v) if v > gesetz => {
                monate = v;
                e.schritt(
                    format!("Der Verkäufer hat die Haftung auf längere Zeit übernommen: {v} Monate (Eingabe)"),
                    "OR 210 Abs. 1 (letzter Satzteil)",
                    None,
                );
            }
            Some(v) if v < gesetz => {
                let minimum = if gebraucht { 12 } else { 24 };
                if konsument && v < minimum {
                    let mindest = if gebraucht { "ein Jahr (gebrauchte Sache)" } else { "zwei Jahre" };
                    e.schritt(
                        format!(
                            "Vereinbarte Verkürzung auf {v} Monate ist ungültig: weniger als {mindest}, Sache für den \
                             persönlichen oder familiären Gebrauch, Verkäufer handelt beruflich oder gewerblich → \
                             gesetzliche Frist"
                        ),
                        "OR 210 Abs. 4 lit. a–c",
                        None,
                    );
                    e.hinweis(
                        "unklar",
                        "Folge der ungültigen Verkürzung: gerechnet ist mit der gesetzlichen Frist, nicht mit der \
                         Mindestfrist. Das belegt der Rechner nicht.",
                        format!("OR 210 Abs. 4; {UNGEPRUEFT}"),
                    );
                } else {
                    monate = v;
                    let grund = if !konsument {
                        "kein Konsumentenkauf (Eingabe)".to_string()
                    } else {
                        format!("nicht unter {}", if gebraucht { "einem Jahr (gebrauchte Sache)" } else { "zwei Jahren" })
                    };
                    e.schritt(
                        format!("Vereinbarte Verkürzung auf {v} Monate: nicht ungültig nach OR 210 Abs. 4, da {grund}"),
                        "OR 210 Abs. 4",
                        None,
                    );
                    e.hinweis(
                        "achtung",
                        "Ob die Verkürzung gültig vereinbart wurde (z. B. in AGB) und ob andere Bestimmungen \
                         entgegenstehen, prüft der Rechner nicht.",
                        "OR 210 Abs. 4",
                    );
                    if typ == "integriert" {
                        e.hinweis(
                            "unklar",
                            "Verkürzung der fünfjährigen Frist bei integrierten Sachen: OR 210 Abs. 4 nennt nur die \
                             Mindestfristen von zwei Jahren bzw. einem Jahr. Weitere Schranken belegt der Rechner nicht.",
                            format!("OR 210 Abs. 2, 4; {UNGEPRUEFT}"),
                        );
                    }
                }
            }
            _ => {}
        }
        let ende = monate_ab(&mut e, &mut kal, ablieferung, monate, "Ablieferung an den Käufer", gl)?;
        e.hinweis(
            "info",
            "Der Verkäufer kann die Verjährung nicht geltend machen, wenn ihm eine absichtliche Täuschung des Käufers \
             nachgewiesen wird.",
            "OR 210 Abs. 6",
        );
        ende
    } else {
        return eingabe("Unbekannte Art der Gewährleistung.");
    };
    e.ende = Some(ende);
    e.hinweis(
        "info",
        "Einreden wegen der Mängel bleiben bestehen, wenn innerhalb der Verjährungsfrist die vorgeschriebene Anzeige an \
         den Verkäufer gemacht worden ist.",
        "OR 210 Abs. 5",
    );
    e.hinweis("achtung", "Zusätzlich muss der Mangel rechtzeitig gerügt werden: Fristart «Mängelrüge Kauf».", "OR 201");
    e.hinweis("achtung", "Nicht berechnet: Hinderung, Stillstand und Unterbrechung der Verjährung.", "OR 134–142");
    kanton_hinweis(&mut e, &a.kanton, Some(&kal))?;
    Ok(e)
}

// ---------------------------------------------------------------------------------------------------------------
// 11./12. Fristen nach BGG (Art. 44–48) und StPO (Art. 85, 88–91)
// ---------------------------------------------------------------------------------------------------------------
/// Kantone, deren ZPO-Liste das Gesetz ausdrücklich auch für StPO 90 Abs. 2 nennt.
const STPO_LISTE_BELEGT: [&str; 2] = ["LU", "NW"];

/// Hinweis, welche kantonale Liste für BGG 45 bzw. StPO 90 Abs. 2 verwendet ist.
fn liste_bund(e: &mut Ergebnis, kanton: &str, gesetz: &str, gl: &str) {
    let Some((k, zpo)) = kanton_daten(kanton).and_then(|k| Some((k, k.zpo.as_ref()?))) else { return };
    if gesetz == "StPO" && STPO_LISTE_BELEGT.contains(&kanton.split('-').next().unwrap_or("")) {
        e.hinweis(
            "info",
            format!("{}: Die kantonale Feiertagsliste gilt ausdrücklich auch für StPO 90 Abs. 2.", k.name),
            format!("{gl}; {}", zpo.grundlage),
        );
        return;
    }
    e.hinweis(
        "unklar",
        format!(
            "{} hat für Fristen nach ZPO eine eigene Feiertagsliste; gerechnet ist mit dieser. Ob sie auch für Fristen \
             nach {gesetz} gilt oder die allgemeine Liste des Kantons, nennt das kantonale Recht nicht ausdrücklich.",
            k.name
        ),
        format!("{gl}; {}; {UNGEPRUEFT}", zpo.grundlage),
    );
}

/// Tagesfrist ab dem Folgetag der Mitteilung; Stillstandstage (Zeiten wie ZPO 145 Abs. 1) zählen nicht.
#[allow(clippy::too_many_arguments)]
fn tage_bund(
    e: &mut Ergebnis,
    kal: &mut Kalender,
    mitteilung: Datum,
    anzahl: i64,
    stillstand: bool,
    gl_beginn: &str,
    gl_ende: &str,
    gl_stillstand: &str,
) -> Ergibt<Datum> {
    if let Some(f) = ferien_wenn(stillstand, mitteilung)? {
        let ab = f.1.plus(1)?;
        e.schritt(
            format!(
                "Mitteilung während des Stillstands {} ({} bis {}): die Frist steht still, erster gezählter Tag ist {}",
                f.2,
                fmt(f.0),
                fmt(f.1),
                fmt(ab)
            ),
            format!("{gl_beginn}; {gl_stillstand}"),
            Some(ab),
        );
    } else {
        let ab = mitteilung.plus(1)?;
        e.schritt(format!("Fristenlauf beginnt am Folgetag {}", fmt(ab)), gl_beginn, Some(ab));
    }
    let (mut d, mut n, mut uebersprungen) = (mitteilung, 0, Vec::new());
    while n < anzahl {
        d = d.plus(1)?;
        if let Some(f) = ferien_wenn(stillstand, d)? {
            if !uebersprungen.contains(&f) {
                uebersprungen.push(f);
            }
            continue;
        }
        n += 1;
    }
    for f in &uebersprungen {
        e.schritt(format!("Stillstand {}: diese Tage zählen nicht", zeitraum_text(f)), gl_stillstand, Some(f.1));
    }
    let zusatz = if uebersprungen.is_empty() { String::new() } else { format!("; {gl_stillstand}") };
    e.schritt(format!("{anzahl}. Tag der Frist: {}", fmt(d)), format!("{gl_beginn}{zusatz}"), Some(d));
    let neu = auf_werktag(e, kal, d, gl_ende, (gl_ende, gl_ende))?;
    if neu != d {
        e.schritt(format!("Frist endet am nächsten Werktag: {}", fmt(neu)), gl_ende, Some(neu));
        if ferien_wenn(stillstand, neu)?.is_some() {
            e.hinweis(
                "unklar",
                format!(
                    "Der nächste Werktag {} liegt im Fristenstillstand. Der Rechner nimmt den Wortlaut von {gl_ende} \
                     (nächstfolgender Werktag); eine Verlängerung über den Stillstand hinaus belegt er nicht.",
                    fmt(neu)
                ),
                format!("{gl_ende}; {gl_stillstand}; {UNGEPRUEFT}"),
            );
        }
    } else {
        e.schritt(format!("{} ist ein Werktag: keine Verschiebung", fmt(neu)), gl_ende, Some(neu));
    }
    Ok(neu)
}

#[derive(Clone, Debug)]
pub struct Bgg {
    pub zustellung: Datum,
    pub anzahl: i64,
    pub vorlage: String,
    pub zustellart: String,
    pub ausnahme: String,
    pub kanton: String,
    pub josefstag: bool,
}

impl Bgg {
    /// Wie rechner.bgg in Python (Vorlage «frei»); die API hat eigene Vorgaben (Vorlage «beschwerde»).
    pub fn neu(zustellung: Datum) -> Bgg {
        Bgg {
            zustellung,
            anzahl: 30,
            vorlage: "frei".into(),
            zustellart: "eingeschrieben".into(),
            ausnahme: String::new(),
            kanton: String::new(),
            josefstag: false,
        }
    }
}

pub fn bgg(a: &Bgg) -> Ergibt<Ergebnis> {
    let (zustellung, vorlage, zustellart, ausnahme) =
        (a.zustellung, a.vorlage.as_str(), a.zustellart.as_str(), a.ausnahme.as_str());
    let mut anzahl = a.anzahl;
    let (mut vorlage_text, mut a_vorlage) = (None, "");
    if vorlage != "frei" {
        let Some(&(_, tage, text, gl, aus)) = BGG_VORLAGEN.iter().find(|v| v.0 == vorlage) else {
            return eingabe("Unbekannte Vorlage.");
        };
        anzahl = tage;
        a_vorlage = aus;
        vorlage_text = Some((text, gl));
    }
    if anzahl < 1 {
        return eingabe("Die Frist muss mindestens 1 Tag betragen.");
    }
    if zustellart != "eingeschrieben" && zustellart != "fiktion" {
        return eingabe("Unbekannte Zustellart.");
    }
    if !ausnahme.is_empty() && !BGG_AUSNAHMEN.iter().any(|x| x.0 == ausnahme) {
        return eingabe("Unbekannte Ausnahme nach BGG 46 Abs. 2.");
    }
    let mut kal = Kalender::neu(&a.kanton, a.josefstag, true, true)?;
    let mut e = Ergebnis::neu("bgg", "Frist vor Bundesgericht (BGG 44–46)");
    e.ende_label = "Letzter Tag der Frist".into();
    match vorlage_text {
        Some((text, gl)) => e.schritt(format!("{text} (gesetzliche Frist)"), gl, None),
        None => e.schritt(format!("Frist von {anzahl} Tagen (Eingabe)"), "Eingabe", None),
    }

    let mitteilung = if zustellart == "fiktion" {
        let mitteilung = zustellung.plus(7)?;
        e.schritt(
            format!(
                "Erster erfolgloser Zustellversuch am {}: Mitteilung gilt spätestens am siebenten Tag danach als erfolgt → {}",
                fmt(zustellung),
                fmt(mitteilung)
            ),
            "BGG 44 Abs. 2",
            Some(mitteilung),
        );
        e.hinweis(
            "achtung",
            "«Spätestens»: Wurde die Sendung vor dem siebenten Tag abgeholt, gilt der Tag der Abholung. Dann mit diesem \
             Datum und «Mitteilung entgegengenommen» rechnen.",
            "BGG 44 Abs. 2",
        );
        if !kal.ist_werktag(mitteilung)? {
            e.hinweis(
                "unklar",
                format!(
                    "Der siebente Tag ({}) ist kein Werktag. BGG 44 Abs. 2 verschiebt ihn nach dem Wortlaut nicht; der \
                     Rechner verschiebt ihn nicht.",
                    fmt(mitteilung)
                ),
                format!("BGG 44 Abs. 2; {UNGEPRUEFT}"),
            );
        }
        mitteilung
    } else {
        e.schritt(
            format!("Mitteilung bzw. fristauslösendes Ereignis am {}", fmt(zustellung)),
            "BGG 44 Abs. 1",
            Some(zustellung),
        );
        zustellung
    };

    let mut gruende: Vec<&str> = Vec::new();
    for g in [a_vorlage, ausnahme] {
        if !g.is_empty() && !gruende.contains(&g) {
            gruende.push(g);
        }
    }
    if !gruende.is_empty() {
        for g in &gruende {
            let text = BGG_AUSNAHMEN.iter().find(|x| x.0 == *g).map_or("", |x| x.1);
            e.schritt(format!("Kein Fristenstillstand: Verfahren betreffend {text}"), format!("BGG 46 Abs. 2 lit. {g}"), None);
        }
    } else {
        e.schritt("Fristenstillstand anwendbar (nach Tagen bestimmte Frist, keine Ausnahme gewählt)", "BGG 46 Abs. 1", None);
    }
    let still = gruende.is_empty();
    let ende = tage_bund(&mut e, &mut kal, mitteilung, anzahl, still, "BGG 44 Abs. 1", "BGG 45 Abs. 1", "BGG 46 Abs. 1")?;
    e.ende = Some(ende);

    if still {
        e.hinweis(
            "achtung",
            "Kein Stillstand in Verfahren betreffend aufschiebende Wirkung und vorsorgliche Massnahmen, \
             Wechselbetreibung, Stimmrechtssachen, internationale Rechts- und Amtshilfe, öffentliche Beschaffungen: \
             Verfahren prüfen.",
            "BGG 46 Abs. 2",
        );
    }
    e.hinweis(
        "info",
        "Eingaben spätestens am letzten Tag beim Bundesgericht einreichen oder zu dessen Handen der Schweizerischen Post \
         bzw. einer schweizerischen Vertretung übergeben; elektronisch zählt die Quittung. Rechtzeitig bei der \
         Vorinstanz oder einer unzuständigen Behörde eingereicht genügt auch.",
        "BGG 48 Abs. 1–3",
    );
    e.hinweis(
        "info",
        "Gesetzliche Fristen können nicht erstreckt werden; richterliche nur auf Gesuch vor Fristablauf.",
        "BGG 47",
    );
    e.hinweis(
        "info",
        "Feiertage: massgebend ist der Kanton, in dem die Partei oder ihre Vertretung Wohnsitz oder Sitz hat (nicht der \
         Gerichtsort). Bitte diesen Kanton wählen.",
        "BGG 45 Abs. 2",
    );
    e.hinweis("info", "Nur nach Tagen bestimmte Fristen; Monatsfristen berechnet dieser Modus nicht.", "BGG 46 Abs. 1");
    if vorlage == "beschwerde" {
        e.hinweis(
            "info",
            "Abweichende Beschwerdefristen (BGG 100 Abs. 2–4) über die Vorlage wählen. Nicht berechnet: Beginn bei \
             interkantonalen Kompetenzkonflikten.",
            "BGG 100 Abs. 2–5",
        );
    }
    liste_bund(&mut e, &a.kanton, "BGG", "BGG 45");
    kanton_hinweis(&mut e, &a.kanton, Some(&kal))?;
    Ok(e)
}

#[derive(Clone, Debug)]
pub struct Stpo {
    pub zustellung: Datum,
    pub anzahl: i64,
    pub vorlage: String,
    pub zustellart: String,
    pub kanton: String,
    pub josefstag: bool,
}

impl Stpo {
    /// Wie rechner.stpo in Python (Vorlage «frei»); die API hat eigene Vorgaben (Vorlage «beschwerde»).
    pub fn neu(zustellung: Datum) -> Stpo {
        Stpo {
            zustellung,
            anzahl: 10,
            vorlage: "frei".into(),
            zustellart: "eingeschrieben".into(),
            kanton: String::new(),
            josefstag: false,
        }
    }
}

pub fn stpo(a: &Stpo) -> Ergibt<Ergebnis> {
    let (zustellung, vorlage, zustellart) = (a.zustellung, a.vorlage.as_str(), a.zustellart.as_str());
    let mut anzahl = a.anzahl;
    let mut vorlage_text = None;
    if vorlage != "frei" {
        let Some(&(_, tage, text, gl)) = STPO_VORLAGEN.iter().find(|v| v.0 == vorlage) else {
            return eingabe("Unbekannte Vorlage.");
        };
        anzahl = tage;
        vorlage_text = Some((text, gl));
    }
    if anzahl < 1 {
        return eingabe("Die Frist muss mindestens 1 Tag betragen.");
    }
    if !["eingeschrieben", "fiktion", "verweigert", "amtsblatt"].contains(&zustellart) {
        return eingabe("Unbekannte Zustellart.");
    }
    let mut kal = Kalender::neu(&a.kanton, a.josefstag, true, true)?;
    let mut e = Ergebnis::neu("stpo", "Frist im Strafverfahren (StPO 89–91)");
    e.ende_label = "Letzter Tag der Frist".into();
    match vorlage_text {
        Some((text, gl)) => e.schritt(format!("{text} (gesetzliche Frist)"), gl, None),
        None => e.schritt(format!("Frist von {anzahl} Tagen (Eingabe)"), "Eingabe", None),
    }

    let mut mitteilung = zustellung;
    match zustellart {
        "fiktion" => {
            mitteilung = zustellung.plus(7)?;
            e.schritt(
                format!(
                    "Eingeschriebene Sendung nicht abgeholt; erfolgloser Zustellungsversuch am {}: Zustellung gilt am \
                     siebten Tag danach als erfolgt → {}",
                    fmt(zustellung),
                    fmt(mitteilung)
                ),
                "StPO 85 Abs. 4 lit. a",
                Some(mitteilung),
            );
            e.hinweis(
                "achtung",
                "Die Zustellfiktion gilt nur, sofern die Person mit einer Zustellung rechnen musste.",
                "StPO 85 Abs. 4 lit. a",
            );
            if !kal.ist_werktag(mitteilung)? {
                e.hinweis(
                    "unklar",
                    format!(
                        "Der siebte Tag ({}) ist kein Werktag. StPO 85 Abs. 4 lit. a verschiebt ihn nach dem Wortlaut \
                         nicht; der Rechner verschiebt ihn nicht.",
                        fmt(mitteilung)
                    ),
                    format!("StPO 85 Abs. 4 lit. a; {UNGEPRUEFT}"),
                );
            }
        }
        "verweigert" => e.schritt(
            format!(
                "Persönliche Zustellung, Annahme verweigert und vom Überbringer festgehalten: Zustellung gilt am Tag der \
                 Weigerung als erfolgt → {}",
                fmt(mitteilung)
            ),
            "StPO 85 Abs. 4 lit. b",
            Some(mitteilung),
        ),
        "amtsblatt" => {
            e.schritt(
                format!("Veröffentlichung im Amtsblatt am {}: Zustellung gilt am Tag der Veröffentlichung als erfolgt", fmt(zustellung)),
                "StPO 88 Abs. 2",
                Some(mitteilung),
            );
            e.hinweis(
                "achtung",
                "Öffentliche Bekanntmachung nur unter den Voraussetzungen von StPO 88 Abs. 1 (Aufenthalt unbekannt, \
                 Zustellung unmöglich, kein Zustellungsdomizil in der Schweiz).",
                "StPO 88 Abs. 1",
            );
        }
        _ => e.schritt(
            format!("Zustellung bzw. fristauslösendes Ereignis am {}", fmt(zustellung)),
            "StPO 85 Abs. 2, 3; StPO 90 Abs. 1",
            Some(zustellung),
        ),
    }

    e.schritt(
        "Keine Gerichtsferien im Strafverfahren: die Frist läuft auch an Ostern, im Sommer und über Weihnachten",
        "StPO 89 Abs. 2",
        None,
    );
    let ende =
        tage_bund(&mut e, &mut kal, mitteilung, anzahl, false, "StPO 90 Abs. 1", "StPO 90 Abs. 2", "StPO 89 Abs. 2")?;
    e.ende = Some(ende);

    e.hinweis(
        "info",
        "Eingaben spätestens am letzten Tag bei der Strafbehörde abgeben oder zu deren Handen der Schweizerischen Post, \
         einer schweizerischen Vertretung oder (inhaftierte Personen) der Anstaltsleitung übergeben; elektronisch zählt \
         die Quittung; bei einer unzuständigen schweizerischen Behörde eingegangen genügt auch.",
        "StPO 91 Abs. 1–4",
    );
    e.hinweis("info", "Gesetzliche Fristen können nicht erstreckt werden.", "StPO 89 Abs. 1");
    e.hinweis(
        "info",
        "Feiertage: massgebend ist der Kanton, in dem die Partei oder ihr Rechtsbeistand Wohnsitz oder Sitz hat (nicht \
         der Ort der Behörde). Bitte diesen Kanton wählen.",
        "StPO 90 Abs. 2",
    );
    e.hinweis("info", "Nur nach Tagen bestimmte Fristen; Monatsfristen berechnet dieser Modus nicht.", "StPO 90");
    e.hinweis(
        "info",
        "Für eine Beschwerde an das Bundesgericht gilt das BGG (mit Fristenstillstand nach BGG 46): dafür den Modus \
         «BGG» verwenden.",
        "BGG 46 Abs. 1",
    );
    if vorlage == "beschwerde" {
        e.hinweis(
            "info",
            "Beschwerden wegen Rechtsverweigerung oder Rechtsverzögerung sind an keine Frist gebunden.",
            "StPO 396 Abs. 2",
        );
    }
    liste_bund(&mut e, &a.kanton, "StPO", "StPO 90 Abs. 2");
    kanton_hinweis(&mut e, &a.kanton, Some(&kal))?;
    Ok(e)
}
