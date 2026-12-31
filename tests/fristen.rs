//! Fristarten: je mindestens fünf Fälle mit von Hand nachgerechnetem Ergebnis (Rechnung als Kommentar).
//!
//! Kalenderhilfe: Ostern 2025 = 20.4., 2026 = 5.4., 2027 = 28.3. Luzerner Feiertage nach SRL 855 § 1a.
//! Wochentage von Hand im Kalender nachgeschlagen.

mod common;

use common::{am, d, unklar};
use fristen_rechner::datum::Fehler;
use fristen_rechner::rechner::{
    self, Allgemein, Arbeit, Betreibung, Gericht, Gewaehrleistung, Maengelruege, Miete, Rechtsmittel, Rechtsvorschlag,
    Verjaehrung, Zeitraum,
};

fn zeitraum(von: &str, bis: Option<&str>) -> Zeitraum {
    Zeitraum { von: d(von), bis: bis.map(d) }
}

mod allgemein {
    use super::*;

    fn frist(a: Allgemein) -> rechner::Ergebnis {
        rechner::allgemein(&a).unwrap()
    }

    #[test]
    fn test_tage_ohne_verschiebung() {
        // Ereignis Mo 2.3.2026, nicht mitgezählt (OR 77 Abs. 1 Ziff. 1); 3.3. = Tag 1 ... 12.3. = Tag 10, Do = Werktag
        let e = frist(Allgemein { kanton: "LU".into(), ..Allgemein::neu(d("2026-03-02"), 10, "tage") });
        assert_eq!(e.ende, am("2026-03-12"));
    }

    #[test]
    fn test_monat_ohne_entsprechenden_tag() {
        // 31.1.2026 + 1 Monat: 31.2. fehlt → 28.2.2026 (OR 77 Abs. 1 Ziff. 3). 28.2.2026 ist ein Samstag.
        // Vertragliche Frist: Samstag ist Werktag (OR 78 nennt nur Sonntag/Feiertag) → 28.2.2026
        assert_eq!(frist(Allgemein::neu(d("2026-01-31"), 1, "monate")).ende, am("2026-02-28"));
        // Gesetzliche Frist: Samstag = Feiertag (SR 173.110.3) → So 1.3. → Mo 2.3.2026
        assert_eq!(
            frist(Allgemein { gesetzlich: true, ..Allgemein::neu(d("2026-01-31"), 1, "monate") }).ende,
            am("2026-03-02")
        );
    }

    #[test]
    fn test_wochen_karfreitag_ostermontag() {
        // Fr 20.3.2026 + 2 Wochen = Fr 3.4.2026 (OR 77 Abs. 1 Ziff. 2) = Karfreitag (LU-Feiertag)
        // gesetzlich: Sa 4.4. (Samstagsgesetz) → So 5.4. → Mo 6.4. Ostermontag ist in LU kein Ruhetag → 6.4.2026
        let basis = Allgemein::neu(d("2026-03-20"), 2, "wochen");
        assert_eq!(
            frist(Allgemein { gesetzlich: true, kanton: "LU".into(), ..basis.clone() }).ende,
            am("2026-04-06")
        );
        // vertraglich: Karfreitag → Sa 4.4. ist Werktag → 4.4.2026
        assert_eq!(frist(Allgemein { kanton: "LU".into(), ..basis.clone() }).ende, am("2026-04-04"));
        // ohne Kanton ist Karfreitag kein Feiertag → Fr 3.4.2026
        assert_eq!(frist(basis).ende, am("2026-04-03"));
    }

    #[test]
    fn test_bundesfeiertag() {
        // 17.7.2026 + 15 Tage = 1.8.2026 (Sa, Bundesfeiertag BV 110 Abs. 3) → So 2.8. → Mo 3.8.2026
        assert_eq!(frist(Allgemein::neu(d("2026-07-17"), 15, "tage")).ende, am("2026-08-03"));
    }

    #[test]
    fn test_halber_monat() {
        // 10.1.2026 + 1 Monat = 10.2.; halber Monat = 15 Tage zuletzt (OR 77 Abs. 1 Ziff. 3) → 25.2.2026 (Mi)
        assert_eq!(
            frist(Allgemein { halber_monat: true, ..Allgemein::neu(d("2026-01-10"), 1, "monate") }).ende,
            am("2026-02-25")
        );
    }

    #[test]
    fn test_jahr_ab_29_februar() {
        // 29.2.2028 + 1 Jahr: 29.2.2029 fehlt → 28.2.2029 (Mi)
        assert_eq!(frist(Allgemein::neu(d("2028-02-29"), 1, "jahre")).ende, am("2029-02-28"));
    }

    #[test]
    fn test_josefstag() {
        // 9.3.2026 + 10 Tage = Do 19.3.2026; Josefstag als Gemeinde-Ruhetag → Fr 20.3.2026, sonst 19.3.
        let basis = Allgemein { kanton: "LU".into(), ..Allgemein::neu(d("2026-03-09"), 10, "tage") };
        assert_eq!(frist(Allgemein { josefstag: true, ..basis.clone() }).ende, am("2026-03-20"));
        assert_eq!(frist(basis).ende, am("2026-03-19"));
    }

    #[test]
    fn test_fehler() {
        assert!(matches!(
            rechner::allgemein(&Allgemein::neu(d("2026-03-09"), 0, "tage")),
            Err(Fehler::Eingabe(_))
        ));
        assert!(matches!(
            rechner::allgemein(&Allgemein { halber_monat: true, ..Allgemein::neu(d("2026-03-09"), 1, "tage") }),
            Err(Fehler::Eingabe(_))
        ));
    }
}

mod miete {
    use super::*;

    const ALLE_AUSSER_DEZEMBER: [i128; 11] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

    fn kuendigung(zugang: &str, frist_monate: i128, termine: &[i128]) -> Miete {
        Miete { frist_monate, termine: termine.to_vec(), ..Miete::neu(d(zugang)) }
    }

    fn frist(a: Miete) -> rechner::Ergebnis {
        rechner::miete(&a).unwrap()
    }

    #[test]
    fn test_naechstmoeglicher_termin() {
        // Zugang 15.3.2026, 3 Monate, Termine Ende Jan–Nov.
        // 31.3.: Frist ab 1.1. → Zugang bis 31.12.2025 nötig, verpasst; 30.4.: bis 31.1., verpasst;
        // 31.5.: bis 28.2., verpasst; 30.6.: Frist 1.4.–30.6. → Zugang bis 31.3. → eingehalten → 30.6.2026
        let e = frist(kuendigung("2026-03-15", 3, &ALLE_AUSSER_DEZEMBER));
        assert_eq!(e.ende, am("2026-06-30"));
    }

    #[test]
    fn test_zugang_am_letzten_tag() {
        // Termine Ende März/Juni/Sept.; Zugang 31.3.2026: 30.6. braucht Zugang bis 31.3. → genau eingehalten
        assert_eq!(frist(kuendigung("2026-03-31", 3, &[3, 6, 9])).ende, am("2026-06-30"));
    }

