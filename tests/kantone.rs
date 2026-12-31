//! Kantonale Feiertage: Ostermontag, Auffahrt, Fronleichnam, Mariä Himmelfahrt für alle Kantone.
//!
//! Die Erwartung steht unten als Tabelle, von Hand aus dem Wortlaut der Quellen abgeschrieben (docs/RECHTSGRUNDLAGEN.md,
//! Abschnitt «Kantonale Feiertage»), nicht aus den Daten des Programms. Ostern 2026 = 5.4.: Ostermontag +1 = Mo 6.4.,
//! Auffahrt +39 = Do 14.5., Fronleichnam +60 = Do 4.6.; Mariä Himmelfahrt 15.8.2026 (Sa).
//! Zeichen: F = Feiertag, U = Feiertag, aber als ungeprüft markiert, - = kein Feiertag.
//! Erste Spalte: Liste für Fristen nach OR (staatlich anerkannte Feiertage); zweite: Liste für ZPO 142 Abs. 3.

mod common;

use std::collections::BTreeSet;

use common::{am, d, unklar};
use fristen_rechner::kalender::{Feiertag, feiertage as feiertage_voll};
use fristen_rechner::kantone::{KANTON_DATEN, KANTONE, kanton, status};
use fristen_rechner::rechner::{self, Allgemein, Gericht};

const TAGE_2026: [&str; 4] = ["2026-04-06", "2026-05-14", "2026-06-04", "2026-08-15"];

// Kanton: (OR-Liste, ZPO-Liste) je für Ostermontag, Auffahrt, Fronleichnam, Mariä Himmelfahrt
const SOLL: &[(&str, (&str, &str))] = &[
    // AG: EG ArR § 6 je Bezirk (OR); EG ZPO § 21 für den ganzen Kanton (ZPO)
    ("AG", ("-F--", "FFFF")),    // ohne Bezirk: nur Neujahr, Karfreitag, Auffahrt, Weihnacht (in allen Listen)
    ("AG-A", ("FF--", "FFFF")),  // lit. a: Neujahr, Berchtoldstag, Karfreitag, Ostermontag, Auffahrt, Pfingstmontag, …
    ("AG-B1", ("FF--", "FFFF")), // lit. b Ziff. 1 (Bergdietikon): wie lit. a
    ("AG-B2", ("FFF-", "FFFF")), // lit. b Ziff. 2: … Ostermontag, Auffahrt, Pfingstmontag, Fronleichnam …
    ("AG-C", ("-FFF", "FFFF")),  // lit. c Bremgarten: … Auffahrt, Fronleichnam, Mariä Himmelfahrt, Allerheiligen …
    ("AG-D", ("-FFF", "FFFF")),  // lit. d Laufenburg, Muri
    ("AG-E1", ("-FFF", "FFFF")), // lit. e Ziff. 1
    ("AG-E2", ("FF--", "FFFF")), // lit. e Ziff. 2: … Ostermontag, Auffahrt, Pfingstmontag, Allerheiligen …
    ("AG-F", ("-FF-", "FFFF")),  // lit. f Zurzach: … Auffahrt, Fronleichnam, Allerheiligen …
    ("AI", ("FFFU", "FFFU")),    // Ruhetagsgesetz Art. 2 lit. b; Maria Himmelfahrt nur «lokaler Feiertag» (lit. c)
    ("AR", ("UU--", "UU--")),    // V zum ArG Art. 7: Ostermontag, Auffahrt; ganze Liste ungeprüft
    ("BE", ("FF--", "FF--")),    // FRG Art. 2: Ostermontag (lit. c), Auffahrt (lit. b)
    ("BL", ("FF--", "FF--")),    // RTG § 2 lit. b
    ("BS", ("FF--", "FF--")),    // RLG § 2 lit. b
    ("FR", ("UFUU", "UFUU")),    // JG Art. 121 Abs. 2; Ostermontag/Fronleichnam/15.8. nach BAMG nur konfessionell
    ("GE", ("FF--", "FF--")),    // LJF Art. 1 lit. c, d
    ("GL", ("FF--", "FF--")),    // Ruhetagsgesetz Art. 2 lit. b
    ("GR", ("FF--", "FF--")),    // Ruhetagsgesetz Art. 2 lit. b
    ("JU", ("FFFU", "FFFU")),    // Art. 3 lit. b; Assomption nicht in Art. 4
    ("LU", ("-FFF", "FFFF")),    // SRL 855 § 1a lit. b (OR); JusG § 76 (ZPO)
    ("NE", ("-F--", "FF--")),    // RSN 941.02 Art. 3 (OR); RDF Art. 11: lundi de Pâques, Ascension (ZPO)
    ("NW", ("-FFF", "FFFF")),    // Ruhetagsgesetz Art. 2 Ziff. 3 (OR); Gerichtsgesetz Art. 69 (ZPO)
    ("OW", ("-FFF", "FFFF")),    // Ruhetagsgesetz Art. 2 (OR); + GOG Art. 28 Abs. 2 Ostermontag (ZPO)
    ("SG", ("FF--", "FF--")),    // RLG Art. 2 lit. b
    ("SH", ("FF--", "FF--")),    // Ruhetagsgesetz Art. 1 lit. b
    ("SO", ("-FUU", "FFFF")),    // RTG § 2 lit. b (Fronleichnam, 15.8. nicht im Bucheggberg); EG ZPO § 22 (ZPO)
    ("SZ", ("UFFF", "UFFF")),    // RTG § 2 Abs. 1; Ostermontag nicht in Abs. 2 (Arbeitsgesetz)
    ("TG", ("FF--", "FF--")),    // Ruhetagsgesetz § 1 Ziff. 2
    ("TI", ("FFUF", "FFUF")),    // RL 843.200 Art. 1; Corpus Domini «non parificato» (RL 843.100 Art. 6 lit. b)
    ("UR", ("UFFF", "UFFF")),    // LSG Art. 9 lit. b; Ostermontag nicht in KAV Art. 6
    ("VD", ("UU--", "UU--")),    // LEmp Art. 47: lundi de Pâques, Ascension; ganze Liste ungeprüft
    ("VS", ("-FFF", "FFFF")),    // Règlement 822.200 Art. 1 (OR); LOJ Art. 37 lit. c: lundi de Pâques (ZPO)
    ("ZG", ("FFFF", "FFFF")),    // GOG § 10
    ("ZH", ("FF--", "FF--")),    // Ruhetagsgesetz § 1 lit. b (OR); GOG § 122 (ZPO)
];

