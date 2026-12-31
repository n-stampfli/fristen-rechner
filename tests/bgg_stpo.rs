//! Eigene Fristarten BGG (Art. 44–46, 100) und StPO (Art. 85, 88–90, 94, 354, 396, 399).
//!
//! Jeder Fall nennt im Testnamen die Bestimmung, aus der das Ergebnis folgt; die Rechnung ist von Hand gemacht
//! (Wochentage im Kalender nachgeschlagen). Wortlaut: docs/RECHTSGRUNDLAGEN.md (BGG Stand 1.4.2026, StPO Stand
//! 1.4.2025; fedlex). Keine Rechtsprechung verwendet.
//!
//! Ostern 2026 = 5.4. → Stillstand BGG 46 Abs. 1 lit. a: So 29.3. bis und mit So 12.4.2026.
//! Ostern 2027 = 28.3. → Stillstand So 21.3. bis und mit So 4.4.2027; Ostermontag 29.3.2027.

mod common;

use common::{am, d, unklar};
use fristen_rechner::datum::Fehler;
use fristen_rechner::rechner::{self, Bgg, Ergebnis, Stpo};

/// BGG-Frist mit freier Zahl von Tagen.
fn bgg_tage(zustellung: &str, anzahl: i64) -> Bgg {
    Bgg { anzahl, ..Bgg::neu(d(zustellung)) }
}

fn bgg_vorlage(zustellung: &str, vorlage: &str) -> Bgg {
    Bgg { vorlage: vorlage.into(), ..Bgg::neu(d(zustellung)) }
}

fn bgg(a: Bgg) -> Ergebnis {
    rechner::bgg(&a).unwrap()
}

/// StPO-Frist mit freier Zahl von Tagen.
fn stpo_tage(zustellung: &str, anzahl: i64) -> Stpo {
    Stpo { anzahl, ..Stpo::neu(d(zustellung)) }
}

fn stpo_vorlage(zustellung: &str, vorlage: &str) -> Stpo {
    Stpo { vorlage: vorlage.into(), ..Stpo::neu(d(zustellung)) }
}

fn stpo(a: Stpo) -> Ergebnis {
    rechner::stpo(&a).unwrap()
}

mod bgg_fristen {
    use super::*;

    #[test]
    fn test_bgg_44_abs_1_und_100_abs_1_dreissig_tage() {
        // BGG 100 Abs. 1: 30 Tage. Eröffnung Mo 2.11.2026; BGG 44 Abs. 1: Tag 1 = 3.11.; Tag 30 = Mi 2.12.2026.
        let e = bgg(bgg_vorlage("2026-11-02", "beschwerde"));
        assert_eq!(e.ende, am("2026-12-02"));
        assert_eq!(e.schritte[0].grundlage, "BGG 100 Abs. 1");
    }

    #[test]
    fn test_bgg_45_abs_1_samstag() {
        // Eröffnung Mi 4.11.2026, 10 Tage → Sa 14.11.; BGG 45 Abs. 1: Samstag, Sonntag → Mo 16.11.2026.
        let e = bgg(bgg_tage("2026-11-04", 10));
        assert_eq!(e.ende, am("2026-11-16"));
        assert!(e.schritte.iter().any(|s| s.grundlage.starts_with("BGG 45 Abs. 1")));
    }

    #[test]
    fn test_bgg_46_abs_1_lit_a_ostern_2027() {
        // Eröffnung Fr 12.3.2027, 10 Tage: Tage 1–8 = 13.–20.3.; Stillstand 21.3.–4.4.2027 (BGG 46 Abs. 1 lit. a);
        // Tag 9 = Mo 5.4., Tag 10 = Di 6.4.2027.
        assert_eq!(bgg(bgg_tage("2027-03-12", 10)).ende, am("2027-04-06"));
    }

    #[test]
    fn test_bgg_46_abs_1_lit_b_sommer() {
        // Eröffnung Do 2.7.2026, 30 Tage: Tage 1–12 = 3.–14.7.; Stillstand 15.7.–15.8. (lit. b);
        // Tag 13 = 16.8. ... Tag 30 = Mi 2.9.2026.
        assert_eq!(bgg(bgg_vorlage("2026-07-02", "beschwerde")).ende, am("2026-09-02"));
    }

    #[test]
    fn test_bgg_46_abs_1_lit_c_mitteilung_im_stillstand() {
        // Eröffnung Mo 21.12.2026 im Stillstand 18.12.2026–2.1.2027 (lit. c): Frist steht still;
        // Tag 1 = 3.1.2027, Tag 30 = Mo 1.2.2027.
        assert_eq!(bgg(bgg_tage("2026-12-21", 30)).ende, am("2027-02-01"));
    }