    #[test]
    fn test_einen_tag_zu_spaet() {
        // Zugang 1.4.2026: 30.6. verpasst (bis 31.3.); 30.9.: Frist 1.7.–30.9. → Zugang bis 30.6. → 30.9.2026
        let e = frist(kuendigung("2026-04-01", 3, &[3, 6, 9]));
        assert_eq!(e.ende, am("2026-09-30"));
        assert!(e.schritte.iter().any(|s| s.grundlage.contains("OR 266a Abs. 2")));
    }

    #[test]
    fn test_vereinbarte_laengere_frist() {
        // 6 Monate, Termine Ende März/Sept., Zugang 10.10.2026:
        // 31.3.2027: Frist 1.10.2026–31.3.2027 → Zugang bis 30.9.2026, verpasst;
        // 30.9.2027: Frist 1.4.–30.9.2027 → Zugang bis 31.3.2027 → 30.9.2027
        assert_eq!(frist(kuendigung("2026-10-10", 6, &[3, 9])).ende, am("2027-09-30"));
    }

    #[test]
    fn test_ohne_ortsgebrauch() {
        // Mietbeginn 15.1.2026; Termine = Ende jeder dreimonatigen Mietdauer: 14.4., 14.7., ...
        // Zugang 20.2.2026: 14.4. braucht Zugang bis 14.1. (verpasst); 14.7.: Frist 15.4.–14.7. → bis 14.4. → 14.7.2026
        assert_eq!(
            frist(Miete { mietbeginn: Some(d("2026-01-15")), ..kuendigung("2026-02-20", 3, &[]) }).ende,
            am("2026-07-14")
        );
    }

    #[test]
    fn test_jahreswechsel() {
        // Termin Ende Dezember; Zugang 30.9.2026: Frist 1.10.–31.12. → Zugang bis 30.9. → 31.12.2026
        assert_eq!(frist(kuendigung("2026-09-30", 3, &[12])).ende, am("2026-12-31"));
    }

    #[test]
    fn test_kein_verschieben_aber_hinweis() {
        // Zugang 31.3.2026 (Di); 30.6. bleibt, Hinweis «unklar» zu OR 78 vorhanden
        let e = frist(kuendigung("2026-03-31", 3, &[6]));
        assert!(unklar(&e).iter().any(|h| h.grundlage.contains("OR 78")));
    }

    #[test]
    fn test_fehler() {
        // kürzer als OR 266c
        assert!(matches!(rechner::miete(&kuendigung("2026-03-31", 2, &[6])), Err(Fehler::Eingabe(_))));
        // weder Termine noch Mietbeginn
        assert!(matches!(rechner::miete(&kuendigung("2026-03-31", 3, &[])), Err(Fehler::Eingabe(_))));
    }

    #[test]
    fn test_vermieter_hinweis_formular() {
        let e = frist(Miete { partei: "vermieter".into(), ..kuendigung("2026-03-31", 3, &[6]) });
        assert!(e.hinweise.iter().any(|h| h.grundlage.contains("OR 266l Abs. 2")));
    }
}

mod arbeit {
    use super::*;

    fn neu(beginn: &str, zugang: &str) -> Arbeit {
        Arbeit::neu(d(beginn), d(zugang))
    }

    fn frist(a: Arbeit) -> rechner::Ergebnis {
        rechner::arbeit(&a).unwrap()
    }

    #[test]
    fn test_probezeit() {
        // Beginn 1.3.2026, Probezeit 1 Monat = 1.3.–31.3. (OR 335b Abs. 1); Zugang 20.3. → 7 Tage: 21.3. = Tag 1 → 27.3.2026
        let e = frist(neu("2026-03-01", "2026-03-20"));
        assert_eq!(e.ende, am("2026-03-27"));
    }

    #[test]
    fn test_probezeit_letzter_tag_bge_144_iii_152() {
        // Beginn 15.7.2026, 1 Monat: gerechnet bis 14.8. Wurde der Vertrag am Tag des Stellenantritts geschlossen,
        // zählt dieser Tag nicht (BGE 144 III 152 E. 4.4.3) → bis 15.8.; sonst offen. Hinweis «unklar» mit beiden
        let e = frist(neu("2026-07-15", "2026-07-20"));
        let h: Vec<_> = unklar(&e).into_iter().filter(|h| h.grundlage.contains("BGE 144 III 152")).collect();
        assert_eq!(h.len(), 1);
        assert!(h[0].text.contains("14.08.2026") && h[0].text.contains("15.08.2026"));
        assert_eq!(e.ende, am("2026-07-27"));
    }

    #[test]
    fn test_probezeit_zugang_am_strittigen_tag() {
        // Beginn 1.1.2026, Probezeit bis 31.1. bzw. 1.2. Zugang 1.2.: gerechnet nach der Probezeit (1 Monat: 1.3. →
        // 31.3.); gälte der 1.2. noch, wären es 7 Tage → 8.2.2026. Der Hinweis nennt dieses Datum, das Ende bleibt
        let e = frist(neu("2026-01-01", "2026-02-01"));
        assert_eq!(e.ende, am("2026-03-31"));
        assert!(unklar(&e).iter().any(|h| ["31.01.2026", "01.02.2026", "08.02.2026"].iter().all(|d| h.text.contains(d))));
    }

    #[test]
    fn test_probezeit_verlaengert() {
        // Beginn 1.2.2026, Probezeit 3 Monate = bis 30.4., + 5 Tage (OR 335b Abs. 3) = 5.5.2026;
        // Zugang 4.5. liegt in der Probezeit → 4.5. + 7 = 11.5.2026
        let e = frist(Arbeit { probezeit_monate: 3, probezeit_verlaengerung_tage: 5, ..neu("2026-02-01", "2026-05-04") });
        assert_eq!(e.ende, am("2026-05-11"));
    }

    #[test]
    fn test_erstes_dienstjahr() {
        // Beginn 1.3.2026, Zugang 15.5.2026 (nach Probezeit), 1. Dienstjahr → 1 Monat: 15.6. → Monatsende 30.6.2026
        assert_eq!(frist(neu("2026-03-01", "2026-05-15")).ende, am("2026-06-30"));
    }

    #[test]
    fn test_zugang_monatsletzter() {
        // Zugang 31.5.2026, 1 Monat: 31.6. fehlt → 30.6. (OR 77 Abs. 1 Ziff. 3) = Monatsende → 30.6.2026
        assert_eq!(frist(neu("2026-03-01", "2026-05-31")).ende, am("2026-06-30"));
    }

    #[test]
    fn test_viertes_dienstjahr() {
        // Beginn 1.1.2023, Zugang 10.6.2026 = 4. Dienstjahr → 2 Monate (OR 335c Abs. 1): 10.8. → 31.8.2026
        assert_eq!(frist(neu("2023-01-01", "2026-06-10")).ende, am("2026-08-31"));
    }

    #[test]
    fn test_elftes_dienstjahr() {
        // Beginn 1.1.2016, Zugang 28.2.2026: seit 1.1.2026 11. Dienstjahr → 3 Monate: 28.5. → 31.5.2026
        assert_eq!(frist(neu("2016-01-01", "2026-02-28")).ende, am("2026-05-31"));
    }

