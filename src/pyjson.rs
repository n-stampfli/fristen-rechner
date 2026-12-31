//! JSON lesen wie json.loads in Python (NaN, Infinity, beliebig grosse Zahlen, einzelne Surrogate, gleiche
//! Fehlerstellen) und schreiben wie die JSONResponse der Python-Fassung.

/// Tiefer verschachtelte Anfragen werden abgewiesen (die Python-Fassung erst ab etwa 10 000 Ebenen).
const MAX_TIEFE: usize = 500;
/// sys.get_int_max_str_digits()
const MAX_ZIFFERN: usize = 4300;

#[derive(Debug, Clone)]
pub enum Wert {
    Null,
    Bool(bool),
    /// Ganze Zahl als Ziffernfolge (Python rechnet beliebig gross).
    Ganz(String),
    Komma(f64),
    /// (Text, enthält ein einzelnes Surrogat).
    Text(String, bool),
    Liste(Vec<Wert>),
    /// (Felder, ein Schlüssel enthält ein einzelnes Surrogat).
    Objekt(Vec<(String, Wert)>, bool),
}

impl Wert {
    pub fn feld(&self, name: &str) -> Option<&Wert> {
        match self {
            // Doppelte Schlüssel: der letzte zählt.
            Wert::Objekt(f, _) => f.iter().rev().find(|(k, _)| k == name).map(|(_, v)| v),
            _ => None,
        }
    }

    /// Lässt sich der Wert nicht als JSON ausgeben (NaN, Infinity, Surrogat)? Die Python-Fassung antwortet dann
    /// mit 500, wenn er in einer Fehlermeldung vorkäme.
    pub fn nicht_ausgebbar(&self) -> bool {
        match self {
            Wert::Komma(f) => !f.is_finite(),
            Wert::Text(_, s) => *s,
            Wert::Liste(l) => l.iter().any(Wert::nicht_ausgebbar),
            Wert::Objekt(f, s) => *s || f.iter().any(|(_, v)| v.nicht_ausgebbar()),
            _ => false,
        }
    }
}

pub enum LeseFehler {
    /// Wie json.JSONDecodeError: Stelle in Zeichen.
    Syntax(usize),
    /// Jeder andere Fehler beim Lesen des Körpers (Kodierung, zu grosse Zahl, zu tief).
    Unlesbar,
}

fn dekodieren(b: &[u8]) -> Option<String> {
    let utf16 = |b: &[u8], gross: bool| {
        if !b.len().is_multiple_of(2) {
            return None;
        }
        let e = b.chunks_exact(2).map(|c| if gross { u16::from_be_bytes([c[0], c[1]]) } else { u16::from_le_bytes([c[0], c[1]]) });
        char::decode_utf16(e).collect::<Result<String, _>>().ok()
    };
    let utf32 = |b: &[u8], gross: bool| {
        if !b.len().is_multiple_of(4) {
            return None;
        }
        b.chunks_exact(4)
            .map(|c| {
                let a = [c[0], c[1], c[2], c[3]];
                char::from_u32(if gross { u32::from_be_bytes(a) } else { u32::from_le_bytes(a) })
            })
            .collect()
    };
    match b {
        [0, 0, 0xfe, 0xff, r @ ..] => utf32(r, true),
        [0xff, 0xfe, 0, 0, r @ ..] => utf32(r, false),
        [0xfe, 0xff, r @ ..] => utf16(r, true),
        [0xff, 0xfe, r @ ..] => utf16(r, false),
        [0xef, 0xbb, 0xbf, r @ ..] => String::from_utf8(r.to_vec()).ok(),
        [0, x, _, _, ..] => if *x != 0 { utf16(b, true) } else { utf32(b, true) },
        [_, 0, x, y, ..] => if *x != 0 || *y != 0 { utf16(b, false) } else { utf32(b, false) },
        [0, _] => utf16(b, true),
        [_, 0] => utf16(b, false),
        _ => String::from_utf8(b.to_vec()).ok(),
    }
}

struct Leser {
    z: Vec<char>,
    i: usize,
}

impl Leser {
    fn blick(&self) -> Option<char> {
        self.z.get(self.i).copied()
    }

    fn leer(&mut self) {
        while matches!(self.blick(), Some(' ' | '\t' | '\n' | '\r')) {
            self.i += 1;
        }
    }

    fn fehler<T>(&self, stelle: usize) -> Result<T, LeseFehler> {
        Err(LeseFehler::Syntax(stelle))
    }

    fn wort(&mut self, w: &str) -> bool {
        let passt = w.chars().enumerate().all(|(n, c)| self.z.get(self.i + n) == Some(&c));
        if passt {
            self.i += w.len();
        }
        passt
    }

    fn hex4(&self, ab: usize) -> Option<u32> {
        let t = self.z.get(ab..ab + 4)?;
        t.iter().try_fold(0, |n, c| Some(n * 16 + c.to_digit(16)?))
    }

