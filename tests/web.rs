//! Server über echtes HTTP: Routen, Grenze für den Körper, langsame, abgebrochene und viele Verbindungen,
//! falscher Content-Type, Pfade mit «..».

use fristen_rechner::web::{Grenzen, MAX_KOERPER, dienen};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn starten(grenzen: Grenzen) -> (tokio::runtime::Runtime, SocketAddr) {
    let lz = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("Laufzeit");
    let horcher = lz.block_on(tokio::net::TcpListener::bind("127.0.0.1:0")).expect("Port");
    let adresse = horcher.local_addr().expect("Adresse");
    let wurzel = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    lz.spawn(dienen(horcher, wurzel, grenzen));
    (lz, adresse)
}

fn kurz() -> Grenzen {
    Grenzen {
        verbindungen: 8,
        kopf: Duration::from_millis(400),
        koerper: Duration::from_millis(400),
        verbindung: Duration::from_secs(5),
    }
}

fn verbinden(a: SocketAddr) -> TcpStream {
    let s = TcpStream::connect(a).expect("verbinden");
    s.set_read_timeout(Some(Duration::from_secs(10))).expect("Zeitgrenze");
    s
}

fn lesen(mut s: TcpStream) -> String {
    let mut b = Vec::new();
    let _ = s.read_to_end(&mut b);
    String::from_utf8_lossy(&b).into_owned()
}

fn roh(a: SocketAddr, bytes: &[u8]) -> String {
    let mut s = verbinden(a);
    let _ = s.write_all(bytes);
    lesen(s)
}

fn anfrage(a: SocketAddr, methode: &str, pfad: &str, typ: &str, koerper: &[u8]) -> String {
    let mut b = format!(
        "{methode} {pfad} HTTP/1.1\r\nHost: test\r\nConnection: close\r\nContent-Type: {typ}\r\nContent-Length: {}\r\n\r\n",
        koerper.len()
    )
    .into_bytes();
    b.extend_from_slice(koerper);
    roh(a, &b)
}

fn status(antwort: &str) -> &str {
    antwort.get(9..12).unwrap_or("")
}

const GUT: &[u8] = br#"{"eingabe":{"art":"gericht","zustellung":"2026-03-26","anzahl":10,"kanton":"LU"}}"#;