    #[test]
    fn test_krankheit_unterbricht() {
        // Beginn 1.1.2023 (4. Dienstjahr: Sperrfrist bis 90 Tage), Zugang 30.4.2026, 2 Monate → nominal 30.6.;
        // Frist = 61 Tage (1.5.–30.6.). Krank 1.6.–10.6. (10 Tage, < 90).
        // Gezählt: 1.5.–31.5. = 31 Tage; 1.6.–10.6. gesperrt; noch 30 Tage ab 11.6.: 11.6.–30.6. = 20, 1.7.–10.7. = 10
        // → Fristende 10.7.2026 → nächster Endtermin Monatsende (OR 336c Abs. 3) → 31.7.2026
        let e = frist(Arbeit {
            krankheit: vec![zeitraum("2026-06-01", Some("2026-06-10"))],
            ..neu("2023-01-01", "2026-04-30")
        });
        assert_eq!(e.ende, am("2026-07-31"));
    }

    #[test]
    fn test_krankheit_ohne_ende_erstes_dienstjahr() {
        // Beginn 1.1.2026, Zugang 15.5.2026 (1. Dj.), 1 Monat → nominal 15.6., Frist = 31 Tage (16.5.–15.6.).
        // Krank ab 1.6. ohne Ende: Sperrfrist 30 Tage = 1.6.–30.6. (OR 336c Abs. 1 lit. b).
        // Gezählt 16.5.–31.5. = 16 Tage; Rest 15 Tage ab 1.7. → 15.7. → Monatsende 31.7.2026
        let e = frist(Arbeit { krankheit: vec![zeitraum("2026-06-01", None)], ..neu("2026-01-01", "2026-05-15") });
        assert_eq!(e.ende, am("2026-07-31"));
    }

    #[test]
    fn test_kuendigung_in_sperrfrist_nichtig() {
        // Krank 1.4.–30.4.2026, Zugang 15.4.2026 → nichtig (OR 336c Abs. 2), kein Ende
        let e = frist(Arbeit {
            krankheit: vec![zeitraum("2026-04-01", Some("2026-04-30"))],
            ..neu("2023-01-01", "2026-04-15")
        });
        assert_eq!(e.ende, None);
        assert_eq!(e.ende_label, "Kündigung nichtig");
    }

    #[test]
    fn test_militaer_in_rueckwaerts_gerechneter_frist() {
        // Beginn 1.1.2020, Zugang 2.3.2026 (7. Dj.) → 2 Monate: nominal 2.5. → Endtermin 31.5.
        // Massgebend sind die 2 Monate davor, 1.4.–31.5. = 61 Tage (BGE 134 III 354 E. 3.3).
        // Dienst 1.6.–20.6. (20 Tage > 11) → Sperrfrist 4.5.–18.7. (je 4 Wochen = 28 Tage).
        // Gezählt 1.4.–3.5. = 33 Tage; Rest 28 Tage ab 19.7.: 19.7.–31.7. = 13, 1.8.–15.8. = 15 → 31.8.2026
        // Ab Zugang vorwärts gezählt (3.3.–2.5.) träfe die Sperrfrist die Frist nicht: 31.5. → beide Daten nennen
        let e = frist(Arbeit {
            militaer: vec![zeitraum("2026-06-01", Some("2026-06-20"))],
            ..neu("2020-01-01", "2026-03-02")
        });
        assert_eq!(e.ende, am("2026-08-31"));
        assert!(unklar(&e).iter().any(|h| h.text.contains("31.08.2026") && h.text.contains("31.05.2026")));
    }

    #[test]
    fn test_krankheit_spaet_in_der_kuendigungsfrist() {
        // Beginn 1.1.2020, Zugang 10.1.2026 (7. Dj.) → 2 Monate: nominal 10.3. → Endtermin 31.3.
        // Frist davor: 1.2.–31.3. = 59 Tage. Krank 20.3.–31.3. = 12 Tage gesperrt; gezählt 1.2.–19.3. = 47,
        // Rest 12 Tage ab 1.4. → 12.4. → 30.4.2026. Vorwärts gezählt: 31.3.2026
        let e = frist(Arbeit {
            krankheit: vec![zeitraum("2026-03-20", Some("2026-03-31"))],
            ..neu("2020-01-01", "2026-01-10")
        });
        assert_eq!(e.ende, am("2026-04-30"));
        assert!(unklar(&e).iter().any(|h| h.text.contains("30.04.2026") && h.text.contains("31.03.2026")
            && h.grundlage.contains("BGE 134 III 354")));
    }

    #[test]
    fn test_bge_134_iii_354_schwangerschaft() {
        // Fall des Entscheids: Ende 31.12.2006, 3 Monate → Frist 1.10.–31.12.2006 = 92 Tage. Schwanger ab 10.11.2006,
        // gesperrt bis 22.11.2007 (Niederkunft 2.8.2007 + 112 Tage). Gezählt 1.10.–9.11. = 40, Rest 52 Tage ab
        // 23.11.2007: 8 im November, 31 im Dezember, 13 im Januar → 13.1.2008 → 31.1.2008.
        // Der Rechner kennt keinen Endtermin als Eingabe: Zugang 2.9.2006 (18. Dj., 3 Monate) → Endtermin 31.12.2006
        let e = frist(Arbeit {
            schwangerschaft: Some(zeitraum("2006-11-10", Some("2007-08-02"))),
            ..neu("1989-01-01", "2006-09-02")
        });
        assert_eq!(e.ende, am("2008-01-31"));
        assert!(e.schritte.iter().any(|s| s.datum == Some(d("2008-01-13"))));
    }

    #[test]
    fn test_sperrfrist_ganz_vor_der_rueckwaerts_gerechneten_frist() {
        // Beginn 1.6.2025, Zugang 10.1.2026 (1. Dj.) → 1 Monat: nominal 10.2. → Endtermin 28.2.; Frist davor 1.2.–28.2.
        // Krank 11.1.–31.1. (21 Tage < 30) liegt ganz davor → 28.2.2026. Vorwärts: 31 Tage ab 1.2. → 3.3. → 31.3.
        // Dazu sagt der Entscheid nichts: rückwärts gerechnetes Datum und Hinweis «unklar» mit beiden
        let e = frist(Arbeit {
            krankheit: vec![zeitraum("2026-01-11", Some("2026-01-31"))],
            ..neu("2025-06-01", "2026-01-10")
        });
        assert_eq!(e.ende, am("2026-02-28"));
        assert!(unklar(&e).iter().any(|h| h.text.contains("28.02.2026") && h.text.contains("31.03.2026")
            && h.text.contains("sagt der Entscheid nicht")));
    }

    #[test]
    fn test_offene_sperrfrist_vor_dem_endtermin() {
        // Wie test_krankheit_spaet..., aber Schwangerschaft ab 20.3. ohne Ende: liegt in der Frist 1.2.–31.3.
        // → Ende offen. Vorwärts (bis 10.3.) wäre es 31.3.2026
        let e = frist(Arbeit {
            schwangerschaft: Some(zeitraum("2026-03-20", None)),
            ..neu("2020-01-01", "2026-01-10")
        });
        assert_eq!(e.ende, None);
        assert!(unklar(&e).iter().any(|h| h.text.contains("31.03.2026")));
    }