    /// Ab dem öffnenden Anführungszeichen.
    fn text(&mut self) -> Result<(String, bool), LeseFehler> {
        let anfang = self.i;
        self.i += 1;
        let (mut s, mut surrogat) = (String::new(), false);
        loop {
            let Some(c) = self.blick() else { return self.fehler(anfang) };
            match c {
                '"' => {
                    self.i += 1;
                    return Ok((s, surrogat));
                }
                '\\' => {
                    let schraeg = self.i;
                    let Some(e) = self.z.get(self.i + 1).copied() else { return self.fehler(anfang) };
                    self.i += 2;
                    match e {
                        '"' | '\\' | '/' => s.push(e),
                        'b' => s.push('\u{8}'),
                        'f' => s.push('\u{c}'),
                        'n' => s.push('\n'),
                        'r' => s.push('\r'),
                        't' => s.push('\t'),
                        'u' => {
                            let Some(mut n) = self.hex4(self.i) else { return self.fehler(schraeg + 1) };
                            self.i += 4;
                            if (0xd800..0xdc00).contains(&n)
                                && self.blick() == Some('\\')
                                && self.z.get(self.i + 1) == Some(&'u')
                            {
                                let Some(m) = self.hex4(self.i + 2) else { return self.fehler(self.i + 1) };
                                if (0xdc00..0xe000).contains(&m) {
                                    n = 0x10000 + ((n - 0xd800) << 10) + (m - 0xdc00);
                                    self.i += 6;
                                }
                            }
                            s.push(char::from_u32(n).unwrap_or_else(|| {
                                surrogat = true;
                                '\u{fffd}'
                            }));
                        }
                        _ => return self.fehler(schraeg),
                    }
                }
                c if (c as u32) < 0x20 => return self.fehler(self.i),
                c => {
                    s.push(c);
                    self.i += 1;
                }
            }
        }
    }

    fn ziffern(&mut self) -> usize {
        let a = self.i;
        while self.blick().is_some_and(|c| c.is_ascii_digit()) {
            self.i += 1;
        }
        self.i - a
    }

    fn zahl(&mut self) -> Result<Wert, LeseFehler> {
        let anfang = self.i;
        if self.blick() == Some('-') {
            self.i += 1;
        }
        match self.blick() {
            Some('0') => self.i += 1,
            Some('1'..='9') => {
                self.ziffern();
            }
            _ => return self.fehler(anfang),
        }
        let mut komma = false;
        if self.blick() == Some('.') && self.z.get(self.i + 1).is_some_and(char::is_ascii_digit) {
            self.i += 1;
            self.ziffern();
            komma = true;
        }
        if matches!(self.blick(), Some('e' | 'E')) {
            let davor = self.i;
            self.i += 1;
            if matches!(self.blick(), Some('+' | '-')) {
                self.i += 1;
            }
            if self.ziffern() == 0 {
                self.i = davor;
            } else {
                komma = true;
            }
        }
        let t: String = self.z[anfang..self.i].iter().collect();
        if komma {
            return t.parse().map(Wert::Komma).map_err(|_| LeseFehler::Unlesbar);
        }
        if t.trim_start_matches('-').len() > MAX_ZIFFERN {
            return Err(LeseFehler::Unlesbar);
        }
        Ok(Wert::Ganz(if t == "-0" { "0".into() } else { t }))
    }

    fn wert(&mut self, tiefe: usize) -> Result<Wert, LeseFehler> {
        if tiefe > MAX_TIEFE {
            return Err(LeseFehler::Unlesbar);
        }
        match self.blick() {
            Some('"') => self.text().map(|(s, b)| Wert::Text(s, b)),
            Some('{') => self.objekt(tiefe),
            Some('[') => self.liste(tiefe),
            _ if self.wort("null") => Ok(Wert::Null),
            _ if self.wort("true") => Ok(Wert::Bool(true)),
            _ if self.wort("false") => Ok(Wert::Bool(false)),
            _ if self.wort("NaN") => Ok(Wert::Komma(f64::NAN)),
            _ if self.wort("Infinity") => Ok(Wert::Komma(f64::INFINITY)),
            _ if self.wort("-Infinity") => Ok(Wert::Komma(f64::NEG_INFINITY)),
            Some('-' | '0'..='9') => self.zahl(),
            _ => self.fehler(self.i),
        }
    }

    fn objekt(&mut self, tiefe: usize) -> Result<Wert, LeseFehler> {
        let (mut felder, mut surrogat) = (Vec::new(), false);
        self.i += 1;
        self.leer();
        if self.blick() == Some('}') {
            self.i += 1;
            return Ok(Wert::Objekt(felder, surrogat));
        }
        loop {
            if self.blick() != Some('"') {
                return self.fehler(self.i);
            }
            let (name, s) = self.text()?;
            surrogat |= s;
            self.leer();
            if self.blick() != Some(':') {
                return self.fehler(self.i);
            }
            self.i += 1;
            self.leer();
            felder.push((name, self.wert(tiefe + 1)?));
            self.leer();
            match self.blick() {
                Some('}') => {
                    self.i += 1;
                    return Ok(Wert::Objekt(felder, surrogat));
                }
                Some(',') => {}
                _ => return self.fehler(self.i),
            }
            let komma = self.i;
            self.i += 1;
            self.leer();
            if self.blick() == Some('}') {
                return self.fehler(komma);
            }
        }
    }

