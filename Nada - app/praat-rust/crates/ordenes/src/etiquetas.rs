// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/TextGrid_files.cpp y el final de fon/TextGrid_Sound.cpp (Paul Boersma): archivos de etiquetas ESPS, TIMIT, Kiel y CGN, y los sonidos con sus anotaciones al lado.
use crate::{contexto::Ctx, fon::*, dw::*, comun::*};
use praat_interprete::anfitrion::Anfitrion;
use praat_melder::{readtext::MelderReadText, throw, Context, R};
use praat_numeros::replace_STR;
use praat_objetos::{clases::*, thing::Data};

/// Una línea que se recorre con un puntero; al final da '\0'.
struct Linea { t: Vec<char>, i: usize }
impl Linea {
    fn nueva(t: &str) -> Linea { Linea { t: t.chars().collect(), i: 0 } }
    fn ve(&self) -> char { self.t.get(self.i).copied().unwrap_or('\0') }
    fn toma(&mut self) -> char { let c = self.ve(); self.i += 1; c }
    fn resto(&self) -> String { self.t.get(self.i..).unwrap_or(&[]).iter().collect() }
    fn salta(&mut self) { while horizontal(self.ve()) { self.i += 1 } }
    /// Melder_readInteger y Melder_readReal: el texto del número.
    fn numero(&mut self, que: &str, real: bool) -> R<String> {
        let k = self.toma();
        if k == '\0' { return throw(format!("Looking for {que}, but found the end of the text.")) }
        if praat_numeros::Melder_isVerticalSpace(k as u32) { return throw(format!("Looking for {que}, but found the end of the line.")) }
        let signo = k == '-' || k == '+';
        if !(signo || k.is_ascii_digit()) { return throw(format!("Looking for {que}, but found “{}”.", self.resto())) }
        let mut b = String::from(k);
        if signo { let q = self.toma(); if !q.is_ascii_digit() { return throw(format!("Looking for a digit after “{k}”, but found “{}”.", self.resto())) } b.push(q) }
        let maximo = signo as usize + if real { 100 } else { 40 };
        loop {
            let q = self.ve();
            if !(q.is_ascii_digit() || real && matches!(q, '+' | '-' | 'e' | 'E' | '.')) { return Ok(b) }
            if b.len() >= maximo { return throw(format!("Looking for a normal-sized {}, but found more than {} digits.", if real { "real number" } else { "integer" }, if real { 100 } else { 40 })) }
            b.push(q); self.i += 1;
        }
    }
    /// strtoll: se queda en el límite.
    fn entero(&mut self) -> R<i64> { let b = self.numero("an integer", false)?; Ok(b.trim_start_matches('+').parse().unwrap_or(if b.starts_with('-') { i64::MIN } else { i64::MAX })) }
    fn real(&mut self) -> R<f64> { Ok(Melder_atof(&self.numero("a real number", true)?)) }
}
/// strtoll en base 10.
fn atoi(x: &str) -> i64 { let x = x.trim_start(); let n = x.char_indices().take_while(|(i, c)| c.is_ascii_digit() || *i == 0 && (*c == '-' || *c == '+')).count(); x[..n].trim_start_matches('+').parse().unwrap_or(0) }
fn horizontal(c: char) -> bool { praat_numeros::Melder_isHorizontalSpace(c as u32) }

fn abrevia(t: &str) -> &'static str {
    let e = |x: &str| t.starts_with(x);
    if t == "<VOCNOISE>" { "U" } else if e("<SIL") || e("<IVER") { "S" } else if t == "{B_TRANS}" { "B" } else if t == "{E_TRANS}" { "E" }
    else if e("<UNKNOWN") || e("<CUTOFF") || e("<LAUGH") || e("<EXT") || e("<NOISE") || e("<ERROR") || e("<HES") { "U" } else { "" }
}
fn puntos(x: &mut Box<dyn Data>) -> &mut TextTier { x.as_any_mut().downcast_mut().expect("TextTier") }
fn tramos_(x: &mut Box<dyn Data>) -> &mut IntervalTier { x.as_any_mut().downcast_mut().expect("IntervalTier") }

