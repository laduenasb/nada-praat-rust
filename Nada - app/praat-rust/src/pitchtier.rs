// SPDX-License-Identifier: GPL-3.0-or-later
// Direct Rust translation, 2026-12-26, from Praat 7.0.04, praat/praat 8909a1f7e79738ce815e0171ad3685bdfc9f5ef7.
// fon/PitchTier_to_PointProcess.cpp (c) 1992-2005,2011,2012,2015-2017,2019,2023,2024 Paul Boersma (GPL-2.0-or-later)
// fon/PointProcess.cpp, PointProcess_addPoint (c) 1992-2012,2014-2022,2024 Paul Boersma (GPL-2.0-or-later)
// fon/RealTier.cpp, RealTier_addPoint (c) 1992-2012,2014-2026 Paul Boersma (GPL-3.0-or-later)
// sys/Collection.h, SortedSetOfDoubleOf; melder/NUM.h, NUMsqrt_0. See COPYING.
//
// La lectura de la lista, los límites de tamaño y el JSON son propios de Nāda.

/// Límite de Nāda, no de Praat. El texto exportado cabe así en los 8 MiB que admite /jitter.
pub const MAX_PULSES:usize=200_000;

/// Curva de frecuencia: puntos (segundos, Hz) con tiempos estrictamente crecientes.
#[derive(Debug)]
pub struct PitchTier{pub xmin:f64,pub xmax:f64,points:Vec<(f64,f64)>}

/// Tiempos de los pulsos, en orden, con el dominio de la curva.
#[derive(Debug)]
pub struct Pulses{pub xmin:f64,pub xmax:f64,pub t:Vec<f64>}

// melder/NUM.h, NUMsqrt_0: cero también para NaN.
fn sqrt_0(x:f64)->f64{if x>=0.0 {x.sqrt()} else {0.0}}

// PointProcess_addPoint: un tiempo repetido solo se conserva si llega al final.
fn add_point(t:&mut Vec<f64>,x:f64)->Result<(),String>{
    if !x.is_finite() {return Err("La curva produce un pulso en un tiempo indefinido.".into())}
    if t.last().map_or(true,|&last|x>=last) {
        t.push(x);
    } else {
        let left=t.partition_point(|&v|v<=x);
        if left==0||t[left-1]!=x {t.insert(left,x)}
    }
    Ok(())
}

impl PitchTier{
    /// Admite puntos en cualquier orden. Si un tiempo se repite vale el primero, como en SortedSetOfDouble.
    pub fn new(xmin:f64,xmax:f64,mut points:Vec<(f64,f64)>)->Result<Self,String>{
        if !xmin.is_finite()||!xmax.is_finite()||xmax<=xmin {
            return Err("El final del dominio debe ser mayor que el inicio.".into())
        }
        if !points.iter().all(|p|p.0.is_finite()&&p.1.is_finite()) {
            return Err("La curva contiene valores no finitos.".into())
        }
        points.sort_by(|a,b|a.0.partial_cmp(&b.0).unwrap()); // estable
        points.dedup_by(|later,first|later.0==first.0);
        Ok(Self{xmin,xmax,points})
    }

    pub fn points(&self)->&[(f64,f64)]{&self.points}

    /// PitchTier_to_PointProcess. Interpola linealmente entre puntos y prolonga con valor constante
    /// hasta los extremos del dominio. Coloca un pulso cada vez que el área alcanza un ciclo.
    pub fn to_point_process(&self)->Result<Pulses,String>{
        let mut t=Vec::new();
        let p=&self.points;
        let size=p.len();
        let mut area=0.5_f64; // un suceso imaginario medio periodo antes del comienzo
        if size>0 {
            for interval in 0..=size {
                // `interval` cuenta desde 1 en el original; el punto i de Praat es p[i-1].
                let t1=if interval==0 {self.xmin} else {p[interval-1].0};
                let t2=if interval==size {self.xmax} else {p[interval].0};
                let f1=p[if interval==0 {0} else {interval-1}].1;
                let f2=p[if interval==size {size-1} else {interval}].1;
                // Los mul_add reproducen la fusión esperable en el ejecutable x86-64-v3 de Windows.
                area=((t2-t1)*0.5).mul_add(f1+f2,area);
                if !area.is_finite()||area+t.len() as f64>=MAX_PULSES as f64+1.0 {
                    return Err(format!("La curva produce más de {MAX_PULSES} pulsos. Reduce el dominio o revisa las frecuencias."))
                }
                while area>=1.0 {
                    let slope=(f2-f1)/(t2-t1);
                    area-=1.0;
                    let discriminant=(-(2.0*area)).mul_add(slope,f2*f2);
                    add_point(&mut t,t2-2.0*area/(f2+sqrt_0(discriminant)))?;
                }
            }
        }
        Ok(Pulses{xmin:self.xmin,xmax:self.xmax,t})
    }
}

