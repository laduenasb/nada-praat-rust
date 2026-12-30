// SPDX-License-Identifier: GPL-3.0-or-later
// Direct Rust translation, 2026-12-26, from Praat 7.0.04, praat/praat 8909a1f7e79738ce815e0171ad3685bdfc9f5ef7.
// fon/PitchTier_to_PointProcess.cpp, PointProcess_to_PitchTier
//   (c) 1992-2005,2011,2012,2015-2017,2019,2023,2024 Paul Boersma (GPL-2.0-or-later)
// fon/PitchTier.cpp, PitchTier_create (c) 1992-2008,2010-2013,2015-2018,2021,2022,2024 Paul Boersma (GPL-2.0-or-later)
// fon/RealTier.cpp, RealTier_addPoint (c) 1992-2012,2014-2026 Paul Boersma (GPL-3.0-or-later)
// sys/Collection.h, SortedSetOf::_v_position. fon/praat_Tiers.cpp, NEW_PointProcess_to_PitchTier. See COPYING.

use std::{collections::HashMap,fmt::Write};
use crate::point_process::PointProcess;

/// Valor inicial de «Maximum interval (s)» en Praat.
pub const DEFAULT_MAXIMUM_INTERVAL:f64=0.02;
const MAXIMUM_PULSES:usize=200_000;

/// Puntos (tiempo en s, altura en Hz) ordenados y sin tiempos repetidos.
#[derive(Debug)]
pub struct PitchTier{pub xmin:f64,pub xmax:f64,points:Vec<(f64,f64)>}

impl PitchTier{
    // PitchTier_create
    pub fn new(xmin:f64,xmax:f64)->Self{Self{xmin,xmax,points:Vec::new()}}

    // RealTier_addPoint: `points` es un SortedSetOfDouble, que descarta un punto si su tiempo ya existe.
    pub fn add_point(&mut self,time:f64,value:f64){
        let i=self.points.partition_point(|p|p.0<time);
        if self.points.get(i).is_some_and(|p|p.0==time) {return}
        self.points.insert(i,(time,value));
    }

    /// Todos los puntos. Dos pulsos coincidentes dan una altura infinita, igual que en Praat.
    pub fn points(&self)->&[(f64,f64)]{&self.points}

    /// Archivo de texto largo de Praat. Omite las alturas infinitas, que no son utilizables.
    pub fn to_praat_text(&self)->String{
        let finite:Vec<_>=self.points.iter().filter(|p|p.1.is_finite()).collect();
        let mut s=format!("File type = \"ooTextFile\"\nObject class = \"PitchTier\"\n\nxmin = {} \nxmax = {} \npoints: size = {} \n",
            self.xmin,self.xmax,finite.len());
        for (i,(time,value)) in finite.into_iter().enumerate(){
            let _=write!(s,"points [{}]:\n    number = {time} \n    value = {value} \n",i+1);
        }
        s
    }
}

/// PointProcess_to_PitchTier. Cada intervalo que no supera `maximum_period` (límite incluido) da un punto
/// en su centro, con el inverso de su duración. No hay periodo mínimo ni factor entre vecinos.
pub fn point_process_to_pitch_tier(me:&PointProcess,maximum_period:f64)->PitchTier{
    let mut thee=PitchTier::new(me.xmin,me.xmax);
    for w in me.times().windows(2){
        let interval=w[1]-w[0];
        if interval<=maximum_period {thee.add_point(w[0]+0.5*interval,1.0/interval)}
    }
    thee
}

/// POST /pulsos. Cuerpo: archivo PointProcess de Praat o lista de tiempos en segundos.
/// Consulta: maximo (s), xmin y xmax; el dominio solo se usa con listas y xmax vacío toma el último pulso.
pub fn handle(query:&str,body:&[u8])->Result<Vec<u8>,String>{
    if body.len()>8*1024*1024 {return Err("La lista de pulsos supera 8 MiB.".into())}
    let text=std::str::from_utf8(body).map_err(|_|"El texto debe estar en UTF-8.")?;
    let params:HashMap<_,_>=query.split('&').filter_map(|pair|pair.split_once('=')).collect();
    let num=|key:&str,label:&str|params.get(key).and_then(|n|n.parse::<f64>().ok()).filter(|n|n.is_finite())
        .ok_or_else(||format!("Revisa el campo «{label}»."));
    let maximum=num("maximo","Intervalo máximo")?;
    if maximum<=0.0 {return Err("El intervalo máximo debe ser mayor que cero.".into())}
    let praat_file=PointProcess::is_praat_text(text);
    let p=if praat_file {PointProcess::from_praat_text(text)?} else {
        let xmax=if params.get("xmax").map_or(true,|v|v.is_empty()) {None} else {Some(num("xmax","Dominio: final")?)};
        PointProcess::from_list(text,num("xmin","Dominio: inicio")?,xmax)?
    };
    if p.times().len()>MAXIMUM_PULSES {
        return Err(format!("Hay más de {MAXIMUM_PULSES} pulsos. Usa un fragmento más corto."))
    }
    let tier=point_process_to_pitch_tier(&p,maximum);
    let accepted=p.times().windows(2).filter(|w|w[1]-w[0]<=maximum).count();
    // serde_json escribe null en lugar de una altura infinita.
    serde_json::to_vec(&serde_json::json!({
        "praat_file":praat_file,"xmin":tier.xmin,"xmax":tier.xmax,
        "pulses":p.times().len(),"intervals":p.times().len().saturating_sub(1),"accepted":accepted,
        "points":tier.points(),"pitchtier":tier.to_praat_text()
    })).map_err(|e|e.to_string())
}

