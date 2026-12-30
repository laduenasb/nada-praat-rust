// Praat 7.0.04, dwtools/SpeechSynthesizer.cpp y praat_David_init.cpp
// Copyright (C) 1993-2026 David Weenink, 2012,2013,2015-2026 Paul Boersma
// SPDX-License-Identifier: GPL-3.0-or-later
pub mod archivos;
pub mod espeak_ng;
pub mod sintesis;
use praat_melder::ftoa::double;
use std::sync::LazyLock;

pub struct Propiedad {
    pub nombre:String, pub codigo:&'static str, pub indice:usize,
    pub genero:String, pub edad:String, pub variante:String,
}
pub struct Catalogo {pub idiomas:Vec<Propiedad>,pub voces:Vec<Propiedad>}

fn despues(buffer:&mut [char;101],texto:&str, clave:&str, palabra:bool)->Option<String>{
    let resto=praat_numeros::strstr_regexp(texto,&format!(r"^\s*{clave}\s+")).expect("expresión fija")?;
    // El original avanza sólo la longitud de la clave incluso si hay sangría.
    let valor=resto.get(clave.len()..)?.trim_start_matches([' ','\t']);
    if palabra {
        return Some(valor.split([' ','\t','\n','\r']).next()?.chars().take(99).collect())
    }
    // El *(p+1) de Praat mira el residuo de la llamada anterior.
    let mut p=0;
    for c in valor.chars().chain(['\0']) {
        buffer[p]=c;
        if matches!(c,'\0'|'\n'|'\r'|'/') || buffer[p+1]=='/' || p==99 {break}
        p+=1;
    }
    while p>0 && matches!(buffer[p],' '|'\t'|'\n'|'\r'){p-=1}
    buffer[p+1]='\0';
    Some(buffer.iter().take_while(|&&c|c!='\0').collect())
}

pub static CATALOGO:LazyLock<Catalogo>=LazyLock::new(||{
    let mut buffer=['\0';101];
    let mut idiomas=Vec::new();
    let mut voces=Vec::new();
    for (i,f) in archivos::FICHEROS.iter().enumerate(){
        let (codigo,voz)=if let Some(c)=f.ruta.strip_prefix("./data/lang/"){(c,false)}
        else if let Some(c)=f.ruta.strip_prefix("./data/voices/!v/"){(c,true)}else{continue};
        let texto=String::from_utf8_lossy(f.datos);
        let mut nombre=despues(&mut buffer,&texto,"name",false).unwrap_or_else(||codigo.into());
        if voz {if let Some(c)=nombre.chars().next(){nombre.replace_range(..c.len_utf8(),&c.to_uppercase().to_string())}}
        let mut atributo=|clave,breve| if voz {despues(&mut buffer,&texto,clave,breve).unwrap_or_else(||"0".into())}else{String::new()};
        let fila=Propiedad{nombre,codigo,indice:i+1,genero:atributo("gender",true),edad:atributo("age",true),variante:atributo("variant",false)};
        if voz {voces.push(fila)}else{idiomas.push(fila)}
    }
    for filas in [&mut idiomas,&mut voces]{filas.sort_by(|a,b|a.nombre.cmp(&b.nombre))}
    Catalogo{idiomas,voces}
});

fn resolver(nombre:&str,voz:bool)->Result<&'static Propiedad,String>{
    let filas=if voz{&CATALOGO.voces}else{&CATALOGO.idiomas};
    let buscar=|s:&str|filas.iter().find(|p|p.nombre==s);
    if let Some(p)=buscar(nombre){return Ok(p)}
    let mut otro=nombre.to_owned();
    if let Some(c)=otro.get_mut(..1){
        if c.as_bytes()[0].is_ascii_uppercase(){c.make_ascii_lowercase()}else{c.make_ascii_uppercase()}
        if let Some(p)=buscar(&otro){return Ok(p)}
    }
    let tipo=if voz{"voice"}else{"language"};
    let alias=if voz{
        match nombre.as_bytes(){
            b"default"=>buscar("Male1"),
            [b'f',n @ b'1'..=b'5']=>buscar(&format!("Female{}",*n as char)),
            _=>None
        }
    }else{
        filas.iter().find(|p|p.codigo==nombre||p.codigo.rsplit('/').next()==Some(nombre))
        .or_else(|| match nombre{"Default"|"English"=>buscar("English (Great Britain)"),_=>None})
    };
    alias.ok_or_else(||format!("Unknown {tipo} “{nombre}”.\nIf you think that Praat should know this {tipo}, write to the authors (paul.boersma@uva.nl)."))
}

