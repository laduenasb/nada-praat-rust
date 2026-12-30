// SPDX-License-Identifier: GPL-3.0-or-later
// Direct Rust translation, 2026-12-26, from Praat 7.0.04, praat/praat 8909a1f7e79738ce815e0171ad3685bdfc9f5ef7.
// fon/PointProcess.cpp (c) 1992-2012,2014-2022,2024 Paul Boersma (GPL-2.0-or-later)
// fon/VoiceAnalysis.cpp (c) 1992-2007,2011,2012,2015-2020,2025,2026 Paul Boersma (GPL-3.0-or-later)
// fon/Function.cpp, Function_unidirectionalAutowindow. See COPYING.
//
// Los índices de puntos empiezan en 1, como en el original. None equivale a "undefined".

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

/// Argumentos comunes de las consultas, todos en segundos salvo el factor.
/// Si tmin>=tmax se usa todo el dominio. Si pmin==pmax se aceptan todos los intervalos.
#[derive(Clone,Copy,Debug)]
pub struct Query{
    pub tmin:f64,pub tmax:f64,pub pmin:f64,pub pmax:f64,pub maximum_period_factor:f64
}

#[derive(Debug)]
pub struct PointProcess{pub xmin:f64,pub xmax:f64,t:Vec<f64>}

impl PointProcess{
    /// Ordena los tiempos y conserva los repetidos, como PointProcess_addPoints.
    pub fn new(xmin:f64,xmax:f64,mut t:Vec<f64>)->Result<Self,String>{
        if !xmin.is_finite()||!xmax.is_finite()||xmax<xmin {
            return Err("El final del dominio no puede ser menor que el inicio.".into())
        }
        if !t.iter().all(|v|v.is_finite()) {return Err("Hay tiempos de pulsos no finitos.".into())}
        t.sort_by(f64::total_cmp);
        Ok(Self{xmin,xmax,t})
    }

    /// Lista de tiempos en segundos separados por espacios, saltos de línea o punto y coma.
    /// Sin xmax, el dominio termina en el último pulso.
    pub fn from_list(text:&str,xmin:f64,xmax:Option<f64>)->Result<Self,String>{
        let t=text.split(|c:char|c.is_whitespace()||c==';').filter(|s|!s.is_empty())
            .map(|s|s.parse::<f64>().ok().filter(|v|v.is_finite())
                .ok_or_else(||format!("«{s}» no es un tiempo válido. Usa punto decimal y separa con espacios o líneas.")))
            .collect::<Result<Vec<_>,_>>()?;
        let end=match xmax{
            Some(x)=>x,
            None=>t.iter().copied().reduce(f64::max).ok_or("Escribe los tiempos de los pulsos o el final del dominio.")?
        };
        Self::new(xmin,end,t)
    }

    pub fn is_praat_text(text:&str)->bool{
        text.trim_start_matches('\u{feff}').trim_start().starts_with("File type")
    }

    /// Archivo de texto de Praat con un solo PointProcess, formato largo o corto.
    pub fn from_praat_text(text:&str)->Result<Self,String>{
        let mut lines=text.trim_start_matches('\u{feff}').lines().map(str::trim).filter(|l|!l.is_empty());
        if !lines.next().is_some_and(|l|l.starts_with("File type")&&l.contains("\"ooTextFile\"")) {
            return Err("No es un archivo de texto de Praat.".into())
        }
        if !lines.next().is_some_and(|l|l.starts_with("Object class")&&l.contains("\"PointProcess\"")) {
            return Err("El archivo de Praat debe contener un solo objeto PointProcess.".into())
        }
        let mut values=Vec::new();
        for line in lines{
            // Formato largo: "t [1] = 0.1", con "t []:" como encabezado. Formato corto: un número por línea.
            let token=match line.split_once('='){
                Some((_,v))=>v.trim(),
                None if line.contains("[]")=>continue,
                None=>line
            };
            values.push(token.parse::<f64>().ok().filter(|v|v.is_finite())
                .ok_or_else(||format!("No se entiende la línea «{line}» del PointProcess."))?);
        }
        if values.len()<3 {return Err("El PointProcess está incompleto.".into())}
        let t=values.split_off(3);
        if values[2]!=t.len() as f64 {return Err("El número de puntos no coincide con el declarado.".into())}
        if t.windows(2).any(|w|w[0]>w[1]) {return Err("Los puntos del archivo no están ordenados.".into())}
        Self::new(values[0],values[1],t)
    }

