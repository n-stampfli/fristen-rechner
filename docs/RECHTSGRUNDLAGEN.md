# Rechtsgrundlagen des Fristen-Rechners

Alle Regeln in `src/rechner.rs` und `src/kalender.rs` stützen sich auf die unten zitierten Bestimmungen. Bundesrecht
wörtlich aus fedlex (konsolidierte Fassung, abgerufen am 1.12.2026 über den fedlex-Dateispeicher; die SPARQL-Schnittstelle
fedlex.data.admin.ch lieferte die jeweils neueste Fassung mit Anwendungsdatum bis 1.12.2026). Fussnoten weggelassen.
Kantonales Recht (Luzern) aus der Systematischen Rechtssammlung Luzern (SRL).

**Rechtsprechung:** Im Volltext gelesen sind nur die Entscheide im Abschnitt «Bundesgerichtsentscheide» unten. Wo
die Berechnung sonst von Lehre oder Rechtsprechung abhängt, zeigt der Rechner einen Hinweis «unklar» mit dem Vermerk
«ungeprüft», statt zu raten. Die Rechnung nennt diese Stellen in ihren Hinweisen.

## Bundesgerichtsentscheide (im Volltext gelesen)
Gelesen am 2.12.2026 auf relevancy.bger.ch (Leitentscheide des Bundesgerichts; www.bger.ch war wegen eines
TLS-Zertifikatfehlers nicht abrufbar).

#### BGE 150 III 367 (5A_691/2023 vom 13. August 2024) – Monatsfristen ZPO 142 Abs. 2
Quelle: https://relevancy.bger.ch/cgi-bin/JumpCGI?id=BGE_150_III_367
> Regeste (Auszug): Für die Bestimmung des Fristendes der nach Monaten bestimmten Frist von Art. 209 Abs. 3 ZPO ist sowohl in Anwendung des Europäischen Fristenübereinkommens (E. 4) als auch von Art. 142 Abs. 2 ZPO (E. 5) auf den Tag der Mitteilung bzw. des Ereignisses abzustellen.  
> E. 5.6: Als Ergebnis der Auslegung von Art. 142 Abs. 1 und 2 ZPO ist demzufolge festzuhalten, dass Art. 142 Abs. 2 ZPO in dem Sinn auszulegen ist, als der "Tag, an dem die Frist zu laufen begann", sich nicht nach Art. 142 Abs. 1 ZPO richtet, sondern auf den Tag des fristauslösenden Ereignisses Bezug nimmt.  
> E. 4.5 (Fall): Zustellung Mittwoch, 26. Januar 2022; dies ad quem Dienstag, 26. April 2022; wegen des Stillstands nach Art. 145 Abs. 1 lit. a ZPO verlängerte sich die Frist um 15 Tage auf Mittwoch, 11. Mai 2022.  
> E. 5.4.3 (zu BGE 138 III 610): Die Besonderheit lag indes in der Tatsache, dass die Zustellung des Nichteintretensentscheids am 5. August, also während des Fristenstillstands gemäss Art. 145 Abs. 1 lit. b ZPO, erfolgt war. […] Daher kann aus diesem Entscheid nichts Eindeutiges zur Beantwortung der hier aufgeworfenen Frage abgeleitet werden.  

Folge für den Rechner: Monatsfristen nach ZPO ab dem Tag der Mitteilung (Schritt mit «BGE 150 III 367 E. 5.6»), kein
Hinweis «unklar» mehr. Der Fall aus E. 4.5 ist Test `test_bge_150_iii_367_e_4_5_und_5_6_klagefrist_209`.

#### BGE 138 III 610 (4A_297/2012 vom 9. Oktober 2012) – Zustellung im Stillstand, Monatsfrist ZPO 63
Quelle: https://relevancy.bger.ch/cgi-bin/JumpCGI?id=BGE_138_III_610
> E. 2.8: Die Zustellung erfolgte am 5. August 2011, so dass sowohl die Frist von 30 Tagen zur Berufung nach Art. 311 ZPO als auch die Frist von einem Monat nach Art. 63 Abs. 1 ZPO unter Berücksichtigung der Gerichtsferien vom 15. Juli bis und mit dem 15. August (Art. 145 Abs. 1 lit. b ZPO) am 16. August 2011, dem ersten Tag nach Ende des Stillstandes (Art. 146 Abs. 1 ZPO), zu laufen begannen. Die Frist von 30 Tagen zur Einreichung der Berufung endete am 14. September 2011, die Monatsfrist nach Art. 63 Abs. 1 ZPO dagegen am 16. September 2011, dem Tag, der dieselbe Zahl trägt wie der Tag, an dem die Frist zu laufen begann (Art. 142 Abs. 2 ZPO).  

Folge für den Rechner (er folgt diesem Urteil): Bei Zustellung im Stillstand beginnt die
Monatsfrist am ersten Tag nach dem Stillstand (ZPO 146 Abs. 1) und endet am Tag mit derselben Zahl (ZPO 142 Abs. 2):
5.8.2011 → 16.8. → 16.9.2011. Schritt mit «BGE 138 III 610 E. 2.8»; Hinweis «info» mit dem um einen Tag früheren
Datum nach der anderen Zählung (wegen BGE 150 III 367 E. 5.4.3). Test
`test_bge_138_iii_610_e_2_8_monatsfrist_ab_erstem_tag_nach_stillstand`. (Bis 2.12.2026 rechnete der Rechner ab dem
letzten Stillstandstag, 15.9.2011.)

## Bundesgerichtsentscheide (nachträglich an der Quelle geprüft)
Geprüft am 30.12.2026 auf servat.unibe.ch. Unten steht nur, was daraus wörtlich bzw. sinngemäss übernommen wurde;
die Regel im Programm wurde ohne eigene Lektüre der Volltexte eingebaut.

#### BGE 134 III 354 – Sperrfristen und Kündigungsfrist (OR 336c Abs. 2)
> E. 3.3: «Vielmehr ist diese Frist ausgehend vom Ende des Arbeitsverhältnisses zu bestimmen» und «An dieser
> Rechtsprechung ist daher festzuhalten».

Folge für den Rechner: Bei Endtermin Monatsende ist die massgebende Frist die letzten n Monate VOR dem Endtermin;
die Sperrtage werden darin gezählt. Fall des Entscheids (Kündigung 2.8.2006 auf 31.12.2006, drei Monate, schwanger ab
10.11.2006, gesperrt bis 22.11.2007): 52 Tage Rest → 13.1.2008 → 31.1.2008. **Offen:** Der Entscheid sagt nicht, was
mit einer Sperrfrist geschieht, die ganz zwischen Zugang und Beginn der rückwärts gerechneten Frist liegt. Ergeben
Vorwärts- und Rückwärtszählung verschiedene Enden, zeigt der Rechner das rückwärts gerechnete mit Hinweis «unklar»
und beiden Daten. Ohne Endtermin (wegbedungen) wird wie bisher ab Zugang gezählt.

#### BGE 144 III 152 – letzter Tag der Probezeit (OR 335b)
E. 4.4.3 (sinngemäss): Wird der Vertrag am Tag des Stellenantritts geschlossen, zählt dieser Tag nicht mit (Beginn
15.7., ein Monat: Ende 15.8.). Wurde der Vertrag früher geschlossen, liess das Gericht die Frage offen.

Folge für den Rechner: Er rechnet wie bisher (Beginn 15.7. → 14.8.) und nennt mit Hinweis «unklar» beide letzten Tage.
Ob der Vertrag am Tag des Stellenantritts geschlossen wurde, wird nicht abgefragt.

## OR – Obligationenrecht (SR 220)
Stand: 1. Oktober 2026. Quelle: https://fedlex.data.admin.ch/filestore/fedlex.data.admin.ch/eli/cc/27/317_321_377/20261001/de/html/fedlex-data-admin-ch-eli-cc-27-317_321_377-20261001-de-html-4.html

#### Art. 60
> Abs. 1: Der Anspruch auf Schadenersatz oder Genugtuung verjährt mit Ablauf von drei Jahren von dem Tage an gerechnet, an welchem der Geschädigte Kenntnis vom Schaden und von der Person des Ersatzpflichtigen erlangt hat, jedenfalls aber mit Ablauf von zehn Jahren, vom Tage an gerechnet, an welchem das schädigende Verhalten erfolgte oder aufhörte.  
> Abs. 1bis: Bei Tötung eines Menschen oder bei Körperverletzung verjährt der Anspruch auf Schadenersatz oder Genugtuung mit Ablauf von drei Jahren von dem Tage an gerechnet, an welchem der Geschädigte Kenntnis vom Schaden und von der Person des Ersatzpflichtigen erlangt hat, jedenfalls aber mit Ablauf von zwanzig Jahren, vom Tage an gerechnet, an welchem das schädigende Verhalten erfolgte oder aufhörte.  
> Abs. 2: Hat die ersatzpflichtige Person durch ihr schädigendes Verhalten eine strafbare Handlung begangen, so verjährt der Anspruch auf Schadenersatz oder Genugtuung ungeachtet der vorstehenden Absätze frühestens mit Eintritt der strafrechtlichen Verfolgungsverjährung. Tritt diese infolge eines erstinstanzlichen Strafurteils nicht mehr ein, so verjährt der Anspruch frühestens mit Ablauf von drei Jahren seit Eröffnung des Urteils.  
> Abs. 3: Ist durch die unerlaubte Handlung gegen den Verletzten eine Forderung begründet worden, so kann dieser die Erfüllung auch dann verweigern, wenn sein Anspruch aus der unerlaubten Handlung verjährt ist.  

