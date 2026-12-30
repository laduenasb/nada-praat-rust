// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/Graphics_image.cpp, ramas gdi. Copyright (C) 1992-2021,2024-2026 Paul Boersma.
use crate::*;
use std::ptr::null_mut;
use windows_sys::Win32::Graphics::{Gdi::*, GdiPlus::*};
use windows_sys::Win32::Foundation::RECT;

type G = GraphicsScreen;
/// _autoSize: con los dos lados iguales, el tamaño natural o en proporción.
fn _autoSize(me: G, [x1WC, x2WC, y1WC, y2WC]: [f64; 4], naturalWidthDC: i64, naturalHeightDC: i64) -> [i64; 4] {
    let (mut x1, mut x2, mut y1, mut y2) = (me.wdx(x1WC) as i64, me.wdx(x2WC) as i64, me.wdy(y1WC) as i64, me.wdy(y2WC) as i64);
    let arriba = me.yIsZeroAtTheTop;
    let alto = |y1: &mut i64, y2: &mut i64, height: i64| if arriba { *y2 -= height / 2; *y1 = *y2 + height } else { *y1 -= height / 2; *y2 = *y1 + height };
    if x1WC == x2WC {
        let width = if y1WC == y2WC { alto(&mut y1, &mut y2, naturalHeightDC); naturalWidthDC }
        else { ((if arriba { y1 - y2 } else { y2 - y1 }) as f64 / naturalHeightDC as f64 * naturalWidthDC as f64) as i64 };
        x1 -= width / 2;
        x2 = x1 + width;
    } else if y1WC == y2WC { alto(&mut y1, &mut y2, ((x2 - x1) as f64 / naturalWidthDC as f64 * naturalHeightDC as f64) as i64) }
    [x1, x2, y1, y2]
}
/// Las seis órdenes de celdas e imágenes. `z` va por filas, de abajo arriba; en color, rojo, verde, azul y transparencia.
/// Los números de las de 8 bits se cortan a un byte, como al grabarlos y leerlos.
pub(crate) fn _celdas(me: G, opcode: i32, z: &[f64], nrow: usize, ncol: usize, r: [f64; 4], minimum: f64, maximum: f64) {
    if nrow < 1 || ncol < 1 || minimum == maximum { return; }
    if me.recording { graba(me, opcode, &[&r[..], &[minimum, maximum, nrow as f64, ncol as f64], z].concat()); return; }
    let porCelda = if opcode == CELL_ARRAY_COLOUR || opcode == IMAGE_COLOUR { 4 } else { 1 };
    if z.len() < nrow * ncol * porCelda { return; }
    let interpolate = matches!(opcode, IMAGE | IMAGE8 | IMAGE_COLOUR);
    let [x1DC, x2DC, y1DC, y2DC] = _autoSize(me, r, ncol as i64, nrow as i64);
    let w = me.WC;
    let clip = [me.wdx(w[0]) as i64, me.wdx(w[1]) as i64, me.wdy(w[2]) as i64, me.wdy(w[3]) as i64];
    if me.screen { _GraphicsScreen_cellArrayOrImage(me, z, porCelda == 4, ncol as i64, x1DC, x2DC, nrow as i64, y1DC, y2DC, minimum, maximum, clip, interpolate) }
    _Graphics_setColour(me, me.colour)
}
fn gris(value: f64) -> u8 { if value <= 0.0 { 0 } else if value >= 255.0 { 255 } else { value as i32 as u8 } }
fn _GraphicsScreen_cellArrayOrImage(me: G, z: &[f64], esColor: bool, nx: i64, x1DC: i64, x2DC: i64, ny: i64, y1DC: i64, y2DC: i64, minimum: f64, maximum: f64, clip: [i64; 4], interpolate: bool) {
    let dx = (x2DC - x1DC) as f64 / nx as f64; // Horizontal pixels per cell. Positive.
    let dy = (y2DC - y1DC) as f64 / ny as f64; // Vertical pixels per cell. Negative.
    let scale = 255.0 / (maximum - minimum);
    let offset = minimum.mul_add(scale, 255.0);
    if x2DC <= x1DC || y1DC <= y2DC { return; }
    let (clipx1, clipx2) = (clip[0].max(x1DC), clip[1].min(x2DC));
    let (clipy1, clipy2) = (clip[2].min(y1DC), clip[3].max(y2DC));
    // ix e iy cuentan desde 1.
    let en = |iy: i64, ix: i64| z[((iy - 1) * nx + ix - 1) as usize];
    if !interpolate && nx * ny < 3000 && (dx > 1.0 || dy < -1.0) {
        if esColor { return; } // NYI
        thread_local!(static greyBrush: Vec<HBRUSH> = (0..=255u8).map(|i| unsafe { CreateSolidBrush(RGB(i, i, i)) }).collect());
        let cellHeight = -(dy as i32) as i64 + 1;
        let lefts: Vec<i64> = (0..=nx).map(|i| x1DC + (i as f64 * dx) as i64).collect();
        for iy in 1..=ny {
            let bottom = y1DC + ((iy - 1) as f64 * dy) as i64;
            let top = bottom - cellHeight;
            if top > clipy1 || bottom < clipy2 { continue; }
            let (top, bottom) = (top.max(clipy2), bottom.min(clipy1));
            for ix in 1..=nx {
                let (left, right) = (lefts[ix as usize - 1], lefts[ix as usize]);
                if right < clipx1 || left > clipx2 { continue; }
                let rect = RECT { left: left.max(clipx1) as i32, right: right.min(clipx2) as i32, top: top as i32, bottom: bottom as i32 };
                let value = (-scale).mul_add(en(iy, ix), offset) as i64;
                unsafe { FillRect(me.d_gdiGraphicsContext, &rect, greyBrush.with(|b| b[value.clamp(0, 255) as usize])); }
            }
        }
        return;
    }
    let (bitmapWidth, bitmapHeight) = (clipx2 - clipx1, clipy1 - clipy2);
    if bitmapWidth <= 0 || bitmapHeight <= 0 || bitmapWidth.saturating_mul(bitmapHeight) > i32::MAX as i64 / 4 { return; }
    // De 32 bits por píxel y de abajo arriba: azul, verde, rojo y cero.
    let mut bits = vec![0u8; (bitmapWidth * bitmapHeight * 4) as usize];
    let fila = |yDC: i64| ((clipy1 - 1 - yDC) * bitmapWidth * 4) as usize;
    if interpolate {
        let columnas: Vec<(i64, i64, f64, f64)> = (clipx1..clipx2).map(|xDC| {
            let ix_real = 0.5 + (nx as f64 * (xDC - x1DC) as f64) / (x2DC - x1DC) as f64;
            let ileft = ix_real.floor() as i64;
            let rightWeight = ix_real - ileft as f64;
            (ileft.max(1), (ileft + 1).min(nx), 1.0 - rightWeight, rightWeight)
        }).collect();
        for yDC in clipy2..clipy1 {
            let iy_real = ny as f64 + 0.5 - (ny as f64 * (yDC - y2DC) as f64) / (y1DC - y2DC) as f64;
            let itop = iy_real.ceil() as i64;
            let bottomWeight = itop as f64 - iy_real;
            let topWeight = 1.0 - bottomWeight;
            let (itop, ibottom) = (itop.min(ny), (itop - 1).max(1));
            let mut p = fila(yDC);
            for &(ileft, iright, leftWeight, rightWeight) in &columnas {
                // `v` da un plano de la celda.
                let interpol = |v: &dyn Fn(i64, i64) -> f64| {
                    let columna = |ix| topWeight.mul_add(v(itop, ix), bottomWeight * v(ibottom, ix));
                    rightWeight.mul_add(columna(iright), leftWeight * columna(ileft))
                };
                if esColor {
                    let plano = |k: usize| (interpol(&|iy, ix| z[((iy - 1) * nx + ix - 1) as usize * 4 + k]).clamp(0.0, 1.0) * 255.0) as u8;
                    bits[p..p + 3].copy_from_slice(&[plano(2), plano(1), plano(0)]); // la transparencia no se usa
                } else { let k = gris((-scale).mul_add(interpol(&en), offset)); bits[p..p + 3].fill(k) }
                p += 4;
            }
        }
    } else {
        // En color, C++ lee aquí la matriz de bytes, que está vacía: memoria ajena. Queda en blanco y sin copiar.
        if esColor { return; }
        let ix: Vec<i64> = (clipx1..clipx2).map(|xDC| 1 + (nx * (xDC - x1DC)) / (x2DC - x1DC)).collect();
        for yDC in clipy2..clipy1 {
            let iy = ny - (ny * (yDC - y2DC)) / (y1DC - y2DC);
            let mut p = fila(yDC);
            for i in &ix { let k = gris((-scale).mul_add(en(iy, *i), offset)); bits[p..p + 3].fill(k); p += 4 }
        }
    }
    unsafe {
        let info = cabecera(bitmapWidth as i32, bitmapHeight as i32);
        SetDIBitsToDevice(me.d_gdiGraphicsContext, clipx1 as i32, clipy2 as i32, bitmapWidth as u32, bitmapHeight as u32, 0, 0, 0, bitmapHeight as u32, bits.as_ptr().cast(), &info, DIB_RGB_COLORS);
    }
}
pub(crate) fn cabecera(width: i32, height: i32) -> BITMAPINFO {
    let mut i: BITMAPINFO = unsafe { std::mem::zeroed() };
    i.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: width, biHeight: height, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB, ..i.bmiHeader };
    i
}
macro_rules! celdas { ($($n:ident $c:ident),*) => { $(
    pub fn $n(me: G, z: &[f64], nrow: usize, ncol: usize, x1WC: f64, x2WC: f64, y1WC: f64, y2WC: f64, minimum: f64, maximum: f64) { _celdas(me, $c, z, nrow, ncol, [x1WC, x2WC, y1WC, y2WC], minimum, maximum) }
)* } }
celdas! { Graphics_cellArray CELL_ARRAY, Graphics_cellArray_colour CELL_ARRAY_COLOUR, Graphics_image IMAGE, Graphics_image_colour IMAGE_COLOUR, Graphics_cellArray8 CELL_ARRAY8, Graphics_image8 IMAGE8 }