    #[test]
    fn test_arbeitnehmer_keine_sperrfrist() {
        // Wie test_krankheit_unterbricht, aber der Arbeitnehmer kündigt: 336c gilt nicht → 30.6.2026
        let e = frist(Arbeit {
            partei: "arbeitnehmer".into(),
            krankheit: vec![zeitraum("2026-06-01", Some("2026-06-10"))],
            ..neu("2023-01-01", "2026-04-30")
        });
        assert_eq!(e.ende, am("2026-06-30"));
    }

    #[test]
    fn test_schwangerschaft_offen() {
        // Schwangerschaft ab 1.5.2026, Niederkunft offen; Zugang 30.4.2026 → Frist steht ab 1.5. still, Ende offen
        let e = frist(Arbeit {
            schwangerschaft: Some(zeitraum("2026-05-01", None)),
            ..neu("2023-01-01", "2026-04-30")
        });
        assert_eq!(e.ende, None);
    }

    #[test]
    fn test_fehler() {
        assert!(matches!(
            rechner::arbeit(&Arbeit { probezeit_monate: 4, ..neu("2026-01-01", "2026-05-15") }),
            Err(Fehler::Eingabe(_))
        ));
        assert!(matches!(rechner::arbeit(&neu("2026-01-01", "2025-12-15")), Err(Fehler::Eingabe(_))));
    }
}

mod verjaehrung {
    use super::*;

    fn frist(a: Verjaehrung) -> rechner::Ergebnis {
        rechner::verjaehrung(&a).unwrap()
    }

    fn vertrag(typ: &str, faelligkeit: &str) -> Verjaehrung {
        Verjaehrung { faelligkeit: Some(d(faelligkeit)), ..Verjaehrung::neu(typ) }
    }

    fn delikt(typ: &str, kenntnis: &str, verhalten: &str) -> Verjaehrung {
        Verjaehrung { kenntnis: Some(d(kenntnis)), verhalten: Some(d(verhalten)), ..Verjaehrung::neu(typ) }
    }

    #[test]
    fn test_zehn_jahre_sonntag() {
        // Fälligkeit 15.6.2026 + 10 Jahre = 15.6.2036 (So) → Mo 16.6.2036 (OR 132 Abs. 2, OR 78)
        let e = frist(Verjaehrung { kanton: "LU".into(), ..vertrag("vertrag_10", "2026-06-15") });
        assert_eq!(e.ende, am("2036-06-16"));
    }

    #[test]
    fn test_fuenf_jahre_bundesfeiertag() {
        // Mietzins fällig 1.8.2021 + 5 Jahre = 1.8.2026 (Sa, Bundesfeiertag) → So 2.8. → Mo 3.8.2026
        let e = frist(Verjaehrung { or128_ziffer: 1, ..vertrag("vertrag_5", "2021-08-01") });
        assert_eq!(e.ende, am("2026-08-03"));
    }

    #[test]
    fn test_fuenf_jahre_29_februar() {
        // Fällig 29.2.2024 + 5 Jahre: 29.2.2029 fehlt → 28.2.2029 (Mi)
        assert_eq!(frist(vertrag("vertrag_5", "2024-02-29")).ende, am("2029-02-28"));
    }

    #[test]
    fn test_weihnachten_luzern() {
        // Fällig 25.12.2016 + 10 Jahre = Fr 25.12.2026 (Weihnachten LU) → Sa 26.12. (Stefanstag) → So 27.12. → Mo 28.12.2026
        assert_eq!(
            frist(Verjaehrung { kanton: "LU".into(), ..vertrag("vertrag_10", "2016-12-25") }).ende,
            am("2026-12-28")
        );
        // ohne Kanton: 25.12.2026 ist ein Freitag und kein Bundesfeiertag → 25.12.2026
        assert_eq!(frist(vertrag("vertrag_10", "2016-12-25")).ende, am("2026-12-25"));
    }

    #[test]
    fn test_delikt_relativ_zuerst() {
        // Kenntnis 10.3.2026 + 3 Jahre = 10.3.2029 (Sa) → So → Mo 12.3.2029;
        // absolut 1.2.2025 + 10 Jahre = 1.2.2035 (Do); die frühere: 12.3.2029
        let e = frist(delikt("delikt", "2026-03-10", "2025-02-01"));
        assert_eq!(e.ende, am("2029-03-12"));
    }

    #[test]
    fn test_delikt_absolut_zuerst() {
        // Verhalten 15.1.2021 + 10 Jahre = 15.1.2031 (Mi); Kenntnis 1.6.2030 + 3 = 1.6.2033 → absolut zuerst: 15.1.2031
        let e = frist(delikt("delikt", "2030-06-01", "2021-01-15"));
        assert_eq!(e.ende, am("2031-01-15"));
    }

    #[test]
    fn test_personenschaden_zwanzig_jahre() {
        // Wie oben, Körperverletzung: absolut 20 Jahre = 15.1.2041; relativ 1.6.2033 (Mi) zuerst → 1.6.2033
        let e = frist(delikt("delikt_person", "2030-06-01", "2021-01-15"));
        assert_eq!(e.ende, am("2033-06-01"));
    }

    #[test]
    fn test_altrecht_hinweis() {
        let e = frist(delikt("delikt", "2019-06-01", "2019-05-01"));
        assert!(unklar(&e).iter().any(|h| h.text.contains("1.1.2020")));
    }

    #[test]
    fn test_fehler() {
        assert!(matches!(rechner::verjaehrung(&Verjaehrung::neu("vertrag_10")), Err(Fehler::Eingabe(_))));
        assert!(matches!(
            rechner::verjaehrung(&Verjaehrung { kenntnis: Some(d("2026-01-01")), ..Verjaehrung::neu("delikt") }),
            Err(Fehler::Eingabe(_))
        ));
    }
}

mod gericht {
    use super::*;

    fn neu(zustellung: &str, anzahl: i64) -> Gericht {
        Gericht::neu(d(zustellung), anzahl)
    }

    fn lu(zustellung: &str, anzahl: i64) -> Gericht {
        Gericht { kanton: "LU".into(), ..neu(zustellung, anzahl) }
    }

    fn frist(a: Gericht) -> rechner::Ergebnis {
        rechner::gericht(&a).unwrap()
    }

    #[test]
    fn test_ohne_stillstand() {
        // Zustellung Mo 2.3.2026; 3.3. = Tag 1 (ZPO 142 Abs. 1); Tag 10 = Do 12.3.2026
        assert_eq!(frist(lu("2026-03-02", 10)).ende, am("2026-03-12"));
    }

    #[test]
    fn test_osterstillstand() {
        // Zustellung Do 26.3.2026; 27.3. = 1, 28.3. = 2; Stillstand 29.3.–12.4. (Ostern 5.4. ± 7, ZPO 145 Abs. 1 lit. a);
        // 13.4. = 3 ... 20.4. = 10 → Mo 20.4.2026
        assert_eq!(frist(lu("2026-03-26", 10)).ende, am("2026-04-20"));
    }

    #[test]
    fn test_summarisch_kein_stillstand() {
        // Wie oben, summarisches Verfahren (ZPO 145 Abs. 2 lit. b): 26.3. + 10 = So 5.4. → Mo 6.4. Ostermontag ist in LU
        // für ZPO-Fristen anerkannter Feiertag (JusG § 76, SRL 260) → Di 7.4.2026; ohne Kanton → Mo 6.4.2026
        assert_eq!(
            frist(Gericht { verfahren: "summarisch".into(), ..lu("2026-03-26", 10) }).ende,
            am("2026-04-07")
        );
        assert_eq!(
            frist(Gericht { verfahren: "summarisch".into(), ..neu("2026-03-26", 10) }).ende,
            am("2026-04-06")
        );
    }