#### Art. 77
> Abs. 1: Soll die Erfüllung einer Verbindlichkeit oder eine andere Rechtshandlung mit dem Ablaufe einer bestimmten Frist nach Abschluss des Vertrages erfolgen, so fällt ihr Zeitpunkt:  
> 1. wenn die Frist nach Tagen bestimmt ist, auf den letzten Tag der Frist, wobei der Tag, an dem der Vertrag geschlossen wurde, nicht mitgerechnet und, wenn die Frist auf acht oder 15 Tage lautet, nicht die Zeit von einer oder zwei Wochen verstanden wird, sondern volle acht oder 15 Tage;  
> 2. wenn die Frist nach Wochen bestimmt ist, auf denjenigen Tag der letzten Woche, der durch seinen Namen dem Tage des Vertragsabschlusses entspricht;  
> 3. wenn die Frist nach Monaten oder einem mehrere Monate umfassenden Zeitraume (Jahr, halbes Jahr, Vierteljahr) bestimmt ist, auf denjenigen Tag des letzten Monates, der durch seine Zahl dem Tage des Vertragsabschlusses entspricht, und, wenn dieser Tag in dem letzten Monate fehlt, auf den letzten Tag dieses Monates.  
> Der Ausdruck «halber Monat» wird einem Zeitraume von 15 Tagen gleichgeachtet, die, wenn eine Frist auf einen oder mehrere Monate und einen halben Monat lautet, zuletzt zu zählen sind.  
> Abs. 2: In gleicher Weise wird die Frist auch dann berechnet, wenn sie nicht von dem Tage des Vertragsabschlusses, sondern von einem andern Zeitpunkte an zu laufen hat.  
> Abs. 3: Soll die Erfüllung innerhalb einer bestimmten Frist geschehen, so muss sie vor deren Ablauf erfolgen.  

#### Art. 78
> Abs. 1: Fällt der Zeitpunkt der Erfüllung oder der letzte Tag einer Frist auf einen Sonntag oder auf einen andern am Erfüllungsorte staatlich anerkannten Feiertag, so gilt als Erfüllungstag oder als letzter Tag der Frist der nächstfolgende Werktag.  
> Abs. 2: Abweichende Vereinbarungen bleiben vorbehalten.  

#### Art. 127
> Mit Ablauf von zehn Jahren verjähren alle Forderungen, für die das Bundeszivilrecht nicht etwas anderes bestimmt.  

#### Art. 128
> Mit Ablauf von fünf Jahren verjähren die Forderungen:  
> 1. für Miet-, Pacht- und Kapitalzinse sowie für andere periodische Leistungen;  
> 2. aus Lieferung von Lebensmitteln, für Beköstigung und für Wirtsschulden;  
> 3. aus Handwerksarbeit, Kleinverkauf von Waren, ärztlicher Besorgung, Berufsarbeiten von Anwälten, Rechtsagenten, Prokuratoren und Notaren sowie aus dem Arbeitsverhältnis von Arbeitnehmern.  

#### Art. 130
> Abs. 1: Die Verjährung beginnt mit der Fälligkeit der Forderung.  
> Abs. 2: Ist eine Forderung auf Kündigung gestellt, so beginnt die Verjährung mit dem Tag, auf den die Kündigung zulässig ist.  

#### Art. 132
> Abs. 1: Bei der Berechnung der Frist ist der Tag, von dem an die Verjährung läuft, nicht mitzurechnen und die Verjährung erst dann als beendigt zu betrachten, wenn der letzte Tag unbenützt verstrichen ist.  
> Abs. 2: Im Übrigen gelten die Vorschriften für die Fristberechnungen bei der Erfüllung auch für die Verjährung.  

#### Art. 266a
> Abs. 1: Die Parteien können das unbefristete Mietverhältnis unter Einhaltung der gesetzlichen Fristen und Termine kündigen, sofern sie keine längere Frist oder keinen anderen Termin vereinbart haben.  
> Abs. 2: Halten die Parteien die Frist oder den Termin nicht ein, so gilt die Kündigung für den nächstmöglichen Termin.  

#### Art. 266c
> Bei der Miete von Wohnungen können die Parteien mit einer Frist von drei Monaten auf einen ortsüblichen Termin oder, wenn es keinen Ortsgebrauch gibt, auf Ende einer dreimonatigen Mietdauer kündigen.  

#### Art. 266l
> Abs. 1: Vermieter und Mieter von Wohn- und Geschäftsräumen müssen schriftlich kündigen.  
> Abs. 2: Der Vermieter muss mit einem Formular kündigen, das vom Kanton genehmigt ist und das angibt, wie der Mieter vorzugehen hat, wenn er die Kündigung anfechten oder eine Erstreckung des Mietverhältnisses verlangen will.  

#### Art. 266m
> Abs. 1: Dient die gemietete Sache als Wohnung der Familie, kann ein Ehegatte den Mietvertrag nur mit der ausdrücklichen Zustimmung des anderen kündigen.  
> Abs. 2: Kann der Ehegatte diese Zustimmung nicht einholen oder wird sie ihm ohne triftigen Grund verweigert, so kann er den Richter anrufen.  
> Abs. 3: Die gleiche Regelung gilt bei eingetragenen Partnerschaften sinngemäss.  

#### Art. 266n
> Die Kündigung durch den Vermieter sowie die Ansetzung einer Zahlungsfrist mit Kündigungsandrohung (Art. 257d) sind dem Mieter und seinem Ehegatten, seiner eingetragenen Partnerin oder seinem eingetragenen Partner separat zuzustellen.  

#### Art. 266o
> Die Kündigung ist nichtig, wenn sie den Artikeln 266l–266n nicht entspricht.  

#### Art. 335a
> Abs. 1: Für Arbeitgeber und Arbeitnehmer dürfen keine verschiedenen Kündigungsfristen festgesetzt werden; bei widersprechender Abrede gilt für beide die längere Frist.  
> Abs. 2: Hat der Arbeitgeber das Arbeitsverhältnis aus wirtschaftlichen Gründen gekündigt oder eine entsprechende Absicht kundgetan, so dürfen jedoch durch Abrede, Normalarbeitsvertrag oder Gesamtarbeitsvertrag für den Arbeitnehmer kürzere Kündigungsfristen vereinbart werden.  

#### Art. 335b
> Abs. 1: Das Arbeitsverhältnis kann während der Probezeit jederzeit mit einer Kündigungsfrist von sieben Tagen gekündigt werden; als Probezeit gilt der erste Monat eines Arbeitsverhältnisses.  
> Abs. 2: Durch schriftliche Abrede, Normalarbeitsvertrag oder Gesamtarbeitsvertrag können abweichende Vereinbarungen getroffen werden; die Probezeit darf jedoch auf höchstens drei Monate verlängert werden.  
> Abs. 3: Bei einer effektiven Verkürzung der Probezeit infolge Krankheit, Unfall oder Erfüllung einer nicht freiwillig übernommenen gesetzlichen Pflicht erfolgt eine entsprechende Verlängerung der Probezeit.  

#### Art. 335c
> Abs. 1: Das Arbeitsverhältnis kann im ersten Dienstjahr mit einer Kündigungsfrist von einem Monat, im zweiten bis und mit dem neunten Dienstjahr mit einer Frist von zwei Monaten und nachher mit einer Frist von drei Monaten je auf das Ende eines Monats gekündigt werden.  
> Abs. 2: Diese Fristen dürfen durch schriftliche Abrede, Normalarbeitsvertrag oder Gesamtarbeitsvertrag abgeändert werden; unter einen Monat dürfen sie jedoch nur durch Gesamtarbeitsvertrag und nur für das erste Dienstjahr herabgesetzt werden.  
> Abs. 3: Kündigt der Arbeitgeber das Arbeitsverhältnis und hat die Arbeitnehmerin oder der Arbeitnehmer vor Ende des Arbeitsverhältnisses Anspruch auf den Urlaub des andern Elternteils nach Artikel 329g, so wird die Kündigungsfrist um die noch nicht bezogenen Urlaubstage verlängert.  

#### Art. 336c
> Abs. 1: Nach Ablauf der Probezeit darf der Arbeitgeber das Arbeitsverhältnis nicht kündigen:  
> a. während die andere Partei schweizerischen obligatorischen Militär- oder Schutzdienst oder schweizerischen Zivildienst leistet, sowie, sofern die Dienstleistung mehr als elf Tage dauert, während vier Wochen vorher und nachher;  
> b. während der Arbeitnehmer ohne eigenes Verschulden durch Krankheit oder durch Unfall ganz oder teilweise an der Arbeitsleistung verhindert ist, und zwar im ersten Dienstjahr während 30 Tagen, ab zweitem bis und mit fünftem Dienstjahr während 90 Tagen und ab sechstem Dienstjahr während 180 Tagen;  
> c. während der Schwangerschaft und in den 16 Wochen nach der Niederkunft einer Arbeitnehmerin;  
> c[bis]. vor dem Ende des verlängerten Mutterschaftsurlaubs nach Artikel 329f Absatz 2;  
> c[ter]. zwischen dem Beginn des Urlaubs nach Artikel 329f Absatz 3 und dem letzten bezogenen Urlaubstag, längstens aber während drei Monaten ab dem Ende der Sperrfrist nach Buchstabe c;  
> c[quater]. solange der Anspruch auf Betreuungsurlaub nach Artikel 329i besteht, längstens aber während sechs Monaten ab dem Tag, an dem die Rahmenfrist zu laufen beginnt;  
> c[quinquies]. während des Urlaubs nach Artikel 329g[bis];  
> d. während der Arbeitnehmer mit Zustimmung des Arbeitgebers an einer von der zuständigen Bundesbehörde angeordneten Dienstleistung für eine Hilfsaktion im Ausland teilnimmt.  
> Abs. 2: Die Kündigung, die während einer der in Absatz 1 festgesetzten Sperrfristen erklärt wird, ist nichtig; ist dagegen die Kündigung vor Beginn einer solchen Frist erfolgt, aber die Kündigungsfrist bis dahin noch nicht abgelaufen, so wird deren Ablauf unterbrochen und erst nach Beendigung der Sperrfrist fortgesetzt.  
> Abs. 3: Gilt für die Beendigung des Arbeitsverhältnisses ein Endtermin, wie das Ende eines Monats oder einer Arbeitswoche, und fällt dieser nicht mit dem Ende der fortgesetzten Kündigungsfrist zusammen, so verlängert sich diese bis zum nächstfolgenden Endtermin.  