/// feiertage() mit josefstag=False wie in Python.
fn feiertage(jahr: i64, kanton: &str, zpo: bool) -> Vec<Feiertag> {
    feiertage_voll(jahr, kanton, false, zpo).unwrap()
}

fn tag<'a>(f: &'a [Feiertag], datum: &str) -> Option<&'a Feiertag> {
    f.iter().find(|x| x.datum == d(datum))
}

fn hat(f: &[Feiertag], datum: &str) -> bool {
    tag(f, datum).is_some()
}

fn zeichen(kanton: &str, zpo: bool) -> String {
    let f = feiertage(2026, kanton, zpo);
    let mut out = String::new();
    for datum in TAGE_2026 {
        match tag(&f, datum) {
            None => out.push('-'),
            Some(x) => out.push(if x.grundlage.contains("ungeprüft") { 'U' } else { 'F' }),
        }
    }
    out
}

mod ostermontag_auffahrt_fronleichnam_mariae_himmelfahrt {
    use super::*;

    #[test]
    fn test_alle_kantone_haben_eine_erwartung() {
        let soll: BTreeSet<&str> = SOLL.iter().map(|(k, _)| *k).collect();
        assert_eq!(soll, KANTON_DATEN.iter().map(|k| k.code).collect::<BTreeSet<_>>());
        assert_eq!(
            KANTON_DATEN.iter().map(|k| k.code.split('-').next().unwrap()).collect::<BTreeSet<_>>(),
            BTreeSet::from([
                "AG", "AI", "AR", "BE", "BL", "BS", "FR", "GE", "GL", "GR", "JU", "LU", "NE", "NW", "OW", "SG", "SH",
                "SO", "SZ", "TG", "TI", "UR", "VD", "VS", "ZG", "ZH",
            ])
        );
    }

    #[test]
    fn test_tabelle() {
        for &(kanton, (soll_or, soll_zpo)) in SOLL {
            assert_eq!(zeichen(kanton, false), soll_or, "Liste OR, kanton={kanton}");
            assert_eq!(zeichen(kanton, true), soll_zpo, "Liste ZPO, kanton={kanton}");
        }
    }

    #[test]
    fn test_jeder_feiertag_hat_grundlage() {
        for k in KANTON_DATEN {
            let kanton = k.code;
            for zpo in [false, true] {
                for f in feiertage(2026, kanton, zpo) {
                    let (datum, name, gl) = (f.datum, &f.name, &f.grundlage);
                    assert!(!name.is_empty() && !gl.is_empty(), "{kanton} {datum}");
                    if datum != d("2026-08-01") {
                        let kurz = kanton.split('-').next().unwrap();
                        assert!(gl.contains(&format!("({kurz}")), "{kanton} {datum} {gl}");
                    }
                }
            }
        }
    }
}

