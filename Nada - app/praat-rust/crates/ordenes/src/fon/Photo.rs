// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Photo.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Photo_init(me: &mut Photo, xmin: f64, xmax: f64, nx: i64, dx: f64, x1: f64, ymin: f64, ymax: f64, ny: i64, dy: f64, y1: f64) -> R<()> {
    (me.xmin, me.xmax, me.nx, me.dx, me.x1) = (xmin, xmax, nx, dx, x1);
    (me.ymin, me.ymax, me.ny, me.dy, me.y1) = (ymin, ymax, ny, dy, y1);
    me.d_red = Some(Box::new(Matrix_create(xmin, xmax, nx, dx, x1, ymin, ymax, ny, dy, y1)?));
    me.d_green = Some(Box::new(Matrix_create(xmin, xmax, nx, dx, x1, ymin, ymax, ny, dy, y1)?));
    me.d_blue = Some(Box::new(Matrix_create(xmin, xmax, nx, dx, x1, ymin, ymax, ny, dy, y1)?));
    me.d_transparency = Some(Box::new(Matrix_create(xmin, xmax, nx, dx, x1, ymin, ymax, ny, dy, y1)?));
    Ok(())
}
pub fn Photo_create(xmin: f64, xmax: f64, nx: i64, dx: f64, x1: f64, ymin: f64, ymax: f64, ny: i64, dy: f64, y1: f64) -> R<Photo> {
    (|| -> R<Photo> {
        let mut me = Photo::default();
        Photo_init(&mut me, xmin, xmax, nx, dx, x1, ymin, ymax, ny, dy, y1)?;
        Ok(me)
    })().context(|| "Photo object not created.".into())
}
pub fn Photo_createSimple(numberOfRows: i64, numberOfColumns: i64) -> R<Photo> {
    (|| -> R<Photo> {
        let mut me = Photo::default();
        Photo_init(&mut me, 0.5, numberOfColumns as f64 + 0.5, numberOfColumns, 1.0, 1.0, 0.5, numberOfRows as f64 + 0.5, numberOfRows, 1.0, 1.0)?;
        Ok(me)
    })().context(|| "Photo object not created.".into())
}
pub fn Photo_readFromImageFile(file: &str) -> R<Photo> {
    (|| -> R<Photo> {
        let (nx, ny, z) = praat_graficos::lee_pixeles(file)?;
        let mut me = Photo_createSimple(ny as i64, nx as i64)?;
        for (k, m) in [&mut me.d_red, &mut me.d_green, &mut me.d_blue, &mut me.d_transparency].into_iter().enumerate() {
            let m = m.as_mut().expect("Photo_init");
            for (i, p) in z.iter().enumerate() { m.z[(i / nx + 1, i % nx + 1)] = p[k]; }
        }
        Ok(me)
    })().context(|| format!("Picture file “{file}” not opened as Photo."))
}
pub fn Photo_replaceRed(me: &mut Photo, red: &Matrix) {
    me.d_red = Some(Box::new(copia(red)));
}
pub fn Photo_replaceGreen(me: &mut Photo, green: &Matrix) {
    me.d_green = Some(Box::new(copia(green)));
}
pub fn Photo_replaceBlue(me: &mut Photo, blue: &Matrix) {
    me.d_blue = Some(Box::new(copia(blue)));
}
pub fn Photo_replaceTransparency(me: &mut Photo, transparency: &Matrix) {
    me.d_transparency = Some(Box::new(copia(transparency)));
}