pub fn TextGrid_readFromEspsLabelFile(c: &Ctx, file: &str, tiersArePointTiers: bool, overrideNumberOfTiers: i64) -> R<TextGrid> {
    (|| {
        let mut text = MelderReadText::from_bytes(&c.h.lee_archivo(file)?)?;
        let mut numberOfTiers = 1;
        let mut separator = ';';
        loop {
            let Some(l) = text.read_line() else { return throw("Missing '#' line.") };
            if l.starts_with('#') { break }
            if let Some(x) = l.strip_prefix("nfields ") { numberOfTiers = atoi(x) }
            if l.starts_with("separator ") { separator = l.chars().nth(10).unwrap_or('\0') } else if l.starts_with("separator") { separator = l.chars().nth(9).unwrap_or('\0') }
        }
        if !(numberOfTiers >= 1) { return throw(format!("The number of tiers has to be at least 1, but the file states that it should be {numberOfTiers}.")) }
        if !(numberOfTiers <= 1_000_000_000) { return throw(format!("The number of tiers has to be at most 1,000,000,000, but the file states that it should be {numberOfTiers}.")) }
        if overrideNumberOfTiers >= 1 { numberOfTiers = overrideNumberOfTiers }
        let mut me = TextGrid_createWithoutTiers(0.0, 1e-6)?;
        for i in 1..=numberOfTiers {
            let mut tier: Box<dyn Data> = if tiersArePointTiers { Box::new(TextTier_create(0.0, 1e-6)?) } else { Box::new(IntervalTier_create_raw(0.0, 1e-6)?) };
            tier.thing_mut().name = Some(i.to_string());
            me.tiers.as_mut().unwrap().items.push(tier);
        }
        let g = &mut me.tiers.as_mut().unwrap().items;
        let (mut startingTime, mut endTime) = (0.0, 1e-6);
        while let Some(l) = text.read_line() {
            if l.is_empty() { continue }
            let mut l = Linea::nueva(&l);
            if l.ve() == ';' {
                // Sigue la línea anterior (Buckeye/s35/s3504a.words): el texto es el de la última grada.
                l.i += 1; l.salta();
                let resto = l.resto();
                let ultima = g.last_mut().unwrap();
                if tiersArePointTiers {
                    let Some(q) = puntos(ultima).points.at.last_mut() else { return throw(format!("Stray semicolon in line {}.", text.line_number())) };
                    q.mark = Some(resto);
                } else if let Some(q) = tramos_(ultima).intervals.at.last_mut() { TextInterval_setText(q, &resto)? }
                if g.len() == 4 {
                    if tiersArePointTiers {
                        let v: Vec<Option<(f64, String)>> = g.iter_mut().map(|x| puntos(x).points.at.last().map(|q| (q.number, s(&q.mark).to_string()))).collect();
                        if let [Some(a), Some(b), Some(c), Some(l)] = &v[..] { if a.0 == l.0 && b.0 == l.0 && c.0 == l.0 && !a.1.is_empty() && b.1.is_empty() && c.1.is_empty() {
                            for k in 1..=2 { puntos(&mut g[k]).points.at.last_mut().unwrap().mark = Some(abrevia(&a.1).into()) }
                        } }
                    } else {
                        let v: Vec<Option<(f64, f64, String)>> = g.iter_mut().map(|x| tramos_(x).intervals.at.last().map(|q| (q.xmin, q.xmax, s(&q.text).to_string()))).collect();
                        if let [Some(a), Some(b), Some(c), Some(l)] = &v[..] { if [a, b, c].iter().all(|x| x.0 == l.0 && x.1 == l.1) && !a.2.is_empty() && b.2.is_empty() && c.2.is_empty() {
                            for k in 1..=2 { TextInterval_setText(tramos_(&mut g[k]).intervals.at.last_mut().unwrap(), abrevia(&a.2))? }
                        } }
                    }
                }
                continue;
            }
            l.salta();
            endTime = l.real()?;
            if endTime < 0.0 { Melder_casual(&format!("A negative time in file “{file}” in line {}.", text.line_number())); continue }
            // El error de Buckeye/s28/s2801a/s2301a.words.
            if endTime < startingTime && g.len() == 4 && (endTime - 421.986875f64).abs() < 1e-9 && (startingTime - 431.847408f64).abs() < 1e-9 { endTime += 10.0 }
            if !horizontal(l.toma()) { return throw(format!("There should be a space after the time in line {}.", text.line_number())) }
            l.salta();
            l.entero()?;   // el color
            if !horizontal(l.toma()) { return throw(format!("There should be a space after the colour number in line {}.", text.line_number())) }
            for itier in 1..=numberOfTiers {
                l.salta();
                let mut label = String::new();
                loop { let k = l.ve(); if k == '\0' { break } l.i += 1; if k == separator { break } label.push(k) }
                let label = label.trim_end_matches(horizontal);
                let x = &mut g[u(itier)];
                if tiersArePointTiers { TextTier_addPoint(puntos(x), endTime, label)? } else {
                    let x = tramos_(x);
                    if startingTime == endTime {
                        if x.intervals.at.len() > 1 { let q = x.intervals.at.last_mut().unwrap(); let t = format!("{}//{label}", s(&q.text)); TextInterval_setText(q, &t)? }
                        else { Melder_casual(&format!("A zero-duration interval at the start of file “{file}” in tier {itier}, containing the text “{label}”.")) }
                    } else { IntervalTier_addInterval_raw(x, startingTime, endTime, label)? }
                }
            }
            startingTime = endTime;
        }
        for x in g.iter_mut() { if tiersArePointTiers { puntos(x).xmax = endTime } else { let x = tramos_(x); x.xmax = endTime; IntervalTier_haveAtLeastOneInterval(x)? } }
        me.xmax = endTime;
        TextGrid_checkInvariants_e(&me, true)?;
        Ok(me)
    })().context(|| format!("TextGrid not read from file “{file}”."))
}