    fn liste(&mut self, tiefe: usize) -> Result<Wert, LeseFehler> {
        let mut l = Vec::new();
        self.i += 1;
        self.leer();
        if self.blick() == Some(']') {
            self.i += 1;
            return Ok(Wert::Liste(l));
        }
        loop {
            l.push(self.wert(tiefe + 1)?);
            self.leer();
            match self.blick() {
                Some(']') => {
                    self.i += 1;
                    return Ok(Wert::Liste(l));
                }
                Some(',') => {}
                _ => return self.fehler(self.i),
            }
            let komma = self.i;
            self.i += 1;
            self.leer();
            if self.blick() == Some(']') {
                return self.fehler(komma);
            }
        }
    }
}

pub fn lesen(koerper: &[u8]) -> Result<Wert, LeseFehler> {
    let text = dekodieren(koerper).ok_or(LeseFehler::Unlesbar)?;
    let mut l = Leser { z: text.chars().collect(), i: 0 };
    l.leer();
    let w = l.wert(0)?;
    l.leer();
    if l.i != l.z.len() {
        return l.fehler(l.i);
    }
    Ok(w)
}

/// Text als JSON-Zeichenkette anhängen (wie json.dumps mit ensure_ascii=False).
pub fn schreiben(aus: &mut String, s: &str) {
    aus.push('"');
    for c in s.chars() {
        match c {
            '"' => aus.push_str("\\\""),
            '\\' => aus.push_str("\\\\"),
            '\n' => aus.push_str("\\n"),
            '\r' => aus.push_str("\\r"),
            '\t' => aus.push_str("\\t"),
            '\u{8}' => aus.push_str("\\b"),
            '\u{c}' => aus.push_str("\\f"),
            c if (c as u32) < 0x20 => aus.push_str(&format!("\\u{:04x}", c as u32)),
            c => aus.push(c),
        }
    }
    aus.push('"');
}

/// repr() einer Kommazahl in Python.
fn komma_repr(f: f64) -> String {
    if f.is_nan() {
        return "nan".into();
    }
    if f.is_infinite() {
        return if f > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let e = format!("{f:e}");
    let (mantisse, exp) = e.split_once('e').unwrap_or((&e, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    if f != 0.0 && !(-4..16).contains(&exp) {
        return format!("{mantisse}e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs());
    }
    let s = f.to_string();
    if s.contains('.') { s } else { format!("{s}.0") }
}

fn text_repr(s: &str) -> String {
    let q = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut a = String::from(q);
    for c in s.chars() {
        match c {
            '\\' => a.push_str("\\\\"),
            '\n' => a.push_str("\\n"),
            '\r' => a.push_str("\\r"),
            '\t' => a.push_str("\\t"),
            c if c == q => {
                a.push('\\');
                a.push(c);
            }
            c if c.is_control() || (c != ' ' && c.is_whitespace()) || ('\u{200b}'..='\u{200f}').contains(&c) => {
                let n = c as u32;
                a.push_str(&if n < 0x100 { format!("\\x{n:02x}") } else { format!("\\u{n:04x}") });
            }
            c => a.push(c),
        }
    }
    a.push(q);
    a
}

/// str(wert) in Python, für die Meldung bei unbekannter «art».
pub fn python_str(w: &Wert) -> String {
    match w {
        Wert::Text(s, _) => s.clone(),
        anderes => python_repr(anderes),
    }
}

fn python_repr(w: &Wert) -> String {
    match w {
        Wert::Null => "None".into(),
        Wert::Bool(b) => if *b { "True" } else { "False" }.into(),
        Wert::Ganz(z) => z.clone(),
        Wert::Komma(f) => komma_repr(*f),
        Wert::Text(s, _) => text_repr(s),
        Wert::Liste(l) => format!("[{}]", l.iter().map(python_repr).collect::<Vec<_>>().join(", ")),
        Wert::Objekt(f, _) => {
            // Wie ein dict: Reihenfolge des ersten Vorkommens, Wert des letzten.
            let mut namen: Vec<&str> = Vec::new();
            for (k, _) in f {
                if !namen.contains(&k.as_str()) {
                    namen.push(k);
                }
            }
            let teile: Vec<String> = namen
                .iter()
                .map(|k| format!("{}: {}", text_repr(k), w.feld(k).map(python_repr).unwrap_or_default()))
                .collect();
            format!("{{{}}}", teile.join(", "))
        }
    }
}