#### Art. 336d
> Abs. 1: Nach Ablauf der Probezeit darf der Arbeitnehmer das Arbeitsverhältnis nicht kündigen, wenn ein Vorgesetzter, dessen Funktionen er auszuüben vermag, oder der Arbeitgeber selbst unter den in Artikel 336c Absatz 1 Buchstabe a angeführten Voraussetzungen an der Ausübung der Tätigkeit verhindert ist und der Arbeitnehmer dessen Tätigkeit während der Verhinderung zu übernehmen hat.  
> Abs. 2: Artikel 336c Absätze 2 und 3 sind entsprechend anwendbar.  

#### Art. 201 (Mängelrüge)
> Abs. 1: Der Käufer soll, sobald es nach dem üblichen Geschäftsgange tunlich ist, die Beschaffenheit der empfangenen Sache prüfen und, falls sich Mängel ergeben, für die der Verkäufer Gewähr zu leisten hat, diesem sofort Anzeige machen.  
> Abs. 2: Versäumt dieses der Käufer, so gilt die gekaufte Sache als genehmigt, soweit es sich nicht um Mängel handelt, die bei der übungsgemässen Untersuchung nicht erkennbar waren.  
> Abs. 3: Ergeben sich später solche Mängel, so muss die Anzeige sofort nach der Entdeckung erfolgen, widrigenfalls die Sache auch rücksichtlich dieser Mängel als genehmigt gilt.  
> Abs. 4: Soweit Mängel einer Sache, die bestimmungsgemäss in ein unbewegliches Werk integriert worden ist, die Mangelhaftigkeit des Werks verursacht haben, sind diese innert 60 Tagen anzuzeigen. Mängel, die bei der übungsgemässen Untersuchung nicht erkennbar waren, sind innert 60 Tagen nach ihrer Entdeckung anzuzeigen. Die Vereinbarung kürzerer Fristen ist unwirksam.  

Abs. 4 eingefügt durch BG vom 20.12.2024 (Baumängel), in Kraft seit 1.1.2026 (AS 2025 270).

#### Art. 202 Abs. 1 (Viehhandel; nur als Hinweis)
> Enthält beim Handel mit Vieh die schriftliche Zusicherung keine Fristbestimmung und handelt es sich nicht um Gewährleistung für Trächtigkeit, so haftet der Verkäufer dem Käufer nur, wenn der Mangel binnen neun Tagen, von der Übergabe oder vom Annahmeverzug an gerechnet, entdeckt und angezeigt wird, und wenn binnen der gleichen Frist bei der zuständigen Behörde die Untersuchung des Tieres durch Sachverständige verlangt wird.  

#### Art. 210 (Verjährung der Gewährleistung)
> Abs. 1: Die Klagen auf Gewährleistung wegen Mängel der Sache verjähren mit Ablauf von zwei Jahren nach deren Ablieferung an den Käufer, selbst wenn dieser die Mängel erst später entdeckt, es sei denn, dass der Verkäufer eine Haftung auf längere Zeit übernommen hat.  
> Abs. 2: Die Frist beträgt fünf Jahre, soweit Mängel einer Sache, die bestimmungsgemäss in ein unbewegliches Werk integriert worden ist, die Mangelhaftigkeit des Werkes verursacht haben.  
> Abs. 3: Für Kulturgüter im Sinne von Artikel 2 Absatz 1 des Kulturgütertransfergesetzes vom 20. Juni 2003 verjährt die Klage ein Jahr, nachdem der Käufer den Mangel entdeckt hat, in jedem Fall jedoch 30 Jahre nach dem Vertragsabschluss.  
> Abs. 4: Eine Vereinbarung über die Verkürzung der Verjährungsfrist ist ungültig, wenn:  
> a. sie die Verjährungsfrist auf weniger als zwei Jahre, bei gebrauchten Sachen auf weniger als ein Jahr verkürzt;  
> b. die Sache für den persönlichen oder familiären Gebrauch des Käufers bestimmt ist; und  
> c. der Verkäufer im Rahmen seiner beruflichen oder gewerblichen Tätigkeit handelt.  
> Abs. 5: Die Einreden des Käufers wegen vorhandener Mängel bleiben bestehen, wenn innerhalb der Verjährungsfrist die vorgeschriebene Anzeige an den Verkäufer gemacht worden ist.  
> Abs. 6: Der Verkäufer kann die Verjährung nicht geltend machen, wenn ihm eine absichtliche Täuschung des Käufers nachgewiesen wird. Dies gilt nicht für die 30-jährige Frist gemäss Absatz 3.  

## ZPO – Zivilprozessordnung (SR 272)
Stand: 1. Juli 2026. Quelle: https://fedlex.data.admin.ch/filestore/fedlex.data.admin.ch/eli/cc/2010/262/20260701/de/html/fedlex-data-admin-ch-eli-cc-2010-262-20260701-de-html-3.html

#### Art. 138 Form
> Abs. 1: Die Zustellung von Vorladungen, Verfügungen und Entscheiden erfolgt durch eingeschriebene Postsendung oder auf andere Weise gegen Empfangsbestätigung.  
> Abs. 2: Sie ist erfolgt, wenn die Sendung von der Adressatin oder vom Adressaten oder von einer angestellten oder im gleichen Haushalt lebenden, mindestens 16 Jahre alten Person entgegengenommen wurde. Vorbehalten bleiben Anweisungen des Gerichts, eine Urkunde dem Adressaten oder der Adressatin persönlich zuzustellen.  
> Abs. 3: Sie gilt zudem als erfolgt:  
> a. bei einer eingeschriebenen Postsendung, die nicht abgeholt worden ist: am siebten Tag nach dem erfolglosen Zustellungsversuch, sofern die Person mit einer Zustellung rechnen musste;  
> b. bei persönlicher Zustellung, wenn die Adressatin oder der Adressat die Annahme verweigert und dies von der überbringenden Person festgehalten wird: am Tag der Weigerung.  
> Abs. 4: Andere Sendungen kann das Gericht durch gewöhnliche Post zustellen.  

#### Art. 142 Beginn und Berechnung
> Abs. 1: Fristen, die durch eine Mitteilung oder den Eintritt eines Ereignisses ausgelöst werden, beginnen am folgenden Tag zu laufen.  
> Abs. 1bis: Erfolgt die Zustellung einer Sendung an einem Samstag, einem Sonntag oder einem am Gerichtsort vom Bundesrecht oder vom kantonalen Recht anerkannten Feiertag durch gewöhnliche Post (Art. 138 Abs. 4), so gilt die Mitteilung nach Absatz 1 am nächsten Werktag als erfolgt.  
> Abs. 2: Berechnet sich eine Frist nach Monaten, so endet sie im letzten Monat an dem Tag, der dieselbe Zahl trägt wie der Tag, an dem die Frist zu laufen begann. Fehlt der entsprechende Tag, so endet die Frist am letzten Tag des Monats.  
> Abs. 3: Fällt der letzte Tag einer Frist auf einen Samstag, einen Sonntag oder einen am Gerichtsort vom Bundesrecht oder vom kantonalen Recht anerkannten Feiertag, so endet sie am nächsten Werktag.  

#### Art. 143 Einhaltung
> Abs. 1: Eingaben müssen spätestens am letzten Tag der Frist beim Gericht eingereicht oder zu dessen Handen der Schweizerischen Post oder einer schweizerischen diplomatischen oder konsularischen Vertretung übergeben werden.  
> Abs. 1bis: Eingaben, die innert der Frist irrtümlich bei einem unzuständigen schweizerischen Gericht eingereicht werden, gelten als rechtzeitig eingereicht. Ist ein anderes Gericht in der Schweiz zuständig, leitet das unzuständige Gericht die Eingabe von Amtes wegen weiter.  
> Abs. 2: Bei elektronischer Einreichung ist für die Wahrung einer Frist der Zeitpunkt massgebend, in dem die Quittung ausgestellt wird, die bestätigt, dass alle Schritte abgeschlossen sind, die auf der Seite der Partei für die Übermittlung notwendig sind.  
> Abs. 3: Die Frist für eine Zahlung an das Gericht ist eingehalten, wenn der Betrag spätestens am letzten Tag der Frist zugunsten des Gerichts der Schweizerischen Post übergeben oder einem Post- oder Bankkonto in der Schweiz belastet worden ist.  

#### Art. 144 Erstreckung
> Abs. 1: Gesetzliche Fristen können nicht erstreckt werden.  
> Abs. 2: Gerichtliche Fristen können aus zureichenden Gründen erstreckt werden, wenn das Gericht vor Fristablauf darum ersucht wird.  

