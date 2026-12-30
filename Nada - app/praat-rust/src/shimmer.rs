// SPDX-License-Identifier: GPL-3.0-or-later
// Direct Rust translation, 2026-12-26, from Praat 7.0.04, praat/praat 8909a1f7e79738ce815e0171ad3685bdfc9f5ef7.
// fon/AmplitudeTier.cpp (c) 2003-2012,2014-2022,2024,2025 Paul Boersma (GPL-3.0-or-later):
// AmplitudeTier_getShimmer_local_u, _local_dB_u, _apq3_u, _apq5_u, _apq11_u y _dda_u.
// Orden y repetición de puntos según fon/RealTier.cpp, RealTier_addPoint, y sys/Collection.h,
// SortedSetOf::_v_position, de Paul Boersma. See COPYING.
//
// None equivale a "undefined".
use std::collections::HashMap;

/// Sustituye al acumulador `longdouble` (80 bits en x86-64) con una suma compensada de dos f64.
#[derive(Default)]
struct LongSum{hi:f64,lo:f64}
impl LongSum{
    fn add(&mut self,x:f64){
        let s=self.hi+x;
        let b=s-self.hi;
        self.lo+=(self.hi-(s-b))+(x-b);
        self.hi=s;
    }
    fn divided_by(&self,n:f64)->f64{
        let q=self.hi/n;
        q+((-q).mul_add(n,self.hi)+self.lo)/n
    }
}

/// melder_real.h, isdefined: tanto NaN como infinito son indefinidos.
fn defined(x:f64)->Option<f64>{x.is_finite().then_some(x)}

fn factor(a:f64,b:f64)->f64{if a>b {a/b} else {b/a}}

/// Argumentos comunes de las seis consultas. Los periodos van en segundos.
/// Si pmin==pmax no se filtra por periodo, pero el factor de amplitud sigue activo.
#[derive(Clone,Copy,Debug)]
pub struct Query{pub pmin:f64,pub pmax:f64,pub maximum_amplitude_factor:f64}

/// Resultado de una medida y número de grupos de puntos que pasaron los filtros.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Measure{pub value:Option<f64>,pub groups:usize}

#[derive(Debug)]
pub struct AmplitudeTier{
    pub xmin:f64,pub xmax:f64,
    /// Puntos descartados porque su tiempo ya existía.
    pub repeated:usize,
    points:Vec<(f64,f64)>
}

impl AmplitudeTier{
    /// Ordena los pares (tiempo, amplitud). Si un tiempo se repite conserva el primero, como Praat.
    pub fn new(xmin:f64,xmax:f64,mut points:Vec<(f64,f64)>)->Result<Self,String>{
        if !xmin.is_finite()||!xmax.is_finite()||xmax<xmin {
            return Err("El final del dominio no puede ser menor que el inicio.".into())
        }
        if !points.iter().all(|p|p.0.is_finite()&&p.1.is_finite()) {
            return Err("Hay tiempos o amplitudes no finitos.".into())
        }
        let given=points.len();
        // Orden estable: entre tiempos iguales, el primero aportado queda delante.
        points.sort_by(|a,b|a.0.partial_cmp(&b.0).unwrap());
        points.dedup_by(|later,first|later.0==first.0);
        Ok(Self{xmin,xmax,repeated:given-points.len(),points})
    }

    /// Un par «tiempo amplitud» por línea, separado por espacios, tabulador, coma o punto y coma.
    /// Admite líneas vacías, comentarios con # y una primera línea de encabezado.
    pub fn from_pairs(text:&str)->Result<Self,String>{
        let mut points=Vec::new();
        let mut first=true;
        for (i,line) in text.trim_start_matches('\u{feff}').lines().enumerate(){
            let line=line.trim();
            if line.is_empty()||line.starts_with('#') {continue}
            let fields:Vec<&str>=line.split(|c:char|c.is_whitespace()||c==','||c==';').filter(|s|!s.is_empty()).collect();
            let numbers:Vec<Option<f64>>=fields.iter().map(|s|s.parse::<f64>().ok()).collect();
            let header=first&&numbers.iter().all(Option::is_none);
            first=false;
            if header {continue}
            match numbers[..]{
                [Some(t),Some(a)] if t.is_finite()&&a.is_finite()=>points.push((t,a)),
                _=>return Err(format!("Línea {}: «{}» no es un par tiempo, amplitud. Escribe dos números por línea con punto decimal.",
                    i+1,line.chars().take(60).collect::<String>()))
            }
        }
        if points.is_empty() {return Err("Escribe al menos un par tiempo, amplitud.".into())}
        let xmin=points.iter().map(|p|p.0).fold(f64::INFINITY,f64::min);
        let xmax=points.iter().map(|p|p.0).fold(f64::NEG_INFINITY,f64::max);
        Self::new(xmin,xmax,points)
    }

