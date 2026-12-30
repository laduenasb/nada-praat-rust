// SPDX-License-Identifier: GPL-3.0-or-later
//! Graphics_text.cpp, fuentes, medidas y tramos de texto PostScript.
//! Copyright (C) 1992-2026 Paul Boersma, 2013 Tom Naughton, 2017 David Weenink.
use super::{text::{self, Glyph}, Font, Graphics, Point, Rect, H, V};
use praat_melder::ftoa::percent_g;
use std::fmt::Write;

/// GraphicsPostscript mantiene las fuentes descargadas y la última selección.
pub(crate) struct TextoEps {
    pub(super) fotocopia: bool,
    pub(super) sil: bool,
    pub(super) eps: bool,
    pub(super) falta_xipa: bool,
    estrategia: i32,
    fuentes: [Option<String>; 28],
    ultima: Option<(usize, i32)>,
}

struct Caracter {
    c: char,
    fuente: usize,
    estilo: usize,
    tamano: i32,
    base: i32,
    ancho: f64,
    codigo: u16,
}

impl TextoEps {
    pub(super) fn new(include_fonts: bool, sil: bool, estrategia: i32, eps: bool) -> Self {
        Self {
            fotocopia: false,
            sil,
            eps,
            falta_xipa: include_fonts,
            estrategia,
            fuentes: std::array::from_fn(|_| None),
            ultima: None,
        }
    }

    fn fuente(&mut self, ps: &mut String, a: &Glyph) -> usize {
        let familia = match a.info.alphabet {
            1 => 4,
            2 => 5,
            3 => 6,
            _ => a.font as usize,
        };
        let index = familia * 4 + a.style;
        if self.fuentes[index].is_some() { return index; }

        let fuente = match familia {
            4 => "Symbol".into(),
            5 => {
                if self.falta_xipa {
                    // tablas.py añade una línea de licencia al archivo Rust.
                    let (_, definicion) = include_str!("ipa.ps").split_once('\n').unwrap();
                    ps.push_str(definicion);
                    self.falta_xipa = false;
                }
                let nombre = if !self.sil { "TeX-xipa10-Praat-Regular" }
                else if a.style & 1 != 0 { "SILDoulosIPA93Bold" }
                else { "SILDoulosIPA93Regular" };
                nombre.into()
            }
            6 => "ZapfDingbats".into(),
            _ => {
                let (base, ps_monotype, monotype) = nombres(a.font, a.style);
                let codificada = format!("{base}-Praat");
                match self.estrategia {
                    1 => writeln!(ps, "/{base} /{codificada} PraatEncode").unwrap(),
                    2 => writeln!(ps, "/{monotype} /{codificada} PraatEncode").unwrap(),
                    3 => writeln!(ps, "/{ps_monotype} /{codificada} PraatEncode").unwrap(),
                    _ => {
                        writeln!(ps, "/{ps_monotype} /Font resourcestatus").unwrap();
                        writeln!(ps, "{{ pop pop /{ps_monotype} /{codificada} PraatEncode }}").unwrap();
                        writeln!(ps, "{{ /{base} /{codificada} PraatEncode }}\nifelse").unwrap();
                    }
                }
                codificada
            }
        };
        self.fuentes[index] = Some(fuente);
        index
    }

    pub(super) fn draw_cell(&mut self, ps: &mut String, g: &mut Graphics, punto: Point, glyphs: &[Glyph]) {
        let caracteres = self.mide_celda(ps, g, glyphs);
        self.dibuja_celda_medida(ps, g, punto, &caracteres);
    }

