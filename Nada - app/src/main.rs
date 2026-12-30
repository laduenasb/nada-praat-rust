#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Nāda para Windows: una ventana (WebView2) y un pequeño servidor interno que solo oye esa ventana.
mod audio; mod biblio; mod doc; mod medidor; mod patron; mod segunda; mod sonido; mod voz;
use biblio::Biblio;
use serde_json::{json, Value};
use std::{path::{Path, PathBuf}, sync::{atomic::AtomicU32, Arc}};
use tao::{dpi::LogicalSize, event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoopBuilder}, window::WindowBuilder};
use wry::{http::{Request, Response}, DragDropEvent, NewWindowResponse, WebContext, WebViewBuilder};

enum Aviso { Soltado(Vec<PathBuf>), Titulo(String) }
const AUDIO: &[&str] = &["mp3", "wav", "flac", "ogg", "oga", "m4a", "aac", "aif", "aiff", "mp4"];
const UI: &[(&str, &str, &[u8])] = &[
    ("/", "text/html; charset=utf-8", include_bytes!("../ui/maestros.html")), ("/maestros.js", "text/javascript; charset=utf-8", include_bytes!("../ui/maestros.js")), ("/notas.js", "text/javascript; charset=utf-8", include_bytes!("../ui/notas.js")),
    ("/sonido", "text/html; charset=utf-8", include_bytes!("../ui/sonido.html")), ("/sonido.js", "text/javascript; charset=utf-8", include_bytes!("../ui/sonido.js")),
    ("/estudio.js", "text/javascript; charset=utf-8", include_bytes!("../ui/estudio.js")),
    ("/autrim.json", "application/json; charset=utf-8", include_bytes!("../ui/autrim.json")),
    ("/ragas.json", "application/json; charset=utf-8", include_bytes!("../ui/ragas.json")), ("/componer", "text/html; charset=utf-8", include_bytes!("../../Nada - Raga electronico.html")),
    ("/fisica.js", "text/javascript; charset=utf-8", include_bytes!("../../Nada - codigo/src/fisica.js")), ("/solista.js", "text/javascript; charset=utf-8", include_bytes!("../../Nada - codigo/src/solista.js")), ("/sinte.js", "text/javascript; charset=utf-8", include_bytes!("../../Nada - codigo/src/sinte.js"))];