    #[test]
    fn test_gewoehnliche_post_samstag_und_sommer() {
        // Gewöhnliche Post Sa 4.7.2026 → gilt Mo 6.7. als erfolgt (ZPO 142 Abs. 1bis); 7.7. = 1 ... 14.7. = 8;
        // Stillstand 15.7.–15.8.; 16.8. = 9, 17.8. = 10 → Mo 17.8.2026
        let e = frist(Gericht { zustellart: "gewoehnlich".into(), ..lu("2026-07-04", 10) });
        assert_eq!(e.ende, am("2026-08-17"));
    }

    #[test]
    fn test_zustellung_im_stillstand() {
        // Zustellung 22.12.2026 im Stillstand 18.12.–2.1.2027 → Fristenlauf ab 3.1.2027 (ZPO 146 Abs. 1) = Tag 1;
        // Tag 30 = 1.2.2027 (Mo)
        assert_eq!(frist(lu("2026-12-22", 30)).ende, am("2027-02-01"));
    }

    #[test]
    fn test_zustellfiktion() {
        // Erfolgloser Zustellversuch Di 1.9.2026 → 7. Tag = Di 8.9. (ZPO 138 Abs. 3 lit. a); + 10 = Fr 18.9.2026
        assert_eq!(
            frist(Gericht { zustellart: "fiktion".into(), ..neu("2026-09-01", 10) }).ende,
            am("2026-09-18")
        );
    }

    #[test]
    fn test_monat_sonntag() {
        // Zustellung 15.1.2026, 1 Monat ab dem Tag der Mitteilung (ZPO 142 Abs. 2; BGE 150 III 367 E. 5.6)
        // → 15.2.2026 (So) → Mo 16.2.2026. Lesart ist geklärt: kein «unklar» mehr zu ZPO 142 Abs. 2.
        let e = frist(Gericht { einheit: "monate".into(), ..neu("2026-01-15", 1) });
        assert_eq!(e.ende, am("2026-02-16"));
        assert!(unklar(&e).is_empty(), "{:?}", unklar(&e));
        assert!(e.schritte.iter().any(|s| s.grundlage.contains("BGE 150 III 367")));
    }

    #[test]
    fn test_monat_mit_stillstand() {
        // Zustellung 10.3.2026, 1 Monat → 10.4.; darin Stillstand 29.3.–12.4. = 15 Tage angehängt → 25.4. (Sa)
        // → So 26.4. → Mo 27.4.2026 (Methode als «unklar» markiert)
        let e = frist(Gericht { einheit: "monate".into(), ..neu("2026-03-10", 1) });
        assert_eq!(e.ende, am("2026-04-27"));
        assert!(unklar(&e).iter().any(|h| h.text.contains("Stillstandstage")));
    }

    #[test]
    fn test_luzerner_feiertag_am_ende() {
        // Zustellung Mo 30.11.2026, 8 Tage, summarisch → Di 8.12.2026 (Mariä Empfängnis, LU) → Mi 9.12.2026
        assert_eq!(
            frist(Gericht { verfahren: "summarisch".into(), ..lu("2026-11-30", 8) }).ende,
            am("2026-12-09")
        );
        assert_eq!(
            frist(Gericht { verfahren: "summarisch".into(), ..neu("2026-11-30", 8) }).ende,
            am("2026-12-08")
        );
    }

    #[test]
    fn test_gewoehnliche_post_auffahrt() {
        // Gewöhnliche Post an Auffahrt Do 14.5.2026 (LU, JusG § 76) → Fr 15.5.; summarisch + 10 = Mo 25.5.2026 =
        // Pfingstmontag, für ZPO-Fristen in LU anerkannter Feiertag (JusG § 76) → Di 26.5.2026
        let e = frist(Gericht {
            zustellart: "gewoehnlich".into(),
            verfahren: "summarisch".into(),
            ..lu("2026-05-14", 10)
        });
        assert_eq!(e.ende, am("2026-05-26"));
    }
}

mod betreibung {
    use super::*;

    fn neu(zustellung: &str) -> Betreibung {
        Betreibung::neu(d(zustellung))
    }

    fn vorlage(zustellung: &str, vorlage: &str) -> Betreibung {
        Betreibung { vorlage: vorlage.into(), ..neu(zustellung) }
    }

    fn frist(a: Betreibung) -> rechner::Ergebnis {
        rechner::betreibung(&a).unwrap()
    }

    #[test]
    fn test_rechtsvorschlag_normal() {
        // Zahlungsbefehl zugestellt Mo 2.3.2026; 10 Tage (SchKG 74 Abs. 1) → Do 12.3.2026
        assert_eq!(
            frist(Betreibung { kanton: "LU".into(), ..vorlage("2026-03-02", "rechtsvorschlag") }).ende,
            am("2026-03-12")
        );
    }

    #[test]
    fn test_ende_in_julifereien() {
        // Zustellung Di 7.7.2026 + 10 = Fr 17.7. in den Betreibungsferien 15.–31.7. → bis zum 3. Tag danach,
        // Sa/So/Feiertage nicht gezählt (SchKG 63): 1.8. Sa (Bundesfeiertag), 2.8. So, 3.8. = 1, 4.8. = 2, 5.8. = 3 → 5.8.2026
        assert_eq!(frist(vorlage("2026-07-07", "rechtsvorschlag")).ende, am("2026-08-05"));
    }

    #[test]
    fn test_zustellung_in_ferien_nicht_berechnet() {
        // Zahlungsbefehl am 20.7.2026 (Betreibungsferien, SchKG 56 Ziff. 2) → kein Fristende, Hinweis «unklar»
        let e = frist(vorlage("2026-07-20", "rechtsvorschlag"));
        assert_eq!(e.ende, None);
        assert!(!unklar(&e).is_empty());
    }

    #[test]
    fn test_beschwerde_kenntnis_in_ferien() {
        // Beschwerde (SchKG 17 Abs. 2): Kenntnis 20.7.2026 + 10 = 30.7. in Ferien → 3.8., 4.8., 5.8. → 5.8.2026
        assert_eq!(frist(vorlage("2026-07-20", "beschwerde")).ende, am("2026-08-05"));
    }

    #[test]
    fn test_weihnachten_jahreswechsel() {
        // 20 Tage ab 1.12.2026 → 21.12. in den Ferien 18.12.–1.1.2027 → 2.1. Sa, 3.1. So, 4.1. = 1, 5.1. = 2, 6.1. = 3
        // → 6.1.2027
        assert_eq!(frist(Betreibung { anzahl: 20, ..neu("2026-12-01") }).ende, am("2027-01-06"));
    }

    #[test]
    fn test_sonntag_ausserhalb_ferien() {
        // Zustellung Do 5.3.2026 + 10 = So 15.3. → Mo 16.3.2026 (ZPO 142 Abs. 3 i. V. m. SchKG 31)
        assert_eq!(frist(vorlage("2026-03-05", "rechtsvorschlag")).ende, am("2026-03-16"));
    }