    pub fn times(&self)->&[f64]{&self.t}

    fn at(&self,i:usize)->f64{self.t[i-1]}

    // Duración del intervalo entre los puntos i e i+1.
    fn interval(&self,i:usize)->f64{self.at(i+1)-self.at(i)}

    // PointProcess_getLowIndex
    fn low_index(&self,t:f64)->usize{
        let nt=self.t.len();
        if nt==0||t<self.at(1) {return 0}
        if t>=self.at(nt) {return nt}
        let (mut left,mut right)=(1,nt);
        while left<right-1 {
            let mid=(left+right)/2;
            if t>=self.at(mid) {left=mid} else {right=mid}
        }
        left
    }

    // PointProcess_getHighIndex
    fn high_index(&self,t:f64)->usize{
        let nt=self.t.len();
        if nt==0 {return 0}
        if t<=self.at(1) {return 1}
        if t>self.at(nt) {return nt+1}
        let (mut left,mut right)=(1,nt);
        while left<right-1 {
            let mid=(left+right)/2;
            if t>self.at(mid) {left=mid} else {right=mid}
        }
        right
    }

    // Function_unidirectionalAutowindow + PointProcess_getWindowPoints
    fn window_points(&self,q:&Query)->(usize,usize){
        let (tmin,tmax)=if q.tmin>=q.tmax {(self.xmin,self.xmax)} else {(q.tmin,q.tmax)};
        (self.high_index(tmin),self.low_index(tmax))
    }

    /// Número de pulsos dentro de la ventana, extremos incluidos.
    pub fn points_in_window(&self,q:&Query)->usize{
        let (first,last)=self.window_points(q);
        if first==0 {0} else {(last+1).saturating_sub(first)}
    }

    // PointProcess_isPeriod: ¿es un periodo el intervalo entre los puntos ileft e ileft+1?
    fn is_period(&self,ileft:usize,q:&Query)->bool{
        let nt=self.t.len();
        let iright=ileft+1;
        // Condición 1: los dos puntos existen.
        if ileft<1||iright>nt {return false}
        // Condición 2: límites absolutos. Valores iguales desactivan todos los filtros.
        if q.pmin==q.pmax {return true}
        let interval=self.interval(ileft);
        if interval<=0.0||interval<q.pmin||interval>q.pmax {return false}
        let maximum=q.maximum_period_factor;
        if !maximum.is_finite()||maximum<1.0 {return true}
        // Condición 3: se rechaza solo si difiere demasiado de ambos vecinos.
        // Los vecinos se toman del proceso completo, aunque queden fuera de la ventana.
        let neighbour=|other:f64|->Option<f64>{
            if other<=0.0 {return None}
            defined(interval/other).map(|f|if f>0.0&&f<1.0 {1.0/f} else {f})
        };
        let previous=if ileft<=1 {None} else {neighbour(self.interval(ileft-1))};
        let next=if iright>=nt {None} else {neighbour(self.interval(iright))};
        // Tras invertir, un factor podría desbordar a infinito, que Praat trata como indefinido.
        !matches!((previous.and_then(defined),next.and_then(defined)),(Some(p),Some(n)) if p>maximum&&n>maximum)
    }

    fn periods<'a>(&'a self,q:&'a Query)->impl Iterator<Item=f64>+'a{
        let (first,last)=self.window_points(q);
        (first..last).filter(move|&i|self.is_period(i,q)).map(move|i|self.interval(i))
    }

    pub fn number_of_periods(&self,q:&Query)->usize{self.periods(q).count()}

    /// Periodo medio en segundos.
    pub fn mean_period(&self,q:&Query)->Option<f64>{
        let mut n=0usize;
        let mut sum=LongSum::default();
        for p in self.periods(q) {n+=1;sum.add(p)}
        if n>0 {defined(sum.divided_by(n as f64))} else {None}
    }

    /// Desviación típica de los periodos en segundos, con denominador n-1.
    pub fn stdev_period(&self,q:&Query)->Option<f64>{
        let n=self.number_of_periods(q);
        if n<2 {return None}
        let mean=self.mean_period(q)?;
        let mut sum2=LongSum::default();
        for p in self.periods(q) {let d=p-mean;sum2.add(d*d)}
        defined(sum2.divided_by((n-1) as f64).sqrt())
    }

