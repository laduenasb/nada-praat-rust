// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Movie.cpp. Copyright (C) 2011-2012,2014-2018,2022,2024 Paul Boersma
use crate::comun::*;

pub fn Movie_paintOneImageInside(me: &Movie, graphics: &mut Graphics, frameNumber: i64, xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> R<()> {
    (|| -> R<()> {
        if frameNumber < 1 {
            return throw(format!("Specified frame number is {} but should be at least 1.", frameNumber));
        }
        if frameNumber > me.nx {
            return throw(format!("Specified frame number is {} but there are only {}frames.", frameNumber, me.nx));
        }
        let (carpeta, nombre) = (s(&me.d_folderName), s(&me.d_fileNames.as_ref().unwrap().strings[u(frameNumber)]));
        let ruta = if carpeta.ends_with(['\\', '/']) { format!("{carpeta}{nombre}") } else { format!("{carpeta}\\{nombre}") };
        graphics.Graphics_imageFromFile(&ruta, xmin, xmax, ymin, ymax);
        Ok(())
    })().context(|| format!("{}: image {} not painted.", messageName(me), frameNumber))
}
pub fn Movie_paintOneImage(me: &Movie, graphics: &mut Graphics, frameNumber: i64, xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> R<()> {
    graphics.Graphics_setInner();
    graphics.Graphics_setWindow(0.0, 1.0, 0.0, 1.0)?;
    let r = Movie_paintOneImageInside(me, graphics, frameNumber, xmin, xmax, ymin, ymax);
    graphics.Graphics_unsetInner();
    r
}
