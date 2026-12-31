//! Feste Fälle aus dem Gesetzestext: Wochenende, kantonale Feiertage, Gerichtsferien, Betreibungsferien.
//!
//! Jeder Fall nennt im Testnamen bzw. Kommentar die Bestimmung, aus der das Ergebnis folgt; die Rechnung ist von Hand
//! gemacht (Wochentage im Kalender nachgeschlagen). Wortlaut und Stand: docs/RECHTSGRUNDLAGEN.md (ZPO Stand 1.7.2026,
//! SchKG 1.1.2026, BGG 1.4.2026, StPO 1.4.2025; alle fedlex). Kantonale Listen: LU JusG § 76 (SRL 260), ZH GOG § 122,
//! TI RL 843.200 Art. 1.
//!
//! Rechtsprechung: Nur BGE 150 III 367 und BGE 138 III 610 im Volltext gelesen (relevancy.bger.ch, 2.12.2026), Klasse
//! ZPOMonatsfristenBGE. Eigene Fristarten BGG und StPO (seit 2.12.2026): tests/bgg_stpo.rs. Alle übrigen Fälle stützen sich nur auf den Wortlaut.
//!
//! BGG und StPO: Die Fälle unten (Klassen BGG, StPO) entstanden, bevor es eigene Fristarten gab, und rechnen deshalb über
//! `rechner::gericht` (bleiben als Gegenprobe; die eigenen Fristarten prüft tests/bgg_stpo.rs):
//! - BGG 44–46 entspricht ZPO 142 Abs. 1, 3 und 145 Abs. 1 (gleiche drei Stillstandszeiten) → verfahren="ordentlich";
//!   ohne Stillstand (BGG 46 Abs. 2) → verfahren="summarisch" (nur als Rechenweg; die Schrittbegründung nennt dann ZPO).
//! - StPO 89 Abs. 2 («keine Gerichtsferien») und StPO 90 → verfahren="summarisch".
//! - Kanton: nach BGG 45 Abs. 2 und StPO 90 Abs. 2 der Wohnsitz-/Sitzkanton der Partei bzw. Vertretung, nicht der
//!   Gerichtsort. LU JusG § 76 nennt ausdrücklich ZPO 142 Abs. 3 und StPO 90 Abs. 2.
//!
//! Ostern: 2026 = 5.4., 2027 = 28.3. Gerichtsferien Ostern 2027 (ZPO 145 / BGG 46 lit. a): 21.3.–4.4.2027.
//! Betreibungsferien Ostern 2026 (SchKG 56 Ziff. 2): 29.3.–12.4.2026.

mod common;

use common::{am, d};
use fristen_rechner::rechner::{self, Betreibung, Ergebnis, Gericht, Rechtsmittel, Rechtsvorschlag};

fn neu(zustellung: &str, anzahl: i64) -> Gericht {
    Gericht::neu(d(zustellung), anzahl)
}

fn gericht(a: Gericht) -> Ergebnis {
    rechner::gericht(&a).unwrap()
}

fn summarisch(zustellung: &str, anzahl: i64) -> Gericht {
    Gericht { verfahren: "summarisch".into(), ..neu(zustellung, anzahl) }
}

fn mit_kanton(a: Gericht, kanton: &str) -> Gericht {
    Gericht { kanton: kanton.into(), ..a }
}

/// ZPO 142 Abs. 1, 1bis, 3 und ZPO 138 Abs. 3 lit. a.
mod zpo_wochenende_und_feiertage {
    use super::*;

    #[test]
    fn test_zpo_142_abs_3_samstag() {
        // ZPO 142 Abs. 1: Zustellung Mi 4.11.2026, Lauf ab 5.11.; 10 Tage → Sa 14.11.2026.
        // ZPO 142 Abs. 3: Samstag → nächster Werktag Mo 16.11.2026.
        assert_eq!(gericht(neu("2026-11-04", 10)).ende, am("2026-11-16"));
    }