    #[test]
    fn test_wechselbetreibung() {
        // Wechselbetreibung: keine Betreibungsferien (SchKG 56 Ziff. 2); Rechtsvorschlag innert fünf Tagen (SchKG 179 Abs. 1)
        // → 7.7.2026 + 5 = So 12.7. → Mo 13.7.2026 (ZPO 142 Abs. 3 i. V. m. SchKG 31)
        let e = frist(Betreibung { wechsel: true, ..vorlage("2026-07-07", "rechtsvorschlag") });
        assert_eq!(e.ende, am("2026-07-13"));
        assert!(e.schritte.iter().any(|s| s.grundlage.contains("SchKG 179 Abs. 1")));
    }

    #[test]
    fn test_osterferien_2025() {
        // Ostern 20.4.2025 → Ferien 13.4.–27.4.; Zustellung 8.4. + 10 = 18.4. (Karfreitag, in den Ferien)
        // → Mo 28.4. = 1, 29.4. = 2, 30.4. = 3 → 30.4.2025
        assert_eq!(
            frist(Betreibung { kanton: "LU".into(), ..vorlage("2025-04-08", "rechtsvorschlag") }).ende,
            am("2025-04-30")
        );
    }
}

/// ZPO 311, 314, 321; gerechnet nach ZPO 142–146. Ostern 2026 = 5.4. → Stillstand 29.3.–12.4.
mod rechtsmittel {
    use super::*;

    fn neu(zustellung: &str, fall: &str, kanton: &str) -> Rechtsmittel {
        Rechtsmittel { fall: fall.into(), kanton: kanton.into(), ..Rechtsmittel::neu(d(zustellung)) }
    }

    fn frist(a: Rechtsmittel) -> rechner::Ergebnis {
        rechner::rechtsmittel(&a).unwrap()
    }

    #[test]
    fn test_berufung_osterstillstand() {
        // Zustellung Mo 2.3.2026, 30 Tage (ZPO 311 Abs. 1), Stillstand (ZPO 145 Abs. 1 lit. a):
        // 3.3. = Tag 1 … 28.3. = Tag 26; 29.3.–12.4. zählt nicht; 13.4. = 27, 14.4. = 28, 15.4. = 29, 16.4. = 30 → Do 16.4.2026
        let e = frist(neu("2026-03-02", "berufung", "LU"));
        assert_eq!(e.ende, am("2026-04-16"));
        assert_eq!(e.schritte[0].grundlage, "ZPO 311 Abs. 1");
    }

    #[test]
    fn test_berufung_summarisch_ostermontag() {
        // Summarisch: 10 Tage (ZPO 314 Abs. 1), kein Stillstand (ZPO 145 Abs. 2 lit. b).
        // Zustellung Do 26.3.2026: 27.3. = 1 … 5.4. = 10 (So) → Mo 6.4. = Ostermontag:
        // LU (JusG § 76) und ZH (GOG § 122) Feiertag → Di 7.4.2026; ohne Kanton → Mo 6.4.2026
        assert_eq!(frist(neu("2026-03-26", "berufung_summarisch", "LU")).ende, am("2026-04-07"));
        assert_eq!(frist(neu("2026-03-26", "berufung_summarisch", "ZH")).ende, am("2026-04-07"));
        assert_eq!(frist(neu("2026-03-26", "berufung_summarisch", "")).ende, am("2026-04-06"));
    }

    #[test]
    fn test_berufung_familie_ohne_sommerstillstand() {
        // ZPO 314 Abs. 2: 30 Tage, summarisches Verfahren → kein Stillstand. Zustellung Fr 10.7.2026:
        // 11.7. = 1 … 9.8. = 30 (So) → Mo 10.8.2026 (mit Stillstand wäre es viel später)
        assert_eq!(frist(neu("2026-07-10", "berufung_familie", "LU")).ende, am("2026-08-10"));
    }

    #[test]
    fn test_beschwerde_sommerstillstand() {
        // ZPO 321 Abs. 1: 30 Tage, Stillstand 15.7.–15.8. (ZPO 145 Abs. 1 lit. b). Zustellung Di 30.6.2026:
        // 1.7. = 1 … 14.7. = 14; 16.8. = 15 … 31.8. = 30 → Mo 31.8.2026
        assert_eq!(frist(neu("2026-06-30", "beschwerde", "LU")).ende, am("2026-08-31"));
    }

    #[test]
    fn test_beschwerde_summarisch_ohne_weihnachtsstillstand() {
        // ZPO 321 Abs. 2: 10 Tage, summarisch → kein Stillstand. Zustellung Mo 14.12.2026: 15.12. = 1 … 24.12. = 10 (Do)
        // → 24.12.2026 (in LU kein Feiertag)
        assert_eq!(frist(neu("2026-12-14", "beschwerde_summarisch", "LU")).ende, am("2026-12-24"));
    }

    #[test]
    fn test_beschwerde_prozessleitend_mit_stillstand() {
        // ZPO 321 Abs. 2: 10 Tage; ordentliches Verfahren → Stillstand 18.12.–2.1. (ZPO 145 Abs. 1 lit. c).
        // Zustellung Mo 14.12.2026: 15.12. = 1, 16.12. = 2, 17.12. = 3; 3.1.2027 = 4 … 9.1. = 10 (Sa) → So 10.1. → Mo 11.1.2027
        assert_eq!(frist(neu("2026-12-14", "beschwerde_prozessleitend", "LU")).ende, am("2027-01-11"));
    }

    #[test]
    fn test_zustellfiktion() {
        // Erfolgloser Zustellversuch Di 1.9.2026 → gilt am 7. Tag Di 8.9. als zugestellt (ZPO 138 Abs. 3 lit. a);
        // summarisch 10 Tage → Fr 18.9.2026
        let e = frist(Rechtsmittel { zustellart: "fiktion".into(), ..neu("2026-09-01", "berufung_summarisch", "LU") });
        assert_eq!(e.ende, am("2026-09-18"));
    }

    #[test]
    fn test_hinweis_begruendung_und_fehler() {
        let e = frist(neu("2026-03-02", "beschwerde", ""));
        assert!(e.hinweise.iter().any(|h| h.grundlage == "ZPO 239 Abs. 2"));
        assert!(matches!(rechner::rechtsmittel(&neu("2026-03-02", "revision", "")), Err(Fehler::Eingabe(_))));
    }
}

/// SchKG 74 Abs. 1 (10 Tage) bzw. 179 Abs. 1 (Wechselbetreibung, 5 Tage); Berechnung SchKG 31, 56, 63.
mod rechtsvorschlag {
    use super::*;

    fn neu(zustellung: &str, kanton: &str) -> Rechtsvorschlag {
        Rechtsvorschlag { kanton: kanton.into(), ..Rechtsvorschlag::neu(d(zustellung)) }
    }

    fn frist(a: Rechtsvorschlag) -> rechner::Ergebnis {
        rechner::rechtsvorschlag(&a).unwrap()
    }

