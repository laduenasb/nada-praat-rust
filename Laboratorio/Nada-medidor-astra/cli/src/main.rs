#[path="../../app/src/audio.rs"] mod audio;
#[path="../../app/src/medidor.rs"] mod medidor;
#[path="../../app/src/doc.rs"] mod doc;
#[path="../../app/src/segunda.rs"] mod segunda;
use serde_json::json;use std::{path::Path,sync::atomic::AtomicU32};fn main(){let args:Vec<_>=std::env::args().collect();let en=|i:usize|args.get(i).map(String::as_str).unwrap_or_default();
    if en(1) == "--sa" { let c = medidor::busca_sa(&audio::lee(Path::new(en(2)), None).unwrap(), &doc::escala(en(4)), &AtomicU32::new(0)); std::fs::write(en(3), json!(c.iter().map(|c| vec![c.sa, c.p]).collect::<Vec<_>>()).to_string()).unwrap(); return }
    if en(1) == "--medir" {
        let t = std::time::Instant::now(); let r = audio::lee(Path::new(en(2)), None); let t1 = t.elapsed().as_secs_f32();
        let j = match r { Err(e) => json!({"error":e}), Ok(x) => { let m = medidor::mide(&x, en(5).parse().ok(), &doc::escala(en(6)), Some(Path::new(en(4))), &AtomicU32::new(0)); let mut j = doc::a_json(&m); j["seg"] = json!([t1, t.elapsed().as_secs_f32()]); j } };
        std::fs::write(en(3), j.to_string()).unwrap(); return
    }
}