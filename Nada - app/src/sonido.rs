//! Laboratorio de sonido: abre, graba, dibuja y mide cualquier audio. Las medidas están en voz.rs; aquí solo se guarda el sonido abierto y se responde a la ventana.
use crate::{audio, voz};
use serde_json::{json, Value};
use std::{collections::HashMap, path::Path, sync::{Arc, Mutex}};
/// Se trabaja con los primeros 20 minutos a la frecuencia original: una hora entera ocuparía más de 600 MB.
const TOPE: f64 = 1200.0; const TRAMO: f64 = 60.0;
pub struct Sonido { nombre: String, x: Vec<f32>, fs: f64, cortado: bool }
static ABIERTO: Mutex<Option<Arc<Sonido>>> = Mutex::new(None);
type R = Result<(String, Vec<u8>), String>;
fn js(v: Value) -> R { Ok(("application/json; charset=utf-8".into(), v.to_string().into_bytes())) }
fn nu(v: f64) -> Value { if v.is_finite() { json!((v * 1e5).round() / 1e5) } else { Value::Null } }
fn pone(s: Sonido) -> R { let r = json!({"nombre":s.nombre,"dur":s.x.len() as f64 / s.fs,"fs":s.fs,"cortado":s.cortado}); *ABIERTO.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(s)); js(r) }
fn lee(p: &Path) -> Result<Sonido, String> { let (x, fs, cortado) = audio::lee_original(p, TOPE)?; Ok(Sonido { nombre: p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), x, fs: fs as f64, cortado }) }
fn ajustes(q: &HashMap<String, String>) -> voz::Ajustes {
    let n = |k: &str, a: f64, b: f64, d: f64| q.get(k).and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite()).unwrap_or(d).clamp(a, b); let d = voz::Ajustes::default();
    let f0_min = n("f0a", 40.0, 500.0, d.f0_min); voz::Ajustes { f0_min, f0_max: n("f0b", 80.0, 1500.0, d.f0_max).max(f0_min * 1.5), formante_max: n("fm", 3000.0, 8000.0, d.formante_max), formantes: 5, ventana_ms: n("ven", 3.0, 60.0, d.ventana_ms) }
}
fn informe(x: &[f32], fs: f64, a: f64, b: f64, j: &voz::Ajustes) -> Value {
    let i = voz::informe(x, fs, a, b, j);
    json!({"desde":nu(a),"hasta":nu(b),"duracion":nu(i.duracion),"sonoro":nu(i.sonoro),"f0_mediana":nu(i.f0_mediana),"f0_min":nu(i.f0_min),"f0_max":nu(i.f0_max),"f0_desv":nu(i.f0_desv_semitonos),"db":nu(i.intensidad_media),"jitter":nu(i.jitter_local),"rap":nu(i.jitter_rap),"shimmer":nu(i.shimmer_local),"apq3":nu(i.shimmer_apq3),"hnr":nu(i.hnr),"f":i.f.iter().map(|v| nu(*v)).collect::<Vec<_>>(),"pulsos":i.pulsos,"cortes":nu(i.cortes),"avisos":i.avisos})
}
pub fn sirve(ruta: &str, q: &HashMap<String, String>, cuerpo: &[u8], de_biblioteca: Option<std::path::PathBuf>) -> R {
    let filtro = |t: &str| rfd::FileDialog::new().set_title(t).add_filter("Audio", crate::AUDIO);
    match ruta {
        "abrir" => return match if q.contains_key("id") { Some(de_biblioteca.ok_or("No conozco esa grabación.")?) } else { None }.or_else(|| filtro("Elige un audio").pick_file()) { Some(p) => pone(lee(&p)?), None => js(Value::Null) },
        "grabado" => { // muestras f32 del micrófono, tal como llegan de la ventana
            let fs: f64 = q.get("fs").and_then(|v| v.parse().ok()).filter(|v| (8000.0..=192000.0).contains(v)).ok_or("La grabación no dice su frecuencia.")?;
            let x: Vec<f32> = cuerpo.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).map(|v| if v.is_finite() { v } else { 0.0 }).take((TOPE * fs) as usize).collect();
            if (x.len() as f64) < fs * 0.1 { return Err("La grabación es demasiado corta.".into()) } return pone(Sonido { nombre: "Grabación del micrófono".into(), x, fs, cortado: false }) }
        "lote" => { let l = filtro("Elige los audios que quieres medir").pick_files().unwrap_or_default(); let j = ajustes(q);
            return js(json!(l.iter().map(|p| match lee(p) { Ok(s) => { let d = s.x.len() as f64 / s.fs; let mut v = informe(&s.x, s.fs, 0.0, d, &j); v["archivo"] = json!(s.nombre); v } Err(e) => json!({"archivo":p.file_name().map(|n| n.to_string_lossy().into_owned()),"error":e}) }).collect::<Vec<_>>())) }
        _ => {}
    }
    let s = ABIERTO.lock().unwrap_or_else(|e| e.into_inner()).clone(); if ruta == "actual" { return js(match &s { Some(s) => json!({"nombre":s.nombre,"dur":s.x.len() as f64 / s.fs,"fs":s.fs,"cortado":s.cortado}), None => Value::Null }) }
    let s = s.ok_or("Abre o graba primero un sonido.")?; let dur = s.x.len() as f64 / s.fs;
    let t = |k: &str, d: f64| q.get(k).and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite()).unwrap_or(d).clamp(0.0, dur); let (a, b) = (t("a", 0.0), t("b", dur)); if b - a < 0.001 { return Err("El tramo es demasiado corto.".into()) }
    let en = |k: &str, d: usize, m: usize| q.get(k).and_then(|v| v.parse::<usize>().ok()).unwrap_or(d).clamp(2, m); let (i, k) = ((a * s.fs) as usize, ((b * s.fs) as usize).min(s.x.len())); let j = ajustes(q); let bin = |v: Vec<u8>| Ok(("application/octet-stream".to_string(), v));
    match ruta {
        // mínimo y máximo de cada columna, en i16
        "onda" => { let n = en("n", 1000, 4000); let y = &s.x[i..k]; let mut o = Vec::with_capacity(n * 4); for c in 0..n { let (u, v) = (c * y.len() / n, ((c + 1) * y.len() / n).max(c * y.len() / n + 1).min(y.len())); let (mut lo, mut hi) = (0f32, 0f32); if u < v { lo = f32::MAX; hi = f32::MIN; for z in &y[u..v] { lo = lo.min(*z); hi = hi.max(*z) } } for z in [lo, hi] { o.extend(((z.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()) } } bin(o) }
        "espectro" => { let e = voz::espectrograma(&s.x, s.fs, a, b, en("col", 900, 2400), en("fil", 320, 800), q.get("tope").and_then(|v| v.parse().ok()).filter(|v: &f64| v.is_finite()).unwrap_or(5000.0).clamp(500.0, (s.fs / 2.0).max(500.0)), j.ventana_ms); bin(e.db) }
        "curvas" => { if b - a > TRAMO { return Err("Acerca la vista a un minuto o menos para ver las curvas.".into()) }
            // medio segundo de margen: la altura y los pulsos no notan el borde de la vista
            let m = (0.5 * s.fs) as usize; let i0 = i.saturating_sub(m); let y = &s.x[i0..(k + m).min(s.x.len())]; let t0 = i0 as f64 / s.fs; let al = voz::altura(y, s.fs, &j); let it = voz::intensidad(y, s.fs, j.f0_min);
            let pares = |c: &voz::Curva| c.v.iter().enumerate().map(|(n, v)| (t0 + c.t0 + n as f64 * c.dt, *v)).filter(|p| p.0 >= a && p.0 <= b).map(|p| json!([nu(p.0), nu(p.1 as f64)])).collect::<Vec<_>>();
            let pu: Vec<Value> = if b - a <= 5.0 { voz::pulsos(y, s.fs, &al).into_iter().map(|p| p + t0).filter(|p| *p >= a && *p <= b).map(nu).collect() } else { vec![] };
            let fo: Vec<Value> = voz::formantes(y, s.fs, &j).iter().enumerate().map(|(n, f)| (t0 + n as f64 * 0.01, f)).filter(|p| p.0 >= a && p.0 <= b).map(|(t, f)| json!([nu(t), f.iter().map(|g| (g[0] as f64).round()).collect::<Vec<_>>()])).collect();
            js(json!({"altura":pares(&al),"db":pares(&it),"formantes":fo,"pulsos":pu})) }
        "informe" => js(informe(&s.x, s.fs, a, b, &j)),
        "medio" => js(json!(voz::espectro_medio(&s.x, s.fs, a, b, 50.0).iter().filter(|p| p.0 <= 10000.0).map(|p| json!([nu(p.0 as f64), nu(p.1 as f64)])).collect::<Vec<_>>())),
        "wav" => Ok(("audio/wav".into(), audio::wav16(&s.x[i..k], s.fs as usize))),
        _ => Err("No existe.".into()),
    }
}