    #[test]
    fn test_zpo_142_abs_3_wochenende_und_pfingstmontag_lu() {
        // Zustellung Mi 13.5.2026 + 10 = Sa 23.5.; So 24.5. (Pfingsten); Mo 25.5. Pfingstmontag.
        // LU: JusG § 76 zählt Pfingstmontag zu den Feiertagen nach ZPO 142 Abs. 3 → Di 26.5.2026.
        assert_eq!(gericht(mit_kanton(neu("2026-05-13", 10), "LU")).ende, am("2026-05-26"));
        // Ohne Kanton (nur Bundesrecht): Pfingstmontag kein Feiertag → Mo 25.5.2026.
        assert_eq!(gericht(neu("2026-05-13", 10)).ende, am("2026-05-25"));
    }

    #[test]
    fn test_zpo_142_abs_3_fronleichnam_lu_aber_nicht_zh() {
        // Zustellung Fr 15.5.2026 + 20 = Do 4.6.2026 = Fronleichnam (Ostern 5.4. + 60).
        // LU JusG § 76: Feiertag → Fr 5.6.2026. ZH GOG § 122: kein Feiertag → Do 4.6.2026 (Gerichtsort massgebend).
        assert_eq!(gericht(mit_kanton(neu("2026-05-15", 20), "LU")).ende, am("2026-06-05"));
        assert_eq!(gericht(mit_kanton(neu("2026-05-15", 20), "ZH")).ende, am("2026-06-04"));
    }

    #[test]
    fn test_zpo_142_abs_1bis_gewoehnliche_post_samstag() {
        // ZPO 142 Abs. 1bis: gewöhnliche Post am Sa 7.11.2026 → Mitteilung gilt am Mo 9.11. als erfolgt;
        // ZPO 142 Abs. 1: Lauf ab 10.11.; 10 Tage → Do 19.11.2026.
        assert_eq!(
            gericht(Gericht { zustellart: "gewoehnlich".into(), ..neu("2026-11-07", 10) }).ende,
            am("2026-11-19")
        );
    }

    #[test]
    fn test_zpo_138_abs_3_lit_a_zustellfiktion() {
        // ZPO 138 Abs. 3 lit. a: erfolgloser Versuch Mo 2.11.2026 → Zustellung gilt am 7. Tag, Mo 9.11.;
        // 10 Tage → Do 19.11.2026.
        assert_eq!(
            gericht(Gericht { zustellart: "fiktion".into(), ..neu("2026-11-02", 10) }).ende,
            am("2026-11-19")
        );
    }
}

/// ZPO 145, 146.
mod zpo_gerichtsferien {
    use super::*;

    #[test]
    fn test_zpo_146_abs_1_zustellung_im_weihnachtsstillstand() {
        // ZPO 145 Abs. 1 lit. c: Stillstand 18.12.2026–2.1.2027. Zustellung Mo 21.12.2026 im Stillstand.
        // ZPO 146 Abs. 1: Lauf ab 3.1.2027 (Tag 1); Tag 30 = 1.2.2027 (Mo), Werktag.
        assert_eq!(gericht(neu("2026-12-21", 30)).ende, am("2027-02-01"));
    }

    #[test]
    fn test_zpo_145_abs_1_lit_b_sommer() {
        // Zustellung Fr 10.7.2026; Tage 1–4 = 11.–14.7.; Stillstand 15.7.–15.8. (ZPO 145 Abs. 1 lit. b);
        // Tag 5 = 16.8. ... Tag 10 = Fr 21.8.2026.
        assert_eq!(gericht(neu("2026-07-10", 10)).ende, am("2026-08-21"));
    }

    #[test]
    fn test_zpo_145_abs_1_lit_a_ostern_2027() {
        // Ostern 28.3.2027 → Stillstand So 21.3. bis und mit So 4.4.2027 (ZPO 145 Abs. 1 lit. a).
        // Zustellung Fr 12.3.2027; Tage 1–8 = 13.–20.3.; Tag 9 = 5.4., Tag 10 = Di 6.4.2027.
        assert_eq!(gericht(neu("2027-03-12", 10)).ende, am("2027-04-06"));
    }

    #[test]
    fn test_zpo_145_abs_2_lit_b_summarisch_kein_osterstillstand() {
        // Gleiche Zustellung Fr 12.3.2027, summarisches Verfahren: kein Stillstand (ZPO 145 Abs. 2 lit. b)
        // → 12.3. + 10 = Mo 22.3.2027.
        assert_eq!(gericht(summarisch("2027-03-12", 10)).ende, am("2027-03-22"));
    }

