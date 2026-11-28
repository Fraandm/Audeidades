#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use axum::{extract::{DefaultBodyLimit, Multipart}, http::{StatusCode, header}, response::{Html, IntoResponse}, routing::{get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, io::{Cursor, Read, Write}, path::{Path, PathBuf}};
#[cfg(windows)]
use std::process::Command;

#[derive(Serialize)]
struct Book { title: String, text: String }

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(|| async { Html(include_str!("../app/index.html")) }))
        .route("/api/book", post(upload)).route("/api/speech", post(speech))
        .route("/api/voices", get(available_voices))
        .layer(DefaultBodyLimit::max(40 * 1024 * 1024));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("No se pudo abrir un puerto local");
    let url = format!("http://{}", listener.local_addr().unwrap());
    println!("Audeidades: {url}");
    #[cfg(windows)]
    {
        let mut edge = open_window(&url).expect("No se pudo abrir Microsoft Edge. Comprueba que esté instalado.");
        let server = tokio::spawn(async move { axum::serve(listener, app).await });
        tokio::task::spawn_blocking(move || edge.wait()).await.expect("No se pudo esperar la ventana").expect("Error al cerrar Edge");
        server.abort();
    }
    #[cfg(not(windows))]
    axum::serve(listener, app).await.unwrap();
}

#[derive(Deserialize)]
struct SpeechRequest { text: String, voice: usize }

async fn available_voices() -> Json<Vec<usize>> {
    let mut voices = Vec::new();
    if asset_path("voices/es_MX-ald-medium.onnx").is_some() { voices.push(0); }
    if asset_path("voices/es_MX-claude-high.onnx").is_some() { voices.push(1); }
    if asset_path("voices/es_MX-laura-high.onnx").is_some() { voices.extend([2, 3]); }
    Json(voices)
}

fn asset_path(path: &str) -> Option<PathBuf> {
    let current = std::env::current_exe().ok()?;
    current.ancestors().skip(1).map(|p| p.join(path)).find(|p| p.is_file())
}

// EPUB markup sometimes separates punctuation from the surrounding words.
// Preserve all signs while removing only typographic whitespace at those boundaries.
fn normalize_punctuation(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for ch in text.chars() {
        if ch.is_whitespace() { space = true; continue; }
        let closing = matches!(ch, '.' | ',' | ';' | ':' | '!' | '?' | '…');
        let after_opening = out.ends_with('¿') || out.ends_with('¡');
        if space && !out.is_empty() && !closing && !after_opening { out.push(' '); }
        out.push(ch);
        space = false;
    }
    out
}

async fn speech(Json(request): Json<SpeechRequest>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || -> Result<Vec<u8>, String> {
        if request.text.trim().is_empty() || request.text.len() > 4000 { return Err("Fragmento de texto inválido".into()); }
        let model = match request.voice {
            0 => "voices/es_MX-ald-medium.onnx",
            1 => "voices/es_MX-claude-high.onnx",
            2 | 3 => "voices/es_MX-laura-high.onnx",
            _ => return Err("Voz no disponible".into()),
        };
        let model = asset_path(model).ok_or("No se encontró el modelo de voz. Comprueba la carpeta voices.")?;
        let piper = asset_path("runtime/piper/piper.exe").ok_or("No se encontró el motor Piper en runtime/piper.")?;
        let mut command = std::process::Command::new(piper);
        command.arg("--model").arg(model).arg("--output_raw").arg("--sentence_silence").arg("0.32")
            .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
        // A reversible alternative to Laura's original model settings.
        // These parameters influence delivery, not the underlying voice or emotions.
        if request.voice == 3 {
            command.args(["--noise_scale", "0.5", "--noise_w", "0.6", "--length_scale", "1.08"]);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        let mut child = command.spawn().map_err(|e| format!("No se pudo iniciar Piper: {e}"))?;
        child.stdin.take().unwrap().write_all(normalize_punctuation(&request.text).as_bytes()).map_err(|e| e.to_string())?;
        let output = child.wait_with_output().map_err(|e| e.to_string())?;
        if !output.status.success() { return Err(format!("Error de Piper: {}", String::from_utf8_lossy(&output.stderr))); }
        let raw = output.stdout;
        if raw.is_empty() { return Err("Piper no generó audio".into()); }
        let len = raw.len() as u32;
        let mut wav = Vec::with_capacity(raw.len() + 44);
        wav.extend_from_slice(b"RIFF"); wav.extend_from_slice(&(36 + len).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt "); wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes()); wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&22050u32.to_le_bytes()); wav.extend_from_slice(&44100u32.to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes()); wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data"); wav.extend_from_slice(&len.to_le_bytes()); wav.extend_from_slice(&raw);
        Ok(wav)
    }).await;
    match result {
        Ok(Ok(audio)) => ([(header::CONTENT_TYPE, "audio/wav")], audio).into_response(),
        Ok(Err(e)) => (StatusCode::BAD_REQUEST, e).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[cfg(windows)]
fn open_window(url: &str) -> std::io::Result<std::process::Child> {
    // A separate temporary profile keeps Edge from reusing an existing process,
    // so the server lifetime follows this application window.
    let profile = std::env::temp_dir().join(format!("audeidades-{}", std::process::id()));
    let candidates = [
        std::env::var_os("ProgramFiles(x86)").map(|p| std::path::PathBuf::from(p).join("Microsoft/Edge/Application/msedge.exe")),
        std::env::var_os("ProgramFiles").map(|p| std::path::PathBuf::from(p).join("Microsoft/Edge/Application/msedge.exe")),
        std::env::var_os("LOCALAPPDATA").map(|p| std::path::PathBuf::from(p).join("Microsoft/Edge/Application/msedge.exe")),
    ];
    let executable = candidates.into_iter().flatten().find(|p| p.is_file())
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "Microsoft Edge no encontrado"))?;
    Command::new(executable).arg(format!("--app={url}"))
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg("--no-first-run").spawn()
}

