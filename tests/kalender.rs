//! Kalender: Ostern, Luzerner Feiertage, Gerichts- und Betreibungsferien, Monatsrechnung.

mod common;

use std::collections::BTreeSet;

use common::d;
use fristen_rechner::datum::Fehler;
use fristen_rechner::kalender::{
    Kalender, betreibungsferien, dienstjahr, feiertage, gerichtsferien, ostern, plus_monate,
};

/// Kalender mit den Python-Vorgaben (josefstag=False, samstag=True, zpo=False).
fn kal(kanton: &str) -> Kalender {
    Kalender::neu(kanton, false, true, false).unwrap()
}

mod ostern_daten {
    use super::*;

    #[test]
    fn test_bekannte_osterdaten() {
        // Ostersonntage aus dem Kalender: 31.3.2024, 20.4.2025, 5.4.2026, 28.3.2027, 16.4.2028
        for (jahr, soll) in [
            (2024, "2024-03-31"),
            (2025, "2025-04-20"),
            (2026, "2026-04-05"),
            (2027, "2027-03-28"),
            (2028, "2028-04-16"),
        ] {
            assert_eq!(ostern(jahr), Ok(d(soll)));
        }
    }
}

mod feiertage_lu {
    use super::*;

    #[test]
    fn test_2026() {
        // SRL 855 § 1a Abs. 1 lit. b; Ostern 5.4.2026: Karfreitag −2 = 3.4., Auffahrt +39 = 14.5., Fronleichnam +60 = 4.6.
        let soll: BTreeSet<String> = [
            "2026-01-01", "2026-04-03", "2026-05-14", "2026-06-04", "2026-08-01", "2026-08-15", "2026-11-01",
            "2026-12-08", "2026-12-25", "2026-12-26",
        ]
        .map(String::from)
        .into();
        let ist: BTreeSet<String> =
            feiertage(2026, "LU", false, false).unwrap().iter().map(|f| f.datum.to_string()).collect();
        assert_eq!(ist, soll);
    }

    #[test]
    fn test_ostermontag_pfingstmontag_nicht_in_lu() {
        let mut k = kal("LU");
        assert_eq!(k.ist_werktag(d("2026-04-06")), Ok(true)); // Ostermontag
        assert_eq!(k.ist_werktag(d("2026-05-25")), Ok(true)); // Pfingstmontag
    }

    #[test]
    fn test_josefstag_nur_auf_wunsch() {
        assert_eq!(kal("LU").ist_werktag(d("2026-03-19")), Ok(true));
        assert_eq!(Kalender::neu("LU", true, true, false).unwrap().ist_werktag(d("2026-03-19")), Ok(false));
    }

    #[test]
    fn test_ohne_kanton_nur_bundesfeiertag() {
        let ist: Vec<_> = feiertage(2026, "", false, false).unwrap().iter().map(|f| f.datum).collect();
        assert_eq!(ist, vec![d("2026-08-01")]);
    }

    #[test]
    fn test_samstag() {
        assert_eq!(Kalender::neu("", false, true, false).unwrap().ist_werktag(d("2026-03-07")), Ok(false));
        assert_eq!(Kalender::neu("", false, false, false).unwrap().ist_werktag(d("2026-03-07")), Ok(true));
    }

    #[test]
    fn test_unbekannter_kanton() {
        assert!(matches!(Kalender::neu("XX", false, true, false), Err(Fehler::Kalender(_))));
    }
}

mod ferien {
    use super::*;
    use fristen_rechner::datum::Datum;
    use fristen_rechner::kalender::Zeit;
    use fristen_rechner::datum::Ergibt;

    /// (von, bis) wie [:2] in Python; None ausserhalb.
    fn grenzen(z: Ergibt<Option<Zeit>>) -> Option<(Datum, Datum)> {
        z.unwrap().map(|z| (z.0, z.1))
    }

    #[test]
    fn test_gerichtsferien() {
        // ZPO 145 Abs. 1: Ostern 2026 = 5.4. → 29.3. bis 12.4.; 15.7.–15.8.; 18.12.–2.1.
        assert_eq!(grenzen(gerichtsferien(d("2026-03-29"))), Some((d("2026-03-29"), d("2026-04-12"))));
        assert_eq!(grenzen(gerichtsferien(d("2026-03-28"))), None);
        assert_eq!(grenzen(gerichtsferien(d("2026-04-13"))), None);
        assert_eq!(grenzen(gerichtsferien(d("2026-08-15"))), Some((d("2026-07-15"), d("2026-08-15"))));
        assert_eq!(grenzen(gerichtsferien(d("2027-01-02"))), Some((d("2026-12-18"), d("2027-01-02"))));
        assert_eq!(grenzen(gerichtsferien(d("2027-01-03"))), None);
    }

    #[test]
    fn test_betreibungsferien() {
        // SchKG 56 Ziff. 2: Ostern ±7, Weihnachten ±7 (18.12.–1.1.), 15.–31.7.
        assert_eq!(grenzen(betreibungsferien(d("2026-07-31"))), Some((d("2026-07-15"), d("2026-07-31"))));
        assert_eq!(grenzen(betreibungsferien(d("2026-08-01"))), None);
        assert_eq!(grenzen(betreibungsferien(d("2027-01-01"))), Some((d("2026-12-18"), d("2027-01-01"))));
        assert_eq!(grenzen(betreibungsferien(d("2027-01-02"))), None);
        assert_eq!(grenzen(betreibungsferien(d("2025-04-13"))), Some((d("2025-04-13"), d("2025-04-27"))));
    }
}

mod monate {
    use super::*;

    #[test]
    fn test_plus_monate() {
        assert_eq!(plus_monate(d("2026-01-31"), 1), Ok((d("2026-02-28"), true)));
        assert_eq!(plus_monate(d("2026-03-15"), -3), Ok((d("2025-12-15"), false)));
        assert_eq!(plus_monate(d("2024-02-29"), 12), Ok((d("2025-02-28"), true)));
    }

    #[test]
    fn test_dienstjahr() {
        assert_eq!(dienstjahr(d("2025-03-01"), d("2026-02-28")), Ok(1));
        assert_eq!(dienstjahr(d("2025-03-01"), d("2026-03-01")), Ok(2));
        assert_eq!(dienstjahr(d("2016-01-01"), d("2026-02-28")), Ok(11));
    }
}
