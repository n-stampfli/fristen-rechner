"""API und Oberfläche: Endpunkte, Fehlermeldungen, Design-Variablen.

Braucht Python 3 und httpx. Vorher bauen: cargo build --release.
"""
import atexit
import os
import re
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def client():
    import httpx

    programm = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "release" / "fristen-rechner"
    if not programm.is_file():
        raise SystemExit("Zuerst bauen: cargo build --release (cargo build --release).")
    # Port 0: das System wählt einen freien Port, der Server meldet ihn auf der ersten Zeile.
    p = subprocess.Popen([str(programm)], env={"PORT": "0", "APP_DIR": str(ROOT)}, stdout=subprocess.PIPE, text=True)
    atexit.register(p.wait)
    atexit.register(p.terminate)
    zeile = p.stdout.readline().strip()
    if not zeile.startswith("Bereit auf "):
        raise SystemExit(f"Der Rust-Server startet nicht: {zeile}")
    return httpx.Client(base_url=zeile.removeprefix("Bereit auf "), trust_env=False)


c = client()


def post(eingabe):
    return c.post("/api/berechnen", json={"eingabe": eingabe})


class Api(unittest.TestCase):
    def test_index_und_design(self):
        r = c.get("/")
        self.assertEqual(r.status_code, 200)
        self.assertIn("Keine Rechtsberatung – Prototyp", r.text)
        self.assertEqual(c.get("/design/tokens.css").status_code, 200)

    def test_meta(self):
        m = c.get("/api/meta").json()
        self.assertIn("LU", m["kantone"])
        self.assertEqual(len({k.split("-")[0] for k in m["kantone"] if k}), 26)
        self.assertEqual(m["kantone_info"]["VD"]["status"], "ungeprüft")
        self.assertTrue(m["kantone_info"]["LU"]["zpo_quelle"].startswith("Justizgesetz"))
        self.assertIn("OR (SR 220)", m["stand"])

    def test_jede_fristart(self):
        faelle = [
            ({"art": "allgemein", "start": "2026-03-02", "anzahl": 10, "einheit": "tage", "kanton": "LU"}, "2026-03-12"),
            ({"art": "miete", "zugang": "2026-03-15", "frist_monate": 3, "termine": [6]}, "2026-06-30"),
            ({"art": "arbeit", "beginn": "2023-01-01", "zugang": "2026-04-30",
              "krankheit": [{"von": "2026-06-01", "bis": "2026-06-10"}]}, "2026-07-31"),
            ({"art": "verjaehrung", "typ": "vertrag_5", "faelligkeit": "2021-08-01", "or128_ziffer": 1}, "2026-08-03"),
            ({"art": "gericht", "zustellung": "2026-03-26", "anzahl": 10, "kanton": "LU"}, "2026-04-20"),
            ({"art": "betreibung", "zustellung": "2026-07-07", "vorlage": "rechtsvorschlag"}, "2026-08-05"),
            ({"art": "rechtsmittel", "zustellung": "2026-03-02", "fall": "berufung", "kanton": "LU"}, "2026-04-16"),
            ({"art": "rechtsvorschlag", "zustellung": "2026-12-01", "kanton": "LU"}, "2026-12-11"),
            ({"art": "maengelruege", "ablieferung": "2026-03-02"}, None),
            ({"art": "maengelruege", "ablieferung": "2026-03-02", "entdeckung": "2026-06-01", "verdeckt": True,
              "integriert": True, "kanton": "ZH"}, "2026-07-31"),
            ({"art": "gewaehrleistung", "ablieferung": "2026-03-02", "kanton": "GE"}, "2028-03-02"),
            ({"art": "bgg", "zustellung": "2026-07-02", "vorlage": "beschwerde", "kanton": "LU"}, "2026-09-02"),
            ({"art": "bgg", "zustellung": "2026-11-13", "vorlage": "frei", "anzahl": 30, "zustellart": "fiktion",
              "ausnahme": "a"}, "2026-12-21"),
            ({"art": "stpo", "zustellung": "2026-07-22", "vorlage": "beschwerde", "kanton": "LU"}, "2026-08-03"),
            ({"art": "stpo", "zustellung": "2026-11-03", "vorlage": "frei", "anzahl": 10, "zustellart": "verweigert"},
             "2026-11-13"),
        ]
        for eingabe, ende in faelle:
            with self.subTest(art=eingabe["art"]):
                r = post(eingabe)
                self.assertEqual(r.status_code, 200, r.text)
                j = r.json()
                self.assertEqual(j["ende"], ende)
                self.assertTrue(all(s["grundlage"] for s in j["schritte"]), "jeder Schritt braucht eine Rechtsgrundlage")
                # Export: jeder Schritt mit Rechtsgrundlage im Text
                for s in j["schritte"]:
                    self.assertIn(s["text"], j["text"])
                    self.assertIn("Grundlage: " + s["grundlage"], j["text"])

    def test_export_nennt_kanton_und_stand(self):
        j = post({"art": "rechtsvorschlag", "zustellung": "2026-12-01", "kanton": "TI"}).json()
        self.assertIn("Feiertage: Tessin", j["text"])
        self.assertIn("SchKG (SR 281.1) 1. Januar 2026", j["text"])

    def test_fachlicher_fehler_ist_422_mit_text(self):
        r = post({"art": "miete", "zugang": "2026-03-15", "frist_monate": 2, "termine": [6]})
        self.assertEqual(r.status_code, 422)
        self.assertIn("drei Monate", r.json()["detail"])

    def test_ungueltige_eingabe(self):
        self.assertEqual(post({"art": "gericht", "zustellung": "kein Datum", "anzahl": 10}).status_code, 422)
        self.assertEqual(post({"art": "unbekannt"}).status_code, 422)
        self.assertEqual(post({"art": "allgemein", "start": "2026-01-01", "anzahl": 1, "einheit": "tage",
                               "kanton": "XX"}).status_code, 422)


class Design(unittest.TestCase):
    def test_ui_nutzt_nur_variablen_aus_tokens(self):
        html = (ROOT / "static" / "index.html").read_text(encoding="utf-8")
        tokens = (ROOT / "design" / "tokens.css").read_text(encoding="utf-8")
        benutzt = set(re.findall(r"var\((--[a-z0-9-]+)", html))
        definiert = set(re.findall(r"[{;\s](--[a-z0-9-]+)\s*:", tokens))
        self.assertTrue(benutzt)
        self.assertEqual(benutzt - definiert, set())
        # keine eigenen Variablen in der Seite
        self.assertEqual(set(re.findall(r"[{;]\s*(--[a-z0-9-]+)\s*:", html)), set())

    def test_keine_externen_quellen(self):
        html = (ROOT / "static" / "index.html").read_text(encoding="utf-8")
        self.assertNotRegex(html, r"(src|href)=\"https?://")


if __name__ == "__main__":
    unittest.main()