#### Art. 145 Stillstand der Fristen
> Abs. 1: Gesetzliche und gerichtliche Fristen stehen still:  
> a. vom siebten Tag vor Ostern bis und mit dem siebten Tag nach Ostern;  
> b. vom 15. Juli bis und mit dem 15. August;  
> c. vom 18. Dezember bis und mit dem 2. Januar.  
> Abs. 2: Dieser Fristenstillstand gilt nicht für:  
> a. das Schlichtungsverfahren;  
> b. das summarische Verfahren.  
> Abs. 3: Die Parteien sind auf die Ausnahmen nach Absatz 2 hinzuweisen.  
> Abs. 4: Die Bestimmungen dieses Gesetzes über den Stillstand der Fristen sind für alle Klagen nach dem SchKG, die vor einem Gericht einzureichen sind, anwendbar. Sie sind für die Beschwerde vor der Aufsichtsbehörde nicht anwendbar.  

#### Art. 146 Wirkungen des Stillstandes
> Abs. 1: Bei Zustellung während des Stillstandes beginnt der Fristenlauf am ersten Tag nach Ende des Stillstandes.  
> Abs. 2: Während des Stillstandes der Fristen finden keine Gerichtsverhandlungen statt, es sei denn, die Parteien seien einverstanden.  

#### Art. 239 Eröffnung und Begründung
> Abs. 2: Eine schriftliche Begründung ist nachzuliefern, wenn eine Partei dies innert zehn Tagen seit der Eröffnung des Entscheides verlangt. Wird keine Begründung verlangt, so gilt dies als Verzicht auf die Anfechtung des Entscheides mit Berufung oder Beschwerde.  

#### Art. 308 Anfechtbare Entscheide
> Abs. 1: Mit Berufung sind anfechtbar: a. erstinstanzliche End- und Zwischenentscheide; b. erstinstanzliche Entscheide über vorsorgliche Massnahmen.  
> Abs. 2: In vermögensrechtlichen Angelegenheiten ist die Berufung nur zulässig, wenn der Streitwert der zuletzt aufrechterhaltenen Rechtsbegehren mindestens 10 000 Franken beträgt.  

#### Art. 311 Einreichen der Berufung
> Abs. 1: Die Berufung ist bei der Rechtsmittelinstanz innert 30 Tagen seit Zustellung des begründeten Entscheides beziehungsweise seit der nachträglichen Zustellung der Entscheidbegründung (Art. 239) schriftlich und begründet einzureichen.  
> Abs. 2: Der angefochtene Entscheid ist beizulegen.  

#### Art. 314 Summarisches Verfahren
> Abs. 1: Gegen einen im summarischen Verfahren ergangenen Entscheid beträgt die Frist zur Einreichung der Berufung und zur Berufungsantwort je zehn Tage. Die Anschlussberufung ist unzulässig.  
> Abs. 2: Bei familienrechtlichen Streitigkeiten nach den Artikeln 271, 276, 302 und 305 beträgt die Frist zur Einreichung der Berufung und der Berufungsantwort je 30 Tage. Die Anschlussberufung ist zulässig.  

#### Art. 319 Anfechtungsobjekt
> Mit Beschwerde sind anfechtbar: a. nicht berufungsfähige erstinstanzliche Endentscheide, Zwischenentscheide und Entscheide über vorsorgliche Massnahmen; b. andere erstinstanzliche Entscheide und prozessleitende Verfügungen: 1. in den vom Gesetz bestimmten Fällen, 2. wenn durch sie ein nicht leicht wiedergutzumachender Nachteil droht; c. Fälle von Rechtsverzögerung.  

#### Art. 321 Einreichen der Beschwerde
> Abs. 1: Die Beschwerde ist bei der Rechtsmittelinstanz innert 30 Tagen seit der Zustellung des begründeten Entscheides oder seit der nachträglichen Zustellung der Entscheidbegründung (Art. 239) schriftlich und begründet einzureichen.  
> Abs. 2: Wird ein im summarischen Verfahren ergangener Entscheid oder werden andere erstinstanzliche Entscheide und prozessleitende Verfügungen angefochten, so beträgt die Beschwerdefrist zehn Tage, sofern das Gesetz nichts anderes bestimmt.  
> Abs. 3: Der angefochtene Entscheid oder die angefochtene prozessleitende Verfügung ist beizulegen, soweit die Partei sie in Händen hat.  
> Abs. 4: Gegen Rechtsverzögerung kann jederzeit Beschwerde eingereicht werden.  

## SchKG – Schuldbetreibung und Konkurs (SR 281.1)
Stand: 1. Januar 2026. Quelle: https://fedlex.data.admin.ch/filestore/fedlex.data.admin.ch/eli/cc/11/529_488_529/20260101/de/html/fedlex-data-admin-ch-eli-cc-11-529_488_529-20260101-de-html-3.html

#### Art. 17
> Abs. 1: Mit Ausnahme der Fälle, in denen dieses Gesetz den Weg der gerichtlichen Klage vorschreibt, kann gegen jede Verfügung eines Betreibungs- oder eines Konkursamtes bei der Aufsichtsbehörde wegen Gesetzesverletzung oder Unangemessenheit Beschwerde geführt werden.  
> Abs. 2: Die Beschwerde muss binnen zehn Tagen seit dem Tage, an welchem der Beschwerdeführer von der Verfügung Kenntnis erhalten hat, angebracht werden.  
> Abs. 3: Wegen Rechtsverweigerung oder Rechtsverzögerung kann jederzeit Beschwerde geführt werden.  
> Abs. 4: Das Amt kann bis zu seiner Vernehmlassung die angefochtene Verfügung in Wiedererwägung ziehen. Trifft es eine neue Verfügung, so eröffnet es sie unverzüglich den Parteien und setzt die Aufsichtsbehörde in Kenntnis.  

#### Art. 31
> Für die Berechnung, die Einhaltung und den Lauf der Fristen gelten die Bestimmungen der Zivilprozessordnung vom 19. Dezember 2008 (ZPO), sofern dieses Gesetz nichts anderes bestimmt.  

#### Art. 56
> Abs. 1: Ausser im Arrestverfahren oder wenn es sich um unaufschiebbare Massnahmen zur Erhaltung von Vermögensgegenständen handelt, dürfen Betreibungshandlungen nicht vorgenommen werden:  
> 1. in den geschlossenen Zeiten, nämlich zwischen 20 Uhr und 7 Uhr sowie an Sonntagen und staatlich anerkannten Feiertagen;  
> 2. während der Betreibungsferien, nämlich sieben Tage vor und sieben Tage nach Ostern und Weihnachten sowie vom 15. Juli bis zum 31. Juli; in der Wechselbetreibung gibt es keine Betreibungsferien;  
> 3. gegen einen Schuldner, dem der Rechtsstillstand (Art. 57–62) gewährt ist.  
> Abs. 2: Für die Klagen nach diesem Gesetz, die vor einem Gericht einzureichen sind, sind ausschliesslich die Bestimmungen der ZPO über den Stillstand der Fristen anwendbar.  

#### Art. 63
> Betreibungsferien und Rechtsstillstand hemmen den Fristenlauf nicht. Fällt jedoch für den Schuldner, den Gläubiger oder den Dritten das Ende einer Frist in die Zeit der Betreibungsferien oder des Rechtsstillstandes, so wird die Frist bis zum dritten Tag nach deren Ende verlängert. Bei der Berechnung der Frist von drei Tagen werden Samstag und Sonntag sowie staatlich anerkannte Feiertage nicht mitgezählt.  

#### Art. 74
> Abs. 1: Will der Betriebene Rechtsvorschlag erheben, so hat er dies sofort dem Überbringer des Zahlungsbefehls oder innert zehn Tagen nach der Zustellung dem Betreibungsamt mündlich oder schriftlich zu erklären.  
> Abs. 2: Bestreitet der Betriebene die Forderung nur teilweise, so hat er den bestrittenen Betrag genau anzugeben; unterlässt er dies, so gilt die ganze Forderung als bestritten.  
> Abs. 3: Die Erklärung des Rechtsvorschlags ist dem Betriebenen auf Verlangen gebührenfrei zu bescheinigen.  

#### Art. 75
> Abs. 1: Der Rechtsvorschlag bedarf keiner Begründung. Wer ihn trotzdem begründet, verzichtet damit nicht auf weitere Einreden.  
> Abs. 2: Bestreitet der Schuldner, zu neuem Vermögen gekommen zu sein (Art. 265, 265a), so hat er dies im Rechtsvorschlag ausdrücklich zu erklären; andernfalls ist diese Einrede verwirkt.  
> Abs. 3: Vorbehalten bleiben die Bestimmungen über den nachträglichen Rechtsvorschlag (Art. 77) und über den Rechtsvorschlag in der Wechselbetreibung (Art. 179 Abs. 1).  

#### Art. 77 (nur als Hinweis, nicht berechnet)
> Abs. 1: Wechselt während des Betreibungsverfahrens der Gläubiger, so kann der Betriebene einen Rechtsvorschlag noch nachträglich bis zur Verteilung oder Konkurseröffnung anbringen.  
> Abs. 2: Der Betriebene muss den Rechtsvorschlag innert zehn Tagen, nachdem er vom Gläubigerwechsel Kenntnis erhalten hat, beim Richter des Betreibungsortes schriftlich und begründet anbringen und die Einreden gegen den neuen Gläubiger glaubhaft machen.  