    /// Graphics_rectangleText_wrapAndTruncate, con las medidas PostScript calculadas una sola vez.
    pub(super) fn wrap_rectangle(&mut self, ps: &mut String, g: &mut Graphics, [a, b, c, d]: Rect, s: &str) {
        let alto_linea = (1.1 / 72.0) * g.size * g.dpi;
        let izquierda = (a * g.scale[0] + g.delta[0] + 2.0).trunc();
        let derecha = (b * g.scale[0] + g.delta[0] - 2.0).trunc();
        let inferior = (c * g.scale[1] + g.delta[1]).trunc();
        let superior = (d * g.scale[1] + g.delta[1]).trunc();
        let direccion = if g.top { -1.0 } else { 1.0 };
        let disponibles = (((superior - inferior) * direccion / alto_linea) as usize).max(1);
        let ancho = derecha - izquierda;
        if ancho <= 0.0 { return; }

        let glifos = g.parseTextIntoCellsLinesRuns(s);
        let caracteres = self.mide_celda(ps, g, &glifos);
        if caracteres.is_empty() { return; }

        let mut ocupados = 1;
        let mut avance = 0.0;
        for a in &caracteres {
            avance += a.ancho;
            if avance > ancho {
                ocupados += 1;
                if ocupados > disponibles { break; }
                avance = 0.0;
            }
        }
        let lineas = ocupados.min(disponibles);
        let x = match g.pen.align.0 {
            H::Left => izquierda,
            H::Right => derecha,
            H::Centre => 0.5 * (a + b) * g.scale[0] + g.delta[0],
        }.trunc();
        let mut inicio = 0;
        for i in 1..=lineas {
            avance = 0.0;
            let mut fin = inicio;
            while fin < caracteres.len() {
                avance += caracteres[fin].ancho;
                if avance > ancho { break; }
                fin += 1;
            }
            let y = match g.pen.align.1 {
                V::Bottom => inferior + direccion * (lineas - i) as f64 * alto_linea,
                V::Top => superior - direccion * (i - 1) as f64 * alto_linea,
                _ => 0.5 * (c + d) * g.scale[1] + g.delta[1] +
                    0.5 * direccion * (lineas as f64 - 2.0 * i as f64 + 1.0) * alto_linea,
            }.trunc();
            self.dibuja_celda_medida(ps, g, [x, y], &caracteres[inicio..fin]);
            inicio = fin;
            if inicio == caracteres.len() { break; }
        }
    }

    fn mide_celda(&mut self, ps: &mut String, g: &Graphics, glyphs: &[Glyph]) -> Vec<Caracter> {
        let glyphs = prepara(glyphs);
        let em = g.size * g.dpi / 72.0;
        let escala = 0.01 * em.trunc();
        let mut caracteres = self.mide_caracteres(ps, &glyphs, escala);
        for i in 0..caracteres.len() {
            let a = &caracteres[i];
            let siguiente = caracteres.get(i + 1);
            let inclinacion = a.estilo & 2 != 0 && siguiente.is_none_or(|b| {
                (b.estilo & 2 == 0 && b.base >= a.base) || (a.base == 0 && b.base > 0)
            });
            if inclinacion {
                let divisor = if siguiente.is_some_and(|b| matches!(b.c, '.' | ',')) { 144.0 } else { 72.0 };
                caracteres[i].ancho += (0.05 / divisor) * g.size * g.dpi;
            }
        }
        caracteres
    }

    fn dibuja_celda_medida(&mut self, ps: &mut String, g: &mut Graphics, [x, y]: Point, caracteres: &[Caracter]) {
        let em = g.size * g.dpi / 72.0;
        let width: f64 = caracteres.iter().map(|a| a.ancho).sum();
        let dx = match g.pen.align.0 {
            H::Left => 1.0 + (0.1 / 72.0) * g.size * g.dpi,
            H::Centre => -width / 2.0,
            H::Right if width != 0.0 => -width - (0.1 / 72.0) * g.size * g.dpi,
            H::Right => 0.0,
        };
        let dy = em * match g.pen.align.1 { V::Bottom => 0.4, V::Half => -0.3, V::Top => -1.0, V::Baseline => 0.0 };
        let angulo = g.pen.angle;
        let (sin, cos) = match angulo {
            90.0 => (1.0, 0.0),
            270.0 => (-1.0, 0.0),
            _ => angulo.to_radians().sin_cos(),
        };
        let mut izquierda = if angulo == 0.0 { x.trunc() + dx } else { dx };
        let mut inicio = 0;
        while inicio < caracteres.len() {
            let primero = &caracteres[inicio];
            let mut fin = inicio + 1;
            while fin < caracteres.len() {
                let siguiente = &caracteres[fin];
                if (primero.fuente, primero.tamano, primero.base) != (siguiente.fuente, siguiente.tamano, siguiente.base)
                    || derecha_a_izquierda(primero.c) != derecha_a_izquierda(siguiente.c)
                { break; }
                fin += 1;
            }
            let alto = dy + f64::from(primero.base);
            let (x_run, y_run) = if angulo == 0.0 {
                (izquierda, y.trunc() + alto)
            } else {
                (x.trunc() + cos * izquierda - sin * alto, y.trunc() + sin * izquierda + cos * alto)
            };
            self.tramo(ps, [x_run, y_run], angulo, &caracteres[inicio..fin]);
            for a in &caracteres[inicio..fin] { izquierda += a.ancho; }
            inicio = fin;
        }
        if angulo == 0.0 {
            g.position = [(izquierda - g.delta[0]) / g.scale[0], (y.trunc() - g.delta[1]) / g.scale[1]];
        }
    }

