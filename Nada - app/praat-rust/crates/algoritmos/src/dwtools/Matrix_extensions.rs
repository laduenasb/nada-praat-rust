// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Matrix_extensions.cpp (David Weenink 1993-2026), sin el dibujo. SVD_to_Matrix está en TableOfReal_and_SVD y Matrix_to_Eigen(_special) en Eigen_and_Matrix.
use crate::comun::*;
use crate::dwsys::Eigen::Eigen_createFromSquareMAT;
use crate::fon::*;
use praat_numeros::{num2::solve_VEC, svd, *};
use praat_objetos::{clases::Matrix, enums::kMAT_TYPE};
type MAT = praat_numeros::MAT;

/// 1: toda la matriz; 2: por filas; 3: por columnas. Lo que tenga extremo 0 se queda igual (Praat avisa).
pub fn Matrix_scale(me: &mut Matrix, choice: integer) -> R<()> {
    require(choice > 0 && choice < 4, || "Matrix_scale: choice should be > 0 && <= 3.".into())?;
    let (nx, ny) = (me.nx as usize, me.ny as usize);
    let grupos: Vec<Vec<usize>> = match choice {
        1 => vec![(0..nx * ny).collect()],
        2 => (0..ny).map(|i| (i * nx..(i + 1) * nx).collect()).collect(),
        _ => (0..nx).map(|j| (0..ny).map(|i| i * nx + j).collect()).collect(),
    };
    for g in grupos {
        let (mut mi, mut ma) = (f64::INFINITY, f64::NEG_INFINITY);
        for &i in &g { let x = me.z.cells[i]; if x < mi { mi = x } if x > ma { ma = x } }
        let extremum = max(fabs(ma), fabs(mi));
        if extremum != 0.0 { for i in g { me.z.cells[i] /= extremum } }
    }
    Ok(())
}
pub fn Matrix_transpose(me: &Matrix) -> Matrix {
    let mut thee = Matrix_create(me.ymin, me.ymax, me.ny, me.dy, me.y1, me.xmin, me.xmax, me.nx, me.dx, me.x1);
    thee.z = transpose_MAT(&me.z);
    thee
}
pub fn Matrix_solveEquation(me: &Matrix, tolerance: f64) -> R<Matrix> {
    (|| {
        let nc = me.nx - 1;
        require(nc > 0, || "There should be at least 2 columns in the matrix.".into())?;
        let mut thee = Matrix_create(0.5, 0.5 + nc as f64, nc, 1.0, 1.0, 0.5, 1.5, 1, 1.0, 1.0);
        thee.z.cells = solve_VEC(&columnas(&me.z, 1, nc), &crate::comun::columna(&me.z, me.nx), tolerance)?;
        Ok(thee)
    })().context(|| format!("{}: matrix equation not solved.", messageName(me)))
}
/// Matrix_solveEquation con dos matrices.
pub fn Matrix_Matrix_solveEquation(me: &Matrix, thee: &Matrix, tolerance: f64) -> R<Matrix> {
    (|| {
        require(me.ny == thee.ny, || "The number of rows must be equal.".into())?;
        let mut him = Matrix_create(0.5, 0.5 + thee.nx as f64, thee.nx, 1.0, 1.0, 0.5, 0.5 + me.nx as f64, me.nx, 1.0, 1.0);
        let mut s = svd::SVD_createFromGeneralMatrix(&me.z)?;
        svd::SVD_zeroSmallSingularValues(&mut s, tolerance);
        // Con menos ecuaciones que incógnitas Praat se detiene en una comprobación interna; aquí se resuelve.
        for j in 1..=thee.nx { for (i, x) in svd::SVD_solve(&s, &crate::comun::columna(&thee.z, j))?.into_iter().take(me.nx as usize).enumerate() { him.z[(i + 1, j as usize)] = x } }
        Ok(him)
    })().context(|| format!("{}: matrix equation not solved.", messageName(me)))
}
fn ventana(me: &Matrix, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64) -> R<Option<MAT>> {
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    if ymin >= ymax { ymin = me.ymin; ymax = me.ymax }
    let (a, x1, x2) = Matrix_getWindowSamplesX(me, xmin, xmax)?;
    let (b, y1, y2) = Matrix_getWindowSamplesY(me, ymin, ymax)?;
    Ok(if a == 0 || b == 0 { None } else { Some(part_MAT(&me.z, y1, y2, x1, x2)) })
}
pub fn Matrix_getMean(me: &Matrix, xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> R<f64> { Ok(ventana(me, xmin, xmax, ymin, ymax)?.map_or(undefined, |m| NUMmean_MAT(&m))) }
pub fn Matrix_getStandardDeviation(me: &Matrix, xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> R<f64> {
    Ok(ventana(me, xmin, xmax, ymin, ymax)?.map_or(undefined, |m| if m.cells.len() == 1 { undefined } else { NUMmeanStdev_MAT(&m).stdev }))
}
/// Devuelve (vectores, valores): cada número complejo ocupa dos columnas.
pub fn Matrix_Eigen_complex(me: &Matrix) -> R<(Matrix, Matrix)> {
    (|| {
        require(me.nx == me.ny, || "The Matrix should be square.".into())?;
        let e = Eigen_createFromSquareMAT(&me.z, kMAT_TYPE::GENERAL, me.nx, false)?;
        let n = me.ny as usize;
        let (mut vectores, mut valores) = (Matrix_createSimple(me.ny, 2 * me.ny), Matrix_createSimple(me.ny, 2));
        // Con valores propios todos reales Praat no guarda la parte imaginaria y lee fuera de la memoria: aquí 0.
        let im = |i, j| if e.eigenvectors_im.nrow >= i { e.eigenvectors_im[(i, j)] } else { 0.0 };
        for i in 1..=n {
            for j in 1..=n { vectores.z[(i, 2 * j - 1)] = e.eigenvectors[(i, j)]; vectores.z[(i, 2 * j)] = im(i, j) }
            valores.z[(i, 1)] = e.eigenvalues[i - 1];
            valores.z[(i, 2)] = e.eigenvalues_im.get(i - 1).copied().unwrap_or(0.0);
        }
        Ok((vectores, valores))
    })().context(|| "Cannot create Eigenvalues from Matrix.".into())
}
/// IDXFormattedMatrixFileRecognizer: ¿es un archivo IDX?
pub fn IDXFormattedMatrixFileRecognizer(b: &[u8]) -> bool {
    if b.len() < 9 || b[0] != 0 || b[1] != 0 || b[2] < 8 || b[2] > 127 || b.len().min(512) < 4 + (b[3] as i8).max(0) as usize * 4 || b[3] > 127 { return false }
    let dims = b[3] as usize;
    let celdas = (0..dims).fold(1.0, |n, i| n * u32::from_be_bytes(b[4 + 4 * i..8 + 4 * i].try_into().unwrap()) as f64);
    let ancho = match b[2] { 0x08 | 0x09 => 1, 0x0B => 2, 0x0C | 0x0D => 4, 0x0E => 8, _ => return false };
    celdas * ancho as f64 + 4.0 + dims as f64 * 4.0 == b.len() as f64
}
pub fn Matrix_readFromIDXFormatFile(b: &[u8], archivo: &str) -> R<Matrix> {
    (|| {
        let fin = || throw::<()>("Early end of file.").unwrap_err();
        let entero = |p: usize| b.get(p..p + 4).map(|x| i32::from_be_bytes(x.try_into().unwrap()) as integer).ok_or_else(fin);
        require(b.len() >= 4 && b[0] == 0 && b[1] == 0, || "Starting two bytes should be zero.".into())?;
        let (tipo, mut dims, mut p) = (b[2], b[3], 8);
        let (mut ncols, mut nrows) = (entero(4)?, 1);
        if dims > 1 { nrows = ncols; ncols = entero(p)?; p += 4 }
        while dims > 2 { ncols *= entero(p)?; p += 4; dims -= 1 }
        let mut me = Matrix_create(0.0, ncols as f64, ncols, 1.0, 0.5, 0.0, nrows as f64, nrows, 1.0, 0.5);
        let ancho = match tipo { 8 | 9 => 1, 0x0B => 2, 0x0C | 0x0D => 4, 0x0E => 8, _ => return throw("Not a valid data type.") };
        for x in &mut me.z.cells {
            let v = b.get(p..p + ancho).ok_or_else(fin)?;
            p += ancho;
            *x = match tipo {
                8 => v[0] as f64,
                9 => v[0] as i8 as f64,
                0x0B => i16::from_be_bytes([v[0], v[1]]) as f64,
                0x0C => i32::from_be_bytes(v.try_into().unwrap()) as f64,
                0x0D => f32::from_be_bytes(v.try_into().unwrap()) as f64,
                _ => f64::from_be_bytes(v.try_into().unwrap()),
            };
        }
        Ok(me)
    })().context(|| format!("Cannot read from IDX format file {archivo}."))
}