pub struct SpeechSynthesizer{
    pub idioma:&'static Propiedad,pub voz:&'static Propiedad,pub fonemas:&'static Propiedad,
    pub entrada:i32,pub cod_entrada:i32,pub cod_salida:i32,
    pub frecuencia:f64,pub pausa:f64,pub tono:f64,pub rango:f64,pub velocidad:f64,pub estimar:bool,
}
impl SpeechSynthesizer{
    pub fn crear(idioma:&str,voz:&str)->Result<Self,String>{
        let error=|e:String|format!("{e}\nSpeechSynthesizer not created.");
        let idioma=resolver(idioma,false).map_err(error)?;
        let voz=resolver(voz,true).map_err(error)?;
        Ok(Self{idioma,voz,fonemas:idioma,entrada:3,cod_entrada:1,cod_salida:2,frecuencia:44100.,pausa:0.01,tono:1.,rango:1.,velocidad:175.,estimar:true})
    }
    pub fn conjunto(&mut self,nombre:&str)->Result<(),String>{self.fonemas=resolver(nombre,false)?;Ok(())}
    pub fn entrada(&mut self,formato:i32,codigo:i32){self.entrada=formato;self.cod_entrada=codigo}
    pub fn estimar(&mut self,valor:bool){self.estimar=valor}
    pub fn salida(&mut self,hz:f64,pausa:f64,tono:f64,rango:f64,ppm:f64,codigo:i32){
        self.frecuencia=hz;self.pausa=pausa;self.tono=tono.clamp(0.5,2.);
        self.rango=rango.clamp(0.,2.);self.velocidad=if ppm<=0.{175.}else{ppm.clamp(80.,450.)};self.cod_salida=codigo
    }
    pub fn info(&self)->String{
        let formato=match self.entrada{1=>"text only",2=>"phonemes only",_=>"tagged text"};
        let entrada=if self.cod_entrada==1{"Kirshenbaum"}else{"???"};
        // v1_info consulta la codificación de entrada también para la salida.
        let salida=match self.cod_entrada{1=>"Kirshenbaum",2=>"IPA",_=>"???"};
        let estimar=if self.estimar{"but estimated from speech if possible"}else{"fixed"};
        format!("Language: {}\nVoice: {}\nPhoneme set: {}\nInput text format: {formato}\nInput phoneme coding: {entrada}\nSampling frequency: {} Hz\nWord gap: {} s\nPitch multiplier: {} (0.5-2.0)\nPitch range multiplier: {} (0.0-2.0)\nSpeaking rate: {} words per minute ({estimar})\nOutput phoneme coding: {salida}\n",self.idioma.nombre,self.voz.nombre,self.fonemas.nombre,double(self.frecuencia),double(self.pausa),double(self.tono),double(self.rango),double(self.velocidad))
    }
}
pub mod salida;
pub mod textgrid;

/// `semilla`: los segundos del reloj que siembran el ruido de espeak; None, los de ahora.
/// El resto del estado de espeak es global, como en Praat.
#[derive(Default)]
pub struct Sesion { pub semilla:Option<u32> }

impl SpeechSynthesizer {
    pub fn generar_sordas(&self, texto: &str)
        -> Result<(salida::Sonido,Vec<textgrid::Evento>),String>
    {
        self.generar(&mut Sesion::default(),texto)
    }

    pub fn fonemas(&self,sesion:&mut Sesion,texto:&str,espacios:bool)->Result<String,String> {
        let (s,e)=self.generar(sesion,texto)?;
        textgrid::fonemas_de_eventos(&e,texto,s.muestras.len(),1./s.dx,espacios)
    }

    pub fn generar(&self,sesion:&mut Sesion,texto:&str)
        ->Result<(salida::Sonido,Vec<textgrid::Evento>),String> {
        let (pcm,hz,eventos)=sintesis::genera(self,texto,sesion.semilla.map(i64::from))?;
        Ok((salida::buffer_to_sound(&pcm,hz),eventos))
    }

    pub fn sonido_sordas(&self, texto: &str, con_tabla: bool)
        -> Result<(salida::Sonido,Option<textgrid::TextGrid>),String>
    {
        self.sonido(&mut Sesion::default(),texto,con_tabla)
    }

    pub fn sonido(&self,sesion:&mut Sesion,texto:&str,con_tabla:bool)
        ->Result<(salida::Sonido,Option<textgrid::TextGrid>),String> {
        let (sonido,eventos)=self.generar(sesion,texto)?;
        let sonido=sonido.remuestrear(self.frecuencia,50)?;
        let tabla=if con_tabla {
            Some(textgrid::textgrid_de_sonido(&eventos,texto,sonido.xmax)?)
        } else {None};
        Ok((sonido,tabla))
    }
}