    /// Bucle común de los jitter: grupos de N intervalos consecutivos dentro de la ventana.
    /// Un grupo cuenta si todos sus intervalos están en [pmin,pmax] y todos los factores
    /// entre vecinos son aceptables. Cada grupo rechazado descuenta un periodo.
    fn perturbation<const N:usize>(&self,q:&Query,deviation:impl Fn(&[f64;N])->f64)->Option<f64>{
        let (first,last)=self.window_points(q);
        let mut periods=(last+1).saturating_sub(first) as isize-1;
        if periods<N as isize {return None}
        let mut sum=LongSum::default();
        for start in first..=last-N {
            let p:[f64;N]=std::array::from_fn(|k|self.interval(start+k));
            // Con intervalos nulos el factor es infinito o NaN y la comparación falla, como en C++.
            if q.pmin==q.pmax||(p.iter().all(|&v|v>=q.pmin&&v<=q.pmax)
                &&p.windows(2).all(|w|factor(w[0],w[1])<=q.maximum_period_factor)) {
                sum.add(deviation(&p));
            } else {
                periods-=1;
            }
        }
        if periods<N as isize {return None}
        defined(sum.divided_by((periods-(N as isize-1)) as f64))
    }

    fn relative(&self,q:&Query,absolute:Option<f64>)->Option<f64>{
        defined(absolute?/self.mean_period(q)?)
    }

    /// PointProcess_getJitter_local_absolute, en segundos.
    pub fn jitter_local_absolute(&self,q:&Query)->Option<f64>{
        self.perturbation::<2>(q,|&[p1,p2]|(p1-p2).abs())
    }

    /// PointProcess_getJitter_local, fracción del periodo medio.
    pub fn jitter_local(&self,q:&Query)->Option<f64>{
        self.relative(q,self.jitter_local_absolute(q))
    }

    /// PointProcess_getJitter_rap, fracción del periodo medio.
    pub fn jitter_rap(&self,q:&Query)->Option<f64>{
        self.relative(q,self.perturbation::<3>(q,|&[p1,p2,p3]|(p2-(p1+p2+p3)/3.0).abs()))
    }

    /// PointProcess_getJitter_ppq5, fracción del periodo medio.
    pub fn jitter_ppq5(&self,q:&Query)->Option<f64>{
        self.relative(q,self.perturbation::<5>(q,|&[p1,p2,p3,p4,p5]|(p3-(p1+p2+p3+p4+p5)/5.0).abs()))
    }

