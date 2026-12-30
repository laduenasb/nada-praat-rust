// Praat 7.0.04, dwtools/SpeechSynthesizer.cpp y praat_David_init.cpp
// Copyright (C) 1993-2026 David Weenink, 2012,2013,2015-2026 Paul Boersma
// SPDX-License-Identifier: GPL-3.0-or-later
// fon/TextGrid.cpp, Copyright (C) 1992-2025 Paul Boersma.
// IntervalTier_timeTo{Low,High}Index y TextGrid_extractPart para síntesis.
use crate::salida::concatenar;

#[derive(Debug,Clone)]
pub struct Intervalo {
    pub xmin: f64,
    pub xmax: f64,
    pub texto: String,
}

pub type Capa = Vec<Intervalo>;
pub type TextGrid = [Capa;4];

pub fn textgrid_de_sonido(eventos: &[Evento], texto: &str, duracion: f64)
    -> Result<TextGrid,String>
{
    let xmin = eventos.first().ok_or("TextGrid not created from Table with events.")?.tiempo().min(0.);
    let xmax = eventos.last().unwrap().tiempo().max(duracion);
    let mut tg = tabla_a_textgrid(eventos,texto,xmin,xmax)?;
    if duracion > 0. {
        for capa in &mut tg {
            capa.retain_mut(|t| {
                if t.xmin >= duracion || t.xmax <= 0. { return false; }
                t.xmin = t.xmin.max(0.);
                t.xmax = t.xmax.min(duracion);
                true
            });
        }
    }
    Ok(tg)
}

pub struct Evento {
    pub tipo: i32,
    pub posicion: i32,
    pub longitud: i32,
    pub ms: i32,
    pub muestra: i32,
    pub id: String,
    pub unico: u32,
}

impl Evento {
    pub fn tiempo(&self) -> f64 { f64::from(self.ms) * 0.001 }

    pub fn tipo_texto(&self) -> &'static str {
        match self.tipo {
            1 => "word", 2 => "sent", 3 => "mark", 4 => "play",
            5 => "s-end", 6 => "msg_term", 7 => "phoneme", _ => "0",
        }
    }
}

fn casi(a: f64, b: f64) -> bool { (a-b).abs() <= 1e-12*a.abs() }

fn fusionar(capa: &mut Capa) {
    let vacio = |s: &str| s.is_empty() || s == "\x01";
    for i in (1..capa.len()).rev() {
        if vacio(&capa[i-1].texto) && vacio(&capa[i].texto) {
            let der = capa.remove(i);
            capa[i-1].xmax = der.xmax;
            capa[i-1].texto.clear();
        }
    }
}

fn insertar_vacios(palabras: &mut Capa, fonemas: &Capa) -> Result<(),String> {
    for f in fonemas.iter().filter(|f| f.texto.is_empty()) {
        let (a,b) = (f.xmin,f.xmax);
        if palabras.is_empty() { return Err("Empty word tier.".into()); }
        let i = palabras.partition_point(|p| a >= p.xmax);
        if a >= palabras[0].xmin && i < palabras.len() && !casi(palabras[i].xmin,a) {
            let xmax = palabras[i].xmax;
            palabras[i].xmax = a;
            palabras.insert(i+1,Intervalo { xmin:a, xmax, texto:String::new() });
        }
        let j = palabras.partition_point(|p| b > p.xmax);
        if b <= palabras[0].xmin || j >= palabras.len() {
            return Err("Invalid word interval.".into());
        }
        if !casi(b,palabras[j].xmax) {
            let xmin = palabras[j].xmin;
            palabras[j].xmin = b;
            palabras.insert(j,Intervalo { xmin, xmax:b, texto:String::new() });
        }
    }
    Ok(())
}

fn marca(texto: &[char], inicio: i64, longitud: i64) -> Result<String,String> {
    if inicio < 1 || inicio > texto.len() as i64 + 1 {
        return Err("Invalid text position.".into());
    }
    let resto = &texto[(inicio-1) as usize..];
    let mut n = resto.len().min(longitud.max(0) as usize);
    while n > 1 && matches!(resto[n-1],' '|'\t'|'\r'|'\n') { n -= 1; }
    Ok(resto[..n].iter().collect())
}