    #[test]
    fn test_zpo_145_abs_2_lit_a_schlichtung_kein_sommerstillstand() {
        // Schlichtungsverfahren: kein Stillstand (ZPO 145 Abs. 2 lit. a). Zustellung Do 9.7.2026 + 10 = So 19.7.
        // → ZPO 142 Abs. 3: Mo 20.7.2026.
        assert_eq!(
            gericht(Gericht { verfahren: "schlichtung".into(), ..neu("2026-07-09", 10) }).ende,
            am("2026-07-20")
        );
    }

    #[test]
    fn test_zpo_145_und_142_abs_3_sonntag_nach_weihnachtsstillstand() {
        // Zustellung Mi 2.12.2026, 30 Tage: Tage 1–15 = 3.–17.12.; Stillstand 18.12.–2.1. (ZPO 145 Abs. 1 lit. c);
        // Tag 16 = 3.1.2027 ... Tag 30 = So 17.1.2027 → ZPO 142 Abs. 3: Mo 18.1.2027.
        assert_eq!(gericht(neu("2026-12-02", 30)).ende, am("2027-01-18"));
    }
}

/// SchKG 31, 56 Ziff. 2, 63; Rechtsvorschlag SchKG 74 Abs. 1, 179 Abs. 1.
mod schkg_betreibungsferien {
    use super::*;

    fn rv(zustellung: &str, kanton: &str) -> Ergebnis {
        rechner::rechtsvorschlag(&Rechtsvorschlag { kanton: kanton.into(), ..Rechtsvorschlag::neu(d(zustellung)) })
            .unwrap()
    }

    #[test]
    fn test_schkg_63_satz_2_osterferien_2026() {
        // Zahlungsbefehl Fr 20.3.2026; SchKG 74 Abs. 1: 10 Tage → Mo 30.3. in den Betreibungsferien 29.3.–12.4.
        // (SchKG 56 Ziff. 2) → SchKG 63 Satz 2: bis zum dritten Tag danach: Mo 13.4. = 1, 14.4. = 2, Mi 15.4.2026 = 3.
        assert_eq!(rv("2026-03-20", "LU").ende, am("2026-04-15"));
    }

    #[test]
    fn test_schkg_63_satz_3_dreikoenige_tessin() {
        // Zahlungsbefehl Mo 14.12.2026 + 10 = Do 24.12. in den Ferien 18.12.2026–1.1.2027 (SchKG 56 Ziff. 2).
        // SchKG 63 Satz 3: Sa 2.1., So 3.1. zählen nicht; Mo 4.1. = 1, Di 5.1. = 2; Mi 6.1. = Dreikönige
        // (TI RL 843.200 Art. 1, staatlich anerkannter Feiertag) zählt nicht; Do 7.1.2027 = 3.
        assert_eq!(rv("2026-12-14", "TI").ende, am("2027-01-07"));
        // LU (JusG § 76 ohne 6.1.): Mi 6.1.2027 = 3.
        assert_eq!(rv("2026-12-14", "LU").ende, am("2027-01-06"));
    }

    #[test]
    fn test_schkg_63_satz_3_bundesfeiertag_nach_juliferien() {
        // Zahlungsbefehl Mo 6.7.2026 + 10 = Do 16.7. in den Ferien 15.–31.7. (SchKG 56 Ziff. 2).
        // SchKG 63 Satz 3: Sa 1.8. (Samstag und Bundesfeiertag, BV 110 Abs. 3), So 2.8. zählen nicht;
        // Mo 3.8. = 1, Di 4.8. = 2, Mi 5.8.2026 = 3.
        assert_eq!(rv("2026-07-06", "").ende, am("2026-08-05"));
    }

    #[test]
    fn test_schkg_56_ziff_2_wechselbetreibung_ohne_ferien() {
        // SchKG 56 Ziff. 2 Halbsatz 2: in der Wechselbetreibung keine Betreibungsferien; SchKG 179 Abs. 1: 5 Tage.
        // Zahlungsbefehl Mo 13.7.2026 + 5 = Sa 18.7. → ZPO 142 Abs. 3 i. V. m. SchKG 31: Mo 20.7.2026
        // (keine Verlängerung bis nach dem 31.7.).
        let e = rechner::rechtsvorschlag(&Rechtsvorschlag { wechsel: true, ..Rechtsvorschlag::neu(d("2026-07-13")) })
            .unwrap();
        assert_eq!(e.ende, am("2026-07-20"));
    }