    pub fn is_praat_text(text:&str)->bool{
        text.trim_start_matches('\u{feff}').trim_start().starts_with("File type")
    }

    /// Archivo de texto de Praat con un solo AmplitudeTier, formato largo o corto.
    pub fn from_praat_text(text:&str)->Result<Self,String>{
        let mut lines=text.trim_start_matches('\u{feff}').lines()
            .map(|l|l.split('!').next().unwrap_or_default().trim()).filter(|l|!l.is_empty());
        if !lines.next().is_some_and(|l|l.starts_with("File type")&&l.contains("\"ooTextFile\"")) {
            return Err("No es un archivo de texto de Praat.".into())
        }
        if !lines.next().is_some_and(|l|l.starts_with("Object class")&&l.contains("\"AmplitudeTier\"")) {
            return Err("El archivo de Praat debe contener un solo objeto AmplitudeTier.".into())
        }
        let mut values=Vec::new();
        for line in lines{
            // Formato largo: "number = 0.1", con "points [1]:" como encabezado. Formato corto: solo números.
            let numbers=match line.split_once('='){
                Some((_,v))=>v,
                None if line.ends_with(':')=>continue,
                None=>line
            };
            let before=values.len();
            for token in numbers.split_whitespace(){
                values.push(token.parse::<f64>().ok().filter(|v|v.is_finite())
                    .ok_or_else(||format!("No se entiende la línea «{line}» del AmplitudeTier."))?);
            }
            if values.len()==before {return Err(format!("Falta un número en la línea «{line}» del AmplitudeTier."))}
        }
        if values.len()<3 {return Err("El AmplitudeTier está incompleto.".into())}
        let rest=values.split_off(3);
        if rest.len()%2!=0||values[2]!=(rest.len()/2) as f64 {
            return Err("El número de puntos no coincide con el declarado.".into())
        }
        Self::new(values[0],values[1],rest.chunks_exact(2).map(|p|(p[0],p[1])).collect())
    }

    /// Pares (tiempo, amplitud) ordenados y sin tiempos repetidos.
    pub fn points(&self)->&[(f64,f64)]{&self.points}

    /// Denominador de las medidas relativas: media de todas las amplitudes salvo la última.
    /// No depende de los filtros, igual que en el original.
    pub fn mean_amplitude(&self)->Option<f64>{
        let n=self.points.len();
        if n<2 {return None}
        let mut sum=LongSum::default();
        for p in &self.points[..n-1] {sum.add(p.1)}
        defined(sum.divided_by((n-1) as f64))
    }

    /// Bucle común: grupos de N puntos consecutivos. Un grupo cuenta si todos sus intervalos están en
    /// [pmin,pmax] y todos los factores entre amplitudes vecinas son aceptables.
    fn perturbation<const N:usize>(&self,q:&Query,deviation:impl Fn(&[f64;N])->f64)->Measure{
        let mut groups=0usize;
        let mut sum=LongSum::default();
        for w in self.points.windows(N){
            let periods=q.pmin==q.pmax||w.windows(2).all(|p|{
                let period=p[1].0-p[0].0;
                period>=q.pmin&&period<=q.pmax
            });
            let a:[f64;N]=std::array::from_fn(|k|w[k].1);
            // Con amplitudes nulas el factor es infinito o NaN y la comparación falla, como en C++.
            if periods&&a.windows(2).all(|p|factor(p[0],p[1])<=q.maximum_amplitude_factor) {
                sum.add(deviation(&a));
                groups+=1;
            }
        }
        Measure{value:if groups<1 {None} else {defined(sum.divided_by(groups as f64))},groups}
    }