#### Art. 179
> Abs. 1: Der Schuldner kann beim Betreibungsamt innert fünf Tagen nach Zustellung des Zahlungsbefehls schriftlich Rechtsvorschlag erheben; dabei muss er darlegen, dass eine der Voraussetzungen nach Artikel 182 erfüllt ist. Auf Verlangen bescheinigt ihm das Betreibungsamt die Einreichung des Rechtsvorschlags gebührenfrei.  

Folge für den Rechner: In der Wechselbetreibung beträgt die Frist für den Rechtsvorschlag fünf Tage (Meilenstein 1 rechnete
dort fälschlich zehn Tage; korrigiert in Meilenstein 2).

## BGG – Bundesgerichtsgesetz (SR 173.110) und StPO – Strafprozessordnung (SR 312.0)
Eigene Fristarten seit 2.12.2026 (`rechner.bgg`, `rechner.stpo`; Tests `tests/bgg_stpo.rs`). Abgerufen am
2.12.2026 über den fedlex-Dateispeicher (neueste Fassung laut SPARQL mit Anwendungsdatum bis 2.12.2026); die
Artikel 47, 48, 100 Abs. 2 und 4 (BGG) sowie 85, 88, 91, 94, 354 und 399 Abs. 3 (StPO) am selben Tag aus denselben
Dateien nachgetragen.

Folge für den Rechner:
- BGG: Beginn am Folgetag (44 Abs. 1), Zustellfiktion am siebenten Tag nach dem ersten erfolglosen Versuch (44 Abs. 2,
  «spätestens»: frühere Abholung als Eingabe), Ende am nächsten Werktag (45 Abs. 1), Stillstand mit denselben drei
  Zeiten wie ZPO 145 Abs. 1 (46 Abs. 1), ausser in den Verfahren nach 46 Abs. 2 lit. a–e (Wahl in der Eingabe; die
  Vorlagen nach 100 Abs. 2 lit. b, Abs. 3 lit. a, b und Abs. 4 setzen die zugehörige Ausnahme selbst). Mitteilung im
  Stillstand: die Frist «steht still», erster gezählter Tag ist der Tag nach dem Stillstand. Nur Tagesfristen.
- StPO: Beginn am Folgetag (90 Abs. 1), Ende am nächsten Werktag (90 Abs. 2), keine Gerichtsferien (89 Abs. 2),
  Zustellfiktion (85 Abs. 4 lit. a), Annahmeverweigerung (85 Abs. 4 lit. b), Amtsblatt (88 Abs. 2). Nur Tagesfristen.
- Feiertage: Kanton der Partei bzw. Vertretung (BGG 45 Abs. 2, StPO 90 Abs. 2), Liste für Fristen nach ZPO, falls der
  Kanton eine eigene hat. LU (JusG § 76) und NW (Gerichtsgesetz Art. 69 Abs. 1) nennen StPO 90 ausdrücklich; sonst
  und für das BGG Hinweis «unklar».

BGG Stand: 1. April 2026. Quelle: https://fedlex.data.admin.ch/filestore/fedlex.data.admin.ch/eli/cc/2006/218/20260401/de/html/fedlex-data-admin-ch-eli-cc-2006-218-20260401-de-html-2.html

#### BGG Art. 44 Beginn
> Abs. 1: Fristen, die durch eine Mitteilung oder den Eintritt eines Ereignisses ausgelöst werden, beginnen am folgenden Tag zu laufen.  
> Abs. 2: Eine Mitteilung, die nur gegen Unterschrift des Adressaten oder der Adressatin oder einer anderen berechtigten Person überbracht wird, gilt spätestens am siebenten Tag nach dem ersten erfolglosen Zustellungsversuch als erfolgt.  

#### BGG Art. 45 Ende
> Abs. 1: Ist der letzte Tag der Frist ein Samstag, ein Sonntag oder ein vom Bundesrecht oder vom kantonalen Recht anerkannter Feiertag, so endet sie am nächstfolgenden Werktag.  
> Abs. 2: Massgebend ist das Recht des Kantons, in dem die Partei oder ihr Vertreter beziehungsweise ihre Vertreterin den Wohnsitz oder den Sitz hat.  

#### BGG Art. 46 Stillstand
> Abs. 1: Gesetzlich oder richterlich nach Tagen bestimmte Fristen stehen still:  
> a. vom siebenten Tag vor Ostern bis und mit dem siebenten Tag nach Ostern;  
> b. vom 15. Juli bis und mit dem 15. August;  
> c. vom 18. Dezember bis und mit dem 2. Januar.  
> Abs. 2: Absatz 1 gilt nicht in Verfahren betreffend:  
> a. die aufschiebende Wirkung und andere vorsorgliche Massnahmen;  
> b. die Wechselbetreibung;  
> c. Stimmrechtssachen (Art. 82 Bst. c);  
> d. die internationale Rechtshilfe in Strafsachen und die internationale Amtshilfe in Steuersachen;  
> e. die öffentlichen Beschaffungen.  

#### BGG Art. 47 Erstreckung
> Abs. 1: Gesetzlich bestimmte Fristen können nicht erstreckt werden.  
> Abs. 2: Richterlich bestimmte Fristen können aus zureichenden Gründen erstreckt werden, wenn das Gesuch vor Ablauf der Frist gestellt worden ist.  

#### BGG Art. 48 Einhaltung
> Abs. 1: Eingaben müssen spätestens am letzten Tag der Frist beim Bundesgericht eingereicht oder zu dessen Handen der Schweizerischen Post oder einer schweizerischen diplomatischen oder konsularischen Vertretung übergeben werden.  
> Abs. 2: Im Falle der elektronischen Einreichung ist für die Wahrung einer Frist der Zeitpunkt massgebend, in dem die Quittung ausgestellt wird, die bestätigt, dass alle Schritte abgeschlossen sind, die auf der Seite der Partei für die Übermittlung notwendig sind.  
> Abs. 3: Die Frist gilt auch als gewahrt, wenn die Eingabe rechtzeitig bei der Vorinstanz oder bei einer unzuständigen eidgenössischen oder kantonalen Behörde eingereicht worden ist. Die Eingabe ist unverzüglich dem Bundesgericht zu übermitteln.  

#### BGG Art. 100 Abs. 1–5 (Auszug)
> Abs. 1: Die Beschwerde gegen einen Entscheid ist innert 30 Tagen nach der Eröffnung der vollständigen Ausfertigung beim Bundesgericht einzureichen.  
> Abs. 2: Die Beschwerdefrist beträgt zehn Tage:  
> a. bei Entscheiden der kantonalen Aufsichtsbehörden in Schuldbetreibungs- und Konkurssachen;  
> b. bei Entscheiden auf den Gebieten der internationalen Rechtshilfe in Strafsachen und der internationalen Amtshilfe in Steuersachen;  
> c. bei Entscheiden über die Rückgabe eines Kindes nach dem Europäischen Übereinkommen vom 20. Mai 1980 über die Anerkennung und Vollstreckung von Entscheidungen über das Sorgerecht für Kinder und die Wiederherstellung des Sorgerechts oder nach dem Übereinkommen vom 25. Oktober 1980 über die zivilrechtlichen Aspekte internationaler Kindesentführung;  
> d. bei Entscheiden des Bundespatentgerichts über die Erteilung einer Lizenz nach Artikel 40d des Patentgesetzes vom 25. Juni 1954.  
> Abs. 3: Die Beschwerdefrist beträgt fünf Tage:  
> a. bei Entscheiden der kantonalen Aufsichtsbehörden in Schuldbetreibungs- und Konkurssachen im Rahmen der Wechselbetreibung;  
> b. bei Entscheiden der Kantonsregierungen über Beschwerden gegen eidgenössische Abstimmungen.  
> Abs. 4: Bei Entscheiden der Kantonsregierungen über Beschwerden gegen die Nationalratswahlen beträgt die Beschwerdefrist drei Tage.  
> Abs. 5: Bei Beschwerden wegen interkantonaler Kompetenzkonflikte beginnt die Beschwerdefrist spätestens dann zu laufen, wenn in beiden Kantonen Entscheide getroffen worden sind, gegen welche beim Bundesgericht Beschwerde geführt werden kann.  

StPO Stand: 1. April 2025. Quelle: https://fedlex.data.admin.ch/filestore/fedlex.data.admin.ch/eli/cc/2010/267/20250401/de/html/fedlex-data-admin-ch-eli-cc-2010-267-20250401-de-html-4.html

#### StPO Art. 85 Abs. 2–4 Form der Mitteilungen und der Zustellung
> Abs. 2: Die Zustellung erfolgt durch eingeschriebene Postsendung oder auf andere Weise gegen Empfangsbestätigung, insbesondere durch die Polizei.  
> Abs. 3: Sie ist erfolgt, wenn die Sendung von der Adressatin oder dem Adressaten oder von einer angestellten oder im gleichen Haushalt lebenden, mindestens 16 Jahre alten Person entgegengenommen wurde. Vorbehalten bleiben Anweisungen der Strafbehörden, eine Mitteilung der Adressatin oder dem Adressaten persönlich zuzustellen.  
> Abs. 4: Sie gilt zudem als erfolgt:  
> a. bei einer eingeschriebenen Postsendung, die nicht abgeholt worden ist: am siebten Tag nach dem erfolglosen Zustellungsversuch, sofern die Person mit einer Zustellung rechnen musste;  
> b. bei persönlicher Zustellung, wenn die Adressatin oder der Adressat die Annahme verweigert und dies von der Überbringerin oder dem Überbringer festgehalten wird: am Tag der Weigerung.  