    #[test]
    fn test_normal() {
        // Zahlungsbefehl Di 1.12.2026: 2.12. = 1 … 11.12. = 10 (Fr), keine Ferien (beginnen 18.12.) → 11.12.2026
        let e = frist(neu("2026-12-01", "LU"));
        assert_eq!(e.ende, am("2026-12-11"));
        assert_eq!(e.schritte[0].grundlage, "SchKG 74 Abs. 1");
    }

    #[test]
    fn test_samstag() {
        // Mi 25.11.2026 + 10 = Sa 5.12. → Samstag (ZPO 142 Abs. 3 i. V. m. SchKG 31) → So 6.12. → Mo 7.12.2026
        assert_eq!(frist(neu("2026-11-25", "LU")).ende, am("2026-12-07"));
    }

    #[test]
    fn test_ende_in_weihnachtsferien() {
        // Mo 14.12.2026 + 10 = Do 24.12. in den Betreibungsferien 18.12.–1.1.2027 (SchKG 56 Ziff. 2)
        // → dritter Tag nach Ende, Sa/So/Feiertage nicht gezählt (SchKG 63): 2.1. Sa, 3.1. So, 4.1. = 1, 5.1. = 2,
        // 6.1. = 3 → Mi 6.1.2027 (Dreikönige in LU kein Ruhetag)
        assert_eq!(frist(neu("2026-12-14", "LU")).ende, am("2027-01-06"));
        // Tessin: Epifania ist giorno festivo ufficiale (RL 843.200 Art. 1) → 4.1., 5.1., 7.1. → Do 7.1.2027
        assert_eq!(frist(neu("2026-12-14", "TI")).ende, am("2027-01-07"));
    }

    #[test]
    fn test_wechselbetreibung() {
        // SchKG 179 Abs. 1: fünf Tage, keine Betreibungsferien. Di 7.7.2026 + 5 = So 12.7. → Mo 13.7.2026
        let e = frist(Rechtsvorschlag { wechsel: true, ..neu("2026-07-07", "LU") });
        assert_eq!(e.ende, am("2026-07-13"));
        assert!(e.titel.contains("179"), "{}", e.titel);
    }

    #[test]
    fn test_zustellung_in_ferien() {
        // Zahlungsbefehl am Mo 20.7.2026 (Betreibungsferien 15.–31.7.) → kein Ende, Hinweis «unklar»
        let e = frist(neu("2026-07-20", ""));
        assert_eq!(e.ende, None);
        assert!(!unklar(&e).is_empty());
    }

    #[test]
    fn test_samstag_vor_osterferien_2027() {
        // Ostern 28.3.2027 → Betreibungsferien 21.3.–4.4.2027 (Ostermontag 29.3. liegt darin). Mi 10.3.2027 + 10 =
        // Sa 20.3. (vor den Ferien) → So 21.3. → Mo 22.3. liegt in den Ferien → SchKG 63 (als «unklar» markiert):
        // Ende der Ferien So 4.4.; Mo 5.4. = 1, Di 6.4. = 2, Mi 7.4. = 3 → Mi 7.4.2027
        let e = frist(neu("2027-03-10", "LU"));
        assert_eq!(e.ende, am("2027-04-07"));
        assert!(!unklar(&e).is_empty());
    }

    #[test]
    fn test_pfingstmontag() {
        // Fr 15.5.2026 + 10 = Mo 25.5.2026 = Pfingstmontag: LU für ZPO/SchKG-Fristen Feiertag (JusG § 76 über SchKG 31)
        // → Di 26.5.2026; ohne Kanton → Mo 25.5.2026
        assert_eq!(frist(neu("2026-05-15", "LU")).ende, am("2026-05-26"));
        assert_eq!(frist(neu("2026-05-15", "")).ende, am("2026-05-25"));
    }
}

/// OR 201: «sofort» ohne Datum; Abs. 4 (in ein unbewegliches Werk integrierte Sache): 60 Tage.
mod maengelruege {
    use super::*;

    fn neu(ablieferung: &str) -> Maengelruege {
        Maengelruege::neu(d(ablieferung))
    }

    fn frist(a: Maengelruege) -> rechner::Ergebnis {
        rechner::maengelruege(&a).unwrap()
    }

    #[test]
    fn test_sofort_kein_datum() {
        // Erkennbarer Mangel: Prüfung «sobald tunlich», Anzeige «sofort» (OR 201 Abs. 1) → kein Datum
        let e = frist(neu("2026-03-02"));
        assert_eq!(e.ende, None);
        assert!(e.ende_label.contains("Sofort"), "{}", e.ende_label);
        assert!(e.hinweise.iter().any(|h| h.grundlage.starts_with("OR 201 Abs. 1")));
    }

    #[test]
    fn test_verdeckt_sofort_nach_entdeckung() {
        // Verdeckter Mangel, entdeckt Fr 15.5.2026: Anzeige sofort nach Entdeckung (OR 201 Abs. 3) → kein Datum
        let e = frist(Maengelruege { entdeckung: Some(d("2026-05-15")), verdeckt: true, ..neu("2026-03-02") });
        assert_eq!(e.ende, None);
        assert!(e.ende_label.contains("15.05.2026"), "{}", e.ende_label);
        assert!(e.schritte.iter().any(|s| s.grundlage == "OR 201 Abs. 3"));
    }

    #[test]
    fn test_integriert_verdeckt_60_tage() {
        // OR 201 Abs. 4 Satz 2: 60 Tage nach Entdeckung Mo 1.6.2026: 2.6.–30.6. = 29 Tage, 1.7.–31.7. = 31 → 60. Tag
        // Fr 31.7.2026 (Werktag)
        let e = frist(Maengelruege {
            entdeckung: Some(d("2026-06-01")),
            verdeckt: true,
            integriert: true,
            kanton: "LU".into(),
            ..neu("2026-03-02")
        });
        assert_eq!(e.ende, am("2026-07-31"));
    }

    #[test]
    fn test_integriert_bundesfeiertag() {
        // Entdeckung Di 2.6.2026 + 60 = Sa 1.8.2026 (Bundesfeiertag, Samstag) → So 2.8. → Mo 3.8.2026 (OR 78 Abs. 1);
        // Verschiebung als «unklar» markiert
        let e = frist(Maengelruege {
            entdeckung: Some(d("2026-06-02")),
            verdeckt: true,
            integriert: true,
            ..neu("2026-03-02")
        });
        assert_eq!(e.ende, am("2026-08-03"));
        assert!(unklar(&e).iter().any(|h| h.text.contains("Verschiebung")));
    }

    #[test]
    fn test_integriert_erkennbar_fristbeginn_unklar() {
        // Erkennbarer Mangel, festgestellt Fr 16.10.2026: 17.10.–31.10. = 15, November 30 → 45, 1.12.–15.12. = 15 → 60
        // → Di 15.12.2026. Ab Ablieferung Do 1.10.: 2.10.–31.10. = 30, November 30 → Mo 30.11.2026 (im Hinweis)
        let e = frist(Maengelruege {
            entdeckung: Some(d("2026-10-16")),
            integriert: true,
            kanton: "LU".into(),
            ..neu("2026-10-01")
        });
        assert_eq!(e.ende, am("2026-12-15"));
        assert!(unklar(&e).iter().any(|h| h.text.contains("30.11.2026")));
    }