pub fn tabla_a_textgrid(eventos: &[Evento], texto: &str, xmin: f64, xmax: f64)
    -> Result<TextGrid,String>
{
    if xmin >= xmax { return Err("TextGrid not created from Table with events.".into()); }
    let mut tg: TextGrid = std::array::from_fn(|_| vec![Intervalo {
        xmin, xmax, texto:String::new(),
    }]);
    let [frase,clausulas,palabras,fonemas] = &mut tg;
    frase[0].texto = texto.to_owned();
    let letras: Vec<char> = texto.chars().collect();
    let largo = letras.len() as i64;
    let (mut pc,mut pp) = (1,1);
    let mut anterior = xmin;
    let mut fin = false;
    let dentro = |t| t > xmin && t < xmax;
    let dividir = |capa: &mut Capa, t: f64, mut etiqueta: String, izq: bool| -> Result<(),String> {
        if !dentro(t) {
            return Err(format!("The time ({t} seconds) is not inside the domain of the interval tier ({xmin} .. {xmax} seconds)."));
        }
        let ultimo = capa.last_mut().unwrap();
        ultimo.xmax = t;
        if izq { ultimo.texto = std::mem::take(&mut etiqueta); }
        capa.push(Intervalo { xmin:t, xmax, texto:etiqueta });
        Ok(())
    };
    for e in eventos {
        let mut t = e.tiempo();
        let pos = i64::from(e.posicion);
        match e.tipo {
            2 => {
                if dentro(t) { dividir(clausulas,t,String::new(),true)?; }
                pc = pos;
            }
            5 => {
                let s = marca(&letras,pc,pos-pc+1)?;
                if dentro(t) { dividir(clausulas,t,s,true)?; }
                else { clausulas.last_mut().unwrap().texto = s; }
                pc = pos;
                if pos <= largo {
                    let s = marca(&letras,pp,pos-pp+1)?;
                    if dentro(t) { dividir(palabras,t,s,true)?; }
                    else { palabras.last_mut().unwrap().texto = s; }
                    fin = false;
                }
            }
            1 => {
                if pos < pp { continue; }
                if dentro(t) {
                    let s = marca(&letras,pp,pos-pp+i64::from(pos==largo))?;
                    dividir(palabras,t,if fin {s} else {String::new()},true)?;
                }
                fin = true;
                pp = pos;
            }
            7 => {
                let ultimo = fonemas.last_mut().unwrap();
                if t > anterior {
                    if t > ultimo.xmin && t < ultimo.xmax {
                        dividir(fonemas,t,e.id.clone(),false)?;
                    }
                } else if !e.id.is_empty() {
                    ultimo.texto.clone_from(&e.id);
                } else {
                    t = 0.001_f64.mul_add(ultimo.xmax,0.999*ultimo.xmin);
                    dividir(fonemas,t,e.id.clone(),false)?;
                }
                anterior = t;
            }
            _ => {}
        }
    }
    for capa in [&mut *clausulas,&mut *palabras,&mut *fonemas] {
        capa.sort_by(|a,b| a.xmin.total_cmp(&b.xmin));
    }
    fusionar(fonemas);
    palabras.retain(|x| !casi(x.xmin,x.xmax));
    clausulas.retain(|x| !casi(x.xmin,x.xmax));
    insertar_vacios(palabras,fonemas)?;
    fusionar(palabras);
    Ok(tg)
}

pub fn fonemas_de_eventos(eventos: &[Evento], texto: &str, muestras: usize, hz: f64,
                           espacios: bool) -> Result<String,String> {
    let xmin = eventos.first().ok_or("Phonemes not generated.")?.tiempo().max(0.);
    let xmax = eventos.last().unwrap().tiempo().min(muestras as f64 * (1.0/hz));
    let tg = tabla_a_textgrid(eventos,texto,xmin,xmax)?;
    let etiquetas: Vec<_> = tg[3].iter().map(|i| i.texto.as_str()).collect();
    concatenar(&etiquetas,espacios).map_err(String::from)
}
