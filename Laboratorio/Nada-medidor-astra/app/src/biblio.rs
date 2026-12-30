//! La biblioteca: una ficha por grabación (lo que escribe la persona) y una medida (lo que calcula la app). El audio nunca se copia ni se toca.
use crate::{audio, doc, medidor};
use serde_json::{json, Value};
use std::{collections::HashMap, path::{Path, PathBuf}, sync::{atomic::{AtomicU32, Ordering}, Arc, Mutex}};
struct Obra { av: Arc<AtomicU32>, error: Option<String>, fin: bool }
pub struct Biblio { dir: PathBuf, obras: Mutex<HashMap<String, Obra>>, turno: Mutex<()> }

pub fn decodifica(s: &str) -> String { let b = s.as_bytes(); let mut o = vec![]; let mut i = 0; while i < b.len() { if b[i] == b'%' { if let Some(h) = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) { o.push(h); i += 3; continue } } o.push(if b[i] == b'+' { b' ' } else { b[i] }); i += 1 } String::from_utf8_lossy(&o).into_owned() }
pub fn mime(p: &Path) -> &'static str { match p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase().as_str() { "mp3" => "audio/mpeg", "ogg" | "oga" => "audio/ogg", "flac" => "audio/flac", "mp4" => "video/mp4", "m4a" | "aac" => "audio/mp4", _ => "audio/wav" } }
fn huella(p: &Path) -> String { let mut h: u64 = 0xcbf29ce484222325; for b in p.to_string_lossy().to_lowercase().bytes() { h = (h ^ b as u64).wrapping_mul(0x100000001b3) } format!("{h:016x}") }
fn vale(id: &str) -> bool { id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit()) }
fn praat() -> Option<PathBuf> { let mut l: Vec<PathBuf> = vec![]; if let Some(p) = std::env::var_os("NADA_PRAAT") { l.push(p.into()) } if let Ok(e) = std::env::current_exe() { if let Some(d) = e.parent() { l.push(d.join("Praat.exe")) } } l.into_iter().find(|p| p.is_file()) }
/// escribe entero o no escribe: un corte de luz no deja una ficha a medias
fn escribe(p: &Path, d: &[u8]) -> Result<(), String> { let t = p.with_extension("tmp"); std::fs::write(&t, d).and_then(|_| std::fs::rename(&t, p)).map_err(|e| format!("No se pudo guardar: {e}")) }