/// Los enlaces se abren en el navegador de siempre, nunca dentro de la app
fn fuera(u: &str) { if u.starts_with("https://") && !u.contains(['"', ' ', '\n']) { let _ = std::process::Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler", u]).spawn(); } }
fn dentro(u: &str) -> bool { u.starts_with("http://nada.localhost/") || u.starts_with("nada://") || u == "about:blank" || u.starts_with("blob:") || u.starts_with("data:") }

fn sirve(b: &Arc<Biblio>, r: &Request<Vec<u8>>) -> Result<(String, Vec<u8>), String> {
    let p = r.uri().path(); let q: std::collections::HashMap<String, String> = r.uri().query().unwrap_or("").split('&').filter_map(|k| k.split_once('=')).map(|(a, v)| (a.to_string(), biblio::decodifica(v))).collect();
    if let Some((_, m, d)) = UI.iter().find(|u| u.0 == p) {
        if p != "/componer" { return Ok((m.to_string(), d.to_vec())) }
        let t = String::from_utf8_lossy(d).replacen("<!--MODO-->", "<nav aria-label=\"Modo\" style=\"display:flex;gap:4px;flex-shrink:0\"><a href=\"/\" style=\"color:inherit;text-decoration:none;padding:8px 12px\">Maestros</a><a href=\"/sonido\" style=\"color:inherit;text-decoration:none;padding:8px 12px\">Laboratorio</a><b aria-current=\"page\" style=\"font-weight:400;background:var(--cr);color:var(--deep);padding:8px 12px;border-radius:8px\">Componer</b></nav>", 1); return Ok((m.to_string(), t.into_bytes()))
    }
    let id = q.get("id").cloned().unwrap_or_default(); let cu = || serde_json::from_slice::<Value>(r.body()).map_err(|_| "Petición mal formada.".to_string()); let ok = |v: Value| Ok(("application/json; charset=utf-8".to_string(), v.to_string().into_bytes()));
    match p {
        "/api/lista" => ok(b.lista()),
        "/api/importar-ragas" if r.method() == "POST" => {
            let dir = rfd::FileDialog::new()
                .set_title("Selecciona la carpeta Videos de ragas").pick_folder();
            match dir { Some(dir) => ok(b.importa_ragas(&dir)?), None => ok(Value::Null) }
        }
        "/api/abrir" => { let f = rfd::FileDialog::new().set_title("Elige una o varias grabaciones").add_filter("Audio", AUDIO).pick_files().unwrap_or_default(); ok(json!(f.iter().map(|p| b.anade(p)).collect::<Vec<_>>())) }
        "/api/anade" => ok(json!(cu()?.as_array().map(|a| { let l: Vec<_> = a.iter().filter_map(|p| p.as_str()).map(Path::new).filter(|p| AUDIO.contains(&p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase().as_str())).map(|p| b.anade(p)).collect(); if l.is_empty() { Err("Ahí no hay ningún audio que la app sepa leer. Prueba con MP3, WAV, FLAC, OGG o M4A.") } else { Ok(l) } }).transpose()?)),
        "/api/medir" => { let c = cu()?; b.clone().medir(&id, c["sa"].as_f64(), c["notas"].as_str().unwrap_or("")); ok(json!(true)) }
        "/api/progreso" => ok(b.progreso(&id)),
        "/api/ficha" if r.method() == "POST" => { b.guarda_ficha(&id, cu()?)?; ok(json!(true)) }
        "/api/ficha" => ok(b.ficha(&id)),
        "/api/medida" => Ok(("application/json".into(), b.medida(&id)?)),
        "/api/autrim" => Ok(("application/json".into(), b.autrim(&id))),
        "/api/quitar" => { b.quita(&id); ok(json!(true)) }
        "/api/buscar-audio" => { let f = rfd::FileDialog::new().set_title("¿Dónde está ahora la grabación?").pick_file(); if let Some(f) = &f { b.recoloca(&id, f) } ok(json!(f.is_some())) }
        "/api/guardar" => { let n = q.get("nombre").cloned().unwrap_or("nada".into()); let e = n.rsplit('.').next().unwrap_or("").to_string(); match rfd::FileDialog::new().set_title("Guardar").set_file_name(&n).add_filter(e.to_uppercase(), &[e.as_str()]).save_file() { Some(f) => { std::fs::write(&f, r.body()).map_err(|e| format!("No se pudo guardar: {e}"))?; ok(json!(f.display().to_string())) } None => ok(Value::Null) } }
        "/api/modulo-praat" => {
            let modulo = std::env::current_exe().map_err(|e| e.to_string())?
                .with_file_name("Nada-Praat.exe");
            if r.method() == "POST" {
                if !modulo.is_file() { return Err("No se encuentra Nada-Praat.exe junto a Nāda.".into()) }
                std::process::Command::new(&modulo).spawn().map_err(|e| e.to_string())?;
            }
            ok(json!(modulo.is_file()))
        }
        "/api/fuera" => { fuera(cu()?.as_str().unwrap_or("")); ok(json!(true)) }
        "/audio" => { let f = b.ruta(&id).ok_or("No conozco esa grabación.")?; let d = std::fs::read(&f).map_err(|_| "La grabación ya no está donde estaba.".to_string())?; Ok((biblio::mime(&f).into(), d)) }
        _ if p.starts_with("/api/sonido/") => sonido::sirve(&p[12..], &q, r.body(), b.ruta(&id)),
        _ => Err("No existe.".into()),
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect(); let en = |i: usize| a.get(i).map(|s| s.as_str()).unwrap_or("");
    // Uso sin ventana, para pruebas:  nada.exe --sa audio salida.json [notas]   ·   nada.exe --medir audio salida.json [sa | -] [notas]
    if en(1) == "--sa" { let c = medidor::busca_sa(&audio::lee(Path::new(en(2)), None).unwrap(), &doc::escala(en(4)), &AtomicU32::new(0)); std::fs::write(en(3), json!(c.iter().map(|c| vec![c.sa, c.p]).collect::<Vec<_>>()).to_string()).unwrap(); return }
    if en(1) == "--analiza" { let (x, fs, _) = audio::lee_original(Path::new(en(2)), 1200.0).unwrap(); let x: Vec<f64> = x.iter().map(|v| *v as f64).collect(); std::fs::write(en(3), patron::todo(&x, fs as f64).to_string()).unwrap(); return }
    if en(1) == "--medir" {
        let t = std::time::Instant::now(); let r = audio::lee(Path::new(en(2)), None); let t1 = t.elapsed().as_secs_f32();
        let j = match r { Err(e) => json!({"error":e}), Ok(x) => { let m = medidor::mide(&x, en(4).parse().ok(), &doc::escala(en(5)), &AtomicU32::new(0)); let mut j = doc::a_json(&m); j["seg"] = json!([t1, t.elapsed().as_secs_f32()]); j } };
        std::fs::write(en(3), j.to_string()).unwrap(); return
    }
    let dir = std::env::var_os("NADA_DATOS").map(PathBuf::from).or_else(|| {
        let exe = std::env::current_exe().ok()?;
        let parent = exe.parent()?;
        parent.join("estudio.portable").is_file().then(|| parent.join("Datos"))
    }).unwrap_or_else(|| PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Nada"));
    let bib = Arc::new(Biblio::nueva(dir.join("biblioteca"))); if en(1) == "--importar-ragas" {
        let result = bib.importa_ragas(Path::new(en(2))).unwrap_or_else(|e| json!({"error":e}));
        std::fs::write(en(3), result.to_string()).unwrap();
        return
    }
    let ev = EventLoopBuilder::<Aviso>::with_user_event().build(); let px = ev.create_proxy();
    // archivos pasados al abrir la app («Abrir con…»)
    let ini: Vec<PathBuf> = a.iter().skip(1).filter(|s| !s.starts_with("--")).map(PathBuf::from).filter(|p| p.is_file()).collect(); for p in &ini { bib.anade(p); }
    let ve = WindowBuilder::new().with_title("Nāda").with_inner_size(LogicalSize::new(1280.0, 820.0)).with_min_inner_size(LogicalSize::new(720.0, 560.0)).with_window_icon(icono()).build(&ev).expect("no se pudo crear la ventana");
    let mut cx = WebContext::new(Some(dir.join("ventana"))); let (b2, p2, p3) = (bib.clone(), px.clone(), px.clone());
    let w = WebViewBuilder::new_with_web_context(&mut cx).with_background_color((53, 16, 42, 255)).with_autoplay(true).with_devtools(std::env::var_os("NADA_DATOS").is_some())
        .with_asynchronous_custom_protocol("nada".into(), move |_, r, s| { let b = b2.clone(); std::thread::spawn(move || { let (c, (m, d)) = match sirve(&b, &r) { Ok(x) => (200, x), Err(e) => (400, ("text/plain; charset=utf-8".into(), e.into_bytes())) }; s.respond(Response::builder().status(c).header("Content-Type", m).header("Cache-Control", "no-store").body(d).unwrap()) }); })
        .with_drag_drop_handler(move |e| { if let DragDropEvent::Drop { paths, .. } = e { let _ = p2.send_event(Aviso::Soltado(paths)); } true })
        .with_navigation_handler(|u| { if dentro(&u) { true } else { fuera(&u); false } }).with_new_window_req_handler(|u, _| { fuera(&u); NewWindowResponse::Deny })
        .with_document_title_changed_handler(move |t| { let _ = p3.send_event(Aviso::Titulo(t)); }).with_url("nada://localhost/").build(&ve);
    let w = match w { Ok(w) => w, Err(e) => { rfd::MessageDialog::new().set_title("Nāda").set_description(format!("Nāda necesita Microsoft Edge WebView2, que Windows 10 y 11 suelen traer.\n\nInstálalo desde microsoft.com/edge/webview2 y vuelve a abrirla.\n\n{e}")).show(); return } };
    ev.run(move |e, _, cf| { *cf = ControlFlow::Wait; match e {
        Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *cf = ControlFlow::Exit,
        Event::UserEvent(Aviso::Soltado(p)) => { let _ = w.evaluate_script(&format!("window.alSoltar&&alSoltar({})", json!(p.iter().map(|p| p.display().to_string()).collect::<Vec<_>>()))); }
        Event::UserEvent(Aviso::Titulo(t)) => ve.set_title(&t), _ => {} } });
}
/// La curva dorada sobre granate, dibujada por código
fn icono() -> Option<tao::window::Icon> { let n = 64u32; tao::window::Icon::from_rgba(biblio::dibuja_icono(n), n, n).ok() }