    #[test]
    fn test_schkg_17_abs_2_und_31_fronleichnam_lu() {
        // SchKG 17 Abs. 2: Beschwerde binnen 10 Tagen seit Kenntnis. Kenntnis Mo 25.5.2026 (Pfingstmontag; Kenntnis
        // ist keine Betreibungshandlung nach SchKG 56) + 10 = Do 4.6.2026 = Fronleichnam, ausserhalb der Ferien.
        // SchKG 31 i. V. m. ZPO 142 Abs. 3, LU JusG § 76 → Fr 5.6.2026.
        let e = rechner::betreibung(&Betreibung {
            vorlage: "beschwerde".into(),
            kanton: "LU".into(),
            ..Betreibung::neu(d("2026-05-25"))
        })
        .unwrap();
        assert_eq!(e.ende, am("2026-06-05"));
        // (Ein Zahlungsbefehl am 25.5.2026 in LU wäre in geschlossener Zeit zugestellt, SchKG 56 Ziff. 1: kein Ende.)
        assert_eq!(rv("2026-05-25", "LU").ende, None);
    }
}

/// ZPO 142 Abs. 2 nach Bundesgericht (beide Entscheide im Volltext gelesen auf relevancy.bger.ch, 2.12.2026).
mod zpo_monatsfristen_bge {
    use super::*;

    #[test]
    fn test_bge_150_iii_367_e_4_5_und_5_6_klagefrist_209() {
        // BGE 150 III 367 (5A_691/2023 vom 13.8.2024), E. 4.5 und 5.6: Klagebewilligung zugestellt Mi 26.1.2022;
        // 3 Monate (ZPO 209 Abs. 3) ab dem Tag der Mitteilung → Di 26.4.2022; Osterstillstand 10.–24.4.2022
        // (Ostern 17.4.2022, ZPO 145 Abs. 1 lit. a) = 15 Tage → Mi 11.5.2022. Klage vom 12.5.2022 verspätet.
        // Gerichtsort Bezirksgericht Höfe (SZ).
        let e = gericht(Gericht { einheit: "monate".into(), ..mit_kanton(neu("2022-01-26", 3), "SZ") });
        assert_eq!(e.ende, am("2022-05-11"));
        assert!(e.schritte.iter().any(|s| s.grundlage.contains("BGE 150 III 367")));
        assert!(!e
            .hinweise
            .iter()
            .filter(|h| h.art == "unklar")
            .any(|h| h.grundlage.contains("BGE") && h.grundlage.contains("142 Abs. 2")));
    }

    #[test]
    fn test_bge_138_iii_610_e_2_8_berufung_30_tage_zustellung_im_stillstand() {
        // BGE 138 III 610 E. 2.8: Zustellung 5.8.2011 im Sommerstillstand → Lauf ab 16.8.2011 (ZPO 146 Abs. 1);
        // 30 Tage Berufung (ZPO 311) → 14.9.2011 (Mi).
        let e = rechner::rechtsmittel(&Rechtsmittel { fall: "berufung".into(), ..Rechtsmittel::neu(d("2011-08-05")) })
            .unwrap();
        assert_eq!(e.ende, am("2011-09-14"));
    }

    #[test]
    fn test_bge_138_iii_610_e_2_8_monatsfrist_ab_erstem_tag_nach_stillstand() {
        // BGE 138 III 610 E. 2.8 (im Volltext gelesen, relevancy.bger.ch; diesem Urteil zu
        // folgen): Zustellung Fr 5.8.2011 im Sommerstillstand 15.7.–15.8. (ZPO 145 Abs. 1 lit. b); die Frist beginnt
        // am ersten Tag nach dem Stillstand, 16.8.2011 (ZPO 146 Abs. 1); Monatsfrist endet am Tag mit derselben Zahl,
        // Fr 16.9.2011 (ZPO 142 Abs. 2). Werktag: keine Verschiebung.
        let e = gericht(Gericht { einheit: "monate".into(), ..neu("2011-08-05", 1) });
        assert_eq!(e.ende, am("2011-09-16"));
        assert!(e.schritte.iter().any(|s| s.grundlage.contains("BGE 138 III 610 E. 2.8")));
        assert!(!e.hinweise.iter().filter(|h| h.art == "unklar").any(|h| h.grundlage.contains("BGE 138 III 610")));
    }
}