const TIMIT: &str = "iy i|ih \\ic|eh \\ef|ey e|ae \\ae|aa \\as|aw a\\hs|ay a\\ic|ah \\vt|ao \\ct|oy \\ct\\ic|ow o|uh \\hs|uw u|ux \\u-|er \\er\\hr|ax \\sw|ix \\i-|axr \\sr|ax-h \\sw\\0v|l l|r \\rt|w w|y j|hh h|hv \\h^|el l\\|v|m m|n n|ng \\ng|em m\\|v|en n\\|v|eng \\ng\\|v|nx \\fh\\~^|s s|sh \\sh|z z|zh \\zh|f f|th \\tf|v v|dh \\dh|jh d\\zh|ch t\\sh|b b|d d|g g|p p|t t|k k|bcl b\\cn|dcl d\\cn|gcl g\\cn|pcl p\\cn|tcl t\\cn|kcl k\\cn|dx \\fh|q \\?g|pau (pau)|epi (epi)|h# (h#)|1 \\'1|2 \\'2";
fn timit(x: &str) -> Option<&'static str> {
    // Los «|» de dentro de un símbolo van siempre detrás de una barra inversa.
    let mut desde = 0;
    let b = TIMIT.as_bytes();
    for i in 0..=b.len() {
        if i < b.len() && !(b[i] == b'|' && b[i - 1] != b'\\') { continue }
        let (a, z) = TIMIT[desde..i].split_once(' ').unwrap();
        if a == x { return Some(z) }
        desde = i + 1;
    }
    None
}
/// sscanf con %td y %511s.
fn escanea(d: &[u8], i: &mut usize) -> Option<(i64, i64, String)> {
    let blanco = |b: u8| b.is_ascii_whitespace() || b == 0x0b;
    let salta = |i: &mut usize| while *i < d.len() && blanco(d[*i]) { *i += 1 };
    let mut entero = |i: &mut usize| {
        salta(i);
        let a = *i;
        if *i < d.len() && (d[*i] == b'-' || d[*i] == b'+') { *i += 1 }
        while *i < d.len() && d[*i].is_ascii_digit() { *i += 1 }
        std::str::from_utf8(&d[a..*i]).ok()?.trim_start_matches('+').parse::<i64>().ok()
    };
    let (x, y) = (entero(i)?, entero(i)?);
    salta(i);
    let a = *i;
    while *i < d.len() && *i - a < 511 && !blanco(d[*i]) && d[*i] != 0 { *i += 1 }
    if a == *i { return None }
    Some((x, y, String::from_utf8_lossy(&d[a..*i]).into_owned()))
}
pub fn TextGrid_TIMITLabelFileRecognizer(c: &mut Ctx, f: &str, d: &[u8]) -> R<Option<Box<dyn Data>>> {
    let h = &d[..d.len().min(512)];
    let h = &h[..h.iter().position(|b| *b == 0).unwrap_or(h.len())];
    let mut i = 0;
    if d.len() < 12 { return Ok(None) }
    let Some((a, b, l1)) = escanea(h, &mut i) else { return Ok(None) };
    if a < 0 || b <= a { return Ok(None) }
    let Some((a, b, l2)) = escanea(h, &mut i) else { return Ok(None) };
    if b <= a { return Ok(None) }
    let palabra = |x: &str| !x.chars().any(|c| praat_numeros::Melder_isUpperCaseLetter(c as u32));
    let mut phn = false;
    if l1 == "h#" { if timit(&l2).is_some() { phn = true } else if !palabra(&l2) { return Ok(None) } }
    else if !palabra(&l1) || !palabra(&l2) { return Ok(None) }
    Ok(Some(Box::new(TextGrid_readFromTimitLabelFile(c, f, phn)?)))
}
fn IntervalTier_readFromTimitLabelFile(c: &Ctx, file: &str, hasPhones: bool) -> R<IntervalTier> {
    (|| {
        let mut text = MelderReadText::from_bytes(&c.h.lee_archivo(file)?)?;
        const T: f64 = 1.0 / 16000.0;
        let mut tragada = String::new();
        let mut me = IntervalTier_create_raw(1e308, -1e308)?;
        let (mut antes, mut finAntes) = (-2, -1);
        while let Some(l) = text.read_line() {
            let mut l = Linea::nueva(&l);
            let a = l.entero()?;
            if me.intervals.at.is_empty() && a != 0 {
                if !(a > 0) { return throw("The annotation should not start at a negative sample number.") }
                IntervalTier_addInterval_raw(&mut me, 0.0, a as f64 * T, "")?;
                antes = 0; finAntes = a;
            }
            if !(a >= antes) { return throw(format!("The starting sample in line {} should be at least the starting sample of the previous line, but {a} is less than {antes}.", text.line_number() - 1)) }
            if !horizontal(l.toma()) { return throw(format!("There should be a space after the starting sample in line {}.", text.line_number() - 1)) }
            l.salta();
            let b = l.entero()?;
            if !(b >= a) { return throw(format!("End sample should be at least starting sample in line {} but {b} is less than {a}.", text.line_number())) }
            if !(b >= finAntes) { return throw(format!("The end sample in line {} should be at least the end sample of the previous line, but {b} is less than {finAntes}.", text.line_number() - 1)) }
            if !horizontal(l.toma()) { return throw(format!("There should be a space after the end sample in line {}.", text.line_number() - 1)) }
            l.salta();
            let linea = l.resto();
            if b == a {
                if hasPhones { return throw(format!("Zero-duration phone found at line {}.", text.line_number())) }
                tragada = linea;
                continue;
            }
            let mut t = a as f64 * T;
            if !me.intervals.at.is_empty() && a != finAntes {
                if hasPhones { return throw(format!("Overlapping phones around line {}: previous end sample {finAntes}, current starting sample {a}.", text.line_number())) }
                if a < finAntes { t = 0.5 * (t + finAntes as f64 * T); me.intervals.at.last_mut().unwrap().xmax = t }
                else { IntervalTier_addInterval_raw(&mut me, finAntes as f64 * T, t, "")? }
            }
            IntervalTier_addInterval_raw(&mut me, t, b as f64 * T, &if tragada.is_empty() { linea } else { format!("{tragada}+{linea}") })?;
            tragada.clear();
            antes = a; finAntes = b;
        }
        if me.intervals.at.is_empty() { return throw("The file should contain at least one interval, but none were found.") }
        Ok(me)
    })().context(|| format!("Interval tier not read from file “{file}”."))
}
pub fn TextGrid_readFromTimitLabelFile(c: &Ctx, file: &str, hasPhones: bool) -> R<TextGrid> {
    (|| {
        let mut result = TextGrid_createWithoutTiers(1e308, -1e308)?;
        let tier = IntervalTier_readFromTimitLabelFile(c, file, hasPhones)?;
        if hasPhones {
            let mut ipa = tier.clone();
            for x in &mut ipa.intervals.at { if let Some(y) = timit(s(&x.text)) { TextInterval_setText(x, y)? } }
            TextGrid_addTier_move(&mut result, Box::new(ipa))?;
        }
        TextGrid_addTier_move(&mut result, Box::new(tier))?;
        Ok(result)
    })().context(|| format!("TextGrid not read from file “{file}”."))
}
pub fn TextGrid_KielLabelFileRecognizer(c: &mut Ctx, f: &str, d: &[u8]) -> R<Option<Box<dyn Data>>> {
    if d.len() < 512 || !f.ends_with(".s1h") { return Ok(None) }
    Ok(Some(Box::new(TextGrid_readFromKielLabelFile(c, f)?)))
}
fn IntervalTier_readFromKielLabelFile(c: &Ctx, file: &str) -> R<IntervalTier> {
    (|| {
        let mut text = MelderReadText::from_bytes(&c.h.lee_archivo(file)?)?;
        const T: f64 = 1.0 / 16000.0;
        let mut label = String::new();
        let mut me = IntervalTier_create_raw(1e308, -1e308)?;
        let (mut antes, mut tAntes, mut dentro) = (-2, undefined, false);
        while let Some(l) = text.read_line() {
            if !dentro { dentro = l == "hend"; continue }
            let mut l = Linea::nueva(&l);
            l.salta();
            let a = l.entero()?;
            if !(a > 0) { return throw("The annotation should not start at a negative sample number.") }
            if antes == -2 { antes = a; tAntes = a as f64 * T; continue }
            if !(a >= antes) { return throw(format!("The starting sample in line {} should be at least the starting sample of the previous line, but {a} is less than {antes}.", text.line_number() - 1)) }
            if !horizontal(l.toma()) { return throw(format!("There should be a space after the starting sample in line {}.", text.line_number() - 1)) }
            let t = a as f64 * T;
            if t != tAntes { IntervalTier_addInterval_raw(&mut me, tAntes, t, label.split(' ').next().unwrap_or(""))? }
            l.salta();
            label = l.resto();
            antes = a; tAntes = t;
        }
        if me.intervals.at.is_empty() { return throw("The file should contain at least one interval, but none were found.") }
        Ok(me)
    })().context(|| format!("Interval tier not read from file “{file}”."))
}
pub fn TextGrid_readFromKielLabelFile(c: &Ctx, file: &str) -> R<TextGrid> {
    (|| {
        let mut result = TextGrid_createWithoutTiers(1e308, -1e308)?;
        TextGrid_addTier_move(&mut result, Box::new(IntervalTier_readFromKielLabelFile(c, file)?))?;
        Ok(result)
    })().context(|| format!("TextGrid not read from file “{file}”."))
}

