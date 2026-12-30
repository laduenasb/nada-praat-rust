// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/Eigen.cpp y las funciones con Eigen de dwsys/MAT_numerics.cpp (David Weenink 1993-2025).
//! `MAT_getEigenSystemFromSymmetricMatrix`, `MAT_asPrincipalComponents` y `MAT_createKacSylvester` están en praat-numeros.
use crate::comun::*;
use praat_numeros::{lapack, num2::*, svd::*, *};
use praat_objetos::{clases::Eigen, enums::kMAT_TYPE};
type MAT = praat_numeros::MAT;

pub fn Eigen_getSpectralRadius(me: &Eigen) -> f64 {
    let mut norm = NUMsum2(&me.eigenvalues);
    // La condición al revés es de Praat.
    if me.onlyReals { norm += NUMsum2(&me.eigenvalues_im) }
    norm.sqrt()
}
pub fn Eigen_init(me: &mut Eigen, numberOfEigenvalues: integer, dimension: integer) {
    me.numberOfEigenvalues = numberOfEigenvalues;
    me.dimension = dimension;
    me.eigenvalues = vec![0.0; numberOfEigenvalues as usize];
    me.eigenvectors = MAT::zero(numberOfEigenvalues as usize, dimension as usize);
    me.onlyReals = true;
}
pub fn Eigen_initImaginaryParts(me: &mut Eigen) {
    me.onlyReals = false;
    me.eigenvalues_im = vec![0.0; me.numberOfEigenvalues as usize];
    me.eigenvectors_im = MAT::zero(me.numberOfEigenvalues as usize, me.dimension as usize);
}
pub fn Eigen_create(numberOfEigenvalues: integer, dimension: integer) -> Eigen {
    let mut me = Eigen::default();
    Eigen_init(&mut me, numberOfEigenvalues, dimension);
    me
}
pub fn Eigen_initFromSquareMAT(me: &mut Eigen, mat: &MAT, matType: kMAT_TYPE, numberOfEigenvalues: integer, sortAscending: bool) -> R<()> {
    assert!(numberOfEigenvalues >= 1 && numberOfEigenvalues <= mat.nrow as integer);
    Eigen_init(me, numberOfEigenvalues, mat.ncol as integer);
    MAT_into_Eigen(mat, matType, me, sortAscending)
}
pub fn Eigen_createFromSquareMAT(mat: &MAT, matType: kMAT_TYPE, mut numberOfEigenvalues: integer, sortAscending: bool) -> R<Eigen> {
    (|| {
        let dimension = mat.ncol as integer;
        require(mat.nrow == mat.ncol, || "The matrix is not square. Its number of rows and columns should be equal.".into())?;
        if numberOfEigenvalues <= 0 { numberOfEigenvalues = dimension }
        require(numberOfEigenvalues <= dimension, || format!("The number of eigenvalues is too large. It should be in the interval from 1 to {dimension}."))?;
        let mut me = Eigen::default();
        Eigen_initFromSquareMAT(&mut me, mat, matType, numberOfEigenvalues, sortAscending)?;
        Ok(me)
    })().context(|| format!("Cannot create Eigen from {} matrix.", matType.text()))
}
/// Pone los valores singulares al cuadrado y los vectores (las columnas de V) en las filas.
fn de_svd(me: &mut Eigen, svd: &SVD, cuantos: usize, soloPositivos: bool) {
    let mut k = 0;
    for i in 1..=cuantos {
        if soloPositivos && !(svd.d[i - 1] > 0.0) { continue }
        k += 1;
        me.eigenvalues[k - 1] = svd.d[i - 1] * svd.d[i - 1];
        for j in 1..=me.dimension as usize { me.eigenvectors[(k, j)] = svd.v[(j, i)] }
    }
}
pub fn Eigen_initFromSquareRoot(me: &mut Eigen, a: &MAT) -> R<()> {
    require(a.nrow >= 1, || "The matrix must at least have one row.".into())?;
    let nsv = a.nrow.min(a.ncol);
    let mut svd = SVD_createFromGeneralMatrix(a)?;
    let numberOfZeroed = SVD_zeroSmallSingularValues(&mut svd, 0.0);
    Eigen_init(me, nsv as integer - numberOfZeroed, a.ncol as integer);
    // Con menos filas que columnas la SVD está traspuesta, y Praat toma `v` de la traspuesta.
    if svd.isTransposed && svd.v.nrow < a.ncol { return throw("Eigen: la SVD traspuesta no tiene bastantes filas (Praat se detiene aquí).") }
    de_svd(me, &svd, nsv, true);
    Ok(())
}
pub fn Eigen_createFromSquareRoot(a: &MAT, mut numberOfEigenvalues: integer) -> R<Eigen> {
    require(a.nrow >= a.ncol, || "The number of rows must be greater than or equal to the number of columns.".into())?;
    if numberOfEigenvalues <= 0 { numberOfEigenvalues = a.ncol as integer }
    require(numberOfEigenvalues <= a.ncol as integer, || "The number of eigenvalues cannot be larger than the number of columns.".into())?;
    (|| {
        let mut svd = SVD_createFromGeneralMatrix(a)?;
        SVD_zeroSmallSingularValues(&mut svd, 0.0);
        let mut me = Eigen_create(numberOfEigenvalues, a.ncol as integer);
        de_svd(&mut me, &svd, numberOfEigenvalues as usize, false);
        Ok(me)
    })().context(|| "Cannot create Eigen from square root matrix.".into())
}
pub fn Eigen_initFromSquareRootPair(me: &mut Eigen, a: &MAT, b: &MAT) -> R<()> {
    require(a.ncol == b.ncol, || format!("The numbers of columns should be equal, not {} and {}.", a.ncol, b.ncol))?;
    let n = a.ncol;
    let (mut ac, mut bc) = (transpose_MAT(a), transpose_MAT(b));
    let mut g = lapack::dggsvd_q(a.nrow as i64, n as i64, b.nrow as i64, &mut ac.cells, &mut bc.cells);
    require(g.info == 0, || format!("LAPACK dggsvd fails with code {}.", g.info))?;
    let (k, kl) = (g.k as usize, (g.k + g.l) as usize);
    for i in k..kl { let t = g.alpha[i] / g.beta[i]; g.alpha[i] = t * t }
    let maxEigenvalue = NUMmax_e(&g.alpha[k..kl])?;
    let elegidos: Vec<usize> = (k..kl).filter(|i| !(g.alpha[*i] < NUMfpp_eps * maxEigenvalue) && !isundef(g.alpha[*i])).collect();
    // Praat cuenta solo los que descarta por pequeños.
    let deselected = (k..kl).filter(|i| g.alpha[*i] < NUMfpp_eps * maxEigenvalue).count();
    require(kl - k > deselected, || "No eigenvectors can be found. Matrix too singular.".into())?;
    Eigen_init(me, (kl - k - deselected) as integer, n as integer);
    for (m, i) in elegidos.into_iter().enumerate() {
        me.eigenvalues[m] = g.alpha[i];
        me.eigenvectors.row_mut(m + 1).copy_from_slice(&g.q[i * n..(i + 1) * n]);
    }
    Eigen_sort(me, false)?;
    MATnormalizeRows_inplace(&mut me.eigenvectors, 2.0, 1.0);
    Ok(())
}
pub fn Eigen_initFromSymmetricMatrix(me: &mut Eigen, a: &MAT) -> R<()> {
    if me.eigenvectors.cells.is_empty() { Eigen_init(me, a.ncol as integer, a.ncol as integer) }
    (me.eigenvectors, me.eigenvalues) = MAT_getEigenSystemFromSymmetricMatrix(a, false)?;
    Ok(())
}
fn tridiagonal(me: &mut Eigen, diagonal: &[f64], offDiagonal: &[f64], ilow: integer, iup: integer, nombre: &str) -> R<()> {
    let range = if me.numberOfEigenvalues < me.dimension { 'I' } else { 'A' };
    let (m, w, z, info) = lapack::dstevr_v(range, me.dimension, &mut diagonal.to_vec(), &mut offDiagonal.to_vec(), ilow, iup, 2.0 * lapack::dlamch('S'));
    require(info == 0, || format!("{nombre} fails with code {info}."))?;
    require(m == me.numberOfEigenvalues, || format!("The number of eigenvalues found ({m}) differs from the number of eigenvalues wanted ({}).", me.numberOfEigenvalues))?;
    me.eigenvalues.copy_from_slice(&w[..m as usize]);
    let c = me.eigenvectors.cells.len();
    me.eigenvectors.cells.copy_from_slice(&z[..c]);
    Ok(())
}
pub fn Eigen_initFromSymmetricTridiagonal(me: &mut Eigen, diagonal: &[f64], offDiagonal: &[f64], sortAscending: bool) -> R<()> {
    let ilow = if sortAscending { 1 } else { me.dimension - me.numberOfEigenvalues + 1 };
    tridiagonal(me, diagonal, offDiagonal, ilow, ilow + me.numberOfEigenvalues - 1, "LAPACK dstevr")?;
    Eigen_sort_special(me, sortAscending)
}
pub fn Eigen_getNumberOfEigenvectors(me: &Eigen) -> integer { me.numberOfEigenvalues }
pub fn Eigen_getEigenvectorElement(me: &Eigen, ivec: integer, element: integer) -> f64 {
    if ivec > me.numberOfEigenvalues || element < 1 || element > me.dimension { undefined } else { me.eigenvectors[(ivec as usize, element as usize)] }
}
pub fn Eigen_listEigenvalues(me: &Eigen) -> VEC { me.eigenvalues.clone() }
pub fn Eigen_listEigenvalues_imag(me: &Eigen) -> VEC { if me.onlyReals { vec![0.0; me.dimension as usize] } else { me.eigenvalues_im.clone() } }
fn compruebaVector(me: &Eigen, ivec: integer) -> R<()> {
    require(ivec >= 1 && ivec <= me.numberOfEigenvalues, || format!("The eigenvector number should be in the interval from 1 to {}.", me.numberOfEigenvalues))
}
pub fn Eigen_getEigenvector(me: &Eigen, ivec: integer) -> R<VEC> {
    compruebaVector(me, ivec).context(|| format!("{}: cannot get eigenvector.", messageName(me)))?;
    Ok(me.eigenvectors.row(ivec as usize).to_vec())
}
/// Con vectores complejos devuelve la parte real, como Praat.
pub fn Eigen_getEigenvector_imag(me: &Eigen, ivec: integer) -> R<VEC> {
    let v = Eigen_getEigenvector(me, ivec)?;
    Ok(if me.onlyReals { vec![0.0; me.dimension as usize] } else { v })
}
pub fn Eigen_getEigenvector_complex(me: &Eigen, ivec: integer) -> R<Vec<numcomplex::dcomplex>> {
    let v = Eigen_getEigenvector(me, ivec)?;
    Ok(v.iter().enumerate().map(|(i, x)| numcomplex::dcomplex(*x, if me.onlyReals { 0.0 } else { me.eigenvectors_im[(ivec as usize, i + 1)] })).collect())
}
pub fn Eigen_getDimensionOfComponents(me: &Eigen) -> integer { me.dimension }
pub fn Eigen_areAllEigenvaluesReal(me: &Eigen) -> bool { me.onlyReals }
pub fn Eigen_getSumOfEigenvalues(me: &Eigen, mut from: integer, mut to: integer) -> f64 {
    if from < 1 { from = 1 }
    if to < 1 { to = me.numberOfEigenvalues }
    if to > me.numberOfEigenvalues || from > to { undefined } else { NUMsum(part(&me.eigenvalues, from, to)) }
}
pub fn Eigen_getCumulativeContributionOfComponents(me: &Eigen, from: integer, mut to: integer) -> f64 {
    let (mut partial, mut sum) = (Largo::from(0.0), Largo::from(0.0));
    if to == 0 { to = me.numberOfEigenvalues }
    if from > 0 && to <= me.numberOfEigenvalues && from <= to {
        for i in 1..=me.numberOfEigenvalues {
            sum += Largo::from(me.eigenvalues[i as usize - 1]);
            if i >= from && i <= to { partial += Largo::from(me.eigenvalues[i as usize - 1]) }
        }
    }
    if f64::from(sum) > 0.0 { (partial / sum).into() } else { 0.0 }
}
pub fn Eigen_getDimensionOfFraction(me: &Eigen, fraction: f64) -> integer {
    let sum = Eigen_getSumOfEigenvalues(me, 1, me.numberOfEigenvalues);
    if sum == 0.0 { return 1 }
    let (mut n, mut p) = (1, Largo::from(me.eigenvalues[0]));
    while p / Largo::from(sum) < fraction && n < me.numberOfEigenvalues { n += 1; p += Largo::from(me.eigenvalues[n as usize - 1]) }
    n
}
fn soloReales(me: &Eigen) -> R<()> { require(me.onlyReals, || "Don't know how to sort complex numbers.".into()) }
/// Da la vuelta al orden si hace falta (los valores ya están ordenados).
pub fn Eigen_sort_special(me: &mut Eigen, sortAscending: bool) -> R<()> {
    soloReales(me)?;
    let (n, c) = (me.eigenvectors.nrow, me.eigenvectors.ncol);
    if (me.eigenvalues[0] <= me.eigenvalues[n - 1]) != sortAscending {
        me.eigenvalues.reverse();
        for i in 0..n / 2 { for j in 0..c { me.eigenvectors.cells.swap(i * c + j, (n - 1 - i) * c + j) } }
    }
    Ok(())
}
/// Tal cual en Praat, que da la vuelta al resultado una vez de más.
pub fn Eigen_sort(me: &mut Eigen, sortAscending: bool) -> R<()> {
    soloReales(me).context(|| format!("{}Could not sort eigenvectors.", messageName(me)))?;
    let mut keys: Vec<usize> = (1..=me.eigenvalues.len()).collect();
    sort::NUMsortTogether(&mut me.eigenvalues, &mut keys);
    if !sortAscending { keys.reverse(); me.eigenvalues.reverse() }
    keys.reverse();
    me.eigenvalues.reverse();
    let antes = me.eigenvectors.clone();
    for (i, k) in keys.iter().enumerate() { me.eigenvectors.row_mut(*k).copy_from_slice(antes.row(i + 1)) }
    Ok(())
}
pub fn Eigen_invertEigenvector(me: &mut Eigen, ivec: integer) -> R<()> {
    compruebaVector(me, ivec)?;
    me.eigenvectors.row_mut(ivec as usize).iter_mut().for_each(|x| *x = -*x);
    Ok(())
}
pub fn Eigens_alignEigenvectors(me: &mut [Eigen]) -> R<()> {
    if me.len() < 2 { return Ok(()) }
    let (e1, resto) = me.split_first_mut().unwrap();
    for (i, e) in resto.iter().enumerate() { require(e.dimension == e1.dimension, || format!("The dimension of the eigenvectors should be equal (offending object is {}).", i + 2))? }
    for e2 in resto {
        for j in 1..=e1.numberOfEigenvalues.min(e2.numberOfEigenvalues) as usize {
            if NUMinner(e1.eigenvectors.row(j), e2.eigenvectors.row(j)) < 0.0 { e2.eigenvectors.row_mut(j).iter_mut().for_each(|x| *x = -*x) }
        }
    }
    Ok(())
}
fn Eigens_getAnglesBetweenSubspaces(me: &Eigen, thee: &Eigen, ivec_from: integer, ivec_to: integer) -> R<VEC> {
    require(me.dimension == thee.dimension, || "The eigenvectors should have equal dimensions.".into())?;
    require(ivec_from > 0 && ivec_from <= ivec_to && ivec_to <= me.numberOfEigenvalues.min(thee.numberOfEigenvalues), || "Eigenvector range too large.".into())?;
    let c = mul_MAT(&banda(&me.eigenvectors, ivec_from, ivec_to), &transpose_MAT(&banda(&thee.eigenvectors, ivec_from, ivec_to)));
    Ok(SVD_createFromGeneralMatrix(&c)?.d.iter().map(|d| d.acos() * (180.0 / std::f64::consts::PI)).collect())
}
pub fn Eigens_getAngleBetweenEigenplanes_degrees(me: &Eigen, thee: &Eigen) -> R<f64> { Ok(Eigens_getAnglesBetweenSubspaces(me, thee, 1, 2)?[1]) }

