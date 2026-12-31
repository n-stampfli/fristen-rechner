// Feiertagstabellen.

pub const OR128: &[(i128, &str)] = &[
    (1, "Miet-, Pacht- und Kapitalzinse sowie andere periodische Leistungen"),
    (2, "Lieferung von Lebensmitteln, Beköstigung, Wirtsschulden"),
    (3, "Handwerksarbeit, Kleinverkauf, ärztliche Besorgung, Berufsarbeit von Anwälten u. a., Arbeitsverhältnis"),
];

pub const VORLAGEN_SCHKG: &[(&str, i64, &str, &str)] = &[
    ("rechtsvorschlag", 10, "Rechtsvorschlag innert zehn Tagen nach Zustellung des Zahlungsbefehls", "SchKG 74 Abs. 1"),
    ("beschwerde", 10, "Beschwerde an die Aufsichtsbehörde binnen zehn Tagen seit Kenntnis der Verfügung", "SchKG 17 Abs. 2"),
];

pub const RV_WECHSEL: (i64, &str, &str) = (5, "Rechtsvorschlag in der Wechselbetreibung: innert fünf Tagen nach Zustellung des Zahlungsbefehls, schriftlich beim Betreibungsamt", "SchKG 179 Abs. 1");

pub const RECHTSMITTEL: &[(&str, i64, &str, &str, &str, &str)] = &[
    ("berufung", 30, "ordentlich", "Berufung (ZPO 311)", "Berufung innert 30 Tagen seit Zustellung des begründeten Entscheides bzw. seit der nachträglichen Zustellung der Entscheidbegründung", "ZPO 311 Abs. 1"),
    ("berufung_summarisch", 10, "summarisch", "Berufung im summarischen Verfahren (ZPO 314 Abs. 1)", "Berufung gegen einen im summarischen Verfahren ergangenen Entscheid: zehn Tage", "ZPO 314 Abs. 1"),
    ("berufung_familie", 30, "summarisch", "Berufung, familienrechtliches summarisches Verfahren (ZPO 314 Abs. 2)", "Berufung bei familienrechtlichen Streitigkeiten nach ZPO 271, 276, 302 und 305: 30 Tage", "ZPO 314 Abs. 2"),
    ("beschwerde", 30, "ordentlich", "Beschwerde (ZPO 321 Abs. 1)", "Beschwerde innert 30 Tagen seit der Zustellung des begründeten Entscheides bzw. seit der nachträglichen Zustellung der Entscheidbegründung", "ZPO 321 Abs. 1"),
    ("beschwerde_summarisch", 10, "summarisch", "Beschwerde im summarischen Verfahren (ZPO 321 Abs. 2)", "Beschwerde gegen einen im summarischen Verfahren ergangenen Entscheid: zehn Tage", "ZPO 321 Abs. 2"),
    ("beschwerde_prozessleitend", 10, "ordentlich", "Beschwerde gegen prozessleitende Verfügung (ZPO 321 Abs. 2)", "Beschwerde gegen andere erstinstanzliche Entscheide und prozessleitende Verfügungen (ordentliches oder vereinfachtes Verfahren): zehn Tage", "ZPO 321 Abs. 2"),
];

pub const BGG_AUSNAHMEN: &[(&str, &str)] = &[
    ("a", "die aufschiebende Wirkung und andere vorsorgliche Massnahmen"),
    ("b", "die Wechselbetreibung"),
    ("c", "Stimmrechtssachen (Art. 82 Bst. c)"),
    ("d", "die internationale Rechtshilfe in Strafsachen und die internationale Amtshilfe in Steuersachen"),
    ("e", "die öffentlichen Beschaffungen"),
];

pub const BGG_VORLAGEN: &[(&str, i64, &str, &str, &str)] = &[
    ("beschwerde", 30, "Beschwerde gegen einen Entscheid: innert 30 Tagen nach der Eröffnung der vollständigen Ausfertigung", "BGG 100 Abs. 1", ""),
    ("schkg", 10, "Beschwerde gegen Entscheide der kantonalen Aufsichtsbehörden in Schuldbetreibungs- und Konkurssachen: zehn Tage", "BGG 100 Abs. 2 lit. a", ""),
    ("rechtshilfe", 10, "Beschwerde auf den Gebieten der internationalen Rechtshilfe in Strafsachen und der internationalen Amtshilfe in Steuersachen: zehn Tage", "BGG 100 Abs. 2 lit. b", "d"),
    ("kindesrueckgabe", 10, "Beschwerde gegen Entscheide über die Rückgabe eines Kindes (Europäisches Übereinkommen vom 20.5.1980, Haager Übereinkommen vom 25.10.1980): zehn Tage", "BGG 100 Abs. 2 lit. c", ""),
    ("wechsel", 5, "Beschwerde gegen Entscheide der kantonalen Aufsichtsbehörden in Schuldbetreibungs- und Konkurssachen im Rahmen der Wechselbetreibung: fünf Tage", "BGG 100 Abs. 3 lit. a", "b"),
    ("abstimmung", 5, "Beschwerde gegen Entscheide der Kantonsregierungen über Beschwerden gegen eidgenössische Abstimmungen: fünf Tage", "BGG 100 Abs. 3 lit. b", "c"),
    ("nationalrat", 3, "Beschwerde gegen Entscheide der Kantonsregierungen über Beschwerden gegen die Nationalratswahlen: drei Tage", "BGG 100 Abs. 4", "c"),
];

pub const STPO_VORLAGEN: &[(&str, i64, &str, &str)] = &[
    ("einsprache", 10, "Einsprache gegen den Strafbefehl bei der Staatsanwaltschaft: innert 10 Tagen", "StPO 354 Abs. 1"),
    ("beschwerde", 10, "Beschwerde gegen schriftlich oder mündlich eröffnete Entscheide: innert 10 Tagen schriftlich und begründet", "StPO 396 Abs. 1"),
    ("berufung_anmeldung", 10, "Anmeldung der Berufung beim erstinstanzlichen Gericht: innert 10 Tagen seit Eröffnung des Urteils", "StPO 399 Abs. 1"),
    ("berufungserklaerung", 20, "Berufungserklärung an das Berufungsgericht: innert 20 Tagen seit der Zustellung des begründeten Urteils", "StPO 399 Abs. 3"),
    ("wiederherstellung", 30, "Gesuch um Wiederherstellung: innert 30 Tagen nach Wegfall des Säumnisgrundes; die versäumte Verfahrenshandlung ist innert der gleichen Frist nachzuholen", "StPO 94 Abs. 2"),
];
