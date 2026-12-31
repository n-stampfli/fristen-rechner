//! Eingabeprüfung wie bei Pydantic-Modellen (lax-Modus): Vorgaben, Grenzen, Auswahlfelder,
//! Umwandlungen (Zahl als Text usw.), gleiche Fehlerarten, Orte und Meldungen.

use crate::datum::Datum;
use crate::pyjson::{Wert, python_str};
use crate::rechner as r;
use speedate::{Date, DateTime, DateTimeConfig, MicrosecondsPrecisionOverflowBehavior, TimeConfig};
use strum::EnumMessage;

pub enum Ort {
    Feld(&'static str),
    Nummer(usize),
}

pub struct Fehlerzeile {
    pub typ: &'static str,
    pub ort: Vec<Ort>,
    pub meldung: String,
}

/// Gesammelte Fehler; `unausgebbar` heisst: die Python-Fassung antwortet mit 500.
#[derive(Default)]
pub struct Fehlerliste {
    pub zeilen: Vec<Fehlerzeile>,
    pub unausgebbar: bool,
}

pub enum Anfrage {
    Allgemein(r::Allgemein),
    Miete(r::Miete),
    Arbeit(r::Arbeit),
    Verjaehrung(r::Verjaehrung),
    Gericht(r::Gericht),
    Betreibung(r::Betreibung),
    Rechtsmittel(r::Rechtsmittel),
    Rechtsvorschlag(r::Rechtsvorschlag),
    Maengelruege(r::Maengelruege),
    Gewaehrleistung(r::Gewaehrleistung),
    Bgg(r::Bgg),
    Stpo(r::Stpo),
}

pub const ARTEN: [&str; 12] = [
    "allgemein", "miete", "arbeit", "verjaehrung", "gericht", "betreibung", "rechtsmittel", "rechtsvorschlag",
    "maengelruege", "gewaehrleistung", "bgg", "stpo",
];

const MAX_ZAHLTEXT: usize = 4300;

type Feld<T> = Result<T, (&'static str, String)>;

fn f<T>(typ: &'static str, meldung: impl Into<String>) -> Feld<T> {
    Err((typ, meldung.into()))
}

/// Ganze Zahl aus Text wie pydantic-core 2.50.5 (an 2,4 Mio. Zeichenfolgen nachgeprüft): Leerraum, ein Vorzeichen,
/// «.000», führende Nullen und «_»; hinter führenden Nullen wird auch ein «-» gelesen («0-9» ist -9).
pub fn zahl_aus_text(s: &str) -> Feld<i128> {
    let ungueltig = || f("int_parsing", "Input should be a valid integer, unable to parse string as an integer");
    let mut s = s.trim();
    let mut minus = false;
    if let Some(r) = s.strip_prefix('+') {
        if r.starts_with('-') {
            return ungueltig();
        }
        s = r;
    } else if let Some(r) = s.strip_prefix('-') {
        (minus, s) = (true, r);
    }
    if let Some((ganz, nach)) = s.split_once('.') {
        if nach.is_empty() || !nach.bytes().all(|c| c == b'0') {
            return ungueltig();
        }
        s = ganz;
    }
    if s.is_empty() || s.starts_with('_') || s.ends_with('_') {
        return ungueltig();
    }
    if s.starts_with('0') {
        s = s.trim_start_matches(['0', '_']);
        if s.is_empty() {
            return Ok(0);
        }
    }
    if !minus && let Some(r) = s.strip_prefix('-') {
        (minus, s) = (true, r);
    }
    if s.contains("__") || !s.bytes().all(|c| c.is_ascii_digit() || c == b'_') {
        return ungueltig();
    }
    let ziffern = || s.bytes().filter(u8::is_ascii_digit);
    let anzahl = ziffern().count();
    if anzahl == 0 || (anzahl > 1 && ziffern().next() == Some(b'0')) {
        return ungueltig();
    }
    if anzahl > MAX_ZAHLTEXT {
        return f("int_parsing_size", "Unable to parse input string as an integer, exceeded maximum size");
    }
    let n = ziffern().fold(0i128, |n, c| n.saturating_mul(10).saturating_add(i128::from(c - b'0')));
    Ok(if minus { -n } else { n })
}

fn ganz(w: &Wert) -> Feld<i128> {
    match w {
        Wert::Bool(b) => Ok(i128::from(*b)),
        Wert::Ganz(z) => Ok(z.parse().unwrap_or(if z.starts_with('-') { -i128::MAX } else { i128::MAX })),
        Wert::Komma(k) => {
            if !k.is_finite() {
                f("finite_number", "Input should be a finite number")
            } else if k.fract() != 0.0 {
                f("int_from_float", "Input should be a valid integer, got a number with a fractional part")
            } else if *k <= -9_223_372_036_854_775_808.0 || *k >= 9_223_372_036_854_775_808.0 {
                f("int_parsing_size", "Unable to parse input string as an integer, exceeded maximum size")
            } else {
                Ok(*k as i128)
            }
        }
        Wert::Text(s, _) => zahl_aus_text(s),
        _ => f("int_type", "Input should be a valid integer"),
    }
}

fn wahr(w: &Wert) -> Feld<bool> {
    let art = || f("bool_type", "Input should be a valid boolean");
    let unklar = || f("bool_parsing", "Input should be a valid boolean, unable to interpret input");
    let aus_zahl = |n: i64| match n {
        0 => Ok(false),
        1 => Ok(true),
        _ => unklar(),
    };
    match w {
        Wert::Bool(b) => Ok(*b),
        Wert::Ganz(z) => z.parse().map_or_else(|_| art(), aus_zahl),
        Wert::Komma(k) if k.fract() == 0.0 && k.abs() < 9.2e18 => aus_zahl(*k as i64),
        Wert::Text(s, _) => match s.to_lowercase().as_str() {
            "0" | "off" | "f" | "false" | "n" | "no" => Ok(false),
            "1" | "on" | "t" | "true" | "y" | "yes" => Ok(true),
            _ => unklar(),
        },
        _ => art(),
    }
}

fn zeichenkette(w: &Wert) -> Feld<String> {
    match w {
        Wert::Text(s, _) => Ok(s.clone()),
        _ => f("string_type", "Input should be a valid string"),
    }
}

fn auswahl(w: &Wert, werte: &[&str]) -> Feld<String> {
    match w {
        Wert::Text(s, false) if werte.contains(&s.as_str()) => Ok(s.clone()),
        _ => {
            let q: Vec<String> = werte.iter().map(|v| format!("'{v}'")).collect();
            let (letzter, davor) = q.split_last().map_or((String::new(), Vec::new()), |(l, d)| (l.clone(), d.to_vec()));
            f("literal_error", format!("Input should be {} or {letzter}", davor.join(", ")))
        }
    }
}

fn zeit_einstellung() -> DateTimeConfig {
    DateTimeConfig {
        time_config: TimeConfig {
            microseconds_precision_overflow_behavior: MicrosecondsPrecisionOverflowBehavior::Truncate,
            unix_timestamp_offset: Some(0),
        },
        ..Default::default()
    }
}

fn aus_speedate(d: Date) -> Feld<Datum> {
    Datum::neu(i128::from(d.year), u32::from(d.month), u32::from(d.day))
        .or_else(|_| f("date_parsing", "Input should be a valid date in the format YYYY-MM-DD, year 0 is out of range"))
}

fn aus_zeitpunkt(z: Result<DateTime, speedate::ParseError>) -> Feld<Datum> {
    match z {
        Err(e) => f(
            "date_from_datetime_parsing",
            format!("Input should be a valid date or datetime, {}", e.get_documentation().unwrap_or_default()),
        ),
        Ok(z) if z.time.hour != 0 || z.time.minute != 0 || z.time.second != 0 || z.time.microsecond != 0 => f(
            "date_from_datetime_inexact",
            "Datetimes provided to dates should have zero time - e.g. be exact dates",
        ),
        Ok(z) => aus_speedate(z.date),
    }
}

fn datum(w: &Wert) -> Feld<Datum> {
    let zeitstempel = |s: i64, mikro: u32| aus_zeitpunkt(DateTime::from_timestamp_with_config(s, mikro, &zeit_einstellung()));
    match w {
        Wert::Text(s, false) => match Date::parse_bytes_rfc3339(s.as_bytes()) {
            Ok(d) => aus_speedate(d),
            Err(_) => aus_zeitpunkt(DateTime::parse_bytes_with_config(s.as_bytes(), &zeit_einstellung())),
        },
        Wert::Ganz(z) => match z.parse() {
            Ok(n) => zeitstempel(n, 0),
            Err(_) => zeitstempel(if z.starts_with('-') { i64::MIN } else { i64::MAX }, 0),
        },
        Wert::Komma(k) => zeitstempel(k.floor() as i64, (k.fract().abs() * 1_000_000.0).round() as u32),
        _ => f("date_type", "Input should be a valid date"),
    }
}

/// Ein Objekt der Eingabe mit dem Ort für die Fehlermeldungen.
struct Objekt<'a, 'f> {
    w: &'a Wert,
    ort: Vec<&'static str>,
    nummer: Option<usize>,
    fehler: &'f mut Fehlerliste,
}

impl<'a> Objekt<'a, '_> {
    fn melden(&mut self, feld: &'static str, nummer: Option<usize>, typ: &'static str, meldung: String, wert: &Wert) {
        self.fehler.unausgebbar |= wert.nicht_ausgebbar();
        let mut ort: Vec<Ort> = self.ort.iter().map(|s| Ort::Feld(s)).collect();
        // Listen: [..., feld, nummer] bzw. [..., liste, nummer, feld]
        if let Some(n) = self.nummer {
            ort.push(Ort::Nummer(n));
        }
        ort.push(Ort::Feld(feld));
        if let Some(n) = nummer {
            ort.push(Ort::Nummer(n));
        }
        self.fehler.zeilen.push(Fehlerzeile { typ, ort, meldung });
    }

    /// Feld prüfen; fehlt es, gilt die Vorgabe, ohne Vorgabe ist es ein Fehler.
    fn mit<T>(&mut self, name: &'static str, vorgabe: Option<T>, p: impl FnOnce(&Wert) -> Feld<T>) -> Option<T> {
        let w = self.w;
        match w.feld(name) {
            None => {
                if vorgabe.is_none() {
                    self.melden(name, None, "missing", "Field required".into(), w);
                }
                vorgabe
            }
            Some(v) => match p(v) {
                Ok(x) => Some(x),
                Err((typ, m)) => {
                    self.melden(name, None, typ, m, v);
                    None
                }
            },
        }
    }

    fn datum(&mut self, name: &'static str) -> Option<Datum> {
        self.mit(name, None, datum)
    }

    fn datum_oder_nichts(&mut self, name: &'static str) -> Option<Datum> {
        self.mit(name, Some(None), |w| if matches!(w, Wert::Null) { Ok(None) } else { datum(w).map(Some) }).flatten()
    }

    fn wahr(&mut self, name: &'static str, vorgabe: bool) -> bool {
        self.mit(name, Some(vorgabe), wahr).unwrap_or(vorgabe)
    }

    fn zahl(&mut self, name: &'static str, vorgabe: i128) -> i128 {
        self.mit(name, Some(vorgabe), ganz).unwrap_or(vorgabe)
    }

    fn zahl_in(&mut self, name: &'static str, vorgabe: Option<i64>, ge: i64, le: i64) -> i64 {
        self.mit(name, vorgabe, |w| grenzen(ganz(w)?, ge, le)).unwrap_or(0)
    }

    fn auswahl(&mut self, name: &'static str, werte: &[&str], vorgabe: Option<&str>) -> String {
        self.mit(name, vorgabe.map(String::from), |w| auswahl(w, werte)).unwrap_or_default()
    }

    fn liste(&mut self, name: &'static str) -> Vec<(usize, &'a Wert)> {
        let w = self.w;
        match w.feld(name) {
            None => Vec::new(),
            Some(Wert::Liste(l)) => l.iter().enumerate().collect(),
            Some(v) => {
                self.melden(name, None, "list_type", "Input should be a valid list".into(), v);
                Vec::new()
            }
        }
    }
}

fn grenzen(n: i128, ge: i64, le: i64) -> Feld<i64> {
    if n < i128::from(ge) {
        f("greater_than_equal", format!("Input should be greater than or equal to {ge}"))
    } else if n > i128::from(le) {
        f("less_than_equal", format!("Input should be less than or equal to {le}"))
    } else {
        Ok(n as i64)
    }
}

const KEIN_OBJEKT: &str = "Input should be a valid dictionary or object to extract fields from";

/// Ein Zeitraum (ZeitraumIn). ort endet mit dem Feldnamen; nummer: Platz in der Liste.
fn zeitraum(w: &Wert, ort: &[&'static str], nummer: Option<usize>, fehler: &mut Fehlerliste) -> Option<r::Zeitraum> {
    if !matches!(w, Wert::Objekt(..)) {
        fehler.unausgebbar |= w.nicht_ausgebbar();
        let mut o: Vec<Ort> = ort.iter().map(|s| Ort::Feld(s)).collect();
        o.extend(nummer.map(Ort::Nummer));
        fehler.zeilen.push(Fehlerzeile { typ: "model_attributes_type", ort: o, meldung: KEIN_OBJEKT.into() });
        return None;
    }
    let mut o = Objekt { w, ort: ort.to_vec(), nummer, fehler };
    let von = o.datum("von");
    let bis = o.datum_oder_nichts("bis");
    Some(r::Zeitraum { von: von?, bis })
}

/// Fehlende Pflichtwerte werden hier durch einen Platzhalter ersetzt; die Anfrage gilt nur ohne Fehler.
fn ohne(d: Option<Datum>) -> Datum {
    d.unwrap_or_else(|| Datum::iso("2000-01-01"))
}

fn felder(art: &'static str, w: &Wert, fehler: &mut Fehlerliste) -> Anfrage {
    let mut o = Objekt { w, ort: vec!["body", "eingabe", art], nummer: None, fehler };
    // Reihenfolge wie die Felder der Pydantic-Modelle (zuerst die von «Ort»): so sind die Fehler sortiert.
    let (mut kanton, mut josefstag) = (String::new(), false);
    if !matches!(art, "miete" | "arbeit") {
        kanton = o.mit("kanton", Some(String::new()), zeichenkette).unwrap_or_default();
        josefstag = o.wahr("josefstag", false);
    }
    const ZUSTELLARTEN: [&str; 3] = ["eingeschrieben", "gewoehnlich", "fiktion"];
    match art {
        "allgemein" => {
            let start = o.datum("start");
            let anzahl = o.zahl_in("anzahl", None, 0, 10000);
            let einheit = o.auswahl("einheit", &["tage", "wochen", "monate", "jahre"], None);
            Anfrage::Allgemein(r::Allgemein {
                halber_monat: o.wahr("halber_monat", false),
                gesetzlich: o.wahr("gesetzlich", false),
                start: ohne(start),
                anzahl,
                einheit,
                kanton,
                josefstag,
            })
        }
        "miete" => {
            let zugang = o.datum("zugang");
            let frist_monate = o.zahl("frist_monate", 3);
            let mut termine = Vec::new();
            for (n, v) in o.liste("termine") {
                match ganz(v) {
                    Ok(z) => termine.push(z),
                    Err((typ, m)) => o.melden("termine", Some(n), typ, m, v),
                }
            }
            Anfrage::Miete(r::Miete {
                zugang: ohne(zugang),
                frist_monate,
                termine,
                mietbeginn: o.datum_oder_nichts("mietbeginn"),
                partei: o.auswahl("partei", &["mieter", "vermieter"], Some("mieter")),
            })
        }
        "arbeit" => {
            let beginn = o.datum("beginn");
            let zugang = o.datum("zugang");
            let mut a = r::Arbeit::neu(ohne(beginn), ohne(zugang));
            a.partei = o.auswahl("partei", &["arbeitgeber", "arbeitnehmer"], Some("arbeitgeber"));
            a.probezeit_monate = o.zahl("probezeit_monate", 1);
            a.probezeit_verlaengerung_tage = o.zahl("probezeit_verlaengerung_tage", 0);
            a.frist_probezeit_tage = o.zahl("frist_probezeit_tage", 7);
            a.frist_monate = o
                .mit("frist_monate", Some(None), |w| if matches!(w, Wert::Null) { Ok(None) } else { ganz(w).map(Some) })
                .flatten();
            a.endtermin_monatsende = o.wahr("endtermin_monatsende", true);
            for (name, ziel) in [("krankheit", &mut a.krankheit), ("militaer", &mut a.militaer)] {
                for (n, v) in o.liste(name) {
                    ziel.extend(zeitraum(v, &["body", "eingabe", "arbeit", name], Some(n), o.fehler));
                }
            }
            match w.feld("schwangerschaft") {
                None | Some(Wert::Null) => {}
                Some(v) => a.schwangerschaft = zeitraum(v, &["body", "eingabe", "arbeit", "schwangerschaft"], None, o.fehler),
            }
            Anfrage::Arbeit(a)
        }
        "verjaehrung" => Anfrage::Verjaehrung(r::Verjaehrung {
            typ: o.auswahl("typ", &["vertrag_10", "vertrag_5", "delikt", "delikt_person"], None),
            faelligkeit: o.datum_oder_nichts("faelligkeit"),
            or128_ziffer: o.zahl("or128_ziffer", 1),
            kenntnis: o.datum_oder_nichts("kenntnis"),
            verhalten: o.datum_oder_nichts("verhalten"),
            kanton,
            josefstag,
        }),
        "gericht" => {
            let zustellung = o.datum("zustellung");
            Anfrage::Gericht(r::Gericht {
                anzahl: o.zahl_in("anzahl", None, 1, 3650),
                einheit: o.auswahl("einheit", &["tage", "monate"], Some("tage")),
                zustellart: o.auswahl("zustellart", &ZUSTELLARTEN, Some("eingeschrieben")),
                verfahren: o.auswahl("verfahren", &["ordentlich", "summarisch", "schlichtung"], Some("ordentlich")),
                zustellung: ohne(zustellung),
                kanton,
                josefstag,
            })
        }
        "betreibung" => {
            let zustellung = o.datum("zustellung");
            Anfrage::Betreibung(r::Betreibung {
                anzahl: o.zahl_in("anzahl", Some(10), 1, 3650),
                vorlage: o.auswahl("vorlage", &["frei", "rechtsvorschlag", "beschwerde"], Some("frei")),
                wechsel: o.wahr("wechsel", false),
                zustellung: ohne(zustellung),
                kanton,
                josefstag,
            })
        }
        "rechtsmittel" => {
            let zustellung = o.datum("zustellung");
            const FAELLE: [&str; 6] = [
                "berufung", "berufung_summarisch", "berufung_familie", "beschwerde", "beschwerde_summarisch",
                "beschwerde_prozessleitend",
            ];
            Anfrage::Rechtsmittel(r::Rechtsmittel {
                fall: o.auswahl("fall", &FAELLE, Some("berufung")),
                zustellart: o.auswahl("zustellart", &ZUSTELLARTEN, Some("eingeschrieben")),
                zustellung: ohne(zustellung),
                kanton,
                josefstag,
            })
        }
        "rechtsvorschlag" => {
            let zustellung = o.datum("zustellung");
            Anfrage::Rechtsvorschlag(r::Rechtsvorschlag {
                wechsel: o.wahr("wechsel", false),
                zustellung: ohne(zustellung),
                kanton,
                josefstag,
            })
        }
        "maengelruege" => {
            let ablieferung = o.datum("ablieferung");
            Anfrage::Maengelruege(r::Maengelruege {
                entdeckung: o.datum_oder_nichts("entdeckung"),
                verdeckt: o.wahr("verdeckt", false),
                integriert: o.wahr("integriert", false),
                ablieferung: ohne(ablieferung),
                kanton,
                josefstag,
            })
        }
        "gewaehrleistung" => Anfrage::Gewaehrleistung(r::Gewaehrleistung {
            typ: o.auswahl("typ", &["kauf", "integriert", "kulturgut"], Some("kauf")),
            ablieferung: o.datum_oder_nichts("ablieferung"),
            vereinbart_monate: o
                .mit("vereinbart_monate", Some(None), |w| {
                    if matches!(w, Wert::Null) { Ok(None) } else { grenzen(ganz(w)?, 1, 600).map(Some) }
                })
                .flatten(),
            gebraucht: o.wahr("gebraucht", false),
            konsument: o.wahr("konsument", false),
            entdeckung: o.datum_oder_nichts("entdeckung"),
            vertragsabschluss: o.datum_oder_nichts("vertragsabschluss"),
            kanton,
            josefstag,
        }),
        "bgg" => {
            let zustellung = o.datum("zustellung");
            const VORLAGEN: [&str; 8] = [
                "frei", "beschwerde", "schkg", "rechtshilfe", "kindesrueckgabe", "wechsel", "abstimmung", "nationalrat",
            ];
            Anfrage::Bgg(r::Bgg {
                anzahl: o.zahl_in("anzahl", Some(30), 1, 3650),
                vorlage: o.auswahl("vorlage", &VORLAGEN, Some("beschwerde")),
                zustellart: o.auswahl("zustellart", &["eingeschrieben", "fiktion"], Some("eingeschrieben")),
                ausnahme: o.auswahl("ausnahme", &["", "a", "b", "c", "d", "e"], Some("")),
                zustellung: ohne(zustellung),
                kanton,
                josefstag,
            })
        }
        _ => {
            let zustellung = o.datum("zustellung");
            const VORLAGEN: [&str; 6] =
                ["frei", "einsprache", "beschwerde", "berufung_anmeldung", "berufungserklaerung", "wiederherstellung"];
            const ARTEN: [&str; 4] = ["eingeschrieben", "fiktion", "verweigert", "amtsblatt"];
            Anfrage::Stpo(r::Stpo {
                anzahl: o.zahl_in("anzahl", Some(10), 1, 3650),
                vorlage: o.auswahl("vorlage", &VORLAGEN, Some("beschwerde")),
                zustellart: o.auswahl("zustellart", &ARTEN, Some("eingeschrieben")),
                zustellung: ohne(zustellung),
                kanton,
                josefstag,
            })
        }
    }
}

fn einzeln(typ: &'static str, ort: &[&'static str], meldung: impl Into<String>, wert: &Wert) -> Fehlerliste {
    Fehlerliste {
        zeilen: vec![Fehlerzeile { typ, ort: ort.iter().map(|s| Ort::Feld(s)).collect(), meldung: meldung.into() }],
        unausgebbar: wert.nicht_ausgebbar(),
    }
}

/// Der gelesene Körper (Huelle mit dem Feld «eingabe»).
pub fn pruefen(koerper: &Wert) -> Result<(Anfrage, &Wert), Fehlerliste> {
    if !matches!(koerper, Wert::Objekt(..)) {
        return Err(einzeln("model_attributes_type", &["body"], KEIN_OBJEKT, koerper));
    }
    let Some(e) = koerper.feld("eingabe") else {
        return Err(einzeln("missing", &["body", "eingabe"], "Field required", koerper));
    };
    let ort = ["body", "eingabe"];
    if !matches!(e, Wert::Objekt(..)) {
        return Err(einzeln("model_attributes_type", &ort, KEIN_OBJEKT, e));
    }
    let Some(art) = e.feld("art") else {
        return Err(einzeln("union_tag_not_found", &ort, "Unable to extract tag using discriminator 'art'", e));
    };
    let bekannt = match art {
        Wert::Text(s, false) => ARTEN.iter().find(|a| **a == s.as_str()),
        _ => None,
    };
    let Some(&art) = bekannt else {
        let q: Vec<String> = ARTEN.iter().map(|a| format!("'{a}'")).collect();
        let m = format!(
            "Input tag '{}' found using 'art' does not match any of the expected tags: {}",
            python_str(art),
            q.join(", ")
        );
        return Err(einzeln("union_tag_invalid", &ort, m, e));
    };
    let mut fehler = Fehlerliste::default();
    let anfrage = felder(art, e, &mut fehler);
    if fehler.zeilen.is_empty() { Ok((anfrage, e)) } else { Err(fehler) }
}