// MAT_numerics.cpp
pub fn MAT_to_Eigen(mat: &MAT, matType: kMAT_TYPE, numberOfEigenvalues: integer) -> R<Eigen> {
    let mut me = Eigen_create(numberOfEigenvalues, mat.ncol as integer);
    MAT_into_Eigen(mat, matType, &mut me, false).context(|| "MAT_to_Eigen did not succeed.".into())?;
    Ok(me)
}
/// Toma los `numberOfEigenvalues` valores más pequeños, y los da de mayor a menor.
pub fn symmetricTridiagonal_into_Eigen(diagonal: &[f64], offDiagonal: &[f64], me: &mut Eigen) -> R<()> {
    let iu = me.numberOfEigenvalues;
    tridiagonal(me, diagonal, offDiagonal, 1, iu, "NUMlapack_dstevr").and_then(|_| Eigen_sort_special(me, false)).context(|| "symmetricTridiagonal_into_Eigen: not succesful.".into())
}
pub fn squareRoot_into_Eigen(mat: &MAT, me: &mut Eigen) -> R<()> {
    assert!(mat.ncol <= mat.nrow && mat.ncol as integer == me.dimension);
    let mut svd = SVD_createFromGeneralMatrix(mat)?;
    let numberOfEigenvalues = mat.ncol as integer - SVD_zeroSmallSingularValues(&mut svd, 0.0);
    Eigen_init(me, numberOfEigenvalues, mat.ncol as integer);
    de_svd(me, &svd, numberOfEigenvalues as usize, true);
    Ok(())
}
/// Praat no hace caso de `sortAscending` al ordenar: siempre de mayor a menor.
pub fn MAT_into_Eigen(mat: &MAT, matType: kMAT_TYPE, me: &mut Eigen, sortAscending: bool) -> R<()> {
    assert!(mat.nrow == mat.ncol && me.dimension == mat.ncol as integer);
    let (n, k) = (mat.ncol, me.numberOfEigenvalues as usize);
    let ilow = if sortAscending { 1 } else { n - k + 1 };
    (|| {
        if matType == kMAT_TYPE::SYMMETRIC {
            let (mut c, mut w) = (mat.clone(), vec![0.0; n.max(k)]);
            let info = lapack::dsyev_lwork('V', 'U', n as i64, &mut c.cells, n as i64, &mut w, 3 * n as i64);
            require(info == 0, || format!("NUMlapack_dsyev fails with code {info}."))?;
            // Los valores son siempre los `k` primeros, aunque los vectores sean del `ilow` en adelante, como en Praat.
            me.eigenvalues.copy_from_slice(&w[..k]);
            me.eigenvectors.cells.copy_from_slice(&c.cells[(ilow - 1) * n..(ilow - 1 + k) * n]);
            Eigen_sort_special(me, false)?;
        } else if matType == kMAT_TYPE::SYMMETRIC_TRIDIAGONAL {
            let diagonal: VEC = (1..=n).map(|i| mat[(i, i)]).collect();
            let offDiagonal: VEC = (1..n).map(|i| mat[(i, i + 1)]).collect();
            Eigen_initFromSymmetricTridiagonal(me, &diagonal, &offDiagonal, false)?;
        } else if matType == kMAT_TYPE::GENERAL {
            if k < n { return throw("MAT_into_Eigen: con una matriz general hacen falta todos los valores propios (Praat se sale de los vectores).") }
            Eigen_initImaginaryParts(me);
            let mut t = transpose_MAT(mat);
            let (re, im, _, z, info) = lapack::dgeev('N', 'V', n as i64, &mut t.cells, n as i64);
            require(info == 0, || format!("NUMlapack_dgeev fails with code {info}."))?;
            let fila = |i: usize| &z[(i - 1) * n..i * n];
            me.eigenvalues.copy_from_slice(&re);
            me.eigenvalues_im.copy_from_slice(&im);
            let mut ivec = 1;
            while ivec <= n {
                me.eigenvectors.row_mut(ivec).copy_from_slice(fila(ivec));
                if im[ivec - 1] != 0.0 {
                    me.eigenvectors_im.row_mut(ivec).copy_from_slice(fila(ivec + 1));
                    me.eigenvectors.row_mut(ivec + 1).copy_from_slice(fila(ivec));
                    ivec += 1;
                    for (d, x) in me.eigenvectors_im.row_mut(ivec).iter_mut().zip(fila(ivec)) { *d = -x }
                }
                ivec += 1;
            }
        }
        Ok(())
    })().context(|| "MAT_into_Eigen did not succeed.".into())
}
