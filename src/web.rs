//! HTTP: Routen wie die Python-Fassung (FastAPI/Starlette), mit Grenzen für Körpergrösse, langsame und viele
//! Verbindungen. Es wird nichts über den Inhalt einer Anfrage protokolliert.

use crate::api::{self, Antwort};
use http_body_util::{BodyExt, Full};
use hyper::body::{Bytes, Incoming};
use hyper::header::{self, HeaderValue};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::{TokioIo, TokioTimer};
use std::convert::Infallible;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::sync::Semaphore;

/// Die Seite schickt wenige hundert Bytes; 64 KiB reichen für rund 1500 Zeiträume.
pub const MAX_KOERPER: usize = 64 * 1024;
/// So viel wird von einer zu grossen Anfrage noch gelesen (und verworfen), damit die Meldung ankommt.
const MAX_VERWORFEN: usize = 1024 * 1024;

#[derive(Clone, Copy)]
pub struct Grenzen {
    /// Gleichzeitige Verbindungen; weitere warten.
    pub verbindungen: usize,
    /// Kopfzeilen (auch Leerlauf zwischen zwei Anfragen derselben Verbindung).
    pub kopf: Duration,
    /// Der ganze Körper.
    pub koerper: Duration,
    /// Höchstdauer einer Verbindung, auch wenn die Gegenseite die Antwort nicht abholt.
    pub verbindung: Duration,
}

impl Default for Grenzen {
    fn default() -> Self {
        Grenzen {
            verbindungen: 256,
            kopf: Duration::from_secs(10),
            koerper: Duration::from_secs(10),
            verbindung: Duration::from_secs(60),
        }
    }
}

struct Zustand {
    wurzel: PathBuf,
    grenzen: Grenzen,
    /// Höchstens so viele Berechnungen gleichzeitig.
    rechnen: Semaphore,
}

type Antwortkoerper = Response<Full<Bytes>>;

fn antwort(status: u16, typ: &'static str, koerper: impl Into<Bytes>) -> Antwortkoerper {
    let mut r = Response::new(Full::new(koerper.into()));
    *r.status_mut() = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static(typ));
    r
}

const JSON: &str = "application/json";
const TEXT: &str = "text/plain; charset=utf-8";

fn aus_api(a: Antwort) -> Antwortkoerper {
    antwort(a.status, if a.json { JSON } else { TEXT }, a.koerper)
}