    fn relative(&self,m:Measure)->Measure{
        let value=m.value.zip(self.mean_amplitude().filter(|&d|d!=0.0)).and_then(|(n,d)|defined(n/d));
        Measure{value,..m}
    }

    /// AmplitudeTier_getShimmer_local_u, fracción de la amplitud media.
    pub fn shimmer_local(&self,q:&Query)->Measure{
        self.relative(self.perturbation::<2>(q,|&[a1,a2]|(a1-a2).abs()))
    }

    /// AmplitudeTier_getShimmer_local_dB_u, en dB. Un cociente negativo la deja indefinida.
    pub fn shimmer_local_db(&self,q:&Query)->Measure{
        let m=self.perturbation::<2>(q,|&[a1,a2]|(a1/a2).log10().abs());
        Measure{value:m.value.and_then(|v|defined(20.0*v)),..m}
    }

    /// AmplitudeTier_getShimmer_apq3_u, fracción de la amplitud media.
    pub fn shimmer_apq3(&self,q:&Query)->Measure{
        self.relative(self.perturbation::<3>(q,|&[a1,a2,a3]|(a2-(a1+a2+a3)/3.0).abs()))
    }

    /// AmplitudeTier_getShimmer_apq5_u, fracción de la amplitud media.
    pub fn shimmer_apq5(&self,q:&Query)->Measure{
        self.relative(self.perturbation::<5>(q,|&[a1,a2,a3,a4,a5]|(a3-((a1+a2+a3)+(a4+a5))/5.0).abs()))
    }

    /// AmplitudeTier_getShimmer_apq11_u, fracción de la amplitud media.
    pub fn shimmer_apq11(&self,q:&Query)->Measure{
        self.relative(self.perturbation::<11>(q,|&[a1,a2,a3,a4,a5,a6,a7,a8,a9,a10,a11]|
            (a6-(((a1+a2+a3)+(a4+a5+a6))+((a7+a8+a9)+(a10+a11)))/11.0).abs()))
    }

    /// AmplitudeTier_getShimmer_dda_u, tres veces APQ3.
    pub fn shimmer_dda(&self,q:&Query)->Measure{
        let m=self.shimmer_apq3(q);
        Measure{value:m.value.and_then(|v|defined(3.0*v)),..m}
    }
}

/// POST /shimmer. Parámetros pmin, pmax y factor. Cuerpo: AmplitudeTier de Praat o pares tiempo, amplitud.
pub fn handle(query:&str,body:&[u8])->Result<Vec<u8>,String>{
    if body.len()>8*1024*1024 {return Err("La lista de amplitudes supera 8 MiB.".into())}
    let text=std::str::from_utf8(body).map_err(|_|"El texto debe estar en UTF-8.")?;
    let params:HashMap<_,_>=query.split('&').filter_map(|pair|pair.split_once('=')).collect();
    let num=|key:&str,label:&str|params.get(key).and_then(|n|n.parse::<f64>().ok()).filter(|n|n.is_finite())
        .ok_or_else(||format!("Revisa el campo «{label}»."));
    let q=Query{pmin:num("pmin","Periodo mínimo")?,pmax:num("pmax","Periodo máximo")?,
        maximum_amplitude_factor:num("factor","Factor máximo de amplitud")?};
    if q.maximum_amplitude_factor<=0.0 {return Err("El factor máximo de amplitud debe ser positivo.".into())}
    let praat_file=AmplitudeTier::is_praat_text(text);
    let tier=if praat_file {AmplitudeTier::from_praat_text(text)?} else {AmplitudeTier::from_pairs(text)?};
    let json=|m:Measure|serde_json::json!({"value":m.value,"groups":m.groups});
    serde_json::to_vec(&serde_json::json!({
        "praat_file":praat_file,"xmin":tier.xmin,"xmax":tier.xmax,
        "points":tier.points().len(),"repeated":tier.repeated,"mean_amplitude":tier.mean_amplitude(),
        "local":json(tier.shimmer_local(&q)),"local_db":json(tier.shimmer_local_db(&q)),
        "apq3":json(tier.shimmer_apq3(&q)),"apq5":json(tier.shimmer_apq5(&q)),
        "apq11":json(tier.shimmer_apq11(&q)),"dda":json(tier.shimmer_dda(&q))
    })).map_err(|e|e.to_string())
}