/// BGG 44–46, 100 (Rechenweg über rechner.gericht, siehe Modulkommentar).
mod bgg {
    use super::*;

    #[test]
    fn test_bgg_100_abs_1_und_46_abs_1_lit_b_sommer() {
        // BGG 100 Abs. 1: 30 Tage. Eröffnung Do 2.7.2026; BGG 44 Abs. 1: Tage 1–12 = 3.–14.7.;
        // BGG 46 Abs. 1 lit. b: Stillstand 15.7.–15.8.; Tag 13 = 16.8. ... Tag 30 = Mi 2.9.2026.
        assert_eq!(gericht(neu("2026-07-02", 30)).ende, am("2026-09-02"));
    }

    #[test]
    fn test_bgg_44_abs_2_zustellfiktion_und_46_abs_1_lit_c() {
        // BGG 44 Abs. 2: erster erfolgloser Versuch Fr 13.11.2026 → Zustellung spätestens am 7. Tag, Fr 20.11.
        // 30 Tage: Tage 1–27 = 21.11.–17.12.; Stillstand 18.12.–2.1. (BGG 46 Abs. 1 lit. c);
        // Tag 28 = 3.1., 29 = 4.1., 30 = Di 5.1.2027.
        assert_eq!(
            gericht(Gericht { zustellart: "fiktion".into(), ..neu("2026-11-13", 30) }).ende,
            am("2027-01-05")
        );
    }

    #[test]
    fn test_bgg_100_abs_3_lit_a_und_46_abs_2_lit_b_wechselbetreibung() {
        // BGG 100 Abs. 3 lit. a: 5 Tage (Aufsichtsbehörde, Wechselbetreibung); BGG 46 Abs. 2 lit. b: kein Stillstand.
        // Eröffnung Do 17.12.2026 + 5 = Di 22.12.2026 (Werktag; Weihnachtsstillstand gilt nicht).
        assert_eq!(gericht(summarisch("2026-12-17", 5)).ende, am("2026-12-22"));
    }
}

/// StPO 89 Abs. 2, 90, 396, 399 (Rechenweg über rechner.gericht, siehe Modulkommentar).
mod stpo {
    use super::*;

    #[test]
    fn test_stpo_89_abs_2_keine_gerichtsferien_bundesfeiertag() {
        // StPO 396 Abs. 1: Beschwerde 10 Tage. StPO 89 Abs. 2: keine Gerichtsferien.
        // Eröffnung Mi 22.7.2026; StPO 90 Abs. 1: Lauf ab 23.7.; Tag 10 = Sa 1.8. (Samstag, Bundesfeiertag)
        // → StPO 90 Abs. 2: So 2.8. → Mo 3.8.2026.
        assert_eq!(gericht(summarisch("2026-07-22", 10)).ende, am("2026-08-03"));
    }

    #[test]
    fn test_stpo_90_abs_2_ostermontag_lu_jusg_76() {
        // StPO 399 Abs. 1: Anmeldung der Berufung 10 Tage. Eröffnung Fr 19.3.2027 + 10 = Mo 29.3.2027 = Ostermontag.
        // StPO 89 Abs. 2: kein Osterstillstand. StPO 90 Abs. 2 mit LU JusG § 76 (nennt StPO 90 Abs. 2
        // ausdrücklich; Ostermontag ist Feiertag) → Di 30.3.2027.
        assert_eq!(gericht(mit_kanton(summarisch("2027-03-19", 10), "LU")).ende, am("2027-03-30"));
        // Gegenprobe ZPO ordentlich (mit Stillstand 21.3.–4.4.2027): Tage 1 = 20.3., 2 = 5.4. ... 10 = Di 13.4.2027.
        assert_eq!(gericht(mit_kanton(neu("2027-03-19", 10), "LU")).ende, am("2027-04-13"));
    }
}