    #[test]
    fn test_bgg_44_abs_2_zustellfiktion() {
        // BGG 44 Abs. 2: erster erfolgloser Versuch Fr 13.11.2026 → gilt spätestens am 7. Tag, Fr 20.11., als erfolgt.
        // 30 Tage: Tage 1–27 = 21.11.–17.12.; Stillstand 18.12.–2.1. (BGG 46 Abs. 1 lit. c);
        // Tag 28 = 3.1., 29 = 4.1., 30 = Di 5.1.2027.
        let e = bgg(Bgg { zustellart: "fiktion".into(), ..bgg_tage("2026-11-13", 30) });
        assert_eq!(e.ende, am("2027-01-05"));
        assert!(e.schritte.iter().any(|s| s.grundlage == "BGG 44 Abs. 2" && s.datum == am("2026-11-20")));
    }

    #[test]
    fn test_bgg_46_abs_2_lit_b_wechselbetreibung_100_abs_3_lit_a() {
        // BGG 100 Abs. 3 lit. a: 5 Tage; BGG 46 Abs. 2 lit. b: kein Stillstand.
        // Eröffnung Do 17.12.2026 + 5 = Di 22.12.2026 (der Weihnachtsstillstand gilt nicht).
        let e = bgg(bgg_vorlage("2026-12-17", "wechsel"));
        assert_eq!(e.ende, am("2026-12-22"));
        assert!(e.schritte.iter().any(|s| s.grundlage == "BGG 46 Abs. 2 lit. b"));
    }

    #[test]
    fn test_bgg_46_abs_2_lit_a_vorsorgliche_massnahmen() {
        // BGG 46 Abs. 2 lit. a: kein Stillstand. Eröffnung Fr 10.7.2026 + 10 = Mo 20.7.2026.
        assert_eq!(bgg(Bgg { ausnahme: "a".into(), ..bgg_tage("2026-07-10", 10) }).ende, am("2026-07-20"));
        // Gegenprobe ohne Ausnahme: Tage 1–4 = 11.–14.7.; Stillstand 15.7.–15.8.; Tag 10 = Fr 21.8.2026.
        assert_eq!(bgg(bgg_tage("2026-07-10", 10)).ende, am("2026-08-21"));
    }

    #[test]
    fn test_bgg_46_abs_2_lit_c_nationalratswahlen_100_abs_4() {
        // BGG 100 Abs. 4: 3 Tage; Stimmrechtssache → BGG 46 Abs. 2 lit. c: kein Stillstand.
        // Eröffnung Do 31.12.2026 + 3 = So 3.1.2027 → BGG 45 Abs. 1: Mo 4.1.2027.
        let e = bgg(bgg_vorlage("2026-12-31", "nationalrat"));
        assert_eq!(e.ende, am("2027-01-04"));
        assert_eq!(e.schritte[0].grundlage, "BGG 100 Abs. 4");
        // Gegenprobe mit Stillstand (freie Frist 3 Tage): Mitteilung im Stillstand; Tag 1 = 3.1., Tag 3 = Di 5.1.2027.
        assert_eq!(bgg(bgg_tage("2026-12-31", 3)).ende, am("2027-01-05"));
    }

    #[test]
    fn test_bgg_45_abs_2_wohnsitzkanton_fronleichnam() {
        // Eröffnung Fr 15.5.2026 + 20 = Do 4.6.2026 = Fronleichnam (Ostern + 60).
        // BGG 45 Abs. 2: Wohnsitzkanton der Partei. LU (JusG § 76 zählt Fronleichnam) → Fr 5.6.2026;
        // ZH (GOG § 122 ohne Fronleichnam) → Do 4.6.2026.
        let lu = bgg(Bgg { kanton: "LU".into(), ..bgg_tage("2026-05-15", 20) });
        assert_eq!(lu.ende, am("2026-06-05"));
        assert_eq!(bgg(Bgg { kanton: "ZH".into(), ..bgg_tage("2026-05-15", 20) }).ende, am("2026-06-04"));
        // Keine kantonale Liste nennt das BGG: Hinweis «unklar», welche Liste gilt.
        assert!(unklar(&lu).iter().any(|h| h.grundlage.contains("BGG 45")));
    }