#[cfg(test)]
mod tests{
    use super::*;
    fn convert(t:&[f64],maximum:f64)->Vec<(f64,f64)>{
        let p=PointProcess::new(0.,1.,t.to_vec()).unwrap();
        point_process_to_pitch_tier(&p,maximum).points().to_vec()
    }
    fn json(query:&str,body:&str)->serde_json::Value{
        serde_json::from_slice(&handle(query,body.as_bytes()).unwrap()).unwrap()
    }

    #[test]fn midpoint_and_inverse(){
        // Intervalos binarios exactos: 1/128 y 1/64 s.
        assert_eq!(convert(&[0.,1./128.,3./128.],0.02),[(1./256.,128.),(1./64.,64.)]);
    }
    #[test]fn maximum_interval_is_inclusive(){
        let t=[0.,1./128.,3./128.];
        assert_eq!(convert(&t,1./64.).len(),2);
        assert_eq!(convert(&t,0.0156),[(1./256.,128.)]);
        assert!(convert(&t,0.001).is_empty());
    }
    #[test]fn silence_leaves_a_gap(){
        assert_eq!(convert(&[0.,1./64.,0.5,0.5+1./64.],0.02),[(1./128.,64.),(0.5+1./128.,64.)]);
    }
    #[test]fn too_few_pulses(){
        assert!(convert(&[],0.02).is_empty()&&convert(&[0.5],0.02).is_empty());
    }
    #[test]fn repeated_pulses(){
        // Los intervalos nulos caen en el mismo tiempo y el conjunto ordenado conserva solo el primero.
        assert_eq!(convert(&[0.5;4],0.02),[(0.5,f64::INFINITY)]);
        assert_eq!(convert(&[0.25,0.25,0.5],1.),[(0.25,f64::INFINITY),(0.375,4.)]);
    }
    #[test]fn add_point_keeps_a_sorted_set(){
        let mut tier=PitchTier::new(0.,1.);
        for (t,v) in [(0.5,1.),(0.1,2.),(0.3,3.),(0.3,4.),(0.5,5.)] {tier.add_point(t,v)}
        assert_eq!(tier.points(),[(0.1,2.),(0.3,3.),(0.5,1.)]);
    }
    #[test]fn praat_text(){
        let p=PointProcess::new(0.,1.,vec![0.25,0.25,0.5]).unwrap();
        assert_eq!(point_process_to_pitch_tier(&p,1.).to_praat_text(),
            "File type = \"ooTextFile\"\nObject class = \"PitchTier\"\n\nxmin = 0 \nxmax = 1 \npoints: size = 1 \npoints [1]:\n    number = 0.375 \n    value = 4 \n");
    }
    #[test]fn request(){
        let d=json("maximo=1&xmin=0&xmax=","0.5 0.25; 0.25");
        assert_eq!(d["points"],serde_json::json!([[0.25,null],[0.375,4.0]]));
        assert_eq!((d["pulses"].as_u64(),d["intervals"].as_u64(),d["accepted"].as_u64()),(Some(3),Some(2),Some(2)));
        assert_eq!((d["xmin"].as_f64(),d["xmax"].as_f64(),d["praat_file"].as_bool()),(Some(0.),Some(0.5),Some(false)));
        // El dominio del archivo prevalece sobre el escrito en la consulta.
        let file="File type = \"ooTextFile\"\nObject class = \"PointProcess\"\n\n-1\n2\n2\n0.25\n0.5\n";
        let d=json("maximo=1&xmin=0&xmax=9",file);
        assert_eq!((d["xmin"].as_f64(),d["xmax"].as_f64(),d["praat_file"].as_bool()),(Some(-1.),Some(2.),Some(true)));
        assert_eq!(d["points"],serde_json::json!([[0.375,4.0]]));
    }
    #[test]fn bad_requests(){
        for q in ["xmin=0","maximo=0&xmin=0","maximo=-1&xmin=0","maximo=NaN&xmin=0","maximo=inf&xmin=0","maximo=0.02","maximo=0.02&xmin=1&xmax=0"] {
            assert!(handle(q,b"0.1 0.2").is_err(),"{q}");
        }
        for body in [&b""[..],b"0,1 0,2",b"\xff"] {assert!(handle("maximo=0.02&xmin=0",body).is_err())}
        let many="0 ".repeat(MAXIMUM_PULSES+1);
        assert!(handle("maximo=0.02&xmin=0",many.as_bytes()).is_err());
    }
}