impl Pulses{
    /// Archivo de texto largo de Praat. `{}` escribe los decimales necesarios para recuperar el mismo f64.
    pub fn to_praat_text(&self)->String{
        use std::fmt::Write;
        let mut s=format!("File type = \"ooTextFile\"\nObject class = \"PointProcess\"\n\nxmin = {} \nxmax = {} \nnt = {} \nt []: \n",
            self.xmin,self.xmax,self.t.len());
        for (i,t) in self.t.iter().enumerate() {let _=writeln!(s,"    t [{}] = {t} ",i+1);}
        s
    }
    /// Praat no recorta los pulsos cuando la curva tiene puntos fuera del dominio.
    pub fn outside(&self)->usize{self.t.iter().filter(|&&t|t<self.xmin||t>self.xmax).count()}
}

/// Un punto por línea: tiempo en segundos y frecuencia en Hz, separados por espacios, tabulador o punto y coma.
pub fn parse_points(text:&str)->Result<Vec<(f64,f64)>,String>{
    let mut points=Vec::new();
    for (i,line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let fields:Vec<_>=line.split(|c:char|c.is_whitespace()||c==';').filter(|s|!s.is_empty()).collect();
        if fields.is_empty() {continue}
        let number=|s:&str|s.parse::<f64>().ok().filter(|v|v.is_finite());
        let point=match fields[..] {[t,f]=>number(t).zip(number(f)),_=>None};
        let (t,f)=point.ok_or_else(||format!("Línea {}: escribe un tiempo en segundos y una frecuencia en Hz, con punto decimal y separados por un espacio.",i+1))?;
        if f<0.0 {return Err(format!("Línea {}: la frecuencia no puede ser negativa.",i+1))}
        points.push((t,f));
    }
    Ok(points)
}

