//! POST /api/berechnen und GET /api/meta ohne HTTP: Status und Körper.

use crate::datum::{Ergibt, Fehler};
use crate::eingabe::{Anfrage, Fehlerliste, Ort, pruefen};
use crate::kantone::{KANTON_DATEN, KANTONE, name_in_auswahl, status};
use crate::pyjson::{LeseFehler, Wert, lesen, schreiben};
use crate::rechner::{self as r, Ergebnis};

/// Konsolidierungsstand der verwendeten Erlasse.
pub const STAND: [(&str, &str); 10] = [
    ("OR (SR 220)", "1. Oktober 2026"),
    ("ZPO (SR 272)", "1. Juli 2026"),
    ("SchKG (SR 281.1)", "1. Januar 2026"),
    ("BGG (SR 173.110)", "1. April 2026"),
    ("StPO (SR 312.0)", "1. April 2025"),
    ("BV (SR 101)", "3. März 2024"),
    ("Fristenlauf an Samstagen (SR 173.110.3)", "3. Oktober 1963"),
    ("LU Ruhetagsgesetz (SRL 855)", "27. September 2026"),
    ("LU Justizgesetz (SRL 260)", "1. Januar 2026"),
    ("Kantonale Feiertage", "je Kanton, abgerufen 1. Dezember 2026"),
];

pub struct Antwort {
    pub status: u16,
    pub json: bool,
    pub koerper: String,
}

impl Antwort {
    fn json(status: u16, koerper: String) -> Antwort {
        Antwort { status, json: true, koerper }
    }

    fn detail(status: u16, text: &str) -> Antwort {
        let mut a = String::from("{\"detail\":");
        schreiben(&mut a, text);
        a.push('}');
        Antwort::json(status, a)
    }

    fn intern() -> Antwort {
        Antwort { status: 500, json: false, koerper: "Internal Server Error".into() }
    }
}

fn fehlerantwort(f: &Fehlerliste) -> Antwort {
    if f.unausgebbar {
        return Antwort::intern();
    }
    let mut a = String::from("{\"detail\":[");
    for (i, z) in f.zeilen.iter().enumerate() {
        // Sehr viele Fehler (lange Listen) nicht alle zurückschicken.
        if i == 1000 {
            break;
        }
        if i > 0 {
            a.push(',');
        }
        a.push_str("{\"type\":");
        schreiben(&mut a, z.typ);
        a.push_str(",\"loc\":[");
        for (j, o) in z.ort.iter().enumerate() {
            if j > 0 {
                a.push(',');
            }
            match o {
                Ort::Feld(s) => schreiben(&mut a, s),
                Ort::Nummer(n) => a.push_str(&n.to_string()),
            }
        }
        a.push_str("],\"msg\":");
        schreiben(&mut a, &z.meldung);
        a.push('}');
    }
    a.push_str("]}");
    Antwort::json(422, a)
}

fn syntaxfehler(stelle: usize) -> Antwort {
    Antwort::json(
        422,
        format!("{{\"detail\":[{{\"type\":\"json_invalid\",\"loc\":[\"body\",{stelle}],\"msg\":\"JSON decode error\"}}]}}"),
    )
}

/// Wie FastAPI (strict_content_type): nur application/json und application/*+json werden gelesen.
fn ist_json(content_type: Option<&str>) -> bool {
    let Some(t) = content_type else { return false };
    let t = t.split(';').next().unwrap_or("").trim().to_lowercase();
    match t.split_once('/') {
        Some(("application", unter)) if !unter.contains('/') => unter == "json" || unter.ends_with("+json"),
        _ => false,
    }
}

fn berechne(a: &Anfrage) -> Ergibt<Ergebnis> {
    match a {
        Anfrage::Allgemein(x) => r::allgemein(x),
        Anfrage::Miete(x) => r::miete(x),
        Anfrage::Arbeit(x) => r::arbeit(x),
        Anfrage::Verjaehrung(x) => r::verjaehrung(x),
        Anfrage::Gericht(x) => r::gericht(x),
        Anfrage::Betreibung(x) => r::betreibung(x),
        Anfrage::Rechtsmittel(x) => r::rechtsmittel(x),
        Anfrage::Rechtsvorschlag(x) => r::rechtsvorschlag(x),
        Anfrage::Maengelruege(x) => r::maengelruege(x),
        Anfrage::Gewaehrleistung(x) => r::gewaehrleistung(x),
        Anfrage::Bgg(x) => r::bgg(x),
        Anfrage::Stpo(x) => r::stpo(x),
    }
}

