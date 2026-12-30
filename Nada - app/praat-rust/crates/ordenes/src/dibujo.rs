// SPDX-License-Identifier: GPL-3.0-or-later
//! La ventana de dibujo de sys/praat_picture.cpp (Paul Boersma): el Picture de ../graficos, las órdenes que el generador no sabe pasar y las de guardar.
//! Las demás órdenes de dibujo están en dibujos_generados.rs.
use crate::{a_mano::algo::con_minimizador, contexto::{ver, Ctx}, guarda::escribe_en, ui::Color, Tabla};
use praat_graficos::{comun::*, Font, Picture};
use praat_objetos::praat_picture::PraatPictureFunction;
use std::cell::RefMut;

pub struct Dibujo { pub picture: Picture }
impl Default for Dibujo { fn default() -> Self { Dibujo { picture: Picture::Picture_create() } } }

/// El dibujo, prestado de la ventana y no de `c`: mientras se dibuja se puede seguir usando `c`.
pub fn dibujo<'a>(c: &Ctx<'a>) -> RefMut<'a, Picture> { RefMut::map(c.h.dibujo.borrow_mut(), |d| &mut d.picture) }
pub fn color(c: Color) -> Colour { [c.red, c.green, c.blue] }
pub fn h(i: i64) -> H { [H::Left, H::Centre, H::Right][i as usize] }
pub fn v(i: i64) -> V { [V::Bottom, V::Half, V::Top, V::Baseline][i as usize] }
pub fn letra(i: i64) -> Font { [Font::Helvetica, Font::Times, Font::Courier, Font::Palatino][i as usize] }

pub fn apunta(t: &mut Tabla) {
    t.insert("GRAPHICS_EACH__FFNet_drawCostHistory", |c| {
        let a = std::mem::take(&mut c.a);
        let mut p = dibujo(c); let g = p.praat_picture_open();
        for o in c.todos::<FFNet>() {
            con_minimizador(&o.0, |m| FFNet_drawCostHistory(&ver::<FFNet>(&o.0), m.as_ref(), g, a.i("fromIteration"), a.i("toIteration"), a.r("fromCost"), a.r("toCost"), a.b("garnish")))?;
        }
        Ok(())
    });
    t.insert("GRAPHICS_Artword_Speaker_draw", |c| {
        let n = c.a.i("numberOfSteps");
        let mut p = dibujo(c); let g = p.praat_picture_open();
        let (x, y) = (c.uno::<Artword>().0, c.uno::<Speaker>().0);
        let mut x = ver::<Artword>(&x).clone();   // solo cambia _iTarget, que no se guarda
        let r = Artword_Speaker_draw(&mut x, &ver::<Speaker>(&y), g, n); r
    });
    t.insert("GRAPHICS_DrawFunction", |c| {
        let a = std::mem::take(&mut c.a);
        let mut p = dibujo(c);
        let n = a.i("numberOfHorizontalSteps");
        let (mut x1, mut x2) = (a.r("fromX"), a.r("toX"));
        if n < 2 { return Ok(()) }
        let w = p.graphics.Graphics_inqWindow();
        if x2 == x1 { [x1, x2, _, _] = w; }
        let m = PraatPictureFunction { xmin: w[0], xmax: w[1], nx: n, dx: (x2 - x1) / (n - 1) as f64, x1, ..Default::default() };
        compila(c.p, &m, a.s("formula"))?;
        let mut y = vec![];
        for i in 1..=n { y.push(celda(c.p, 1, i)?); }
        p.GRAPHICS_DrawFunction(x1, x2, n as usize, |i, _| Ok(y[i - 1]))
    });
    macro_rules! guarda { ($($n:literal $f:ident $que:literal;)*) => { $(t.insert($n, |c| escribe_en(c, concat!("save the picture to the ", $que, " file"), |c, _| dibujo(c).$f()));)* } }
    guarda! {
        "GRAPHICS_Picture_writeToEpsFile" GRAPHICS_Picture_writeToEpsFile "EPS";
        "GRAPHICS_Picture_writeToFontlessEpsFile_xipa" GRAPHICS_Picture_writeToFontlessEpsFile_xipa "EPS";
        "GRAPHICS_Picture_writeToFontlessEpsFile_silipa" GRAPHICS_Picture_writeToFontlessEpsFile_silipa "EPS";
        "GRAPHICS_Picture_writeToPngFile_300" GRAPHICS_Picture_writeToPngFile_300 "PNG";
        "GRAPHICS_Picture_writeToPngFile_600" GRAPHICS_Picture_writeToPngFile_600 "PNG";
        "GRAPHICS_Picture_writeToPraatPictureFile" GRAPHICS_Picture_writeToPraatPictureFile "praat picture";
    }
    t.insert("GRAPHICS_Picture_readFromPraatPictureFile", |c| {
        let f = c.a.s("file").to_string();
        let b = std::fs::read(&f).map_err(|_| MelderError(format!("Cannot open file “{f}”.")))?;
        dibujo(c).GRAPHICS_Picture_readFromPraatPictureFile(&b)
    });
}
