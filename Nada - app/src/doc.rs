// De la medida a lo que lee la ventana, y al revés.
use crate::medidor::Medida;
use base64::{engine::general_purpose::STANDARD as B, Engine};
use serde_json::{json, Value};
pub fn i16s(v: impl Iterator<Item = f32>) -> String { let mut o = vec![]; for x in v { let q = if x.is_nan() { -32000 } else { (x * 10.0).round().clamp(-31999.0, 32000.0) as i16 }; o.extend(q.to_le_bytes()) } B.encode(o) }
pub fn a_json(m: &Medida) -> Value {
    let n = m.c.len(); let v = m.es.iter().filter(|e| **e > 0).count() as f64; let q = |k: u8| (1000.0 * m.es.iter().filter(|e| **e == k).count() as f64 / v.max(1.0)).round() / 10.0;
    json!({"v":2,"segunda":"nada","n":n,"sa":(m.sa*100.0).round()/100.0,"cand":m.cand.iter().map(|c|json!([(c.sa*100.0).round()/100.0,(c.p*10.0).round()/10.0])).collect::<Vec<_>>(),
      "suena":(1000.0*v/n.max(1) as f64).round()/10.0,"coinciden":q(1),"medias":q(2),"discrepan":q(3),"deriva":m.deriva.iter().map(|d|json!([d.0,(d.1*10.0).round()/10.0])).collect::<Vec<_>>(),
      "contraste_cents10":i16s(m.contraste.iter().cloned()),"rescatadas":m.rescatadas,"c":i16s(m.c.iter().cloned()),"a":i16s(m.alt.iter().cloned()),"e":B.encode(&m.es),"f":B.encode(m.fz.iter().zip(&m.es).map(|(f,e)| if *e==0 {0u8} else {(255.0*(f.clamp(0.0,1.5)/1.5).sqrt()) as u8}).collect::<Vec<u8>>())})
}
pub fn escala(n: &str) -> Vec<i32> { n.chars().filter_map(|c| "SrRgGmMPdDnN".find(c).map(|i| i as i32)).collect() }