/// Faltan uuml, uacute, ugrave y ucirc, como en Praat (repite las de la «o»).
fn sgmlToPraat(t: &str) -> R<String> {
    let mut r = String::new();
    let mut q = t;
    while let Some(i) = q.find('&') {
        r += &q[..i]; q = &q[i + 1..];
        let Some(k) = q.bytes().take(200).position(|b| b == b';') else { return throw("Unfinished SGML code.") };
        if k == 0 { return throw("Empty SGML code.") }
        let codigo = &q[..k];
        let v = codigo.chars().next().unwrap();
        let marca = match &codigo[v.len_utf8()..] { "uml" => "\"", "acute" => "'", "grave" => "`", "circ" => "^", _ => "" };
        if marca.is_empty() || !"aeioAEIOU".contains(v) { return throw(format!("Unknown SGML code &{codigo};.")) }
        r.push('\\'); r.push(v); r += marca;
        q = &q[k + 1..];
    }
    Ok(r + q)
}
pub fn cgnSyntaxFileRecognizer(_: &mut Ctx, f: &str, d: &[u8]) -> R<Option<Box<dyn Data>>> {
    let doc = b"<!DOCTYPE ttext SYSTEM \"ttext.dtd\">";
    if d.len() < 58 || !d.starts_with(b"<?xml version=\"1.0\"?>") || !(d[22..].starts_with(doc) || d[23..].starts_with(doc)) { return Ok(None) }
    Ok(Some(Box::new(TextGrid_readFromCgnSyntaxFile(f, d)?)))
}
/// Rellena el hueco hasta tb, o protesta.
fn hueco(x: &mut IntervalTier, tb: f64) -> R<()> {
    let antes = x.intervals.at.last().map_or(0.0, |q| q.xmax);
    if tb > antes { let q = TextInterval_create(antes, tb, "")?; agrega(&mut x.intervals, q); }
    else if tb < antes { return throw(if x.intervals.at.is_empty() { "Negative times not allowed." } else { "Overlap on tier not allowed." }) }
    Ok(())
}
fn TextGrid_readFromCgnSyntaxFile(file: &str, d: &[u8]) -> R<TextGrid> {
    (|| {
        let mut me = TextGrid::default();
        me.tiers = Some(Default::default());
        let lineas: Vec<String> = d.split(|b| *b == b'\n').map(|l| String::from_utf8_lossy(l.strip_suffix(b"\r").unwrap_or(l)).into_owned()).collect();
        if lineas[0] != "<?xml version=\"1.0\"?>" || lineas.get(1).map_or("", |x| x) != "<!DOCTYPE ttext SYSTEM \"ttext.dtd\">" { return throw("This is not a CGN syntax file.") }
        let lineas = lineas.get(3..).unwrap_or(&[]);
        // sscanf "%40s%40s%40s%40s%40s%40s%200s"
        let trozos = |l: &str| -> Option<Vec<String>> {
            let t: Vec<char> = l.chars().collect(); let mut i = 0; let mut v = Vec::new();
            for w in [40, 40, 40, 40, 40, 40, 200] {
                while i < t.len() && t[i].is_ascii_whitespace() { i += 1 }
                let a = i; while i < t.len() && i - a < w && !t[i].is_ascii_whitespace() { i += 1 }
                if a == i { return None }
                v.push(t[a..i].iter().collect());
            }
            Some(v)
        };
        let n4 = |x: &str| ftoa::atof(x.get(4..).unwrap_or(""));
        let tau = |l: &str| l.starts_with("  <tau ref=\"");
        for l in lineas { if tau(l) { let Some(v) = trozos(l) else { return throw("Too few strings in tau line.") }; me.xmax = n4(&v[4]) } }
        if !(me.xmax > 0.0) { return throw(format!("Duration ({} seconds) should be greater than zero.", d_(me.xmax))) }
        let (mut frase, mut numero, mut ini, mut fin) = (String::new(), 0, 0.0, 0.0);
        let mut grada: Option<usize> = None;   // la de oraciones; la siguiente es la de frases
        let mut ultimo: Option<(usize, usize)> = None;   // el tramo que espera su texto
        fn pone(me: &mut TextGrid, u: Option<(usize, usize)>, frase: &str) -> R<()> {
            if let Some((g, i)) = u { let t = sgmlToPraat(frase)?; TextInterval_setText(&mut tramos_(&mut me.tiers.as_mut().unwrap().items[g]).intervals.at[i], &t)? }
            Ok(())
        }
        for l in lineas {
            if tau(l) {
                let v = trozos(l).unwrap();
                if !(v[2].len() >= 5 && v[2].starts_with("s=\"")) { return throw("Missing speaker name.") }
                let quien = &v[2][3..v[2].len() - 1];
                let g = &mut me.tiers.as_mut().unwrap().items;
                let k = g.iter().position(|x| s(&x.thing().name) == quien).unwrap_or_else(|| {
                    for _ in 0..2 { let mut x = IntervalTier::default(); x.xmax = me.base.xmax; x.name = Some(quien.into()); g.push(Box::new(x)) }
                    g.len() - 2
                });
                grada = Some(k);
                let (tb, te) = (n4(&v[3]), n4(&v[4]));
                if !(te > tb) { return throw("Zero duration for sentence.") }
                let x = tramos_(&mut g[k]);
                hueco(x, tb)?;
                numero += 1;
                let q = TextInterval_create(tb, te, &numero.to_string())?; agrega(&mut x.intervals, q);
            } else if l.starts_with("    <tw ref=\"") {
                let Some(v) = trozos(l) else { return throw("Too few strings in tw line.") };
                if !(v[2].len() >= 6 && v[2].starts_with("tb=\"")) { return throw("Missing tb.") }
                if !(v[3].len() >= 6 && v[3].starts_with("te=\"")) { return throw("Missing te.") }
                let (tb, te) = (n4(&v[2]), n4(&v[3]));
                if !(te > tb) { return throw("Zero duration for phrase.") }
                // Praat no admite palabras de una letra.
                let palabra = || if v[6].len() >= 6 && v[6].starts_with("w=\"") { Ok(v[6][3..].get(..v[6].len() - 6).unwrap_or("").to_string()) } else { throw("Missing word.") };
                if tb == ini && te == fin { frase.push(' '); frase += &palabra()?; continue }
                pone(&mut me, ultimo, &frase)?;
                frase = palabra()?;
                let Some(k) = grada else { return throw("Phrase outside sentence.") };   // aquí Praat se cierra
                let x = tramos_(&mut me.tiers.as_mut().unwrap().items[k + 1]);
                hueco(x, tb)?;
                let q = TextInterval_create(tb, te, "")?; agrega(&mut x.intervals, q);
                ultimo = Some((k + 1, x.intervals.at.len() - 1));
                ini = tb; fin = te;
            }
        }
        pone(&mut me, ultimo, &frase)?;
        let (a, b) = (me.xmin, me.xmax);
        for x in &mut me.tiers.as_mut().unwrap().items {
            let x = tramos_(x);
            let desde = x.intervals.at.last().map_or(a, |q| q.xmax);
            if b > desde || x.intervals.at.is_empty() { let q = TextInterval_create(desde, b, "")?; agrega(&mut x.intervals, q); }
        }
        Ok(me)
    })().context(|| format!("TextGrid not read from CGN syntax file “{file}”."))
}
use crate::comun::d as d_;

