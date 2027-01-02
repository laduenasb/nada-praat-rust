// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/ICA.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
use praat_melder::progreso::{avisa, Progreso};
fn cruz(me: &CrossCorrelationTableList, i: i64) -> &SSCP { SSCP::de(&*me.items[u(i)]).expect("SSCP") }
fn cruz_mut(me: &mut CrossCorrelationTableList, i: i64) -> &mut SSCP { SSCP::de_mut(&mut *me.items[u(i)]).expect("SSCP") }
use crate::clases::Clase;
pub fn MATmul_VCVt_preallocated(r: &mut MAT, v: &MAT, c: &MAT, csym: bool) {
    for i in 1..=r.nrow as i64 {
        let jstart = (if csym { i } else { 1 });
        for j in jstart..=r.nrow as i64 {
            let mut vcv = Largo::from(0.0);
            for k in 1..=c.nrow as i64 {
                for l in 1..=c.nrow as i64 {
                    vcv += Largo::from(v[p(i, k)] * c[p(k, l)] * v[p(j, l)]);
                }
            }
            r[p(i, j)] = vcv.f64();
            if csym {
                r[p(j, i)] = vcv.f64();
            }
        }
    }
}
pub fn multiplyScaleAdd_preallocated(r: &mut MAT, m: &MAT, scalef: f64) {
    for i in 1..=r.nrow as i64 {
        for j in 1..=r.nrow as i64 {
            r[p(i, j)] = fma(scalef, NUMinner(m.row(i as usize), m.row(j as usize)), r[p(i, j)]);
        }
    }
}
pub fn normalizeColumnVectors(w: &mut MAT, c: &MAT) {
    for i in 1..=w.ncol as i64 {
        let mut di = Largo::from(0.0);
        for k in 1..=w.ncol as i64 {
            for l in 1..=w.nrow as i64 {
                di += Largo::from(w[p(k, i)] * c[p(k, l)] * w[p(l, i)]);
            }
        }
        di = Largo::from(1.0) / di.sqrt();
        for j in 1..=w.nrow as i64 {
            w[p(j, i)] = (Largo::from(w[p(j, i)]) * di).f64();
        }
    }
}
pub fn diagonalityMeasure(v: &MAT) -> f64 {
    let mut dmsq = Largo::from(0.0);
    if (v.nrow as i64) < 2 {
        return 0.0;
    }
    for i in 1..=v.nrow as i64 {
        for j in 1..=v.nrow as i64 {
            if i != j {
                dmsq += Largo::from(v[p(i, j)] * v[p(i, j)]);
            }
        }
    }
    dmsq.f64() / (v.nrow as i64 * (v.nrow as i64 - 1)) as f64
}
// REVISAR: función Melder_clearError; función mul_MAT_out
pub fn Diagonalizer_CrossCorrelationTableList_ffdiag(me: &mut Diagonalizer, thee: &CrossCorrelationTableList, maxNumberOfIterations: i64, delta: f64) -> R<()> {
    (|| -> R<()> {
        let dimension = me.numberOfRows;
        let mut ccts = CrossCorrelationTableList_Diagonalizer_diagonalize(thee, me)?;
        let mut w = MAT::zero((dimension) as usize, (dimension) as usize);
        let mut vnew = MAT::zero((dimension) as usize, (dimension) as usize);
        let mut cc_ = MAT::zero((dimension) as usize, (dimension) as usize);
        for i in 1..=dimension {
            w[p(i, i)] = 1.0;
        }
        let _progress = Progreso::nuevo("Simultaneous diagonalization of many CrossCorrelationTables...")?;
        let mut dm_new = CrossCorrelationTableList_getDiagonalityMeasure(&ccts, None, 0, 0);
        let mut iter = 0;
        let _ = (|| -> R<()> {
            let theta = 1.0;
            let mut dm_old = 0.0;
            let dm_start = dm_new;
            loop {
                dm_old = dm_new;
                for i in 1..=dimension {
                    for j in i + 1..=dimension {
                        let mut zii = Largo::from(0.0);
                        let mut zij = Largo::from(0.0);
                        let mut zjj = Largo::from(0.0);
                        let mut yij = Largo::from(0.0);
                        let mut yji = Largo::from(0.0);
                        for k in 1..=ccts.items.len() as i64 {
                            let ct = cruz_mut(&mut ccts, k);
                            zii += Largo::from(ct.data[p(i, i)] * ct.data[p(i, i)]);
                            zij += Largo::from(ct.data[p(i, i)] * ct.data[p(j, j)]);
                            zjj += Largo::from(ct.data[p(j, j)] * ct.data[p(j, j)]);
                            yij += Largo::from(ct.data[p(j, j)] * ct.data[p(i, j)]);
                            yji += Largo::from(ct.data[p(i, i)] * ct.data[p(i, j)]);
                        }
                        let denom = zjj * zii - zij * zij;
                        if denom != 0.0 {
                            w[p(i, j)] = ((zij * yji - zii * yij) / denom).f64();
                            w[p(j, i)] = ((zij * yij - zjj * yji) / denom).f64();
                        } else {}
                    }
                }
                let mut norma = Largo::from(0.0);
                for i in 1..=dimension {
                    let mut normai = Largo::from(0.0);
                    for j in 1..=dimension {
                        if i != j {
                            normai += Largo::from(fabs(w[p(i, j)]));
                        }
                    }
                    if (normai - norma).f64() > 0.0 {
                        norma = normai;
                    }
                }
                if norma > theta {
                    let mut normf = Largo::from(0.0);
                    for i in 1..=dimension {
                        for j in 1..=dimension {
                            if i != j {
                                normf += Largo::from(w[p(i, j)] * w[p(i, j)]);
                            }
                        }
                    }
                    let scalef = Largo::from(theta) / normf.sqrt();
                    for i in 1..=dimension {
                        for j in 1..=dimension {
                            if i != j {
                                w[p(i, j)] = (Largo::from(w[p(i, j)]) * scalef).f64();
                            }
                        }
                    }
                }
                vnew = me.data.clone();
                mul_MAT_out(&mut me.data, &w, &vnew);
                for k in 1..=ccts.items.len() as i64 {
                    let ct = cruz_mut(&mut ccts, k);
                    cc_ = ct.data.clone();
                    MATmul_VCVt_preallocated(&mut ct.data, &w, &cc_, true);
                }
                dm_new = CrossCorrelationTableList_getDiagonalityMeasure(&ccts, None, 0, 0);
                iter += 1;
                avisa(iter as f64 / maxNumberOfIterations as f64,
                    &format!("Iteration: {iter}, measure: {}\n fractional measure: {}", d(dm_new), d(dm_new / dm_start)))?;
                if !(fabs(dm_old - dm_new) > max(fabs(delta * dm_new), NUMeps) && iter < maxNumberOfIterations) { break }
            }
            Ok(())
        })();
        Ok(())
    })().context(|| format!("{} & {}: no joint diagonalization (ffdiag).", messageName(me), messageName(thee)))
}
// REVISAR: función mul_VEC_out
pub fn update_one_column(me: &CrossCorrelationTableList, d: &mut MAT, wp: &[f64], wvec: &[f64], scalef: f64, work: &mut [f64]) {
    let dimension = cruz(me, 1).numberOfColumns;
    for ic in 2..=me.items.len() as i64 {
        let cov = cruz(me, ic);
        work.copy_from_slice(&mul_VEC_mv(&cov.data, wvec));
        for i in 1..=dimension {
            for j in 1..=dimension {
                d[p(i, j)] = fma(2.0 * scalef * wp[u(ic)] * work[u(i)], work[u(j)], d[p(i, j)]);
            }
        }
    }
}
// REVISAR: función MATpseudoInverse; función Melder_clearError; función mul_MAT_out
pub fn Diagonalizer_CrossCorrelationTable_qdiag(me: &mut Diagonalizer, thee: &CrossCorrelationTableList, cweights: &[f64], maxNumberOfIterations: i64, delta: f64) -> R<()> {
    (|| -> R<()> {
        let c0 = cruz(thee, 1);
        let dimension = c0.numberOfColumns;
        let mut eigen = alg::Eigen_createFromSquareMAT(&c0.data, kMAT_TYPE::SYMMETRIC, dimension, false)?;
        let mut ccts = copia(thee);
        let mut d = MAT::zero((dimension) as usize, (dimension) as usize);
        let mut pinv = MAT::zero((dimension) as usize, (dimension) as usize);
        let mut p = MAT::zero((dimension) as usize, (dimension) as usize);
        let mut m1 = MAT::zero((dimension) as usize, (dimension) as usize);
        let mut wvec = vec![0.0; (dimension) as usize];
        let mut wnew = vec![0.0; (dimension) as usize];
        let mut mvec = vec![0.0; (dimension) as usize];
        let mut wc = transpose_MAT(&me.data);
        normalizeColumnVectors(&mut wc, &c0.data);
        for i in 1..=dimension {
            if !(eigen.eigenvalues[u(i)] >= 0.0) { return throw(format!("Covariance matrix should be positive definite. Eigenvalue [{}] is negative.", i)); }
            let scalef = 1.0 / sqrt(eigen.eigenvalues[u(i)]);
            for (a, b) in p.row_mut((dimension - i + 1) as usize).iter_mut().zip(eigen.eigenvectors.row(i as usize)) { *a = b * scalef }
        }
        for ic in 1..=thee.items.len() as i64 {
            let cov1 = cruz(thee, ic);
            let cov2 = cruz_mut(&mut ccts, ic);
            MATmul_VCVt_preallocated(&mut cov2.data, &p, &cov1.data, true);
        }
        MATpseudoInverse(&mut pinv, &p, 0.0)?;
        mul_MAT_out(&mut me.data, &transpose_MAT(&pinv), &wc);
        for ic in 2..=thee.items.len() as i64 {
            let cov = cruz(&ccts, ic);
            mul_MAT_out(&mut m1, &cov.data, &me.data);
            multiplyScaleAdd_preallocated(&mut d, &m1, 2.0 * cweights[u(ic)]);
        }
        let mut iter = 0;
        let mut delta_w = 0.0;
        let _progress = Progreso::nuevo("Simultaneous diagonalization of many CrossCorrelationTables...")?;
        let _ = (|| -> R<()> {
            loop {
                delta_w = 0.0;
                for kol in 1..=dimension {
                    asigna(&mut wvec, &columna(&me.data, kol as usize).vec());
                    update_one_column(&ccts, &mut d, cweights, &wvec, -1.0, &mut mvec);
                    alg::MAT_into_Eigen(&d, kMAT_TYPE::SYMMETRIC, &mut eigen, false)?;
                    asigna(&mut wnew, eigen.eigenvectors.row(dimension as usize));
                    update_one_column(&ccts, &mut d, cweights, &wnew, 1.0, &mut mvec);
                    for (i, x) in wnew.iter().enumerate() { me.data[(i + 1, kol as usize)] = *x }
                    let mut normp = 0.0;
                    let mut normm = 0.0;
                    for j in 1..=dimension {
                        let dm = wvec[u(j)] - wnew[u(j)];
                        let dp = wvec[u(j)] + wnew[u(j)];
                        normp = fma(dm, dm, normp);
                        normm = fma(dp, dp, normm);
                    }
                    normp = min(normp, normm);
                    normp = sqrt(normp);
                    delta_w = max(normp, delta_w);
                }
                iter += 1;
                avisa(iter as f64 / (maxNumberOfIterations as f64 + 1.0),
                    &format!("Iteration: {iter}, norm: {}", crate::comun::d(delta_w)))?;
                if !(delta_w > delta && iter < maxNumberOfIterations) { break }
            }
            Ok(())
        })();
        wc = me.data.clone();
        mul_MAT_out(&mut me.data, &transpose_MAT(&wc), &p);
        Ok(())
    })().context(|| format!("{} & {}: no joint diagonalization (qdiag).", messageName(me), messageName(thee)))
}
// REVISAR: función MATpseudoInverse
pub fn MixingMatrix_CrossCorrelationTableList_improveUnmixing(me: &mut MixingMatrix, thee: &CrossCorrelationTableList, maxNumberOfIterations: i64, tol: f64, method: i64) -> R<()> {
    let mut him = MixingMatrix_to_Diagonalizer(me)?;
    Diagonalizer_CrossCorrelationTableList_improveDiagonality(&mut him, thee, maxNumberOfIterations, tol, method)?;
    MATpseudoInverse(&mut me.data, &him.data, 0.0)?;
    Ok(())
}
pub fn NUMcrossCorrelate_rows(x: &MAT, icol1: i64, icol2: i64, mut lag: i64, inout_cc: &mut MAT, inout_centroid: &mut [f64], scale: f64) -> R<()> {
    lag = lag.abs();
    let nsamples = icol2 - icol1 + 1 + lag;
    if !(nsamples > 0) { return throw("Not enough samples to perform cross-correlations."); }
    for i in 1..=x.nrow as i64 {
        inout_centroid[u(i)] = NUMmean(part(&x.row(i as usize), icol1, icol2 + lag));
    }
    for irow in 1..=x.nrow as i64 {
        for icol in irow..=x.nrow as i64 {
            let mut ccor = Largo::from(0.0);
            for k in icol1..=icol2 {
                ccor += Largo::from((x[p(irow, k)] - inout_centroid[u(irow)]) * (x[p(icol, k + lag)] - inout_centroid[u(icol)]));
            }
            inout_cc[p(irow, icol)] = (ccor * Largo::from(scale)).f64();
            inout_cc[p(icol, irow)] = inout_cc[p(irow, icol)];
        }
    }
    Ok(())
}
pub fn Sound_to_CrossCorrelationTable(me: &Sound, mut startTime: f64, mut endTime: f64, lagStep: f64) -> R<CrossCorrelationTable> {
    (|| -> R<CrossCorrelationTable> {
        if endTime <= startTime {
            startTime = me.xmin;
            endTime = me.xmax;
        }
        let lag = Melder_iround(lagStep / me.dx)?;
        let mut i1 = Sampled_xToNearestIndex(me, startTime)?;
        Melder_clipLeft(1, &mut i1);
        let mut i2 = Sampled_xToNearestIndex(me, endTime)?;
        Melder_clipRight(&mut i2, me.nx);
        i2 -= lag;
        let nsamples = i2 - i1 + 1;
        if !(nsamples > me.ny) { return throw("Not enough samples, choose a longer interval."); }
        let mut thee = CrossCorrelationTable_create(me.ny)?;
        { let t: &mut SSCP = &mut thee; let mut c = std::mem::take(&mut t.centroid); NUMcrossCorrelate_rows(&me.z, i1, i2, lag, &mut t.data, &mut c, me.dx)?; t.centroid = c; }
        thee.numberOfObservations = nsamples as f64;
        Ok(thee)
    })().context(|| format!("{}: CrossCorrelationTable not created.", messageName(me)))
}
pub fn Sounds_to_CrossCorrelationTable_combined(me: &Sound, thee: &Sound, mut relativeStartTime: f64, mut relativeEndTime: f64, lagStep: f64) -> R<CrossCorrelationTable> {
    (|| -> R<CrossCorrelationTable> {
        if !(me.dx == thee.dx) { return throw("Sampling frequencies should be equal."); }
        if relativeEndTime <= relativeStartTime {
            relativeStartTime = me.xmin;
            relativeEndTime = me.xmax;
        }
        let lag = Melder_iround(lagStep / me.dx)?;
        let nchannels = me.ny + thee.ny;
        let mut i1 = Sampled_xToNearestIndex(me, relativeStartTime)?;
        Melder_clipLeft(1, &mut i1);
        let mut i2 = Sampled_xToNearestIndex(me, relativeEndTime)?;
        Melder_clipRight(&mut i2, me.nx);
        i2 -= lag;
        let nsamples = i2 - i1 + 1;
        if !(nsamples > nchannels) { return throw("Not enough samples"); }
        let mut him = CrossCorrelationTable_create(nchannels)?;
        let mut centroid1 = vec![0.0; (me.ny) as usize];
        let mut x1x1 = MAT::zero((me.ny) as usize, (me.ny) as usize);
        NUMcrossCorrelate_rows(&me.z, i1, i2, lag, &mut x1x1, &mut centroid1, me.dx)?;
        asigna(part_mut(&mut him.centroid, 1, me.ny), &centroid1);
        for irow in 1..=me.ny {
            asigna(part_mut(him.data.row_mut(irow as usize), 1, me.ny), x1x1.row(irow as usize));
        }
        let mut centroid2 = vec![0.0; (thee.ny) as usize];
        let mut x2x2 = MAT::zero((thee.ny) as usize, (thee.ny) as usize);
        NUMcrossCorrelate_rows(&thee.z, i1, i2, lag, &mut x2x2, &mut centroid2, me.dx)?;
        asigna(part_mut(&mut him.centroid, me.ny + 1, nchannels), &centroid2);
        for irow in 1..=thee.ny {
            asigna(part_mut(him.data.row_mut((me.ny + irow) as usize), me.ny + 1, nchannels), x2x2.row(irow as usize));
        }
        for irow in 1..=me.ny {
            for icol in 1..=thee.ny {
                let mut ccor = Largo::from(0.0);
                for k in i1..=i2 {
                    ccor += Largo::from((me.z[p(irow, k)] - centroid1[u(irow)]) * (thee.z[p(icol, k + lag)] - centroid2[u(icol)]));
                }
                him.data[p(me.ny + icol, irow)] = (ccor * Largo::from(me.dx)).f64();
                him.data[p(irow, me.ny + icol)] = him.data[p(me.ny + icol, irow)];
            }
        }
        him.numberOfObservations = nsamples as f64;
        Ok(him)
    })().context(|| format!("{}: CrossCorrelationTable not created.", messageName(me)))
}
// REVISAR: campo o:CrossCorrelationTable.structCrossCorrelationTable; instrucción: esperaba ; y hay: ( Covariance ) ; thy structCrossCorrelationTable :: v1_copy ( him . get ( )
pub fn Sound_to_Covariance_channels(me: &Sound, startTime: f64, endTime: f64) -> R<Covariance> {
    (|| -> R<Covariance> {
        let lagStep = 0.0;
        let thee = Sound_to_CrossCorrelationTable(me, startTime, endTime, lagStep)?;
        let mut him = Covariance::default();
        *(&mut *him as &mut SSCP) = (*(&*thee as &SSCP)).clone();
        Ok(him)
    })().context(|| format!("{}: no Covariance created.", messageName(me)))
}
// REVISAR: función CrossCorrelationTableList_create
pub fn Sound_to_CrossCorrelationTableList(me: &Sound, mut startTime: f64, mut endTime: f64, numberOfCrossCorrelations: i64, mut lagStep: f64) -> R<CrossCorrelationTableList> {
    (|| -> R<CrossCorrelationTableList> {
        Melder_clipLeft(me.dx, &mut lagStep);
        if endTime <= startTime {
            startTime = me.xmin;
            endTime = me.xmax;
        }
        if !(fma(numberOfCrossCorrelations as f64, lagStep, startTime) <= endTime) { return throw("Lag time is too large."); }
        let mut thee = CrossCorrelationTableList::default();
        for i in 1..=numberOfCrossCorrelations {
            let lag = (i - 1) as f64 * lagStep;
            let ct = Sound_to_CrossCorrelationTable(me, startTime, endTime, lag)?;
            thee.items.push(Box::new(ct));
        }
        Ok(thee)
    })().context(|| format!("{}: no CrossCorrelationTableList created.", messageName(me)))
}
pub fn Sound_to_Sound_BSS(me: &Sound, startTime: f64, endTime: f64, numberOfCrossCorrelations: i64, lagStep: f64, maxNumberOfIterations: i64, tol: f64, method: i64) -> R<Sound> {
    (|| -> R<Sound> {
        let him = Sound_to_MixingMatrix(me, startTime, endTime, numberOfCrossCorrelations, lagStep, maxNumberOfIterations, tol, method)?;
        let thee = Sound_MixingMatrix_unmix(me, &him)?;
        Ok(thee)
    })().context(|| format!("{}: not separated.", messageName(me)))
}
pub fn Diagonalizer_create(dimension: i64) -> R<Diagonalizer> {
    (|| -> R<Diagonalizer> {
        let mut me = Diagonalizer::default();
        TableOfReal_init(&mut me, dimension, dimension)?;
        for i in 1..=dimension {
            me.data[p(i, i)] = 1.0;
        }
        Ok(me)
    })().context(|| "Diagonalizer not created.".into())
}
// REVISAR: función MATpseudoInverse
pub fn MixingMatrix_to_Diagonalizer(me: &MixingMatrix) -> R<Diagonalizer> {
    (|| -> R<Diagonalizer> {
        if !(me.numberOfRows == me.numberOfColumns) { return throw("The number of channels and the number of components should be equal."); }
        let mut thee = Diagonalizer_create(me.numberOfRows)?;
        MATpseudoInverse(&mut thee.data, &me.data, 0.0)?;
        Ok(thee)
    })().context(|| format!("{}: no Diagonalizer created.", messageName(me)))
}
// REVISAR: función MATpseudoInverse
pub fn Diagonalizer_to_MixingMatrix(me: &Diagonalizer) -> R<MixingMatrix> {
    (|| -> R<MixingMatrix> {
        let mut thee = alg::MixingMatrix_create(me.numberOfRows, me.numberOfColumns)?;
        alg::MixingMatrix_setRandomGauss(&mut thee, 0.0, 1.0);
        MATpseudoInverse(&mut thee.data, &me.data, 0.0)?;
        Ok(thee)
    })().context(|| format!("{}: no MixingMatrix created.", messageName(me)))
}
pub fn MixingMatrix_Sound_improveUnmixing(me: &mut MixingMatrix, thee: &Sound, startTime: f64, endTime: f64, numberOfCrossCorrelations: i64, lagStep: f64, maxNumberOfIterations: i64, tol: f64, method: i64) -> R<()> {
    let ccs = Sound_to_CrossCorrelationTableList(thee, startTime, endTime, numberOfCrossCorrelations, lagStep)?;
    MixingMatrix_CrossCorrelationTableList_improveUnmixing(me, &ccs, maxNumberOfIterations, tol, method)?;
    Ok(())
}
pub fn Sound_to_MixingMatrix(me: &Sound, startTime: f64, endTime: f64, numberOfCrossCorrelations: i64, lagStep: f64, maxNumberOfIterations: i64, tol: f64, method: i64) -> R<MixingMatrix> {
    (|| -> R<MixingMatrix> {
        let ccs = Sound_to_CrossCorrelationTableList(me, startTime, endTime, numberOfCrossCorrelations, lagStep)?;
        let mut thee = alg::MixingMatrix_create(me.ny, me.ny)?;
        alg::MixingMatrix_setRandomGauss(&mut thee, 0.0, 1.0);
        MixingMatrix_CrossCorrelationTableList_improveUnmixing(&mut thee, &ccs, maxNumberOfIterations, tol, method)?;
        Ok(thee)
    })().context(|| format!("{}: no MixingMatrix created.", messageName(me)))
}
pub fn TableOfReal_to_MixingMatrix(me: &TableOfReal) -> R<MixingMatrix> {
    (|| -> R<MixingMatrix> {
        if !(me.numberOfColumns == me.numberOfRows) { return throw("Number of rows and columns should be equal."); }
        let mut thee = MixingMatrix::default();
        *(&mut *thee as &mut TableOfReal) = me.clone();
        Ok(thee)
    })().context(|| format!("{}: not converted to MixingMatrix.", messageName(me)))
}
pub fn CrossCorrelationTable_create(dimension: i64) -> R<CrossCorrelationTable> {
    (|| -> R<CrossCorrelationTable> {
        let mut me = CrossCorrelationTable::default();
        alg::SSCP_init(&mut me, dimension, false);
        Ok(me)
    })().context(|| "CrossCorrelationTable not created.".into())
}
// REVISAR: función Interpreter_numericExpression
pub fn CrossCorrelationTable_createSimple(covars_string: &str, centroid_string: &str, numberOfSamples: i64) -> R<CrossCorrelationTable> {
    (|| -> R<CrossCorrelationTable> {
        let covars = splitByWhitespace_STRVEC(covars_string);
        let centroid = splitByWhitespace_STRVEC(centroid_string);
        let dimension = centroid.len() as i64;
        let ncovars = covars.len() as i64;
        let ncovars_wanted = dimension * (dimension + 1) / 2;
        if !(ncovars == ncovars_wanted) { return throw("The number of matrix elements and the number of centroid elements should agree. There should be \"d(d+1)/2\" matrix values and \"d\" centroid values."); }
        let mut me = CrossCorrelationTable_create(dimension)?;
        let mut irow = 1;
        for inum in 1..=ncovars {
            let nmissing = (irow - 1) * irow / 2;
            let inumc = inum + nmissing;
            irow = (inumc - 1) / dimension + 1;
            let icol = (inumc - 1) % dimension + 1;
            let mut number = 0.0;
            number = numero(&covars[u(inum)]);
            me.data[p(icol, irow)] = number;
            me.data[p(irow, icol)] = me.data[p(icol, irow)];
            if icol == dimension {
                irow += 1;
            }
        }
        for inum in 1..=dimension {
            let mut number = 0.0;
            number = numero(&centroid[u(inum)]);
            me.centroid[u(inum)] = number;
        }
        me.numberOfObservations = numberOfSamples as f64;
        Ok(me)
    })().context(|| "CrossCorrelationTable not created.".into())
}
pub fn CrossCorrelationTable_getDiagonalityMeasure(me: &CrossCorrelationTable) -> f64 {
    diagonalityMeasure(&me.data)
}
// REVISAR: campo o:OrderedOf.at; campo o:OrderedOf.size; función CrossCorrelationTableList_create
pub fn CrossCorrelationTables_to_CrossCorrelationTableList(me: &[&CrossCorrelationTable]) -> R<CrossCorrelationTableList> {
    (|| -> R<CrossCorrelationTableList> {
        let mut thee = CrossCorrelationTableList::default();
        let mut numberOfRows = 0;
        let mut numberOfColumns = 0;
        for itable in 1..=me.len() as i64 {
            let item = me[u(itable)];
            if itable == 1 {
                numberOfRows = item.numberOfRows;
                numberOfColumns = item.numberOfColumns;
            }
            if !(item.numberOfRows == numberOfRows && item.numberOfColumns == numberOfColumns) { return throw(format!("Dimensions of table {} differs from the rest.", itable)); }
            let myc = copia(item);
            thee.items.push(Box::new(myc));
        }
        Ok(thee)
    })().context(|| "No CrossCorrelationTableList created from CrossCorrelationTable(s)".into())
}
// REVISAR: índice en f64
pub fn CrossCorrelationTableList_getDiagonalityMeasure(me: &CrossCorrelationTableList, w: Option<&[f64]>, mut start: i64, mut end: i64) -> f64 {
    if start >= end {
        start = 1;
        end = me.items.len() as i64;
    }
    Melder_clipLeft(1, &mut start);
    Melder_clipRight(&mut end, me.items.len() as i64);
    let ntables = end - start + 1;
    let mut dmsq = 0.0;
    for itable in start..=end {
        let thee = cruz(me, itable);
        let dmksq = diagonalityMeasure(&thee.data);
        dmsq += (if let Some(w) = w { dmksq * w[u(itable)] } else { dmksq / ntables as f64 });
    }
    dmsq
}
pub fn CrossCorrelationTableList_Diagonalizer_getDiagonalityMeasure(me: &CrossCorrelationTableList, thee: &Diagonalizer, w: Option<&[f64]>, start: i64, end: i64) -> R<f64> {
    let him = CrossCorrelationTableList_Diagonalizer_diagonalize(me, thee)?;
    let dm = CrossCorrelationTableList_getDiagonalityMeasure(&him, w, start, end);
    Ok(dm)
}
pub fn CrossCorrelationTable_Diagonalizer_diagonalize(me: &SSCP, thee: &Diagonalizer) -> R<CrossCorrelationTable> {
    (|| -> R<CrossCorrelationTable> {
        if !(me.numberOfRows == thee.numberOfRows) { return throw("The CrossCorrelationTable and the Diagonalizer matrix dimensions should be equal."); }
        let mut him = CrossCorrelationTable_create(me.numberOfColumns)?;
        MATmul_VCVt_preallocated(&mut him.data, &thee.data, &me.data, true);
        Ok(him)
    })().context(|| "CrossCorrelationTable not diagonalized.".into())
}
// REVISAR: función CrossCorrelationTableList_create
pub fn CrossCorrelationTableList_Diagonalizer_diagonalize(me: &CrossCorrelationTableList, thee: &Diagonalizer) -> R<CrossCorrelationTableList> {
    (|| -> R<CrossCorrelationTableList> {
        let mut him = CrossCorrelationTableList::default();
        for itable in 1..=me.items.len() as i64 {
            let item = cruz(me, itable);
            let ct = CrossCorrelationTable_Diagonalizer_diagonalize(item, thee)?;
            him.items.push(Box::new(ct));
        }
        Ok(him)
    })().context(|| "CrossCorrelationTableList not diagonalized.".into())
}
pub fn CrossCorrelationTableList_to_Diagonalizer(me: &CrossCorrelationTableList, maxNumberOfIterations: i64, tol: f64, method: i64) -> R<Diagonalizer> {
    (|| -> R<Diagonalizer> {
        let him = cruz(me, 1);
        let mut thee = Diagonalizer_create(him.numberOfColumns)?;
        Diagonalizer_CrossCorrelationTableList_improveDiagonality(&mut thee, me, maxNumberOfIterations, tol, method)?;
        Ok(thee)
    })().context(|| "Diagonalizer not created from CrossCorrelationTableList.".into())
}
pub fn Diagonalizer_CrossCorrelationTableList_improveDiagonality(me: &mut Diagonalizer, thee: &CrossCorrelationTableList, maxNumberOfIterations: i64, tol: f64, method: i64) -> R<()> {
    if method == 1 {
        let mut cweights = vec![0.0; (thee.items.len() as i64) as usize];
        llena(&mut cweights, 1.0 / (thee.items.len() as i64) as f64);
        Diagonalizer_CrossCorrelationTable_qdiag(me, thee, &cweights, maxNumberOfIterations, tol)?;
    } else {
        Diagonalizer_CrossCorrelationTableList_ffdiag(me, thee, maxNumberOfIterations, tol)?;
    }
    Ok(())
}
pub fn Sound_whitenChannels(me: &Sound, varianceFraction: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let cov = Sound_to_Covariance_channels(me, 0.0, 0.0)?;
        let thee = Sound_Covariance_whitenChannels(me, &cov, varianceFraction)?;
        Ok(thee)
    })().context(|| format!("{}: not whitened.", messageName(me)))
}
pub fn Sound_Covariance_whitenChannels(me: &Sound, thee: &Covariance, varianceFraction: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let pca = alg::SSCP_to_PCA(thee)?;
        let numberOfComponents = alg::Eigen_getDimensionOfFraction(&pca, varianceFraction);
        let him = Sound_PCA_whitenChannels(me, &pca, numberOfComponents)?;
        Ok(him)
    })().context(|| format!("{}: not whitened from {}", messageName(me), messageName(thee)))
}
// REVISAR: función CrossCorrelationTableList_create
pub fn CrossCorrelationTableList_createTestSet(dimension: i64, n: i64, firstPositiveDefinite: i64, sigma: f64) -> R<CrossCorrelationTableList> {
    (|| -> R<CrossCorrelationTableList> {
        let mut d = randomGauss_MAT(dimension as usize, dimension as usize, 0.0, 1.0);
        let mut v = MAT::zero((dimension) as usize, (dimension) as usize);
        let svd = svd::SVD_createFromGeneralMatrix(&d)?;
        let mut me = CrossCorrelationTableList::default();
        llena(&mut d.cells, 0.0);
        for k in 1..=n {
            let mut ct = CrossCorrelationTable_create(dimension)?;
            let low = (if k == 1 && firstPositiveDefinite != 0 { 0.1 } else { -1.0 });
            for i in 1..=dimension {
                d[p(i, i)] = NUMrandomUniform(low, 1.0);
            }
            for i in 1..=dimension {
                for j in 1..=dimension {
                    v[p(i, j)] = NUMrandomGauss(svd.v[p(i, j)], sigma);
                }
            }
            MATmul_VCVt_preallocated(&mut ct.data, &v, &d, true);
            me.items.push(Box::new(ct));
        }
        Ok(me)
    })().context(|| "CrossCorrelationTableList test set not created.".into())
}

/// En Praat las vueltas no hacen nada y no la llama nadie: solo queda la comprobación.
pub fn Sound_MixingMatrix_improveUnmixing_fica(me: &Sound, thee: &MixingMatrix, _maxNumberOfIterations: i64) -> R<()> {
    praat_algoritmos::comun::require(me.ny == thee.numberOfColumns, || "Dimensions should agree.".into()).context(|| format!("{} & {} .", messageName(me), messageName(thee)))
}