    fn mide_caracteres(&mut self, ps: &mut String, glyphs: &[Glyph], escala: f64) -> Vec<Caracter> {
        let mut caracteres = Vec::with_capacity(glyphs.len());
        for a in glyphs {
            let fuente = self.fuente(ps, a);
            let tamano = ((if a.small { 80.0 } else { 100.0 }) * escala) as i32;
            let base = (f64::from(a.base) * escala) as i32;
            let silipa = self.sil && a.info.alphabet == 2;
            let codigo = if silipa { a.info.win } else { a.info.code };
            let ancho = a.width(self.sil) * (f64::from(tamano) / 1000.0);
            let reemplazo = match (silipa, codigo, a.c) {
                (true, 0, '\u{25a}') => Some(('ə', "/schwa", '\u{2de}')),
                (true, 0, '\u{26b}') => Some(('l', "/l", '\u{334}')),
                _ => None,
            };
            if let Some((c, nombre, marca)) = reemplazo {
                let info = text::DATA.iter().find(|info| info.ps == nombre).unwrap();
                let simple = Glyph { c, info, style: 2, font: Font::Times, base: 0, small: false };
                let ancho_simple = simple.width(true) * f64::from(tamano) / 1000.0;
                // charSize conserva la fuente IPA al recodificar el primer carácter.
                caracteres.push(Caracter { c, fuente, estilo: a.style, tamano, base, ancho: ancho_simple, codigo: info.win });
                // La marca hereda los datos originales y charSize vuelve a escalarlos.
                // Conserva el código cero y el ancho original de SILIPA, sin emitir un glifo.
                let tamano = (f64::from(tamano) * escala) as i32;
                let base = (f64::from(base) * escala) as i32;
                let ancho = a.width(true) * (f64::from(tamano) / 1000.0);
                caracteres.push(Caracter { c: marca, fuente, estilo: a.style, tamano, base, ancho, codigo });
            } else {
                caracteres.push(Caracter { c: a.c, fuente, estilo: a.style, tamano, base, ancho, codigo });
            }
        }
        caracteres
    }

    fn tramo(&mut self, ps: &mut String, [x, y]: Point, angulo: f64, caracteres: &[Caracter]) {
        let (id, size) = (caracteres[0].fuente, caracteres[0].tamano);
        let font = self.fuentes[id].as_deref().unwrap();
        if self.ultima != Some((id, size)) {
            writeln!(ps, "/{font} {size} selectfont").unwrap();
            self.ultima = Some((id, size));
        }
        let estilo = caracteres[0].estilo;
        let solo_normal = font.starts_with('S') || font.starts_with("Te");
        let negrita = estilo & 1 != 0 && solo_normal;
        let inclinada = estilo & 2 != 0 && solo_normal;
        let bordes = if negrita { -3..=3 } else { 0..=0 };
        for borde in bordes {
            write!(ps, "{} {} M ", x as i32 + borde, y as i32).unwrap();
            let transforma = angulo != 0.0 || inclinada;
            if transforma {
                ps.push_str("gsave currentpoint translate ");
                if angulo != 0.0 { writeln!(ps, "{} rotate 0 0 M", percent_g(angulo, 6)).unwrap(); }
                if inclinada { ps.push_str("[1 0 0.25 1 0 0] concat 0 0 M\n"); }
            }
            ps.push('(');
            for a in caracteres {
                match a.codigo {
                    0 => break,
                    40 | 41 | 92 => { ps.push('\\'); ps.push(char::from(a.codigo as u8)); }
                    32..=126 => ps.push(char::from(a.codigo as u8)),
                    _ => write!(ps, "\\{:03o}", a.codigo as u8).unwrap(),
                }
            }
            ps.push_str(") show\n");
            if transforma { ps.push_str("grestore\n"); }
        }
    }
}