#### StPO Art. 88 Abs. 1, 2 Öffentliche Bekanntmachung
> Abs. 1: Die Zustellung erfolgt durch Veröffentlichung in dem durch den Bund oder den Kanton bezeichneten Amtsblatt, wenn: a. der Aufenthaltsort der Adressatin oder des Adressaten unbekannt ist und trotz zumutbarer Nachforschungen nicht ermittelt werden kann; b. eine Zustellung unmöglich ist oder mit ausserordentlichen Umtrieben verbunden wäre; c. eine Partei oder ihr Rechtsbeistand mit Wohnsitz, gewöhnlichem Aufenthaltsort oder Sitz im Ausland kein Zustellungsdomizil in der Schweiz bezeichnet hat.  
> Abs. 2: Die Zustellung gilt am Tag der Veröffentlichung als erfolgt.  

#### StPO Art. 89 Allgemeine Bestimmungen
> Abs. 1: Gesetzliche Fristen können nicht erstreckt werden.  
> Abs. 2: Im Strafverfahren gibt es keine Gerichtsferien.  

#### StPO Art. 90 Beginn und Berechnung der Fristen
> Abs. 1: Fristen, die durch eine Mitteilung oder den Eintritt eines Ereignisses ausgelöst werden, beginnen am folgenden Tag zu laufen.  
> Abs. 2: Fällt der letzte Tag der Frist auf einen Samstag, einen Sonntag oder einen vom Bundesrecht oder vom kantonalen Recht anerkannten Feiertag, so endet sie am nächstfolgenden Werktag. Massgebend ist das Recht des Kantons, in dem die Partei oder ihr Rechtsbeistand den Wohnsitz oder den Sitz hat.  

#### StPO Art. 91 Abs. 1–4 Einhaltung von Fristen
> Abs. 1: Die Frist ist eingehalten, wenn die Verfahrenshandlung spätestens am letzten Tag bei der zuständigen Behörde vorgenommen wird.  
> Abs. 2: Eingaben müssen spätestens am letzten Tag der Frist bei der Strafbehörde abgegeben oder zu deren Handen der Schweizerischen Post, einer schweizerischen diplomatischen oder konsularischen Vertretung oder, im Falle von inhaftierten Personen, der Anstaltsleitung übergeben werden.  
> Abs. 3: Bei elektronischer Einreichung ist für die Wahrung einer Frist der Zeitpunkt massgebend, in dem die Quittung ausgestellt wird, die bestätigt, dass alle Schritte abgeschlossen sind, die auf der Seite der Partei für die Übermittlung notwendig sind.  
> Abs. 4: Die Frist gilt auch dann als gewahrt, wenn die Eingabe spätestens am letzten Tag der Frist bei einer nicht zuständigen schweizerischen Behörde eingeht. Diese leitet die Eingabe unverzüglich an die zuständige Strafbehörde weiter.  

#### StPO Art. 94 Abs. 2 Wiederherstellung (Auszug)
> Abs. 2: Das Gesuch ist innert 30 Tagen nach Wegfall des Säumnisgrundes schriftlich und begründet bei der Behörde zu stellen, bei welcher die versäumte Verfahrenshandlung hätte vorgenommen werden sollen. Innert der gleichen Frist muss die versäumte Verfahrenshandlung nachgeholt werden.  

#### StPO Art. 354 Abs. 1, Art. 396 und Art. 399 Abs. 1, 3 (Auszug)
> Art. 354 Abs. 1: Gegen den Strafbefehl können bei der Staatsanwaltschaft innert 10 Tagen schriftlich Einsprache erheben: a. die beschuldigte Person; abis. die Privatklägerschaft; b. weitere Betroffene; c. soweit vorgesehen die Ober- oder Generalstaatsanwaltschaft des Bundes oder des betreffenden Kantons im jeweiligen eidgenössischen oder kantonalen Verfahren.  
> Art. 396 Abs. 1: Die Beschwerde gegen schriftlich oder mündlich eröffnete Entscheide ist innert 10 Tagen schriftlich und begründet bei der Beschwerdeinstanz einzureichen.  
> Art. 396 Abs. 2: Beschwerden wegen Rechtsverweigerung oder Rechtsverzögerung sind an keine Frist gebunden.  
> Art. 399 Abs. 1: Die Berufung ist dem erstinstanzlichen Gericht innert 10 Tagen seit Eröffnung des Urteils schriftlich oder mündlich zu Protokoll anzumelden.  
> Art. 399 Abs. 3 (Satz 1): Die Partei, die Berufung angemeldet hat, reicht dem Berufungsgericht innert 20 Tagen seit der Zustellung des begründeten Urteils eine schriftliche Berufungserklärung ein.  

## BV – Bundesverfassung (SR 101)
Stand: 3. März 2024. Quelle: https://fedlex.data.admin.ch/filestore/fedlex.data.admin.ch/eli/cc/1999/404/20240303/de/html/fedlex-data-admin-ch-eli-cc-1999-404-20240303-de-html-10.html

#### Art. 110 Arbeit*
> Abs. 1: Der Bund kann Vorschriften erlassen über:  
> a. den Schutz der Arbeitnehmerinnen und Arbeitnehmer;  
> b. das Verhältnis zwischen Arbeitgeber- und Arbeitnehmerseite, insbesondere über die gemeinsame Regelung betrieblicher und beruflicher Angelegenheiten;  
> c. die Arbeitsvermittlung;  
> d. die Allgemeinverbindlicherklärung von Gesamtarbeitsverträgen.  
> Abs. 2: Gesamtarbeitsverträge dürfen nur allgemeinverbindlich erklärt werden, wenn sie begründeten Minderheitsinteressen und regionalen Verschiedenheiten angemessen Rechnung tragen und die Rechtsgleichheit sowie die Koalitionsfreiheit nicht beeinträchtigen.  
> Abs. 3: Der 1. August ist Bundesfeiertag. Er ist arbeitsrechtlich den Sonntagen gleichgestellt und bezahlt.  

## Bundesgesetz über den Fristenlauf an Samstagen (SR 173.110.3)
Stand: 3. Oktober 1963. Quelle: https://fedlex.data.admin.ch/filestore/fedlex.data.admin.ch/eli/cc/1963/819_815_843/19631003/de/html/fedlex-data-admin-ch-eli-cc-1963-819_815_843-19631003-de-html-6.html

#### Art. 1
> Hinsichtlich der gesetzlichen Fristen des eidgenössischen Rechts und der kraft eidgenössischen Rechts von Behörden angesetzten Fristen wird der Samstag einem anerkannten Feiertag gleichgestellt.

## Kanton Luzern: Gesetz über die Ruhetage und die Öffnungs- und Schliessungszeiten der Verkaufsgeschäfte (SRL 855)
Vom 23. November 1987, Stand 27. September 2026. Quelle: PDF der Luzerner Gesetzessammlung, https://lu.lexwork.naz.ch/de/dta/855.pdf
(LexWork-Plattform hinter srl.lu.ch; dass diese URL die amtliche Quelle ist, ist nicht gesondert geprüft).

#### § 1a Öffentliche Ruhetage
> Abs. 1: Öffentliche Ruhetage sind:  
> a. die Sonntage,  
> b. Neujahr, Karfreitag, Auffahrt, Fronleichnam, Bundesfeiertag, Mariä Himmelfahrt, Allerheiligen, Mariä Empfängnis, Weihnachten und Stefanstag,  
> c. der Josefstag und der Tag des in den Kirchgemeinden bezeichneten Patroziniumsfestes, wenn sie von den Einwohnergemeinden zu öffentlichen Ruhetagen erklärt werden.  
> Abs. 2: Die öffentlichen Ruhetage gemäss Absatz 1a und b gelten für das ganze Kantonsgebiet, diejenigen gemäss Absatz 1c für das Gebiet der betreffenden Einwohnergemeinde.  
> Abs. 3: Neujahr, Karfreitag, Auffahrt, Fronleichnam, Mariä Himmelfahrt, Allerheiligen, Weihnachten und Stefanstag gelten als Feiertage im Sinne des Bundesgesetzes über die Arbeit in Industrie, Gewerbe und Handel (Arbeitsgesetz) vom 13. März 1964.

Folge für den Rechner: Für Fristen nach OR (OR 78, OR 132 Abs. 2) sind Ostermontag, Pfingstmontag und der 2. Januar in
Luzern **keine** Feiertage. Für Fristen nach ZPO und SchKG gilt dagegen JusG § 76 (unten). Bewegliche Feiertage aus dem Osterdatum (gregorianisch): Karfreitag = Ostern − 2,
Auffahrt = Ostern + 39, Fronleichnam = Ostern + 60 Tage.

Pfingstmontag = Ostern + 50, Freitag nach Auffahrt = Ostern + 40.

## Kantonale Feiertage (alle 26 Kantone)
Abgerufen am 1.12.2026 aus der amtlichen Sammlung des Kantons (meist LexWork). Wortlaut aus den heruntergeladenen
Dateien gelesen. Umsetzung: `src/kantone_daten.rs`. Zwei Listen je Kanton, wo das kantonale Recht sie trennt:
- **OR** (OR 78 Abs. 1, OR 132 Abs. 2: «staatlich anerkannter Feiertag» am Erfüllungsort): öffentliche Ruhetage bzw.
  anerkannte Feiertage.
- **ZPO** (ZPO 142 Abs. 3: «vom Bundesrecht oder vom kantonalen Recht anerkannter Feiertag»; über SchKG 31 auch
  Betreibungsfristen): eigene Liste im Justiz-/Prozessrecht, wenn vorhanden. Für SchKG 56 und 63 Satz 3 bleibt es bei
  dieser Liste (so entschieden am 2.12.2026; der Hinweis dazu ist seither «info» statt «unklar», Rechtsprechung nicht
  gelesen). BGG 45 und StPO 90 Abs. 2: ebenfalls diese Liste (siehe Abschnitt BGG/StPO).