    /// PointProcess_getJitter_ddp, tres veces RAP.
    pub fn jitter_ddp(&self,q:&Query)->Option<f64>{
        self.jitter_rap(q).and_then(|rap|defined(3.0*rap))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    const Q:Query=Query{tmin:0.,tmax:0.,pmin:1e-4,pmax:0.02,maximum_period_factor:1.3};

    fn train(ms:&[f64])->PointProcess{
        let mut t=vec![0.1];
        for p in ms {t.push(t[t.len()-1]+p/1000.)}
        PointProcess::new(0.,10.,t).unwrap()
    }
    fn close(a:Option<f64>,b:f64){
        let a=a.expect("debía estar definido");
        assert!((a-b).abs()<1e-12,"{a} frente a {b}");
    }

    #[test]fn alternating_periods(){
        let p=train(&[10.,11.,10.,11.,10.]);
        assert_eq!(p.number_of_periods(&Q),5);
        close(p.mean_period(&Q),0.0104);
        close(p.stdev_period(&Q),0.3f64.sqrt()/1000.);
        close(p.jitter_local_absolute(&Q),0.001);
        close(p.jitter_local(&Q),1./10.4);
        close(p.jitter_rap(&Q),2./3./10.4);
        close(p.jitter_ddp(&Q),2./10.4);
        close(p.jitter_ppq5(&Q),0.4/10.4);
    }
    #[test]fn minimum_number_of_periods(){
        for n in 0..7 {
            let p=train(&vec![10.;n]);
            assert_eq!(p.mean_period(&Q).is_some(),n>=1);
            assert_eq!(p.stdev_period(&Q).is_some(),n>=2);
            assert_eq!(p.jitter_local(&Q).is_some(),n>=2);
            assert_eq!(p.jitter_local_absolute(&Q).is_some(),n>=2);
            assert_eq!(p.jitter_rap(&Q).is_some(),n>=3);
            assert_eq!(p.jitter_ddp(&Q).is_some(),n>=3);
            assert_eq!(p.jitter_ppq5(&Q).is_some(),n>=5);
        }
        let empty=PointProcess::new(0.,1.,vec![]).unwrap();
        assert_eq!((empty.number_of_periods(&Q),empty.points_in_window(&Q)),(0,0));
        assert!(empty.mean_period(&Q).is_none()&&empty.jitter_local(&Q).is_none());
    }
    #[test]fn silence_is_not_a_period(){
        let mut ms=vec![10.;5];ms.push(200.);ms.extend([10.;5]);
        let p=train(&ms);
        assert_eq!(p.number_of_periods(&Q),10);
        close(p.mean_period(&Q),0.01);
        close(p.jitter_local(&Q),0.);
        // Sin filtros, el silencio entra en la medida: dos saltos de 190 ms entre diez pares.
        close(p.jitter_local_absolute(&Query{pmin:0.,pmax:0.,..Q}),0.038);
    }
    #[test]fn mean_and_jitter_filters_differ(){
        // El intervalo central difiere de sus dos vecinos. Los laterales no tienen otro vecino.
        let p=train(&[10.,15.,10.]);
        assert_eq!(p.number_of_periods(&Q),2);
        close(p.mean_period(&Q),0.01);
        assert!(p.jitter_local(&Q).is_none());
        // Un escalón conserva todos los periodos, pero descarta el par que lo cruza.
        let p=train(&[10.,10.,10.,15.,15.,15.]);
        assert_eq!(p.number_of_periods(&Q),6);
        close(p.jitter_local_absolute(&Q),0.);
    }
    #[test]fn limits_are_inclusive(){
        // Valores binarios exactos: 1/128, 1/64, 1/128, 1/64.
        let p=PointProcess::new(0.,1.,[0.,1.,3.,4.,6.].map(|k|k/128.).to_vec()).unwrap();
        let q=Query{tmin:0.,tmax:6./128.,pmin:1./128.,pmax:1./64.,maximum_period_factor:2.};
        assert_eq!(p.points_in_window(&q),5);
        assert_eq!(p.jitter_local_absolute(&q),Some(1./128.));
        assert!(p.jitter_local(&Query{maximum_period_factor:1.999,..q}).is_none());
        assert!(p.jitter_local(&Query{pmax:0.0156,..q}).is_none());
        assert_eq!(p.points_in_window(&Query{tmin:1e-9,..q}),4);
        assert_eq!(p.points_in_window(&Query{tmin:2.,tmax:3.,..q}),0);
    }
    #[test]fn repeated_points(){
        let p=PointProcess::new(0.,1.,vec![0.5;4]).unwrap();
        let all=Query{pmin:0.,pmax:0.,..Q};
        assert_eq!(p.number_of_periods(&all),3);
        assert_eq!(p.jitter_local_absolute(&all),Some(0.));
        assert_eq!(p.jitter_local(&all),None); // 0/0
        assert_eq!(p.number_of_periods(&Q),0);
        assert_eq!(p.jitter_local_absolute(&Q),None);
    }
    #[test]fn text_input(){
        let long="File type = \"ooTextFile\"\nObject class = \"PointProcess\"\n\nxmin = 0 \nxmax = 1 \nnt = 2 \nt []: \n    t [1] = 0.25 \n    t [2] = 0.5 \n";
        let short="File type = \"ooTextFile\"\r\nObject class = \"PointProcess\"\r\n\r\n0\r\n1\r\n2\r\n0.25\r\n0.5\r\n";
        for text in [long,short] {
            assert!(PointProcess::is_praat_text(text));
            let p=PointProcess::from_praat_text(text).unwrap();
            assert_eq!((p.xmin,p.xmax,p.times()),(0.,1.,&[0.25,0.5][..]));
        }
        assert!(PointProcess::from_praat_text(&long.replace("nt = 2","nt = 3")).is_err());
        assert!(PointProcess::from_praat_text(&long.replace("PointProcess","Sound")).is_err());
        assert!(PointProcess::from_praat_text(&long.replace("0.25","0.75")).is_err());
        let p=PointProcess::from_list("0.3 0.1;\n0.2",0.,None).unwrap();
        assert_eq!((p.xmax,p.times()),(0.3,&[0.1,0.2,0.3][..]));
        for bad in ["0,1 0,2","0.1 x","nan","inf",""] {assert!(PointProcess::from_list(bad,0.,None).is_err())}
        assert!(PointProcess::from_list("0.1",1.,Some(0.)).is_err());
    }
}