fn derecha_a_izquierda(c: char) -> bool {
    matches!(c, '\u{590}'..='\u{6ff}' | '\u{fe70}'..='\u{feff}' | '\u{fb1e}'..='\u{fdff}')
}

fn prepara(glyphs: &[Glyph]) -> Vec<Glyph> {
    // Graphics_text.cpp: fi y fl tienen ligaduras sólo en PostScript y fuera de Courier.
    let mut out = Vec::with_capacity(glyphs.len());
    let mut it = glyphs.iter().peekable();
    while let Some(a) = it.next() {
        let ligadura = if a.c == 'f' && a.font != Font::Courier {
            it.peek().and_then(|b| {
                if a.style != b.style || a.base != b.base || a.small != b.small || a.font != b.font { return None; }
                match b.c { 'i' => Some('\u{fb01}'), 'l' => Some('\u{fb02}'), _ => None }
            })
        } else { None };
        let (c, info) = if let Some(c) = ligadura {
            it.next();
            let codigo = if c == '\u{fb01}' { 222 } else { 223 };
            (c, text::DATA.iter().find(|d| d.alphabet == 0 && d.code == codigo).unwrap_or(a.info))
        } else { (a.c, a.info) };
        out.push(Glyph { c, info, style: a.style, base: a.base, small: a.small, font: a.font });
    }
    out
}

fn nombres(font: Font, estilo: usize) -> (&'static str, String, String) {
    let (base, ps, mono) = match font {
        Font::Helvetica => (["Helvetica", "Helvetica-Bold", "Helvetica-Oblique", "Helvetica-BoldOblique"], "Arial", "Arial"),
        Font::Times => (["Times-Roman", "Times-Bold", "Times-Italic", "Times-BoldItalic"], "TimesNewRomanPS", "TimesNewRoman"),
        Font::Courier => (["Courier", "Courier-Bold", "Courier-Oblique", "Courier-BoldOblique"], "CourierNewPS", "CourierNew"),
        Font::Palatino => (["Palatino-Roman", "Palatino-Bold", "Palatino-Italic", "Palatino-BoldItalic"], "BookAntiquaPS", "BookAntiqua"),
    };
    let sufijo = ["", "-Bold", "-Italic", "-BoldItalic"][estilo];
    (base[estilo], format!("{ps}{sufijo}MT"), format!("{mono}{sufijo}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_usa_los_avances_silipa_y_trunca() {
        let mut graphics = Graphics::Graphics_create(600).unwrap();
        graphics.Graphics_resetWsViewport([0, 600, 0, 600]);
        graphics.pen.align = (H::Left, V::Bottom);
        let mut texto = TextoEps::new(false, true, 0, true);
        let mut ps = String::new();

        // 68 unidades de ancho y dos líneas. La schwa inicial cabe en la primera
        // línea, su marca queda en la segunda junto con la l y su marca.
        texto.wrap_rectangle(&mut ps, &mut graphics, [0.0, 0.12, 0.0, 0.35], r"\sr\l~\sw");

        let tramos: Vec<_> = ps.lines().filter(|linea| linea.ends_with("show")).collect();
        assert_eq!(tramos, [r"11 124 M (\253) show", "11 33 M () show", "52 33 M (l) show", "75 33 M () show"]);
    }
}
