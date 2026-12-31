//! Grenzen, die kein Python-Test trifft (bei der Gegenprobe mit falschen Regeln aufgefallen, nur hier ergänzt).
//! Die Rechnung ist von Hand gemacht.

mod common;

use common::{am, d};
use fristen_rechner::rechner::{Arbeit, Zeitraum, arbeit};

fn frist(a: Arbeit) -> fristen_rechner::rechner::Ergebnis {
    arbeit(&a).unwrap()
}

#[test]
fn or_335c_abs_1_neuntes_und_zehntes_dienstjahr() {
    // Zugang 10.6.2026. Beginn 1.1.2018: 9. Dienstjahr → 2 Monate: 10.8. → Monatsende 31.8.2026.
    // Beginn 1.1.2017: 10. Dienstjahr → 3 Monate: 10.9. → 30.9.2026.
    assert_eq!(frist(Arbeit::neu(d("2018-01-01"), d("2026-06-10"))).ende, am("2026-08-31"));
    assert_eq!(frist(Arbeit::neu(d("2017-01-01"), d("2026-06-10"))).ende, am("2026-09-30"));
}

#[test]
fn or_336c_abs_1_lit_b_fuenftes_und_sechstes_dienstjahr() {
    // Krank ab 1.3.2026 ohne Ende, Zugang 10.6.2026.
    // Beginn 1.1.2022: 5. Dienstjahr → 90 Tage, 1.3.–29.5.: Zugang nach der Sperrfrist; 2 Monate → 10.8. → 31.8.2026.
    // Beginn 1.1.2021: 6. Dienstjahr → 180 Tage, 1.3.–27.8.: Zugang in der Sperrfrist → nichtig.
    let krank = |beginn: &str| {
        frist(Arbeit {
            krankheit: vec![Zeitraum { von: d("2026-03-01"), bis: None }],
            ..Arbeit::neu(d(beginn), d("2026-06-10"))
        })
    };
    assert_eq!(krank("2022-01-01").ende, am("2026-08-31"));
    let nichtig = krank("2021-01-01");
    assert_eq!((nichtig.ende, nichtig.ende_label.as_str()), (None, "Kündigung nichtig"));
}

#[test]
fn or_336c_abs_1_lit_a_vier_wochen_vor_dem_dienst() {
    // Dienst 1.7.–20.7.2026 (20 Tage > 11): gesperrt 28 Tage vorher und nachher, 3.6.–17.8.2026. Beginn 1.1.2020.
    // Zugang 3.6. → nichtig. Zugang 2.6. (7. Dienstjahr, 2 Monate = 61 Tage bis 2.8.): ab 3.6. steht die Frist still,
    // Massgebend ist die Frist vor dem Endtermin 31.8., 1.7.–31.8. = 62 Tage (BGE 134 III 354): Tag 1 = 18.8.;
    // 14 Tage im August, 30 im September, 18 im Oktober → 18.10. → Monatsende 31.10.2026.
    let dienst = |zugang: &str| {
        frist(Arbeit {
            militaer: vec![Zeitraum { von: d("2026-07-01"), bis: Some(d("2026-07-20")) }],
            ..Arbeit::neu(d("2020-01-01"), d(zugang))
        })
    };
    assert_eq!(dienst("2026-06-03").ende, None);
    assert_eq!(dienst("2026-06-02").ende, am("2026-10-31"));
}