#[cfg(test)]
mod tests{
    use super::*;
    const Q:Query=Query{pmin:1e-4,pmax:0.02,maximum_amplitude_factor:1.6};

    fn tier(amplitudes:&[f64])->AmplitudeTier{
        let points=amplitudes.iter().enumerate().map(|(i,&a)|(0.1+i as f64*0.01,a)).collect();
        AmplitudeTier::new(0.,10.,points).unwrap()
    }
    fn all(t:&AmplitudeTier,q:&Query)->[Measure;6]{
        [t.shimmer_local(q),t.shimmer_local_db(q),t.shimmer_apq3(q),t.shimmer_apq5(q),t.shimmer_apq11(q),t.shimmer_dda(q)]
    }
    fn close(m:Measure,b:f64){
        let a=m.value.expect("debía estar definido");
        assert!((a-b).abs()<1e-12,"{a} frente a {b}");
    }

    #[test]fn alternating_amplitudes(){
        let t=tier(&[1.,1.2].repeat(6));
        let mean=12./11.; // once primeros puntos: seis de 1 y cinco de 1.2
        assert!((t.mean_amplitude().unwrap()-mean).abs()<1e-12);
        close(t.shimmer_local(&Q),0.2/mean);
        close(t.shimmer_local_db(&Q),20.*1.2f64.log10());
        close(t.shimmer_apq3(&Q),0.4/3./mean);
        close(t.shimmer_dda(&Q),0.4/mean);
        close(t.shimmer_apq5(&Q),0.08/mean);
        close(t.shimmer_apq11(&Q),0.1);
        assert_eq!(all(&t,&Q).map(|m|m.groups),[11,11,10,8,2,10]);
    }
    #[test]fn minimum_number_of_points(){
        for n in 0..14 {
            let got=all(&tier(&vec![0.3;n]),&Q).map(|m|m.value.is_some());
            assert_eq!(got,[n>=2,n>=2,n>=3,n>=5,n>=11,n>=3],"{n} puntos");
        }
    }
    #[test]fn denominator_excludes_last_point(){
        close(tier(&[1.,1.5,1.2]).shimmer_local(&Q),0.4/1.25);
    }
    #[test]fn denominator_ignores_filters(){
        // El salto a 10 queda fuera del numerador, pero 10 entra en la media.
        let m=tier(&[1.,1.2,10.,1.]).shimmer_local(&Q);
        assert_eq!(m.groups,1);
        close(m,0.2/(12.2/3.));
    }
    #[test]fn equal_periods_keep_amplitude_filter(){
        let t=tier(&[1.,2.,1.]);
        let q=Query{pmin:0.,pmax:0.,..Q};
        assert!(all(&t,&q).iter().all(|m|m.value.is_none()&&m.groups==0));
        close(t.shimmer_local(&Query{maximum_amplitude_factor:2.,..q}),1./1.5);
    }
    #[test]fn silence_breaks_groups(){
        let points=[0.,0.01,0.02,0.5,0.51,0.52].map(|t|(t,1.)).to_vec();
        let t=AmplitudeTier::new(0.,1.,points).unwrap();
        assert_eq!((t.shimmer_local(&Q).groups,t.shimmer_apq3(&Q).groups,t.shimmer_apq5(&Q).groups),(4,2,0));
        let free=Query{pmin:0.,pmax:0.,..Q};
        assert_eq!((t.shimmer_local(&free).groups,t.shimmer_apq3(&free).groups,t.shimmer_apq5(&free).groups),(5,4,2));
    }
    #[test]fn limits_are_inclusive(){
        // Valores binarios exactos: intervalos de 1/128 y 1/64, amplitudes 1 y 2.
        let points=vec![(0.,1.),(1./128.,2.),(3./128.,1.)];
        let t=AmplitudeTier::new(0.,1.,points).unwrap();
        let q=Query{pmin:1./128.,pmax:1./64.,maximum_amplitude_factor:2.};
        assert_eq!(t.shimmer_local(&q).groups,2);
        assert_eq!(t.shimmer_local(&Query{maximum_amplitude_factor:1.999,..q}).groups,0);
        assert_eq!(t.shimmer_local(&Query{pmax:0.0156,..q}).groups,1);
        assert_eq!(t.shimmer_local(&Query{pmin:0.0079,..q}).groups,1);
        assert_eq!(t.shimmer_local(&Query{pmin:q.pmax,pmax:q.pmin,..q}).groups,0);
    }
    #[test]fn zero_and_negative_amplitudes(){
        assert!(all(&tier(&[0.;12]),&Q).iter().all(|m|m.value.is_none()&&m.groups==0));
        // El cociente negativo pasa el filtro, como en el original. La media es cero y el logaritmo, NaN.
        let t=tier(&[1.,-1.,1.,-1.,5.]);
        assert!(t.shimmer_local(&Q).groups>0);
        assert!(all(&t,&Q).iter().all(|m|m.value.is_none()));
        // Media negativa: el original devuelve un shimmer negativo.
        close(tier(&[-1.,-1.2,-1.]).shimmer_local(&Q),-0.2/1.1);
    }
    #[test]fn repeated_times_keep_first(){
        let t=AmplitudeTier::new(0.,1.,vec![(0.2,5.),(0.1,1.),(0.2,6.),(0.1,2.)]).unwrap();
        assert_eq!((t.points(),t.repeated),(&[(0.1,1.),(0.2,5.)][..],2));
    }
    #[test]fn praat_text(){
        let long="File type = \"ooTextFile\"\nObject class = \"AmplitudeTier\"\n\nxmin = 0 \nxmax = 1 \npoints: size = 2 \npoints [1]:\n    number = 0.25 \n    value = 0.5 \npoints [2]:\n    number = 0.5 \n    value = -3e-2 \n";
        let short="File type = \"ooTextFile\"\r\nObject class = \"AmplitudeTier\"\r\n\r\n0\r\n1\r\n2\r\n0.25\r\n0.5\r\n0.5\r\n-0.03\r\n";
        for text in [long,short] {
            assert!(AmplitudeTier::is_praat_text(text));
            let t=AmplitudeTier::from_praat_text(text).unwrap();
            assert_eq!((t.xmin,t.xmax,t.points()),(0.,1.,&[(0.25,0.5),(0.5,-0.03)][..]));
        }
        for (from,to) in [("size = 2","size = 3"),("AmplitudeTier","IntensityTier"),("0.25","--undefined--"),("0.25",""),("ooTextFile","otro")] {
            assert!(AmplitudeTier::from_praat_text(&long.replace(from,to)).is_err(),"{from} -> {to}");
        }
        let empty="File type = \"ooTextFile\"\nObject class = \"AmplitudeTier\"\n\n0\n1\n0\n";
        assert!(AmplitudeTier::from_praat_text(empty).unwrap().points().is_empty());
    }
    #[test]fn pairs(){
        let t=AmplitudeTier::from_pairs("tiempo,amplitud\n# nota\n0.2, 0.5\n\n0.1\t0.4\r\n0.3;0.6\n").unwrap();
        assert_eq!((t.xmin,t.xmax,t.points()),(0.1,0.3,&[(0.1,0.4),(0.2,0.5),(0.3,0.6)][..]));
        for bad in ["","tiempo amplitud","0.1","0,1 0,2","0.1 x","0.1 nan","inf 1","nan nan","0.1 1\na b","0.1 1 2"] {
            assert!(AmplitudeTier::from_pairs(bad).is_err(),"{bad}");
        }
    }
    #[test]fn request(){
        let ok=handle("pmin=0.0001&pmax=0.02&factor=1.6",b"0.10 1\n0.11 1.5\n0.12 1.2").unwrap();
        let v:serde_json::Value=serde_json::from_slice(&ok).unwrap();
        assert_eq!((v["points"].as_u64(),v["praat_file"].as_bool()),(Some(3),Some(false)));
        assert!((v["local"]["value"].as_f64().unwrap()-0.32).abs()<1e-12);
        assert_eq!(v["local"]["groups"].as_u64(),Some(2));
        assert!(v["apq5"]["value"].is_null());
        for bad in ["","pmin=0&pmax=1","pmin=0&pmax=1&factor=0","pmin=0&pmax=1&factor=-2","pmin=x&pmax=1&factor=2","pmin=0&pmax=inf&factor=2"] {
            assert!(handle(bad,b"0.1 1").is_err(),"{bad}");
        }
        assert!(handle("pmin=0&pmax=1&factor=2",&[0xff,0xfe]).is_err());
    }
}