impl Biblio {
    pub fn nueva(dir: PathBuf) -> Self { let _ = std::fs::create_dir_all(&dir); Self { dir, obras: Default::default(), turno: Default::default() } }
    fn f(&self, id: &str, t: &str) -> PathBuf { self.dir.join(format!("{id}.{t}.json")) }
    pub fn ficha(&self, id: &str) -> Value { if !vale(id) { return Value::Null } std::fs::read(self.f(id, "ficha")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null) }
    pub fn guarda_ficha(&self, id: &str, mut v: Value) -> Result<(), String> { let a = self.ficha(id); if !a.is_object() || !v.is_object() { return Err("No conozco esa grabación.".into()) } for k in ["ruta", "id", "puesta"] { v[k] = a[k].clone() } escribe(&self.f(id, "ficha"), v.to_string().as_bytes()) }
    pub fn medida(&self, id: &str) -> Result<Vec<u8>, String> { if !vale(id) { return Err("No conozco esa grabación.".into()) } std::fs::read(self.f(id, "medida")).map_err(|_| "Esta grabación aún no está medida.".into()) }
    /// La curva que AUTRIM dibujó en el vídeo, leída de la imagen. Es opcional: si falta o está rota, `null`.
    pub fn autrim(&self, id: &str) -> Vec<u8> {
        if !vale(id) { return b"null".to_vec() }
        std::fs::read(self.f(id, "autrim")).ok()
            .filter(|raw| serde_json::from_slice(raw).is_ok_and(|v| traza_valida(&v, None)))
            .unwrap_or_else(|| b"null".to_vec())
    }
    pub fn ruta(&self, id: &str) -> Option<PathBuf> { self.ficha(id)["ruta"].as_str().map(PathBuf::from) }
    pub fn importa_ragas(&self, dir: &Path) -> Result<Value, String> {
        let dir = std::path::absolute(dir).map_err(|e| e.to_string())?;
        let datos = dir.parent().unwrap_or(&dir).join("Laboratorio").join("Nada-ragas");
        let catalogo: Value = std::fs::read_to_string(datos.join("catalogo.json"))
            .ok()
            .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
            .unwrap_or(Value::Null);
        let entradas: HashMap<&str, &Value> = catalogo["videos"].as_array()
            .into_iter().flatten()
            .filter_map(|v| Some((v["archivo"].as_str()?, v))).collect();
        let mut carpetas = 0;
        let mut videos = 0;
        let mut medidas = 0;
        let mut trazas = 0;
        for carpeta in std::fs::read_dir(&dir).map_err(|e| e.to_string())? {
            let carpeta = carpeta.map_err(|e| e.to_string())?;
            if !carpeta.file_type().map_err(|e| e.to_string())?.is_dir() { continue }
            carpetas += 1;
            let nombre = carpeta.file_name().to_string_lossy().into_owned();
            for archivo in std::fs::read_dir(carpeta.path()).map_err(|e| e.to_string())? {
                let archivo = archivo.map_err(|e| e.to_string())?;
                let ruta = archivo.path();
                if !archivo.file_type().map_err(|e| e.to_string())?.is_file()
                    || !ruta.extension().is_some_and(|e| e.eq_ignore_ascii_case("mp4")) { continue }
                let id = self.anade(&ruta);
                let id = id.as_str().expect("El identificador siempre es texto");
                let mut ficha = self.ficha(id);
                if ficha["raga"].as_str().unwrap_or_default().is_empty() {
                    ficha["raga"] = json!(&nombre);
                }
                let relativo = format!("{nombre}/{}", archivo.file_name().to_string_lossy());
                ficha["relativo"] = json!(&relativo);
                if ficha["musico"].as_str().unwrap_or_default().is_empty() {
                    if let Some((_, artista)) = ruta.file_stem().and_then(|s|s.to_str()).and_then(|s|s.split_once("_-_")) {
                        ficha["musico"] = json!(artista.split(" (").next().unwrap_or("").replace('_', " ").split(' ').map(|w| { let mut c = w.chars(); c.next().map(|x| x.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }).collect::<Vec<_>>().join(" "));
                    }
                }
                ficha["coleccion"] = json!("Videos de ragas");
                self.guarda_ficha(id, ficha)?;
                videos += 1;
                let destino = self.f(id, "medida");
                let ya = destino.is_file();
                if ya { medidas += 1 }

                let Some(entrada) = entradas.get(relativo.as_str()) else { continue };
                let Some(resultado) = entrada["resultado"].as_str() else { continue };
                if resultado.len() != 8 || !resultado.ends_with(".json")
                    || !resultado.as_bytes()[..3].iter().all(u8::is_ascii_digit) { continue }
                // La traza se refresca siempre: la persona no la edita. Una traza ausente o rota no borra la anterior.
                // Si el vídeo es otro, la pantalla lo nota por el SHA-256 y no la enseña.
                if let Ok(raw) = std::fs::read(datos.join("traza-autrim").join(resultado)) {
                    if serde_json::from_slice(&raw).is_ok_and(|v| traza_valida(&v, Some(&relativo))) {
                        escribe(&self.f(id, "autrim"), &raw)?;
                    }
                }
                if self.f(id, "autrim").is_file() { trazas += 1 }
                if ya { continue }
                let meta = archivo.metadata().map_err(|e| e.to_string())?;
                let segundos = meta.modified().ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|t| t.as_secs());
                if entrada["bytes"].as_u64() != Some(meta.len())
                    || entrada["modificado"].as_u64() != segundos { continue }
                // primero la medida hecha con el Sa que casa con la curva del vídeo; si no está, la automática
                let Ok(raw) = std::fs::read(datos.join("medidas-eje").join(resultado)).or_else(|_| std::fs::read(datos.join("medidas").join(resultado))) else { continue };
                let Ok(v) = serde_json::from_slice::<Value>(&raw) else { continue };
                if catalogo["version"] == 1 && medida_valida(&v) {
                    escribe(&destino, &raw)?;
                    medidas += 1;
                }
            }
        }
        Ok(json!({"carpetas":carpetas,"videos":videos,"medidas":medidas,"trazas":trazas}))
    }
    pub fn recoloca(&self, id: &str, p: &Path) { let mut v = self.ficha(id); if v.is_object() { v["ruta"] = json!(p.display().to_string()); let _ = escribe(&self.f(id, "ficha"), v.to_string().as_bytes()); } }
    pub fn anade(&self, p: &Path) -> Value { let id = huella(p); if !self.ficha(&id).is_object() { let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0); let _ = escribe(&self.f(&id, "ficha"), json!({"id":id,"ruta":p.display().to_string(),"archivo":p.file_stem().map(|s|s.to_string_lossy().into_owned()),"puesta":t}).to_string().as_bytes()); } json!(id) }
    pub fn quita(&self, id: &str) { if vale(id) { for t in ["ficha", "medida", "autrim"] { let _ = std::fs::remove_file(self.f(id, t)); } } }
    pub fn lista(&self) -> Value { let mut o: Vec<Value> = std::fs::read_dir(&self.dir).into_iter().flatten().flatten().filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".ficha.json").map(|s| s.to_string())).map(|id| { let mut v = self.ficha(&id); v["medida"] = json!(self.f(&id, "medida").is_file()); v["existe"] = json!(v["ruta"].as_str().map(|r| Path::new(r).is_file()).unwrap_or(false)); if let Some(m) = v.as_object_mut() { m.remove("correcciones"); m.remove("sams"); } v }).filter(|v| v["id"].is_string()).collect(); o.sort_by_key(|v| v["puesta"].as_u64().unwrap_or(0)); json!(o) }
    pub fn progreso(&self, id: &str) -> Value { match self.obras.lock().unwrap().get(id) { None => json!({"fin":true,"p":0}), Some(o) => json!({"p":o.av.load(Ordering::Relaxed),"fin":o.fin,"error":o.error}) } }
    pub fn medir(self: Arc<Self>, id: &str, sa: Option<f64>, notas: &str) {
        let (id, esc) = (id.to_string(), doc::escala(notas)); let av = Arc::new(AtomicU32::new(0)); { let mut o = self.obras.lock().unwrap(); if o.get(&id).map(|o| !o.fin).unwrap_or(false) { return } o.insert(id.clone(), Obra { av: av.clone(), error: None, fin: false }); }
        std::thread::spawn(move || { let _t = self.turno.lock().unwrap_or_else(|e| e.into_inner()); // de una en una: cada medida ya usa todos los núcleos
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<(), String> { let p = self.ruta(&id).ok_or("No conozco esa grabación.")?; let x = audio::lee(&p, None)?; let e = praat(); let sa = sa.filter(|s| (40.0..=500.0).contains(s)); escribe(&self.f(&id, "medida"), doc::a_json(&medidor::mide(&x, sa, &esc, e.as_deref(), &av)).to_string().as_bytes()) })).unwrap_or_else(|_| Err("La medición falló con este audio.".into()));
            if let Some(o) = self.obras.lock().unwrap().get_mut(&id) { o.fin = true; o.error = r.err(); } });
    }
}
include!("icono.rs");