mod sonderregeln {
    use super::*;

    #[test]
    fn test_stefanstag_appenzell() {
        // AR V zum ArG Art. 7 / AI Ruhetagsgesetz Art. 2 lit. b: 25.12.2028 ist ein Montag → 26.12.2028 kein Feiertag;
        // 25.12.2026 ist ein Freitag → 26.12.2026 (Sa) entfällt; 25.12.2029 Dienstag → 26.12.2029 Feiertag
        for kt in ["AR", "AI"] {
            assert!(!hat(&feiertage(2028, kt, false), "2028-12-26"), "{kt}");
            assert!(hat(&feiertage(2028, kt, false), "2028-12-25"), "{kt}");
            assert!(hat(&feiertage(2029, kt, false), "2029-12-26"), "{kt}");
        }
    }

    #[test]
    fn test_neuenburg_2_januar() {
        // RSN 941.02 Art. 3: 2.1. nur, wenn der 1.1. ein Sonntag ist: 1.1.2023 = So → 2.1.2023 Feiertag; 2026 nicht
        assert!(hat(&feiertage(2023, "NE", false), "2023-01-02"));
        assert!(!hat(&feiertage(2026, "NE", false), "2026-01-02"));
        // ZPO (RDF Art. 11): 2.1. immer, ebenso Freitag nach Auffahrt (15.5.2026), 24.12., 31.12.
        let f = feiertage(2026, "NE", true);
        for datum in ["2026-01-02", "2026-05-15", "2026-12-24", "2026-12-31", "2026-03-01"] {
            assert!(hat(&f, datum), "{datum}");
        }
    }

    #[test]
    fn test_genf_jeune_genevois_und_31_dezember() {
        // LJF Art. 1 lit. g, i: Jeûne genevois = Donnerstag nach dem ersten Sonntag im September:
        // 2026: erster Sonntag 6.9. → Do 10.9.2026; 2027: erster Sonntag 5.9. → Do 9.9.2027
        assert!(hat(&feiertage(2026, "GE", false), "2026-09-10"));
        assert!(hat(&feiertage(2027, "GE", false), "2027-09-09"));
        assert!(hat(&feiertage(2026, "GE", false), "2026-12-31"));
        assert!(!hat(&feiertage(2026, "GE", false), "2026-12-26"));
    }

    #[test]
    fn test_waadt_bettagsmontag() {
        // LEmp Art. 47: lundi du Jeûne fédéral; dritter Sonntag im September 2026 = 20.9. → Mo 21.9.2026 (ungeprüft)
        let f = feiertage(2026, "VD", false);
        assert!(hat(&f, "2026-09-21"));
        assert!(tag(&f, "2026-09-21").unwrap().grundlage.contains("ungeprüft"));
    }

    #[test]
    fn test_tessin_ohne_karfreitag() {
        // RL 843.200 Art. 1 nennt keinen Venerdì Santo; Karfreitag 2026 = 3.4.
        assert!(!hat(&feiertage(2026, "TI", false), "2026-04-03"));
        assert!(hat(&feiertage(2026, "TI", false), "2026-06-29")); // San Pietro e Paolo
    }

    #[test]
    fn test_berchtoldstag_zuerich_nur_zpo() {
        // ZH: Ruhetagsgesetz § 1 ohne 2. Januar; GOG § 122 mit Berchtoldstag
        assert!(!hat(&feiertage(2026, "ZH", false), "2026-01-02"));
        assert!(hat(&feiertage(2026, "ZH", true), "2026-01-02"));
    }

    #[test]
    fn test_josefstag_luzern_nicht_fuer_zpo() {
        // Gemeinde-Ruhetag nach SRL 855 § 1a lit. c gilt für OR; JusG § 76 nennt den Josefstag nicht
        assert!(hat(&feiertage_voll(2026, "LU", true, false).unwrap(), "2026-03-19"));
        assert!(!hat(&feiertage_voll(2026, "LU", true, true).unwrap(), "2026-03-19"));
    }

    #[test]
    fn test_status() {
        let st = |code: &str, zpo: bool| status(kanton(code).unwrap(), zpo);
        assert_eq!(st("ZH", false), "geprüft");
        assert_eq!(st("UR", false), "teilweise ungeprüft");
        assert_eq!(st("GL", false), "teilweise ungeprüft");
        assert_eq!(st("VD", false), "ungeprüft");
        assert_eq!(st("LU", false), "teilweise ungeprüft"); // Mariä Empfängnis (SRL 855 § 1a Abs. 3)
        assert_eq!(st("LU", true), "geprüft"); // JusG § 76
        let ohne = KANTONE.iter().find(|(c, _)| c.is_empty()).map(|(_, n)| *n);
        assert_eq!(ohne, Some("Kein Kanton (nur Bundesfeiertag)"));
    }
}