    #[test]
    fn test_bgg_45_abs_1_naechster_werktag_im_stillstand() {
        // Eröffnung Mi 18.3.2026 + 10 = Sa 28.3.2026 (Tag vor dem Osterstillstand 29.3.–12.4.).
        // BGG 45 Abs. 1: So 29.3. → Mo 30.3.2026 = nächstfolgender Werktag, liegt im Stillstand → Hinweis «unklar».
        let e = bgg(bgg_tage("2026-03-18", 10));
        assert_eq!(e.ende, am("2026-03-30"));
        assert!(unklar(&e).iter().any(|h| h.grundlage.contains("BGG 46 Abs. 1")));
    }
}

mod stpo_fristen {
    use super::*;

    #[test]
    fn test_stpo_90_abs_1_beginn_am_folgetag() {
        // StPO 396 Abs. 1: 10 Tage. Zustellung Mo 2.11.2026; StPO 90 Abs. 1: Tag 1 = 3.11.; Tag 10 = Do 12.11.2026.
        let e = stpo(stpo_vorlage("2026-11-02", "beschwerde"));
        assert_eq!(e.ende, am("2026-11-12"));
        assert_eq!(e.schritte[0].grundlage, "StPO 396 Abs. 1");
    }

    #[test]
    fn test_stpo_90_abs_2_samstag() {
        // Zustellung Mi 4.11.2026 + 10 = Sa 14.11. → StPO 90 Abs. 2: Mo 16.11.2026.
        assert_eq!(stpo(stpo_tage("2026-11-04", 10)).ende, am("2026-11-16"));
    }

    #[test]
    fn test_stpo_89_abs_2_keine_gerichtsferien_sommer_bundesfeiertag() {
        // StPO 89 Abs. 2: keine Gerichtsferien. Zustellung Mi 22.7.2026 + 10 = Sa 1.8. (Samstag, Bundesfeiertag)
        // → So 2.8. → StPO 90 Abs. 2: Mo 3.8.2026.
        let e = stpo(stpo_tage("2026-07-22", 10));
        assert_eq!(e.ende, am("2026-08-03"));
        assert!(e.schritte.iter().any(|s| s.grundlage == "StPO 89 Abs. 2"));
    }

    #[test]
    fn test_stpo_89_abs_2_und_90_abs_2_ostermontag_lu() {
        // StPO 399 Abs. 1: Anmeldung der Berufung 10 Tage. Eröffnung Fr 19.3.2027 + 10 = Mo 29.3.2027 = Ostermontag;
        // kein Osterstillstand (StPO 89 Abs. 2). LU JusG § 76 (nennt StPO 90 Abs. 2): Feiertag → Di 30.3.2027.
        let e = stpo(Stpo { kanton: "LU".into(), ..stpo_vorlage("2027-03-19", "berufung_anmeldung") });
        assert_eq!(e.ende, am("2027-03-30"));
        assert!(unklar(&e).is_empty(), "{:?}", unklar(&e));
        // Ohne Kanton zählt Ostermontag nicht → Mo 29.3.2027.
        assert_eq!(stpo(stpo_vorlage("2027-03-19", "berufung_anmeldung")).ende, am("2027-03-29"));
    }

    #[test]
    fn test_stpo_89_abs_2_weihnachten() {
        // Zustellung Mo 21.12.2026 + 10 = Do 31.12.2026 (Werktag in LU; kein Stillstand nach StPO 89 Abs. 2).
        assert_eq!(
            stpo(Stpo { kanton: "LU".into(), ..stpo_vorlage("2026-12-21", "beschwerde") }).ende,
            am("2026-12-31")
        );
    }

    #[test]
    fn test_stpo_354_abs_1_einsprache_weihnachten() {
        // StPO 354 Abs. 1: 10 Tage. Strafbefehl zugestellt Di 15.12.2026 + 10 = Fr 25.12. (Weihnachten, LU);
        // Sa 26.12., So 27.12. → StPO 90 Abs. 2: Mo 28.12.2026.
        let e = stpo(Stpo { kanton: "LU".into(), ..stpo_vorlage("2026-12-15", "einsprache") });
        assert_eq!(e.ende, am("2026-12-28"));
        assert_eq!(e.schritte[0].grundlage, "StPO 354 Abs. 1");
    }

    #[test]
    fn test_stpo_85_abs_4_lit_a_zustellfiktion() {
        // StPO 85 Abs. 4 lit. a: erfolgloser Versuch Mo 2.11.2026 → Zustellung gilt am 7. Tag, Mo 9.11., als erfolgt;
        // 10 Tage → Do 19.11.2026.
        let e = stpo(Stpo { zustellart: "fiktion".into(), ..stpo_tage("2026-11-02", 10) });
        assert_eq!(e.ende, am("2026-11-19"));
        assert!(e.schritte.iter().any(|s| s.grundlage == "StPO 85 Abs. 4 lit. a" && s.datum == am("2026-11-09")));
    }