fn nicht_gefunden() -> Antwortkoerper {
    antwort(404, JSON, r#"{"detail":"Not Found"}"#)
}

fn methode_falsch(erlaubt: &'static str) -> Antwortkoerper {
    let mut r = antwort(405, JSON, r#"{"detail":"Method Not Allowed"}"#);
    r.headers_mut().insert(header::ALLOW, HeaderValue::from_static(erlaubt));
    r
}

fn intern() -> Antwortkoerper {
    antwort(500, TEXT, "Internal Server Error")
}

/// %XX auflösen wie urllib.parse.unquote.
fn entschluesseln(pfad: &str) -> String {
    let b = pfad.as_bytes();
    let mut aus = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |n: usize| b.get(n).and_then(|c| (*c as char).to_digit(16));
        match (b[i], hex(i + 1), hex(i + 2)) {
            (b'%', Some(h), Some(l)) => {
                aus.push((h * 16 + l) as u8);
                i += 3;
            }
            (c, ..) => {
                aus.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&aus).into_owned()
}

/// Pfad unterhalb von design/ wie os.path.normpath; None, wenn er hinausführt.
fn normalisieren(teil: &str) -> Option<PathBuf> {
    let mut teile = Vec::new();
    for t in teil.split('/') {
        match t {
            "" | "." => {}
            ".." => {
                teile.pop()?;
            }
            t if t.contains('\0') => return None,
            t => teile.push(t),
        }
    }
    Some(teile.iter().collect())
}

fn dateityp(pfad: &Path) -> &'static str {
    match pfad.extension().and_then(|e| e.to_str()) {
        Some("css") => "text/css; charset=utf-8",
        Some("html") => "text/html; charset=utf-8",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        Some("md") => "text/markdown; charset=utf-8",
        _ => TEXT,
    }
}

async fn design_datei(wurzel: &Path, teil: &str) -> Option<Antwortkoerper> {
    let ordner = tokio::fs::canonicalize(wurzel.join("design")).await.ok()?;
    let pfad = tokio::fs::canonicalize(ordner.join(normalisieren(teil)?)).await.ok()?;
    // Auch Verknüpfungen dürfen nicht aus dem Ordner hinausführen.
    if !pfad.starts_with(&ordner) || !tokio::fs::metadata(&pfad).await.ok()?.is_file() {
        return None;
    }
    let inhalt = tokio::fs::read(&pfad).await.ok()?;
    Some(antwort(200, dateityp(&pfad), inhalt))
}

/// Körper lesen, mit Grenze. Err: Antwort an die Gegenseite.
async fn koerper_lesen(mut k: Incoming) -> Result<Vec<u8>, Antwortkoerper> {
    let mut daten = Vec::new();
    let mut gelesen = 0;
    while let Some(stueck) = k.frame().await {
        let Ok(stueck) = stueck else {
            return Err(antwort(400, JSON, r#"{"detail":"There was an error parsing the body"}"#));
        };
        let Ok(stueck) = stueck.into_data() else { continue };
        gelesen += stueck.len();
        if gelesen > MAX_VERWORFEN {
            break;
        }
        if gelesen <= MAX_KOERPER {
            daten.extend_from_slice(&stueck);
        }
    }
    if gelesen > MAX_KOERPER {
        return Err(antwort(413, JSON, r#"{"detail":"Die Anfrage ist zu gross (max. 64 KB)."}"#));
    }
    Ok(daten)
}

async fn berechnen(z: &Arc<Zustand>, anfrage: Request<Incoming>) -> Antwortkoerper {
    let typ = anfrage.headers().get(header::CONTENT_TYPE).map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned());
    let daten = match tokio::time::timeout(z.grenzen.koerper, koerper_lesen(anfrage.into_body())).await {
        Ok(Ok(d)) => d,
        Ok(Err(a)) => return a,
        Err(_) => return antwort(408, JSON, r#"{"detail":"Die Anfrage wurde nicht vollständig übertragen."}"#),
    };
    let Ok(_platz) = z.rechnen.acquire().await else { return intern() };
    // Ausserhalb der Netzwerk-Threads; ein Absturz in der Berechnung beendet nie den Server.
    tokio::task::spawn_blocking(move || api::berechnen(typ.as_deref(), &daten)).await.map_or_else(|_| intern(), aus_api)
}

async fn bearbeiten(z: Arc<Zustand>, anfrage: Request<Incoming>) -> Antwortkoerper {
    let pfad = entschluesseln(anfrage.uri().path());
    let methode = anfrage.method().clone();
    match pfad.as_str() {
        "/" if methode == Method::GET => match tokio::fs::read(z.wurzel.join("static/index.html")).await {
            Ok(seite) => antwort(200, "text/html; charset=utf-8", seite),
            Err(_) => intern(),
        },
        "/api/meta" if methode == Method::GET => antwort(200, JSON, api::meta()),
        "/api/berechnen" if methode == Method::POST => berechnen(&z, anfrage).await,
        "/" | "/api/meta" => methode_falsch("GET"),
        "/api/berechnen" => methode_falsch("POST"),
        p if p.starts_with("/design/") => {
            if methode != Method::GET && methode != Method::HEAD {
                return methode_falsch("GET, HEAD");
            }
            design_datei(&z.wurzel, &p["/design/".len()..]).await.unwrap_or_else(nicht_gefunden)
        }
        p => {
            // Wie Starlette (redirect_slashes).
            let ohne = p.trim_end_matches('/');
            let ziel = if p == "/design" {
                "/design/"
            } else if p.ends_with('/') && matches!(ohne, "/api/meta" | "/api/berechnen") {
                ohne
            } else {
                return nicht_gefunden();
            };
            let wirt = anfrage.headers().get(header::HOST).and_then(|v| v.to_str().ok()).unwrap_or("localhost");
            let frage = anfrage.uri().query().map_or_else(String::new, |q| format!("?{q}"));
            let mut r = antwort(307, TEXT, Bytes::new());
            if let Ok(v) = HeaderValue::from_str(&format!("http://{wirt}{ziel}{frage}")) {
                r.headers_mut().insert(header::LOCATION, v);
            }
            r
        }
    }
}

/// Verbindungen annehmen, bis der Prozess endet. wurzel enthält static/ und design/.
pub async fn dienen(horcher: TcpListener, wurzel: PathBuf, grenzen: Grenzen) {
    let zustand = Arc::new(Zustand { wurzel, grenzen, rechnen: Semaphore::new(4) });
    let plaetze = Arc::new(Semaphore::new(grenzen.verbindungen));
    loop {
        let Ok(platz) = plaetze.clone().acquire_owned().await else { return };
        let Ok((strom, _)) = horcher.accept().await else {
            // z. B. keine freien Dateideskriptoren: kurz warten statt im Kreis drehen.
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        };
        let z = zustand.clone();
        tokio::spawn(async move {
            let dienst = service_fn(move |a| {
                let z = z.clone();
                async move { Ok::<_, Infallible>(bearbeiten(z, a).await) }
            });
            let verbindung = http1::Builder::new()
                .timer(TokioTimer::new())
                .header_read_timeout(grenzen.kopf)
                .max_buf_size(32 * 1024)
                .serve_connection(TokioIo::new(strom), dienst);
            // Fehler (Abbruch, Unsinn, Zeit überschritten) werden nicht protokolliert.
            let _ = tokio::time::timeout(grenzen.verbindung, verbindung).await;
            drop(platz);
        });
    }
}