fn geht_noch(a: SocketAddr) {
    let r = anfrage(a, "POST", "/api/berechnen", "application/json", GUT);
    assert_eq!(status(&r), "200", "{r}");
    assert!(r.contains(r#""ende":"2026-04-20""#));
}

#[test]
fn routen_und_dateien() {
    let (_lz, a) = starten(Grenzen::default());
    geht_noch(a);
    let seite = anfrage(a, "GET", "/", "", b"");
    assert!(status(&seite) == "200" && seite.contains("Keine Rechtsberatung – Prototyp"));
    assert_eq!(status(&anfrage(a, "GET", "/design/tokens.css", "", b"")), "200");
    assert_eq!(status(&anfrage(a, "GET", "/api/meta", "", b"")), "200");
    assert_eq!(status(&anfrage(a, "GET", "/nix", "", b"")), "404");
    assert_eq!(status(&anfrage(a, "DELETE", "/", "", b"")), "405");
}

#[test]
fn pfade_fuehren_nicht_aus_design_hinaus() {
    let (_lz, a) = starten(Grenzen::default());
    for pfad in [
        "/design/../src/main.rs",
        "/design/%2e%2e/src/main.rs",
        "/design/%2e%2e%2fapp%2fmain.py",
        "/design/..%2f..%2f..%2fetc%2fpasswd",
        "/design/fonts/../../CLAUDE.md",
        "/design/%2fetc/passwd",
        "/design//etc/passwd",
        "/design/....//....//etc/passwd",
        "/design/tokens.css%00",
        "/design/%252e%252e/src/main.rs",
        "/design",
        "/design/",
        "/design/fonts",
        "/static/index.html",
    ] {
        let r = anfrage(a, "GET", pfad, "", b"");
        assert!(matches!(status(&r), "404" | "307"), "{pfad}: {r}");
        assert!(!r.contains("root:") && !r.contains("FastAPI"), "{pfad}");
    }
}

#[test]
fn zu_grosser_koerper() {
    let (_lz, a) = starten(Grenzen::default());
    for n in [MAX_KOERPER + 1, 500_000, 5_000_000] {
        let r = anfrage(a, "POST", "/api/berechnen", "application/json", &vec![b' '; n]);
        // Sehr grosse Körper werden nicht fertig gelesen; dann kann die Verbindung vor der Antwort abbrechen.
        assert!(status(&r) == "413" || (n > 1024 * 1024 && r.is_empty()), "{n}: {r}");
    }
    let mut genau = GUT.to_vec();
    genau.resize(MAX_KOERPER, b' ');
    assert_eq!(status(&anfrage(a, "POST", "/api/berechnen", "application/json", &genau)), "200");
    // Ohne Längenangabe (chunked) gilt dieselbe Grenze.
    let mut b = b"POST /api/berechnen HTTP/1.1\r\nHost: t\r\nConnection: close\r\nTransfer-Encoding: chunked\r\n\r\n".to_vec();
    for _ in 0..80 {
        b.extend_from_slice(b"400\r\n");
        b.extend_from_slice(&[b' '; 1024]);
        b.extend_from_slice(b"\r\n");
    }
    b.extend_from_slice(b"0\r\n\r\n");
    assert_eq!(status(&roh(a, &b)), "413");
    geht_noch(a);
}

#[test]
fn langsame_und_abgebrochene_verbindungen() {
    let (_lz, a) = starten(kurz());
    let beginn = Instant::now();
    // Kopf kommt nie zu Ende: Verbindung wird geschlossen.
    assert!(!roh(a, b"GET / HTTP/1.1\r\nHost: t\r\n").contains("200 OK"));
    // Körper kommt nie zu Ende: 408.
    let r = roh(a, b"POST /api/berechnen HTTP/1.1\r\nHost: t\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: 100\r\n\r\n{");
    assert_eq!(status(&r), "408", "{r}");
    assert!(beginn.elapsed() < Duration::from_secs(5));
    // Mitten in der Anfrage abgebrochen, Unsinn, Riesenkopf.
    for bytes in [&b"POST /api/berechnen HTTP/1.1\r\nContent-Length: 50\r\n\r\n{\"ei"[..], b"\x16\x03\x01\x00", b"GET"] {
        let mut s = verbinden(a);
        let _ = s.write_all(bytes);
        drop(s);
    }
    let riesig = format!("GET / HTTP/1.1\r\nHost: t\r\nX: {}\r\n\r\n", "a".repeat(100_000));
    assert!(!roh(a, riesig.as_bytes()).contains("200 OK"));
    geht_noch(a);
}

#[test]
fn viele_verbindungen_gleichzeitig() {
    let (_lz, a) = starten(Grenzen { verbindungen: 16, ..kurz() });
    // Mehr stumme Verbindungen als Plätze: nach Ablauf der Kopffrist kommen die übrigen dran.
    let stumm: Vec<TcpStream> = (0..40).map(|_| verbinden(a)).collect();
    geht_noch(a);
    drop(stumm);
    std::thread::scope(|s| {
        for _ in 0..100 {
            s.spawn(|| geht_noch(a));
        }
    });
}

#[test]
fn falscher_content_type() {
    let (_lz, a) = starten(Grenzen::default());
    for typ in ["text/plain", "application/x-www-form-urlencoded", "multipart/form-data; boundary=x", ""] {
        let r = anfrage(a, "POST", "/api/berechnen", typ, GUT);
        assert_eq!(status(&r), "422", "{typ}: {r}");
        assert!(r.contains("model_attributes_type"));
    }
}

#[test]
fn grosse_zahlen_und_viele_zeitraeume_enden_rasch() {
    let (_lz, a) = starten(Grenzen::default());
    let zeitraum = r#"{"von":"2026-03-01","bis":"2026-03-05"}"#;
    let viele = vec![zeitraum; 700].join(",");
    let alt = vec![r#"{"von":"9000-01-01"}"#; 1500].join(",");
    let faelle = [
        r#"{"art":"miete","zugang":"2026-01-01","termine":[3],"frist_monate":1000000000000000000000000000000}"#.to_string(),
        r#"{"art":"miete","zugang":"2026-01-01","termine":[3],"frist_monate":-1000000000000000000000000000000}"#.into(),
        r#"{"art":"miete","zugang":"9999-01-01","mietbeginn":"0001-01-31"}"#.into(),
        r#"{"art":"arbeit","beginn":"2020-01-01","zugang":"2026-01-01","frist_monate":95000}"#.into(),
        r#"{"art":"arbeit","beginn":"2020-01-01","zugang":"2026-01-01","frist_monate":-95000000000000000000}"#.into(),
        format!(r#"{{"art":"arbeit","beginn":"2020-01-01","zugang":"2026-01-01","frist_monate":95000,"krankheit":[{viele}]}}"#),
        format!(r#"{{"art":"arbeit","beginn":"0001-01-01","zugang":"9990-01-01","krankheit":[{alt}]}}"#),
        r#"{"art":"gericht","zustellung":"2026-07-20","anzahl":3650,"einheit":"monate"}"#.into(),
        r#"{"art":"allgemein","start":"9999-12-31","anzahl":10000,"einheit":"jahre"}"#.into(),
    ];
    for f in faelle {
        let beginn = Instant::now();
        let r = anfrage(a, "POST", "/api/berechnen", "application/json", format!(r#"{{"eingabe":{f}}}"#).as_bytes());
        assert!(matches!(status(&r), "200" | "422"), "{}", &f[..f.len().min(100)]);
        // Grosszügig, weil ohne Optimierung gebaut.
        assert!(beginn.elapsed() < Duration::from_secs(8), "{:?} für {}", beginn.elapsed(), &f[..f.len().min(100)]);
    }
}