fn medida_valida(v: &Value) -> bool {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let Some(n) = v["n"].as_u64().filter(|x| (1..=100_000_000).contains(x)) else { return false };
    v["v"] == 1 && v["sa"].as_f64().is_some_and(|s| s > 0.0)
        && v["cand"].is_array() && v["deriva"].is_array()
        && [("a",2),("c",2),("e",1),("f",1)].iter().all(|&(k,w)| {
            v[k].as_str().and_then(|s| STANDARD.decode(s).ok()).is_some_and(|bytes|
                bytes.len() == n as usize * w && (k != "e" || bytes.iter().all(|&x| x <= 3)))
        })
}
/// Contrato de `traza-autrim/NNN.json`. Con `archivo`, además tiene que ser la de ese vídeo.
fn traza_valida(v: &Value, archivo: Option<&str>) -> bool {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let Some(n) = v["n"].as_u64().filter(|x| (1..=100_000_000).contains(x)) else { return false };
    let tiempos = |k: &str| v[k].is_null() || v[k].as_array().is_some_and(|a|
        a.iter().all(|t| t.as_f64().is_some_and(|t| t >= 0.0)));
    v["v"] == 1
        && v["archivo"].as_str().is_some_and(|a| archivo.is_none_or(|b| a == b))
        && v["sha256"].as_str().is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        && v["sa"].as_f64().is_some_and(|s| (20.0..=2000.0).contains(&s))
        && v["paso"].as_f64().is_some_and(|p| (p - 0.01).abs() < 1e-9)
        && v["c"].as_str().and_then(|s| STANDARD.decode(s).ok()).is_some_and(|b| b.len() as u64 == n * 2)
        && ["sam", "khali", "vibhag"].into_iter().all(tiempos)
        && (v["valido"].is_null() || v["valido"].as_array().is_some_and(|a| a.iter().all(|q|
            matches!((q[0].as_f64(), q[1].as_f64()), (Some(a), Some(b)) if b >= a))))
}
#[cfg(test)]
mod tests_estudio {
    use super::*;
    fn traza_de(archivo: &str) -> Value {
        json!({"v":1,"archivo":archivo,"sha256":"ab".repeat(32),"sa":131.4,"sa_rotulo":139,"n":2,"paso":0.01,"desfase":0.05,
            "c":"AAAAgw==","resumen":{"comunes":1},"sam":[1.5],"khali":[],"vibhag":[2],"valido":[[0,0.02]]})
    }
    #[test]
    fn traza_exige_su_contrato() {
        let buena = traza_de("Lalit/a.mp4");
        assert!(traza_valida(&buena, Some("Lalit/a.mp4")) && traza_valida(&buena, None));
        assert!(!traza_valida(&buena, Some("Lalit/b.mp4")));
        for k in ["sam", "khali", "vibhag", "valido", "sa_rotulo", "resumen"] {
            let mut v = buena.clone(); v.as_object_mut().unwrap().remove(k);
            assert!(traza_valida(&v, None), "{k} es opcional");
        }
        for (k, malo) in [("v", json!(2)), ("n", json!(3)), ("n", json!(0)), ("c", json!("AAA")), ("sa", json!("139")), ("sha256", json!("ab")),
            ("paso", json!(0.02)), ("sam", json!(["1"])), ("vibhag", json!([-1])), ("valido", json!([[2, 1]])), ("valido", json!([3])), ("archivo", Value::Null)] {
            let mut v = buena.clone(); v[k] = malo.clone();
            assert!(!traza_valida(&v, None), "{k}={malo}");
        }
    }
    #[test]
    fn traza_se_importa_refresca_y_se_quita() {
        let base = std::env::temp_dir().join(format!("nada-traza-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (dir, lab) = (base.join("Videos de ragas"), base.join("Laboratorio").join("Nada-ragas"));
        std::fs::create_dir_all(dir.join("Lalit")).unwrap();
        std::fs::create_dir_all(lab.join("traza-autrim")).unwrap();
        let video = dir.join("Lalit").join("a.mp4");
        std::fs::write(&video, b"test").unwrap();
        std::fs::write(lab.join("catalogo.json"), json!({"version":1,"videos":[{"archivo":"Lalit/a.mp4","resultado":"001.json"}]}).to_string()).unwrap();
        let origen = lab.join("traza-autrim").join("001.json");
        let b = Biblio::nueva(base.join("datos"));
        let id = huella(&video);
        let lee = || serde_json::from_slice::<Value>(&b.autrim(&id)).unwrap();

        assert_eq!(b.importa_ragas(&dir).unwrap()["trazas"], 0);
        assert!(lee().is_null() && b.autrim("../../x") == b"null");
        // con la medida ya puesta también llega, y la medida no se toca
        std::fs::write(b.f(&id, "medida"), b"mia").unwrap();
        let mut t = traza_de("Lalit/a.mp4");
        std::fs::write(&origen, t.to_string()).unwrap();
        assert_eq!(b.importa_ragas(&dir).unwrap()["trazas"], 1);
        assert_eq!(lee()["sa"], 131.4);
        t["sa"] = json!(140);
        std::fs::write(&origen, t.to_string()).unwrap();
        b.importa_ragas(&dir).unwrap();
        assert_eq!(lee()["sa"], 140);
        // una traza rota, o la de otro vídeo, no pisa la buena
        for malo in ["{".to_string(), traza_de("Lalit/b.mp4").to_string()] {
            std::fs::write(&origen, malo).unwrap();
            b.importa_ragas(&dir).unwrap();
            assert_eq!(lee()["sa"], 140);
        }
        assert_eq!(std::fs::read(b.f(&id, "medida")).unwrap(), b"mia");
        assert_eq!(b.lista().as_array().unwrap().len(), 1);
        b.quita(&id);
        assert!(!b.f(&id, "autrim").exists() && lee().is_null());
        std::fs::remove_dir_all(&base).unwrap();
    }
    #[test]
    fn cache_exige_longitud_y_clases_validas() {
        let mut v=json!({"v":1,"n":1,"sa":139,"cand":[],"deriva":[],"a":"AAA=","c":"AAA=","e":"Aw==","f":"AA=="});
        assert!(medida_valida(&v));
        v["e"]=json!("BA==");
        assert!(!medida_valida(&v));
        v["e"]=json!("AA==");
        v["n"]=json!(2);
        assert!(!medida_valida(&v));
    }
    #[test]
    fn importacion_repetida_conserva_usuario_y_original() {
        let base=std::env::temp_dir().join(format!("nada-ragas-test-{}-{:?}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let dir=base.join("Videos de ragas");
        std::fs::create_dir_all(dir.join("Lalit")).unwrap();
        let file=dir.join("Lalit").join("lalit_-_aslam_khan (720p).mp4");
        std::fs::write(&file,b"test").unwrap();
        let b=Biblio::nueva(base.join("datos"));
        assert_eq!(b.importa_ragas(&dir).unwrap()["medidas"],0);
        let id=huella(&file);
        let mut ficha=b.ficha(&id);
        ficha["sa"]=json!(139);
        ficha["sams"]=json!([6.0]);
        b.guarda_ficha(&id,ficha).unwrap();
        b.importa_ragas(&dir).unwrap();
        assert_eq!(b.lista().as_array().unwrap().len(),1);
        assert_eq!(b.ficha(&id)["sa"],139);
        assert_eq!(b.ficha(&id)["sams"],json!([6.0]));
        assert_eq!(std::fs::read(&file).unwrap(),b"test");
        std::fs::remove_file(b.f(&id,"ficha")).unwrap();
        std::fs::remove_file(file).unwrap();
        for path in [dir.join("Lalit"),dir,base.join("datos"),base] {std::fs::remove_dir(path).unwrap()}
    }
}