/// POST /pitchtier?xmin=&xmax= con la lista de puntos. Sin xmin se usa 0; sin xmax, el último punto.
pub fn handle(query:&str,body:&[u8])->Result<Vec<u8>,String>{
    if body.len()>8*1024*1024 {return Err("La curva supera 8 MiB.".into())}
    let text=std::str::from_utf8(body).map_err(|_|"El texto debe estar en UTF-8.")?;
    let number=|key:&str,label:&str|->Result<Option<f64>,String>{
        match query.split('&').filter_map(|pair|pair.split_once('=')).find(|(k,_)|*k==key) {
            None|Some((_,""))=>Ok(None),
            Some((_,v))=>v.parse::<f64>().ok().filter(|v|v.is_finite()).map(Some)
                .ok_or_else(||format!("Revisa el campo «{label}»."))
        }
    };
    let xmin=number("xmin","Dominio: inicio")?.unwrap_or(0.0);
    let xmax=number("xmax","Dominio: final")?;
    let points=parse_points(text)?;
    let last=points.iter().map(|p|p.0).reduce(f64::max).ok_or("Escribe al menos un punto de la curva.")?;
    let given=points.len();
    let tier=PitchTier::new(xmin,xmax.unwrap_or(last),points)?;
    let pulses=tier.to_point_process()?;
    Ok(serde_json::to_vec(&serde_json::json!({
        "xmin":pulses.xmin,"xmax":pulses.xmax,
        "points":tier.points().len(),"ignored":given-tier.points().len(),
        "pulses":pulses.t.len(),"outside":pulses.outside(),
        "first":pulses.t.first(),"last":pulses.t.last(),
        "text":pulses.to_praat_text()
    })).unwrap())
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::point_process::PointProcess;

    fn pulses(xmin:f64,xmax:f64,points:&[(f64,f64)])->Vec<f64>{
        PitchTier::new(xmin,xmax,points.to_vec()).unwrap().to_point_process().unwrap().t
    }

    #[test]fn constant_curve_starts_half_a_period_in(){
        let expected:Vec<f64>=(0..128).map(|k|(k as f64+0.5)/128.).collect();
        assert_eq!(pulses(0.,1.,&[(0.,128.),(1.,128.)]),expected);
        // Un solo punto se prolonga hacia ambos lados.
        assert_eq!(pulses(0.,1.,&[(0.25,128.)]),expected);
    }
    #[test]fn glissando_matches_closed_form(){
        // Fase 0,5 + 100 t + 50 t^2 igual a k.
        let t=pulses(0.,1.,&[(0.,100.),(1.,200.)]);
        assert_eq!(t.len(),150);
        for (i,&x) in t.iter().enumerate() {
            let k=i as f64+1.;
            let y=((10000.+200.*(k-0.5)).sqrt()-100.)/100.;
            assert!((x-y).abs()<1e-13,"{k}: {x} frente a {y}");
        }
    }
    #[test]fn interpolation_and_constant_extrapolation(){
        // 64 Hz hasta 0,25; rampa hasta 128 Hz en 0,75; 128 Hz hasta 1.
        let t=pulses(0.,1.,&[(0.25,64.),(0.75,128.)]);
        assert_eq!(t.len(),96);
        for (i,&x) in t.iter().enumerate() {
            let cycles=if x<=0.25 {64.*x}
                else if x<=0.75 {let d=x-0.25;16.+64.*d+64.*d*d}
                else {64.+128.*(x-0.75)};
            assert!((cycles-(i as f64+0.5)).abs()<1e-10,"pulso {i}: {cycles}");
        }
    }
    #[test]fn order_and_repeated_times(){
        let tier=PitchTier::new(0.,1.,vec![(1.,200.),(0.,100.),(1.,900.),(0.,5.)]).unwrap();
        assert_eq!(tier.points(),&[(0.,100.),(1.,200.)]);
    }
    #[test]fn few_or_no_pulses(){
        assert!(pulses(0.,1.,&[]).is_empty());
        assert!(pulses(0.,1.,&[(0.,0.)]).is_empty());
        assert!(pulses(0.,1.,&[(0.,0.4)]).is_empty());
        assert_eq!(pulses(0.,1.,&[(0.,0.5)]),[1.]); // el área llega justo a 1
    }
    #[test]fn points_outside_domain_are_not_clipped(){
        let p=PitchTier::new(0.,1.,vec![(-0.5,64.),(1.5,64.)]).unwrap().to_point_process().unwrap();
        assert_eq!(p.t,(0..96).map(|k|(k as f64+0.5)/64.).collect::<Vec<_>>());
        assert_eq!(p.outside(),32);
    }
    #[test]fn add_point_like_praat(){
        let mut t=vec![];
        for x in [1.,3.,3.,2.,2.,1.,0.] {add_point(&mut t,x).unwrap()}
        assert_eq!(t,[0.,1.,2.,3.,3.]);
        assert!(add_point(&mut t,f64::NAN).is_err()&&add_point(&mut t,f64::INFINITY).is_err());
    }
    #[test]fn limits_stop_before_looping(){
        for f in [1e6,1e20,f64::MAX] {
            assert!(PitchTier::new(0.,1.,vec![(0.,f)]).unwrap().to_point_process().is_err());
        }
        let max=MAX_PULSES as f64;
        assert_eq!(pulses(0.,1.,&[(0.,max)]).len(),MAX_PULSES);
        assert!(PitchTier::new(0.,1.,vec![(0.,max+1.)]).unwrap().to_point_process().is_err());
        for (a,b) in [(1.,1.),(1.,0.),(0.,f64::NAN)] {assert!(PitchTier::new(a,b,vec![]).is_err())}
        assert!(PitchTier::new(0.,1.,vec![(0.,f64::NAN)]).is_err());
    }
    #[test]fn exported_text_round_trips(){
        for points in [vec![],vec![(0.1,220.),(0.7,331.7)]] {
            let p=PitchTier::new(-0.3,1.1,points).unwrap().to_point_process().unwrap();
            let q=PointProcess::from_praat_text(&p.to_praat_text()).unwrap();
            assert_eq!((q.xmin,q.xmax,q.times()),(p.xmin,p.xmax,&p.t[..]));
        }
    }
    #[test]fn request(){
        let run=|q:&str,b:&str|handle(q,b.as_bytes()).map(|v|serde_json::from_slice::<serde_json::Value>(&v).unwrap());
        let d=run("xmin=0&xmax=1","0 128\r\n\r\n0.5;128\n0.5\t300\n").unwrap();
        assert_eq!((d["points"].as_u64(),d["ignored"].as_u64(),d["pulses"].as_u64()),(Some(2),Some(1),Some(128)));
        assert_eq!(d["first"].as_f64(),Some(0.5/128.));
        assert!(PointProcess::is_praat_text(d["text"].as_str().unwrap()));
        // Sin final de dominio se usa el último punto.
        assert_eq!(run("xmin=&xmax=","2 100\n0 100").unwrap()["xmax"].as_f64(),Some(2.));
        assert!(run("xmax=1","0 0").unwrap()["first"].is_null());
        for bad in ["","0,1 220","0.1","0.1 220 330","0 nan","0 -1","tiempo hz"] {assert!(run("xmax=1",bad).is_err(),"{bad}")}
        for q in ["xmin=x&xmax=1","xmin=0&xmax=inf","xmin=1&xmax=1"] {assert!(run(q,"0 100").is_err(),"{q}")}
        assert!(handle("xmax=1",&[0xff]).is_err());
    }
}