fn ergebnis_json(e: &Ergebnis, text: &str) -> String {
    let mut a = String::with_capacity(8192);
    a.push_str("{\"art\":");
    schreiben(&mut a, e.art);
    a.push_str(",\"titel\":");
    schreiben(&mut a, &e.titel);
    a.push_str(",\"ende\":");
    match e.ende {
        Some(d) => schreiben(&mut a, &d.to_string()),
        None => a.push_str("null"),
    }
    a.push_str(",\"ende_label\":");
    schreiben(&mut a, &e.ende_label);
    a.push_str(",\"schritte\":[");
    for (i, s) in e.schritte.iter().enumerate() {
        a.push_str(if i > 0 { ",{\"text\":" } else { "{\"text\":" });
        schreiben(&mut a, &s.text);
        a.push_str(",\"grundlage\":");
        schreiben(&mut a, &s.grundlage);
        a.push_str(",\"datum\":");
        match s.datum {
            Some(d) => schreiben(&mut a, &d.to_string()),
            None => a.push_str("null"),
        }
        a.push('}');
    }
    a.push_str("],\"hinweise\":[");
    for (i, h) in e.hinweise.iter().enumerate() {
        a.push_str(if i > 0 { ",{\"art\":" } else { "{\"art\":" });
        schreiben(&mut a, h.art);
        a.push_str(",\"text\":");
        schreiben(&mut a, &h.text);
        a.push_str(",\"grundlage\":");
        schreiben(&mut a, &h.grundlage);
        a.push('}');
    }
    a.push_str("],\"text\":");
    schreiben(&mut a, text);
    a.push('}');
    a
}

/// POST /api/berechnen.
pub fn berechnen(content_type: Option<&str>, koerper: &[u8]) -> Antwort {
    if koerper.is_empty() {
        return Antwort::json(422, "{\"detail\":[{\"type\":\"missing\",\"loc\":[\"body\"],\"msg\":\"Field required\"}]}".into());
    }
    if !ist_json(content_type) {
        // Python gibt den rohen Körper als «input» zurück und scheitert, wenn er kein UTF-8 ist.
        if std::str::from_utf8(koerper).is_err() {
            return Antwort::intern();
        }
        return match pruefen(&Wert::Null) {
            Err(f) => fehlerantwort(&f),
            Ok(_) => Antwort::intern(),
        };
    }
    let wert = match lesen(koerper) {
        Ok(w) => w,
        Err(LeseFehler::Syntax(stelle)) => return syntaxfehler(stelle),
        Err(LeseFehler::Unlesbar) => return Antwort::detail(400, "There was an error parsing the body"),
    };
    let (anfrage, eingabe) = match pruefen(&wert) {
        Ok(x) => x,
        Err(f) => return fehlerantwort(&f),
    };
    // getattr(h.eingabe, "kanton", ""): Miete und Arbeit haben keinen Kanton.
    let (kanton, surrogat) = match (&anfrage, eingabe.feld("kanton")) {
        (Anfrage::Miete(_) | Anfrage::Arbeit(_), _) => ("", false),
        (_, Some(Wert::Text(s, b))) => (s.as_str(), *b),
        _ => ("", false),
    };
    match berechne(&anfrage) {
        Ok(e) => {
            let ort = name_in_auswahl(kanton).filter(|_| !kanton.is_empty()).unwrap_or("");
            Antwort::json(200, ergebnis_json(&e, &e.als_text(&STAND, ort)))
        }
        // Python kann eine Meldung, die den Kanton mit Surrogat nennt, nicht ausgeben. Andere Meldungen schon.
        Err(Fehler::Kalender(t)) if surrogat && t.starts_with("Unbekannter Kanton") => Antwort::intern(),
        Err(f) => Antwort::detail(422, &f.detail()),
    }
}

/// GET /api/meta.
pub fn meta() -> String {
    fn paare(a: &mut String, p: &[(&str, &str)]) {
        a.push('{');
        for (i, (k, v)) in p.iter().enumerate() {
            if i > 0 {
                a.push(',');
            }
            schreiben(a, k);
            a.push(':');
            schreiben(a, v);
        }
        a.push('}');
    }
    let mut a = String::from("{\"kantone\":");
    paare(&mut a, KANTONE);
    a.push_str(",\"kantone_info\":{");
    for (i, k) in KANTON_DATEN.iter().enumerate() {
        if i > 0 {
            a.push(',');
        }
        schreiben(&mut a, k.code);
        a.push(':');
        paare(
            &mut a,
            &[
                ("status", status(k, false)),
                ("zpo_status", status(k, true)),
                ("quelle", k.liste.quelle),
                ("url", k.liste.url),
                ("zpo_quelle", k.zpo.as_ref().map_or("", |l| l.quelle)),
                ("zpo_url", k.zpo.as_ref().map_or("", |l| l.url)),
            ],
        );
    }
    a.push_str("},\"stand\":");
    paare(&mut a, &STAND);
    a.push('}');
    a
}