Der Bundesfeiertag zählt immer (BV Art. 110 Abs. 3). «Ungeprüft» heisst: gezählt, aber Widerspruch zwischen kantonalen
Erlassen oder fehlender Beleg; der Rechner zeigt dann einen Hinweis «unklar». Kein Gerichtsentscheid zur Frage, welche
kantonale Liste für OR 78 / ZPO 142 gilt, wurde gelesen.

| Kanton | Liste OR (Quelle, Stand) | Liste ZPO, falls eigene | ungeprüft |
|---|---|---|---|
| AG | EG ArR (SAR 961.200) § 6 Abs. 1, Stand 1.9.2025, je Bezirk | EG ZPO (SAR 221.200) § 21 Abs. 1, Stand 1.1.2022 | Gemeindefusionen seit 2012 |
| AI | Ruhetagsgesetz (GS 822.200) Art. 2 Abs. 1 lit. b, c, Stand 1.1.2011 | – | 15.8., 1.11., 8.12. (lit. c «lokale Feiertage») |
| AR | V zum ArG (bGS 822.11) Art. 7 Abs. 1, Stand 1.1.2016 | – | ganze Liste (nur ArG-Liste) |
| BE | FRG (BSG 555.1) Art. 2 Abs. 1, Stand 1.4.2021 | – | – |
| BL | RTG (SGS 547) § 2 Abs. 1, Stand 1.12.2019 | – | nicht berechnet: GOG (SGS 170) § 46 Abs. 2, Laufental |
| BS | RLG (SG 811.100) § 2 Abs. 1, Stand 1.7.2020 | – | – |
| FR | JG (SGF 130.1) Art. 121 Abs. 2, Fassung 1.1.2024 | – | konfessionelle Tage (BAMG SGF 866.1.1 Art. 49 Abs. 3) |
| GE | LJF (rsGE J 1 45) Art. 1 Abs. 1, Stand 1.1.1991 | – | – |
| GL | Ruhetagsgesetz (GS IX B/21/1) Art. 2 Abs. 1, Stand 1.7.2019 | – | Fahrtsfest nicht berechnet (kein Datum) |
| GR | Ruhetagsgesetz (BR 520.100) Art. 2 Abs. 1, Stand 1.1.2016 | – | – |
| JU | Loi jours fériés (RSJU 555.1) Art. 3 lit. b, seit 1.1.2023 | – | 2.1., 23.6., 15.8., 1.11. (nicht in Art. 4) |
| LU | SRL 855 § 1a Abs. 1 lit. b, Stand 27.9.2026 | JusG (SRL 260) § 76, Stand 1.1.2026 | OR: 8.12. (nicht in § 1a Abs. 3) |
| NE | Loi (RSN 941.02) Art. 3 Abs. 1, Stand 1.1.2010 | LI-CPC (RSN 251.1) Art. 10a i. V. m. RDF (RSN 152.512) Art. 11 Abs. 1, Stand 1.1.2023 | ZPO: Bettagsmontag (Datumsregel) |
| NW | RTG (NG 921.1) Art. 2 Abs. 1, Stand 1.1.2016 | Gerichtsgesetz (NG 261.1) Art. 69 Abs. 1, Stand 1.7.2026 | OR: Josefstag |
| OW | Ruhetagsgesetz (GDB 975.2) Art. 2, Stand 1.8.2009 | dazu GOG (GDB 134.1) Art. 28 Abs. 2, Stand 1.4.2022 | OR: Bruderklausenfest |
| SG | RLG (sGS 552.1) Art. 2 Abs. 1, Stand 22.1.2008 | – | – |
| SH | Ruhetagsgesetz (SHR 900.200) Art. 1 Abs. 1, Stand 1.1.2007 | – | – |
| SO | RTG (BGS 512.41) § 2 Abs. 1, Stand 1.9.2014 | EG ZPO (BGS 221.2) § 22 Abs. 2, Stand 1.1.2025 | OR: Fronleichnam, 15.8., 1.11. (nicht Bucheggberg) |
| SZ | RTG (SRSZ 545.110) § 2 Abs. 1, Stand 1.2.2019 | – | 6.1., Ostermontag, Pfingstmontag, 8.12., 26.12. (nicht in § 2 Abs. 2) |
| TG | RTG (RB 822.9) § 1 Abs. 1, Stand 1.1.2026; gleiche Liste im RTG vom 11.5.1989 (Stand 1.1.2003, gültig bis 31.12.2025) | – | Tage vor 2003 |
| TI | Legge giorni festivi (RL 843.200) Art. 1 | – | 19.3., 1.5., Pfingstmontag, Fronleichnam, 29.6., 8.12. («non parificati», RL 843.100 Art. 6) |
| UR | LSG (RB 70.1421) Art. 9 Abs. 1 lit. b, Stand 1.1.2003 | – | 6.1., 19.3., Ostermontag, Pfingstmontag, 26.12. (nicht in KAV RB 20.1111 Art. 6) |
| VD | LEmp (BLV 822.11) Art. 47 Abs. 1, Fassung 1.9.2007 | – | ganze Liste (nur ArG-Liste); Bettagsmontag (Datumsregel) |
| VS | Règlement (SGS 822.200) Art. 1, Stand 2.12.1966; gleich OcTr (SGS 822.100) Art. 7 | LOJ (SGS 173.1) Art. 37, Stand 1.1.2024 | – |
| ZG | GOG (BGS 161.1) § 10, Stand 17.10.2025 | – | – |
| ZH | Ruhetags- und Ladenöffnungsgesetz (LS 822.4) § 1 Abs. 1 lit. b, Nachtrag 45 | GOG (LS 211.1) § 122, Nachtrag 131 | – |

URLs: in `src/kantone_daten.rs` je Liste (Feld `url`) und in der App unter der Kantonsauswahl.