    #[test]
    fn test_stpo_85_abs_4_lit_b_annahme_verweigert() {
        // StPO 85 Abs. 4 lit. b: Annahme am Di 3.11.2026 verweigert → Zustellung am Tag der Weigerung;
        // 10 Tage → Fr 13.11.2026.
        let e = stpo(Stpo { zustellart: "verweigert".into(), ..stpo_tage("2026-11-03", 10) });
        assert_eq!(e.ende, am("2026-11-13"));
        assert!(e.schritte.iter().any(|s| s.grundlage == "StPO 85 Abs. 4 lit. b"));
    }

    #[test]
    fn test_stpo_399_abs_3_berufungserklaerung_ueber_weihnachten() {
        // StPO 399 Abs. 3: 20 Tage seit Zustellung des begründeten Urteils. Zustellung Do 10.12.2026 + 20
        // = Mi 30.12.2026 (ohne Stillstand, StPO 89 Abs. 2).
        assert_eq!(stpo(stpo_vorlage("2026-12-10", "berufungserklaerung")).ende, am("2026-12-30"));
    }

    #[test]
    fn test_stpo_90_abs_2_wohnsitz_nw_josefstag() {
        // Zustellung Di 9.3.2027 + 10 = Fr 19.3.2027 = Josefstag. NW Gerichtsgesetz Art. 69 Abs. 1 (nennt Art. 90 StPO)
        // zählt ihn → Sa, So → Mo 22.3.2027. LU JusG § 76 ohne Josefstag → Fr 19.3.2027.
        let in_kanton = |kanton: &str| stpo(Stpo { kanton: kanton.into(), ..stpo_tage("2027-03-09", 10) });
        let nw = in_kanton("NW");
        assert_eq!(nw.ende, am("2027-03-22"));
        assert!(unklar(&nw).is_empty(), "{:?}", unklar(&nw));
        assert_eq!(in_kanton("LU").ende, am("2027-03-19"));
        // ZH: GOG § 122 nennt die StPO nicht ausdrücklich → Hinweis «unklar», welche Liste gilt.
        assert!(unklar(&in_kanton("ZH")).iter().any(|h| h.grundlage.contains("StPO 90 Abs. 2")));
    }

    #[test]
    fn test_stpo_88_abs_2_amtsblatt() {
        // StPO 88 Abs. 2: Zustellung gilt am Tag der Veröffentlichung, Fr 6.11.2026; 10 Tage → Mo 16.11.2026.
        assert_eq!(
            stpo(Stpo { zustellart: "amtsblatt".into(), ..stpo_tage("2026-11-06", 10) }).ende,
            am("2026-11-16")
        );
    }

    #[test]
    fn test_stpo_94_abs_2_wiederherstellung() {
        // StPO 94 Abs. 2: 30 Tage nach Wegfall des Säumnisgrundes. Wegfall Do 1.10.2026 + 30 = Sa 31.10.
        // → StPO 90 Abs. 2: So 1.11. → Mo 2.11.2026 (ohne Kanton; Allerheiligen ist ein Sonntag).
        assert_eq!(stpo(stpo_vorlage("2026-10-01", "wiederherstellung")).ende, am("2026-11-02"));
    }
}

mod eingaben {
    use super::*;

    #[test]
    fn test_unbekannte_werte() {
        assert!(matches!(rechner::bgg(&bgg_vorlage("2026-11-02", "x")), Err(Fehler::Eingabe(_))));
        assert!(matches!(
            rechner::bgg(&Bgg { ausnahme: "f".into(), ..bgg_tage("2026-11-02", 10) }),
            Err(Fehler::Eingabe(_))
        ));
        assert!(matches!(
            rechner::stpo(&Stpo { zustellart: "gewoehnlich".into(), ..stpo_tage("2026-11-02", 10) }),
            Err(Fehler::Eingabe(_))
        ));
    }

    #[test]
    fn test_jeder_schritt_mit_grundlage() {
        for e in [
            bgg(Bgg { kanton: "LU".into(), ..bgg_tage("2026-12-21", 30) }),
            stpo(Stpo { zustellart: "fiktion".into(), ..stpo_tage("2026-11-02", 10) }),
        ] {
            assert!(e.schritte.iter().all(|s| !s.grundlage.is_empty()));
        }
    }
}
