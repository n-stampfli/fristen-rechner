//! Fristen-Rechner: Server. PORT (Vorgabe 8000), HOST (Vorgabe 127.0.0.1), APP_DIR (Ordner mit static/, design/).

use fristen_rechner::web::{Grenzen, dienen};
use std::path::PathBuf;
use std::process::ExitCode;

async fn beendet() {
    use tokio::signal::unix::{SignalKind, signal};
    let (Ok(mut term), Ok(mut int)) = (signal(SignalKind::terminate()), signal(SignalKind::interrupt())) else {
        return std::future::pending().await;
    };
    tokio::select! {
        _ = term.recv() => {}
        _ = int.recv() => {}
    }
}

async fn starten() -> Result<(), String> {
    let wurzel = PathBuf::from(
        std::env::var_os("APP_DIR").unwrap_or_else(|| env!("CARGO_MANIFEST_DIR").into()),
    );
    if !wurzel.join("static/index.html").is_file() {
        return Err(format!("Datei fehlt: {} (APP_DIR setzen)", wurzel.join("static/index.html").display()));
    }
    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port: u16 = match std::env::var("PORT") {
        Ok(p) => p.parse().map_err(|_| "PORT ist keine Portnummer.".to_string())?,
        Err(_) => 8000,
    };
    let horcher = tokio::net::TcpListener::bind((host.as_str(), port))
        .await
        .map_err(|e| format!("{host}:{port} ist nicht verfügbar: {}", e.kind()))?;
    let adresse = horcher.local_addr().map_err(|e| e.kind().to_string())?;
    println!("Bereit auf http://{adresse}");
    tokio::select! {
        () = dienen(horcher, wurzel, Grenzen::default()) => {}
        () = beendet() => {}
    }
    Ok(())
}

fn main() -> ExitCode {
    // Panics ohne ihre Meldung ausgeben: sie könnte Teile einer Anfrage enthalten.
    std::panic::set_hook(Box::new(|info| {
        let ort = info.location().map_or_else(String::new, |l| format!(" in {}:{}", l.file(), l.line()));
        eprintln!("Interner Fehler{ort}");
    }));
    let laufzeit = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(4)
        .enable_all()
        .build();
    match laufzeit.map_err(|e| e.kind().to_string()).and_then(|l| l.block_on(starten())) {
        Ok(()) => ExitCode::SUCCESS,
        Err(m) => {
            eprintln!("{m}");
            ExitCode::FAILURE
        }
    }
}