pub fn Graphics_imageFromFile(me: G, relativeFileName: &str, x1: f64, x2: f64, y1: f64, y2: f64) {
    if !graba_texto(me, IMAGE_FROM_FILE, &[x1, x2, y1, y2], relativeFileName) && me.screen { _GraphicsScreen_imageFromFile(me, relativeFileName, x1, x2, y1, y2) }
}
fn _GraphicsScreen_imageFromFile(me: G, relativeFileName: &str, x1: f64, x2: f64, y1: f64, y2: f64) {
    if !me.d_useGdiplus { return; }
    let (mut x1DC, x2DC, y1DC, mut y2DC) = (me.wdx(x1) as i64, me.wdx(x2) as i64, me.wdy(y1) as i64, me.wdy(y2) as i64);
    let (mut width, mut height) = (x2DC - x1DC, if me.yIsZeroAtTheTop { y1DC - y2DC } else { y2DC - y1DC });
    let ruta = std::path::absolute(relativeFileName).map(|p| p.to_string_lossy().into_owned()).unwrap_or(relativeFileName.into());
    unsafe {
        let mut image: *mut GpBitmap = null_mut();
        if GdipCreateBitmapFromFile(w(&ruta).as_ptr(), &mut image) != 0 || image.is_null() { return; } // en C++ tampoco se dibuja nada
        let (mut ancho, mut alto) = (0, 0);
        GdipGetImageWidth(image.cast(), &mut ancho);
        GdipGetImageHeight(image.cast(), &mut alto);
        if x1 == x2 && y1 == y2 { width = ancho as i64; x1DC -= width / 2; height = alto as i64; y2DC -= height / 2 }
        else if x1 == x2 { width = (height as f64 * ancho as f64 / alto as f64) as i64; x1DC -= width / 2 }
        else if y1 == y2 { height = (width as f64 * alto as f64 / ancho as f64) as i64; y2DC -= height / 2 }
        let mut dcplus: *mut GpGraphics = null_mut();
        GdipCreateFromHDC(me.d_gdiGraphicsContext, &mut dcplus);
        GdipDrawImageRectI(dcplus, image.cast(), x1DC as i32, y2DC as i32, width as i32, height as i32);
        GdipDeleteGraphics(dcplus);
        GdipDisposeImage(image.cast());
    }
}
/// `pixeles`: lo que da Photo_readFromImageFile, por filas de abajo arriba, en rojo, verde, azul y transparencia.
/// En C++ un archivo que no se puede leer se calla; aquí quien llama no pasa nada.
pub fn Graphics_imageFromFile_embedded(me: G, relativeFileName: &str, pixeles: Option<(usize, usize, &[f64])>, x1: f64, x2: f64, y1: f64, y2: f64) -> R<()> {
    if relativeFileName.to_lowercase().ends_with(".pdf") { return throw("Cannot embed PDF pictures. Use “Insert picture from file...” instead."); }
    if let Some((ny, nx, z)) = pixeles { Graphics_image_colour(me, z, ny, nx, x1, x2, y1, y2, 0.0, 1.0) } // this does clipping to the canvas
    Result::Ok(())
}
