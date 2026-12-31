# fristen-rechner

Calculates legal deadlines under Swiss law and shows every step with the provision it rests on (German user interface, written in Rust).

> **No legal advice. Prototype.** Check every result yourself before you rely on it. A missed deadline can cost a right.

![A court deadline with its steps (invented dates)](docs/screenshot.png)

## What it does
- Fixed rules, no AI at run time. Where the law is not clear, the app shows a yellow note «unklar» instead of guessing.
- Deadline types: general (OR 77, 78), ending a flat lease (OR 266a, 266c) or an employment contract (OR 335b, 335c, 336c), limitation periods, civil, debt enforcement, Federal Supreme Court and criminal procedure deadlines, notice of defects and warranty (OR 201, 210).
- Public holidays of all 26 cantons. Entries that could not be confirmed are marked «ungeprüft».
- Copy the whole calculation as text.

## Install and start
You need Linux (or another Unix), git, [Rust](https://rustup.rs/) 1.97 or newer and a C linker (Debian/Ubuntu packages: `git`, `build-essential`).

```sh
git clone https://github.com/n-stampfli/fristen-rechner
cd fristen-rechner
cargo build --release
target/release/fristen-rechner
```
Open http://127.0.0.1:8000.

Settings: `PORT` (default 8000), `HOST` (default `127.0.0.1`), `APP_DIR` (folder with `static/` and `design/`; default: the source folder the program was built in). The server has no login and speaks plain HTTP. Request bodies are not logged.

## API
- `POST /api/berechnen` with `{"eingabe": {"art": "gericht", "zustellung": "2026-03-26", "anzahl": 10, "kanton": "BE"}}` returns `{ende, ende_label, titel, schritte: [{text, grundlage, datum}], hinweise: [{art, text, grundlage}], text}`. Bad input gives 422 with `detail`.
- `GET /api/meta` returns the cantons and the legal status date.

## Tests
```sh
cargo test
```
Offline: calculation cases worked out by hand, holiday lists and the HTTP server.

An extra HTTP and page check in Python needs Python 3 with `httpx` (Debian/Ubuntu package: `python3-httpx`):
```sh
cargo build --release && python3 -m unittest tests/test_api.py
```

## Sources and limits
- Wording and versions of the provisions: `docs/RECHTSGRUNDLAGEN.md` (German). The texts were taken from the official collections in December 2026. The app does not update itself: when the law changes, it is wrong until someone changes it.
- The rules and sources were put together and checked with AI help. A review by a lawyer is not documented.
- Some court decisions were followed, others not read; the notes in each result say what is uncertain.
- Cantonal holidays can differ by municipality; check the place that counts.
- The server was rewritten in Rust from a Python program; comments that mention Python describe behaviour it keeps.

## Deutsch
Rechnet Fristen nach Schweizer Recht: Fristende mit jedem Rechenschritt und der Rechtsgrundlage pro Schritt. Feste Regeln, keine KI beim Rechnen. **Prototyp, keine Rechtsberatung.** Starten: `cargo build --release`, dann `target/release/fristen-rechner` und http://127.0.0.1:8000 öffnen.

## Licence and credits
MIT, see `LICENSE`. Fonts (SIL Open Font License 1.1) and Rust crates: `THIRD-PARTY.md`. Legal texts are official enactments of the Swiss Confederation and the cantons.