### Wortlaut (Auszüge)
- **ZH** GOG § 122: «Als Feiertage gelten Neujahrstag, Berchtoldstag (2. Januar), Karfreitag, Ostermontag, 1. Mai, Auffahrtstag, Pfingstmontag, 1. August, Weihnachtstag und Stephanstag (26. Dezember).» LS 822.4 § 1 Abs. 1 lit. b: «Neujahrstag, Karfreitag, Ostermontag, 1. Mai, Auffahrtstag, Pfingstmontag, 1. August, Weihnachtstag und Stephanstag (26. Dezember).»
- **BE** FRG Art. 2 Abs. 1: «b die hohen Festtage, nämlich Karfreitag, Ostern, Auffahrt, Pfingsten, Eidgenössischer Dank-, Buss- und Bettag und Weihnachten, c die übrigen öffentlichen Feiertage, nämlich der Neujahrstag, der 2. Januar, der Ostermontag, der Pfingstmontag, der Bundesfeiertag und der 26. Dezember.»
- **LU** JusG § 76: «Anerkannte Feiertage im Sinn von Artikel 142 Absatz 3 ZPO und Artikel 90 Absatz 2 StPO sind Neujahr, Berchtoldstag, Karfreitag, Ostermontag, Auffahrt, Pfingstmontag, Fronleichnam, Bundesfeiertag, Mariä Himmelfahrt, Allerheiligen, Mariä Empfängnis, Weihnachten und Stephanstag.»
- **UR** LSG Art. 9 Abs. 1 lit. b: «Neujahr, Dreikönigen, Sankt-Josefs-Tag, Karfreitag, Ostermontag, Auffahrt, Pfingstmontag, Fronleichnam, 1. August, Mariä Himmelfahrt, Allerheiligen, Mariä Empfängnis, Weihnachten und Sankt-Stefans-Tag». KAV Art. 6: «Neujahr, Karfreitag, Auffahrt, Fronleichnam, Mariä Himmelfahrt, Allerheiligen, Mariä Empfängnis und Weihnachten.»
- **SZ** RTG § 2 Abs. 1: «2. Hohe Feiertage: Karfreitag, Ostersonntag, Pfingstsonntag, Eidgenössischer Bettag, Allerheiligen und Weihnachten; 3. Feiertage: Neujahr, Dreikönige, St. Josef, Ostermontag, Pfingstmontag, Auffahrt, Fronleichnam, 1. August, Maria Himmelfahrt, Maria Empfängnis, und Stephanstag»; Abs. 2 (ArG): «Neujahr, St. Josef, Karfreitag, Auffahrt, Fronleichnam, 1. August, Maria Himmelfahrt, Allerheiligen und Weihnachten».
- **OW** Ruhetagsgesetz Art. 2 Abs. 1: «b. die Feiertage: Neujahr, Auffahrt (Christi Himmelfahrt), Fronleichnam, Bundesfeiertag (1. August), Mariä Himmelfahrt (15. August), Bruderklausenfest (25. September), Allerheiligen (1. November), Mariä Empfängnis (8. Dezember); c. die hohen Feiertage: Karfreitag, Ostersonntag, Pfingstsonntag, Eidgenössischer Bettag, Weihnachten (25. Dezember).» GOG Art. 28 Abs. 2: «Der 2. Januar, Ostermontag, Pfingstmontag sowie der 26. Dezember werden bezüglich des Fristenlaufs den für den ganzen Kanton geltenden Feiertagen gleichgestellt.»
- **NW** Gerichtsgesetz Art. 69 Abs. 1: «Kantonale Feiertage im Sinne von Art. 142 ZPO und Art. 90 StPO sind: Neujahr (1. Januar), Berchtoldstag (2. Januar), Josefstag (19. März), Karfreitag, Ostermontag, Auffahrt, Pfingstmontag, Fronleichnam, Bundesfeiertag (1. August), Maria Himmelfahrt (15. August), Allerheiligen (1. November), Maria Empfängnis (8. Dezember), Weihnachtstag (25. Dezember) und Stefanstag (26. Dezember).» RTG Art. 2 Abs. 1 Ziff. 3: «die Feiertage: Neujahr, Josefstag (19. März), Auffahrt, Fronleichnam, Bundesfeiertag (1. August), Maria Himmelfahrt (15. August), Allerheiligen (1. November), Maria Empfängnis (8. Dezember)»; Abs. 2 (ArG) ohne Josefstag.
- **GL** Ruhetagsgesetz Art. 2 Abs. 1: «b. die allgemeinen Feiertage: Neujahr, Fahrtsfest, Ostermontag, Auffahrt, Pfingstmontag, 1. August, Allerheiligen und Stephanstag; c. die hohen Feiertage: Karfreitag, Ostersonntag, Pfingstsonntag, Eidgenössischer Dank-, Buss- und Bettag und Weihnachten.»
- **ZG** GOG § 10: «Vom Kanton anerkannte Feiertage sind: Neujahr (1. Januar), Berchtoldstag (2. Januar), Karfreitag, Ostern, Ostermontag, Auffahrt, Pfingsten, Pfingstmontag, Fronleichnam, Bundesfeiertag (1. August), Mariä Himmelfahrt (15.August), Bettag, Allerheiligen (1. November),Maria Empfängnis (8. Dezember), Weihnachten (25. Dezember) und Stephanstag (26. Dezember).»
- **FR** JG Art. 121 Abs. 2: «Als Feiertage gelten im ganzen Kanton Neujahr, Ostern, Pfingsten und Weihnachten und jeweils der folgende Tag sowie der Karfreitag, der Auffahrtstag, der Fronleichnamstag, der 1. August, der 15. August, der 1. November und der 8. Dezember.»
- **SO** EG ZPO § 22 Abs. 2: «Für die Fristbestimmung gemäss Artikel 142 ZPO gelten als vom kantonalen Recht anerkannte Feiertage: Neujahr, der 2. Januar, Karfreitag, der Ostermontag, Auffahrt, der Pfingstmontag, der 1. Mai, Fronleichnam, Mariä Himmelfahrt, Allerheiligen, der 25. und der 26. Dezember.» RTG § 2 Abs. 1 lit. b: «die Feiertage: Neujahr, Auffahrt, 1. Mai ab 12.00 Uhr, Eidgenössischer Bettag, sowie - mit Ausnahme Bezirk Bucheggberg - Fronleichnam, Maria Himmelfahrt, Allerheiligen»; lit. c: «die hohen Feiertage: Karfreitag, Ostern, Pfingsten, Weihnachten».
- **BS** RLG § 2 Abs. 1: «a) die hohen Feiertage: Karfreitag, Ostersonntag, Pfingstsonntag und Weihnachtstag; b) die übrigen Feiertage: Neujahr, Ostermontag, 1. Mai, Auffahrt, Pfingstmontag, Stephanstag, Bettag sowie der 1. August».
- **BL** RTG § 2 Abs. 1: «b. die allgemeinen Feiertage: Neujahrstag, Ostermontag, 1. Mai, Auffahrt, Pfingstmontag, 1. August, eidgenössischer Dank-, Buss- und Bettag sowie Stephanstag; c. die hohen Feiertage: Karfreitag, Ostersonntag, Pfingstsonntag und Weihnachtstag.»
- **SH** Ruhetagsgesetz Art. 1 Abs. 1 lit. b: «die Feiertage Neujahr, Karfreitag, Ostermontag, 1. Mai, Auffahrt, Pfingstmontag, 1. August, Weihnachtstag und Stephanstag».
- **AR** V zum ArG Art. 7 Abs. 1: «Neujahr, Karfreitag, Ostermontag, Auffahrt, Pfingstmontag, beide Weihnachtstage. (Der zweite Weihnachtstag wird nicht gefeiert, wenn der 1. Weihnachtstag auf einen Montag oder Freitag fällt.)»
- **AI** Ruhetagsgesetz Art. 2 Abs. 1: «b) den Sonntagen gleichgestellte Feiertage (Neujahr, Karfreitag, Ostermontag, Auffahrt, Pfingstmontag, Fronleichnam, Weihnachts-Heiligtag, Stephanstag, sofern durch dessen Feier nicht drei Ruhetage aufeinander folgen); c) die übrigen lokalen Feiertage (Maria Himmelfahrt, Allerheiligen, Maria Empfängnis und im innern Landesteil zudem der St. Mauritiustag).»
- **SG** RLG Art. 2 Abs. 1 lit. b: «die Feiertage Neujahr, Karfreitag, Ostermontag, Auffahrt, Pfingstmontag, Bundesfeiertag, Allerheiligen, Weihnachtstag und Stefanstag.»
- **GR** Ruhetagsgesetz Art. 2 Abs. 1 lit. b: «die Feiertage Neujahr, Karfreitag, Ostermontag, Auffahrt, Pfingstmontag, Weihnachtstag und Stefanstag.»
- **AG** EG ZPO § 21 Abs. 1: «Als Feiertage gemäss Art. 142 Abs. 3 ZPO gelten Neujahr, Berchtoldstag, Karfreitag, Ostermontag, 1. Mai, Auffahrt, Pfingstmontag, Fronleichnam, 1. August, Mariä Himmelfahrt, Allerheiligen, Mariä Empfängnis, Weihnachtstag und Stephanstag.» EG ArR § 6 Abs. 1 lit. a–f: Listen je Bezirk (wörtlich in `src/kantone_daten.rs` umgesetzt).
- **TG** RTG § 1 Abs. 1: «1. die Sonntage 2. Neujahr, 2. Januar, Karfreitag, Ostermontag, Auffahrt, Pfingstmontag, Weihnachtstag und 26. Dezember 3. 1. Mai und 1. August»
- **TI** RL 843.200 Art. 1: «Oltre alle domeniche sono designati come giorni festivi ufficiali i seguenti: 1. Capo d'anno; 2. Epifania; 3. San Giuseppe; 4. Lunedì di Pasqua; 5. Primo maggio; 6. Ascensione; 7. Lunedì di Pentecoste; 8. Corpus Domini; 9. San Pietro e Paolo; 10. Il Primo agosto […]; 11. Assunzione; 12. Ognissanti; 13. Immacolata; 14. Natale; 15. Santo Stefano.» RL 843.100 Art. 6 lit. b «non parificati alle domeniche: San Giuseppe, 1° Maggio, Lunedì di Pentecoste, Corpus Domini, SS. Pietro e Paolo, Immacolata.»
- **VD** LEmp Art. 47 Abs. 1: «Les jours fériés assimilés aux dimanches au sens de la LTr sont : le Nouvel-An, le 2 janvier, le Vendredi-Saint, le lundi de Pâques, l'Ascension, le lundi de Pentecôte, le 1er août, le lundi du Jeûne fédéral et Noël.»
- **VS** Règlement 822.200 Art. 1: «… la Circoncision (Nouvel-An), Saint-Joseph, l'Ascension, la Fête-Dieu, l'Assomption, Toussaint, l'Immaculée Conception et Noël.» LOJ Art. 37: «… sont considérés comme fériés: a) les jours fixés par le droit fédéral; b) les jours fixés par la loi cantonale sur le repos du dimanche et des jours de fête et par son règlement d'exécution; c) le 2 janvier, le lundi de Pâques, le lundi de Pentecôte et le 26 décembre.»
- **NE** RSN 941.02 Art. 3 Abs. 1: «Le 1er janvier, le 1er mars, le 1er mai, Vendredi Saint, l'Ascension et le jour de Noël, ainsi que le 2 janvier et le 26 décembre lorsque le 1er janvier, respectivement le jour de Noël tombent un dimanche, sont jours de repos assimilés au dimanche.» LI-CPC Art. 10a: «Sont considérés comme fériés dans le canton les jours où les bureaux de l'administration cantonale sont fermés à raison d'au moins une demi-journée.» RDF Art. 11 Abs. 1: «… les 31 décembre, 1er et 2 janvier – le 1er mars – le vendredi saint – le lundi de Pâques – le 1er mai – le jeudi et le vendredi de l'Ascension – le lundi de Pentecôte – le 1er août – le lundi du Jeûne fédéral – le 24 décembre, le jour de Noël et le 26 décembre.»
- **GE** LJF Art. 1 Abs. 1: «a) 1er Janvier, b) Vendredi saint, c) Lundi de Pâques, d) Ascension, e) Lundi de Pentecôte, f) 1er Août, g) Jeûne genevois, h) Noël, i) 31 Décembre, anniversaire de la restauration de la République.» Anmerkung: «le Jeûne genevois est fixé au jeudi qui suit le premier dimanche du mois de septembre».
- **JU** RSJU 555.1 Art. 3 lit. b: «Nouvel-An, le 2 janvier, Vendredi saint, Pâques, le lundi de Pâques, le 1er mai, l'Ascension, la Pentecôte, le lundi de Pentecôte, la Fête-Dieu, le 23 juin, le 1er août, l'Assomption, la Toussaint et Noël.» Art. 4 (assimilés au dimanche): «Nouvel-An, Vendredi saint, le lundi de Pâques, le 1er mai, l'Ascension, le lundi de Pentecôte, la Fête-Dieu, le 1er août et Noël.»