    #[test]
    fn test_integriert_mariae_empfaengnis_luzern() {
        // Entdeckung Fr 9.10.2026 + 60: 10.10.–31.10. = 22, November 30 → 52, 1.12.–8.12. = 8 → Di 8.12.2026
        // LU: Mariä Empfängnis (SRL 855 § 1a Abs. 1 lit. b) → Mi 9.12.2026; ohne Kanton 8.12.2026
        let basis = Maengelruege {
            entdeckung: Some(d("2026-10-09")),
            verdeckt: true,
            integriert: true,
            ..neu("2026-10-01")
        };
        assert_eq!(frist(Maengelruege { kanton: "LU".into(), ..basis.clone() }).ende, am("2026-12-09"));
        assert_eq!(frist(basis).ende, am("2026-12-08"));
    }

    #[test]
    fn test_fehler() {
        // Entdeckung fehlt
        assert!(matches!(
            rechner::maengelruege(&Maengelruege { verdeckt: true, ..neu("2026-03-02") }),
            Err(Fehler::Eingabe(_))
        ));
        // vor Ablieferung
        assert!(matches!(
            rechner::maengelruege(&Maengelruege { entdeckung: Some(d("2026-03-01")), ..neu("2026-03-02") }),
            Err(Fehler::Eingabe(_))
        ));
    }
}

/// OR 210; Berechnung über OR 132 Abs. 1, 2 i. V. m. OR 77, 78 (wie Verjährung).
mod gewaehrleistung {
    use super::*;

    fn neu(ablieferung: &str) -> Gewaehrleistung {
        Gewaehrleistung { ablieferung: Some(d(ablieferung)), ..Gewaehrleistung::neu() }
    }

    fn frist(a: Gewaehrleistung) -> rechner::Ergebnis {
        rechner::gewaehrleistung(&a).unwrap()
    }

    #[test]
    fn test_zwei_jahre() {
        // Ablieferung Mo 2.3.2026 + 2 Jahre (OR 210 Abs. 1) = Do 2.3.2028
        assert_eq!(frist(neu("2026-03-02")).ende, am("2028-03-02"));
    }

    #[test]
    fn test_29_februar_samstag() {
        // 29.2.2024 + 2 Jahre: 29.2.2026 fehlt → Sa 28.2.2026 (OR 77 Abs. 1 Ziff. 3) → Samstag → So 1.3. → Mo 2.3.2026
        let e = frist(neu("2024-02-29"));
        assert_eq!(e.ende, am("2026-03-02"));
        assert!(!unklar(&e).is_empty());
    }

    #[test]
    fn test_integriert_fuenf_jahre() {
        // OR 210 Abs. 2: Ablieferung 5.5.2026 + 5 Jahre = Mo 5.5.2031
        assert_eq!(frist(Gewaehrleistung { typ: "integriert".into(), ..neu("2026-05-05") }).ende, am("2031-05-05"));
    }

    #[test]
    fn test_laengere_haftung() {
        // Verkäufer haftet 36 Monate (OR 210 Abs. 1 a. E.): 1.6.2025 + 36 Monate = Do 1.6.2028
        assert_eq!(
            frist(Gewaehrleistung { vereinbart_monate: Some(36), ..neu("2025-06-01") }).ende,
            am("2028-06-01")
        );
    }

    #[test]
    fn test_verkuerzung_konsument() {
        // Konsumentenkauf, gebrauchte Sache, 12 Monate: nicht unter einem Jahr → gültig: 1.6.2026 + 12 = Di 1.6.2027
        let basis = Gewaehrleistung { vereinbart_monate: Some(12), ..neu("2026-06-01") };
        assert_eq!(
            frist(Gewaehrleistung { gebraucht: true, konsument: true, ..basis.clone() }).ende,
            am("2027-06-01")
        );
        // Neue Sache, 12 Monate < zwei Jahre → ungültig (OR 210 Abs. 4 lit. a–c) → 24 Monate: Do 1.6.2028
        let e = frist(Gewaehrleistung { konsument: true, ..basis.clone() });
        assert_eq!(e.ende, am("2028-06-01"));
        assert!(e.schritte.iter().any(|s| s.grundlage == "OR 210 Abs. 4 lit. a–c"));
        // Kein Konsumentenkauf: Verkürzung auf 12 Monate nicht nach Abs. 4 ungültig → 1.6.2027
        assert_eq!(frist(basis).ende, am("2027-06-01"));
    }

    #[test]
    fn test_kulturgut() {
        // OR 210 Abs. 3: 1 Jahr ab Entdeckung Di 1.12.2026 = Mi 1.12.2027; 30 Jahre ab Vertrag 1.3.2026 = Mi 1.3.2056
        // → das frühere: 1.12.2027
        let e = frist(Gewaehrleistung {
            typ: "kulturgut".into(),
            entdeckung: Some(d("2026-12-01")),
            vertragsabschluss: Some(d("2026-03-01")),
            ..Gewaehrleistung::neu()
        });
        assert_eq!(e.ende, am("2027-12-01"));
    }

    #[test]
    fn test_weihnachten_luzern() {
        // 25.12.2024 + 2 Jahre = Fr 25.12.2026: LU Weihnachten → Sa 26.12. (Stefanstag/Samstag) → So → Mo 28.12.2026;
        // ohne Kanton: Freitag, kein Bundesfeiertag → 25.12.2026
        assert_eq!(frist(Gewaehrleistung { kanton: "LU".into(), ..neu("2024-12-25") }).ende, am("2026-12-28"));
        assert_eq!(frist(neu("2024-12-25")).ende, am("2026-12-25"));
    }

    #[test]
    fn test_fehler() {
        assert!(matches!(rechner::gewaehrleistung(&Gewaehrleistung::neu()), Err(Fehler::Eingabe(_))));
        assert!(matches!(
            rechner::gewaehrleistung(&Gewaehrleistung {
                typ: "kulturgut".into(),
                entdeckung: Some(d("2026-01-01")),
                ..Gewaehrleistung::neu()
            }),
            Err(Fehler::Eingabe(_))
        ));
    }
}

mod export {
    use super::*;

    #[test]
    fn test_text_enthaelt_jeden_schritt_mit_grundlage() {
        let e = rechner::rechtsmittel(&Rechtsmittel {
            fall: "berufung".into(),
            kanton: "LU".into(),
            ..Rechtsmittel::neu(d("2026-03-02"))
        })
        .unwrap();
        let t = e.als_text(&[("ZPO (SR 272)", "1. Juli 2026")], "Luzern");
        assert!(t.contains("Letzter Tag der Frist: Do 16.04.2026"), "{t}");
        for (i, s) in (1..).zip(&e.schritte) {
            assert!(t.contains(&format!("{i}.")), "{t}");
            assert!(t.contains(&s.text), "{t}");
            assert!(t.contains(&format!("Grundlage: {}", s.grundlage)), "{t}");
        }
        assert!(t.contains("ZPO (SR 272) 1. Juli 2026"), "{t}");
        assert!(t.contains("Keine Rechtsberatung"), "{t}");
    }

    #[test]
    fn test_text_ohne_datum() {
        let t = rechner::maengelruege(&Maengelruege::neu(d("2026-03-02"))).unwrap().als_text(&[], "");
        assert!(t.contains("Sofort nach der Prüfung: kein festes Datum: –"), "{t}");
    }
}