/// El nombre sin extensión; Buckeye y TIMIT piden «.wav».
fn sin_wav(f: &str) -> R<&str> {
    let Some(i) = f.rfind('.') else { return throw(format!("Sound file name should have an extension, but is “{f}”.")) };
    if &f[i..] != ".wav" { return throw(format!("Sound file name should end in “.wav”, not in “{}”.", &f[i..])) }
    Ok(&f[..i])
}
pub fn sonido(c: &Ctx, f: &str) -> R<Sound> { let d = c.h.lee_archivo(f).context(|| format!("Sound not read from sound file “{f}”."))?; crate::audio::Sound_readFromSoundFile(c.p, f, &d) }
fn nombra(x: &mut TextGrid, n: &[&str]) { for (g, n) in x.tiers.as_mut().unwrap().items.iter_mut().zip(n) { g.thing_mut().name = Some(n.to_string()) } }
fn base(f: &str) -> &str { f.rsplit('\\').next().unwrap_or(f) }
fn Sound_readWithAdjacentAnnotationFiles_buckeye(c: &Ctx, f: &str) -> R<(Sound, TextGrid)> {
    (|| {
        let q = sin_wav(f)?;
        let mut sound = sonido(c, f)?;
        let mut phones = TextGrid_readFromEspsLabelFile(c, &format!("{q}.phones"), false, 2)?; nombra(&mut phones, &["phon", "phon*"]);
        let mut words = TextGrid_readFromEspsLabelFile(c, &format!("{q}.words"), false, 4)?; nombra(&mut words, &["words", "dict", "trans", "pos"]);
        let mut log = TextGrid_readFromEspsLabelFile(c, &format!("{q}.log"), true, 1)?; nombra(&mut log, &["log"]);
        let mut t = TextGrids_merge(&[&phones, &words, &log], true)?;
        sound.name = Some(base(q).into()); t.name = Some(base(q).into());
        Ok((sound, t))
    })().context(|| format!("Sound “{f}” not read with adjacent Buckeye annotation files."))
}
pub fn Sound_readWithAdjacentAnnotationFiles_timit(c: &Ctx, f: &str) -> R<(Sound, TextGrid)> {
    (|| {
        let q = sin_wav(f)?;
        let sound = sonido(c, f)?;
        let phones = TextGrid_readFromTimitLabelFile(c, &format!("{q}.phn"), true)?;
        let words = TextGrid_readFromTimitLabelFile(c, &format!("{q}.wrd"), false)?;
        let text = TextGrid_readFromTimitLabelFile(c, &format!("{q}.txt"), false)?;
        let mut t = TextGrids_merge(&[&phones, &words, &text], true)?;
        nombra(&mut t, &["phon-ipa", "phon-arpa", "words", "text"]);
        Ok((sound, t))
    })().context(|| format!("Sound “{f}” not read with adjacent TIMIT annotation files."))
}
fn rejilla_de(c: &mut Ctx, f: &str, prefijo: &str) -> R<TextGrid> {
    let x = crate::archivos::Data_readFromFile(c, f)?;
    let Some(mut x) = x else { return throw(format!("The file “{f}” contains a (null) instead of a TextGrid.")) };
    let clase = x.class_info().name;
    let Some(mut t) = x.as_any_mut().downcast_mut::<TextGrid>().map(std::mem::take) else { return throw(format!("The file “{f}” contains a {clase} instead of a TextGrid.")) };
    for g in &mut t.tiers.as_mut().unwrap().items { let n = format!("{prefijo}/{}", s(&g.thing().name)); g.thing_mut().name = Some(n) }
    Ok(t)
}
fn sin_guiones(t: &mut TextGrid) { for g in &mut t.tiers.as_mut().unwrap().items { let n = replace_STR(s(&g.thing().name), "_", "/", 0); g.thing_mut().name = Some(n) } }
fn largo_y_wav(f: &str, n: usize) -> R<&str> {
    let nombre = base(f); let l = nombre.chars().count();
    if l != n { return throw(format!("Sound file name should be {n} characters long, but “{nombre}” is {l} characters long.")) }
    if !nombre.ends_with(".wav") { return throw(format!("Sound file name should end in “.wav”, but it is “{nombre}”.")) }
    Ok(&nombre[..nombre.len() - 4])
}
/// MelderFile_getParentFolder y MelderFolder_getParentFolder en Windows: un camino relativo no tiene madre.
fn sube(f: &str) -> &str {
    let raiz = if let Some(i) = f.find(':') { i + 1 } else if let Some(r) = f.strip_prefix("\\\\") { r.find('\\').map_or(0, |i| i + 2) } else { 0 };
    match f.rfind('\\') { Some(i) if raiz > 0 && i >= raiz => if i == raiz { if i + 1 == f.len() { "" } else { &f[..=i] } } else { &f[..i] }, _ => "" }
}
pub fn TextGrid_Sound_readFromCorpusGesprokenNederlands(c: &mut Ctx, f: &str, conSonido: bool) -> R<(Option<Sound>, TextGrid)> {
    (|| {
        let mut sound = if conSonido { Some(sonido(c, f)?) } else { None };
        let nombre = largo_y_wav(f, 12)?;
        let region = sube(f); let r = base(region);
        if r != "vl" && r != "nl" { return throw(format!("Folder name should be “vl” or “nl”, not “{r}”.")) }
        let comp = sube(region); let cn = base(comp);
        if !(cn.chars().count() == 6 && cn.starts_with("comp-")) { return throw(format!("Folder name should be “comp-” plus another letter, not “{cn}”.")) }
        let wav = sube(comp); if base(wav) != "wav" { return throw(format!("Folder name should be “wav”, not “{}”.", base(wav))) }
        let audio = sube(wav); if base(audio) != "audio" { return throw(format!("Folder name should be “audio”, not “{}”.", base(audio))) }
        let datos = sube(audio); if base(datos) != "data" { return throw(format!("Folder name should be “data”, not “{}”.", base(datos))) }
        let de = |q: &str| [datos, "annot", "text", q, cn, r, &format!("{nombre}.{q}.gz")].join(std::path::MAIN_SEPARATOR_STR);
        let mut v = vec![rejilla_de(c, &de("ort"), "ort")?, rejilla_de(c, &de("awd"), "awd")?];
        if c.h.lee_archivo(&de("fon")).is_ok() { v.push(rejilla_de(c, &de("fon"), "fon")?) }
        let mut me = TextGrids_merge(&v.iter().collect::<Vec<_>>(), true)?;
        sin_guiones(&mut me);
        TextGrid_checkInvariants_e(&me, true)?;
        if let Some(x) = &mut sound { x.name = Some(nombre.into()) }
        me.name = Some(nombre.into());
        Ok((sound, me))
    })().context(|| format!("Sound “{f}” not read with adjacent CGN annotation files."))
}
fn TextGrid_Sound_readFromKielCorpus(c: &mut Ctx, f: &str) -> R<(Option<Sound>, TextGrid)> {
    (|| {
        let mut sound = sonido(c, f)?;
        let nombre = largo_y_wav(f, 10)?;
        let ort = rejilla_de(c, &format!("{}{}{nombre}.s1h", sube(f), std::path::MAIN_SEPARATOR), "ort")?;
        let mut me = TextGrids_merge(&[&ort], true)?;
        sin_guiones(&mut me);
        sound.name = Some(nombre.into()); me.name = Some(nombre.into());
        Ok((Some(sound), me))
    })().context(|| format!("Sound “{f}” not read with adjacent Kiel annotation files."))
}
/// Con `f`, el nombre de los dos objetos sale del camino entero del archivo.
fn pone(c: &mut Ctx, x: Option<Sound>, t: TextGrid, f: Option<&str>) -> R<()> {
    let n = |x: &Option<String>| f.map_or_else(|| x.clone().unwrap_or_default(), |f| f.to_string());
    if let Some(x) = x { let q = n(&x.name); c.h.nuevo(Box::new(x), None, &q)? }
    let q = n(&t.name); c.h.nuevo(Box::new(t), None, &q)?;
    c.devuelve(praat_interprete::interprete::ReturnType::OBJECT_);
    Ok(())
}
pub fn apunta(t: &mut crate::Tabla) {
    t.insert("READ_ONE__TextGrid_readFromEspsLabelFile", |c| {
        let f = c.p.relativePathToFile(c.a.s("soundFilePath"))?;
        let r = TextGrid_readFromEspsLabelFile(c, &f, c.a.b("tiersArePointTiers"), c.a.i("overrideNumberOfTiers"))?; c.nuevo(r, "")
    });
    t.insert("NEW_Sound_readWithAdjacentAnnotationFiles_buckeye", |c| { let f = c.a.s("soundFileName").to_string(); let (x, y) = Sound_readWithAdjacentAnnotationFiles_buckeye(c, &f)?; pone(c, Some(x), y, None) });
    t.insert("NEW_Sound_readWithAdjacentAnnotationFiles_timit", |c| { let f = c.a.s("soundFileName").to_string(); let (x, y) = Sound_readWithAdjacentAnnotationFiles_timit(c, &f)?; pone(c, Some(x), y, Some(&f)) });
    t.insert("NEW_Sound_readWithAdjacentAnnotationFiles_cgn", |c| { let f = c.a.s("soundFileName").to_string(); let (x, y) = TextGrid_Sound_readFromCorpusGesprokenNederlands(c, &f, true)?; pone(c, x, y, Some(&f)) });
    t.insert("NEW_Sound_readWithAdjacentAnnotationFiles_kiel", |c| { let f = c.a.s("soundFileName").to_string(); let (x, y) = TextGrid_Sound_readFromKielCorpus(c, &f)?; pone(c, x, y, Some(&f)) });
}