async fn upload(mut multipart: Multipart) -> impl IntoResponse {
    let result = async {
        let field = multipart.next_field().await.map_err(|e| e.to_string())?.ok_or("Selecciona un archivo")?;
        let name = field.file_name().unwrap_or("Libro").to_string();
        let data = field.bytes().await.map_err(|e| e.to_string())?;
        let fallback = name.clone();
        let text = tokio::task::spawn_blocking(move || {
            if name.to_lowercase().ends_with(".pdf") {
                pdf_extract::extract_text_from_mem(&data).map_err(|e| format!("No se pudo leer el PDF: {e}"))
            } else if name.to_lowercase().ends_with(".epub") {
                read_epub(&data)
            } else { Err("Elige un archivo PDF o EPUB".into()) }
        }).await.map_err(|e| e.to_string())??;
        if text.trim().is_empty() { return Err("No se encontró texto. Los PDF escaneados requieren OCR, que esta aplicación no incluye.".to_string()); }
        Ok(Book { title: fallback.trim_end_matches(".epub").trim_end_matches(".pdf").to_string(), text })
    }.await;
    match result { Ok(book) => (StatusCode::OK, Json(book)).into_response(), Err(e) => (StatusCode::BAD_REQUEST, e).into_response() }
}

fn read_entry(zip: &mut zip::ZipArchive<Cursor<&[u8]>>, path: &str) -> Result<String, String> {
    let mut file = zip.by_name(path).map_err(|e| format!("Archivo EPUB incompleto ({path}): {e}"))?;
    let mut text = String::new();
    file.read_to_string(&mut text).map_err(|e| e.to_string())?;
    Ok(text)
}

fn read_epub(data: &[u8]) -> Result<String, String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(data)).map_err(|e| format!("EPUB inválido: {e}"))?;
    let container = read_entry(&mut zip, "META-INF/container.xml")?;
    let doc = roxmltree::Document::parse(&container).map_err(|e| e.to_string())?;
    let opf_path = doc.descendants().find(|n| n.has_tag_name("rootfile")).and_then(|n| n.attribute("full-path")).ok_or("EPUB sin índice")?.to_string();
    let opf = read_entry(&mut zip, &opf_path)?;
    let doc = roxmltree::Document::parse(&opf).map_err(|e| e.to_string())?;
    let manifest: HashMap<String, String> = doc.descendants().filter(|n| n.has_tag_name("item"))
        .filter_map(|n| Some((n.attribute("id")?.to_string(), n.attribute("href")?.split('#').next()?.to_string()))).collect();
    let paths: Vec<String> = doc.descendants().filter(|n| n.has_tag_name("itemref"))
        .filter_map(|n| manifest.get(n.attribute("idref")?).cloned()).collect();
    let base = Path::new(&opf_path).parent().unwrap_or(Path::new(""));
    let mut output = String::new();
    for path in paths {
        let path = base.join(path).to_string_lossy().replace('\\', "/");
        let html = read_entry(&mut zip, &path)?;
        let fragment = scraper::Html::parse_document(&html);
        let selector = scraper::Selector::parse("p, h1, h2, h3, h4, blockquote").unwrap();
        for node in fragment.select(&selector) {
            let line = node.text().collect::<Vec<_>>().join(" ");
            let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
            if !line.is_empty() { output.push_str(&line); output.push_str("\n\n"); }
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn punctuation_spacing_preserves_spanish_marks_and_decimal_points() {
        assert_eq!(normalize_punctuation(" ¿ Cómo estás ?  ¡ Muy bien !  3.14 "), "¿Cómo estás? ¡Muy bien! 3.14");
        assert_eq!(normalize_punctuation("Dijo: «Hola... ¿qué tal?»"), "Dijo: «Hola... ¿qué tal?»");
        assert_eq!(normalize_punctuation("Sr. García, por favor."), "Sr. García, por favor.");
    }

    #[test]
    fn rejects_invalid_epub() {
        assert!(read_epub(b"no es un epub").is_err());
    }

    #[test]
    fn extracts_available_sample_books() {
        let entries = std::fs::read_dir(".").unwrap();
        for entry in entries.flatten() {
            let path = entry.path();
            let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");
            if extension.eq_ignore_ascii_case("epub") {
                let text = read_epub(&std::fs::read(&path).unwrap()).unwrap();
                assert!(text.len() > 1000, "EPUB sin suficiente texto");
            } else if extension.eq_ignore_ascii_case("pdf") {
                let text = pdf_extract::extract_text_from_mem(&std::fs::read(&path).unwrap()).unwrap();
                assert!(text.len() > 1000, "PDF sin suficiente texto");
            }
        }
    }
}