mod fristen_mit_kantonen {
    use super::*;

    /// Vertragliche Frist von 10 Tagen.
    fn allgemein(start: &str, kanton: &str) -> rechner::Ergebnis {
        rechner::allgemein(&Allgemein { kanton: kanton.into(), ..Allgemein::neu(d(start), 10, "tage") }).unwrap()
    }

    #[test]
    fn test_gerichtsfrist_ostermontag_je_kanton() {
        // Summarisch (kein Stillstand), Zustellung Do 26.3.2026 + 10 = So 5.4. → Mo 6.4. = Ostermontag (ZPO 142 Abs. 3):
        // in der ZPO-Liste von BE (FRG Art. 2 lit. c), VS (LOJ Art. 37 lit. c), AG (EG ZPO § 21, auch im Bezirk
        // Bremgarten), NE (RDF Art. 11) und TI (RL 843.200 Art. 1) Feiertag → Di 7.4.2026; ohne Kanton → Mo 6.4.2026
        let basis = Gericht { verfahren: "summarisch".into(), ..Gericht::neu(d("2026-03-26"), 10) };
        for kt in ["BE", "VS", "AG-C", "NE", "TI"] {
            let e = rechner::gericht(&Gericht { kanton: kt.into(), ..basis.clone() }).unwrap();
            assert_eq!(e.ende, am("2026-04-07"), "{kt}");
        }
        assert_eq!(rechner::gericht(&basis).unwrap().ende, am("2026-04-06"));
    }

    #[test]
    fn test_allgemeine_frist_fronleichnam() {
        // Vertragliche Frist, 10 Tage ab Mo 25.5.2026 → Do 4.6.2026 = Fronleichnam (OR 78 Abs. 1):
        // LU (SRL 855) → Fr 5.6.2026; ZH (kein Feiertag) → Do 4.6.2026; AG-B2 (lit. b Ziff. 2) → Fr 5.6.2026
        assert_eq!(allgemein("2026-05-25", "LU").ende, am("2026-06-05"));
        assert_eq!(allgemein("2026-05-25", "ZH").ende, am("2026-06-04"));
        assert_eq!(allgemein("2026-05-25", "AG-B2").ende, am("2026-06-05"));
        assert_eq!(allgemein("2026-05-25", "AG-A").ende, am("2026-06-04"));
    }

    #[test]
    fn test_mariae_himmelfahrt_2028() {
        // 15.8.2028 ist ein Dienstag. Vertragliche Frist 10 Tage ab Sa 5.8.2028 → Di 15.8.2028:
        // LU → Mi 16.8.2028; BE (kein Feiertag) → Di 15.8.2028
        assert_eq!(allgemein("2028-08-05", "LU").ende, am("2028-08-16"));
        assert_eq!(allgemein("2028-08-05", "BE").ende, am("2028-08-15"));
    }

    #[test]
    fn test_auffahrt() {
        // 10 Tage ab Mo 4.5.2026 → Do 14.5.2026 = Auffahrt: in allen Kantonen Feiertag → Fr 15.5.2026;
        // ohne Kanton kein Feiertag → 14.5.2026
        for kt in ["ZH", "GE", "TI", "AG", "VS"] {
            assert_eq!(allgemein("2026-05-04", kt).ende, am("2026-05-15"), "{kt}");
        }
        assert_eq!(allgemein("2026-05-04", "").ende, am("2026-05-14"));
    }

    #[test]
    fn test_ungepruefter_feiertag_gibt_hinweis() {
        // Schwyz, Ostermontag (§ 2 Abs. 1, nicht Abs. 2): gesetzliche Frist 14 Tage ab Mo 23.3.2026 → Mo 6.4.2026
        // → als Feiertag gezählt → Di 7.4.2026, mit Hinweis «unklar»: spätestens am Mo 06.04.2026 handeln
        let frist = |kanton: &str| {
            rechner::allgemein(&Allgemein {
                gesetzlich: true,
                kanton: kanton.into(),
                ..Allgemein::neu(d("2026-03-23"), 14, "tage")
            })
            .unwrap()
        };
        let e = frist("SZ");
        assert_eq!(e.ende, am("2026-04-07"));
        assert!(unklar(&e).iter().any(|h| h.text.contains("spätestens am Mo 06.04.2026")));
        // Zürich: Ostermontag gesichert → kein solcher Hinweis
        let e = frist("ZH");
        assert_eq!(e.ende, am("2026-04-07"));
        assert!(!unklar(&e).iter().any(|h| h.text.contains("spätestens am")));
    }
}
