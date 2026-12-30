// SPDX-License-Identifier: GPL-3.0-or-later
//! stat/LogisticRegression.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn LogisticRegression_create(dependent1: &str, dependent2: &str) -> R<LogisticRegression> {
    (|| -> R<LogisticRegression> {
        let mut me = LogisticRegression::default();
        Regression_init(&me);
        me.dependent1 = Some(dependent1.to_string());
        me.dependent2 = Some(dependent2.to_string());
        Ok(me)
    })().context(|| "LogisticRegression not created.".into())
}
pub fn _Table_to_LogisticRegression(me: &mut Table, factors: &[i64], dependent1: i64, dependent2: i64) -> R<LogisticRegression> {
    let numberOfFactors = factors.len() as i64;
    let numberOfParameters = numberOfFactors + 1;
    let numberOfCells = me.rows.at.len() as i64;
    let mut numberOfY0 = 0;
    let mut numberOfY1 = 0;
    let mut numberOfData = 0;
    let mut logLikelihood = 1e307;
    let mut previousLogLikelihood = 1e308;
    if numberOfParameters < 1 {
        return throw("Not enough columns (should be more than 1).");
    }
    let mut x = MAT::zero((numberOfCells) as usize, (1 + numberOfFactors) as usize);
    let mut y0 = vec![0.0; (numberOfCells) as usize];
    let mut y1 = vec![0.0; (numberOfCells) as usize];
    let mut meanX = vec![0.0; (numberOfFactors) as usize];
    let mut stdevX = vec![0.0; (numberOfFactors) as usize];
    let mut smallMatrix = MAT::zero((1 + numberOfFactors) as usize, (1 + numberOfParameters) as usize);
    let mut thee = LogisticRegression_create(s(&me.columnHeaders[u(dependent1)].label), s(&me.columnHeaders[u(dependent2)].label))?;
    for ivar in 1..=numberOfFactors {
        let minimum = Table_getMinimum(me, factors[u(ivar)])?;
        let maximum = Table_getMaximum(me, factors[u(ivar)])?;
        Regression_addParameter(&mut thee, s(&me.columnHeaders[u(factors[u(ivar)])].label), minimum, maximum, 0.0)?;
    }
    for icell in 1..=numberOfCells {
        y0[u(icell)] = Table_getNumericValue_a(me, icell, dependent1);
        y1[u(icell)] = Table_getNumericValue_a(me, icell, dependent2);
        numberOfY0 += y0[u(icell)] as i64;
        numberOfY1 += y1[u(icell)] as i64;
        numberOfData += (y0[u(icell)] + y1[u(icell)]) as i64;
        x[p(icell, 1 + 0)] = 1.0;
        for ivar in 1..=numberOfFactors {
            x[p(icell, 1 + ivar)] = Table_getNumericValue_a(me, icell, factors[u(ivar)]);
            meanX[u(ivar)] = fma(x[p(icell, 1 + ivar)], (y0[u(icell)] + y1[u(icell)]), meanX[u(ivar)]);
        }
    }
    if numberOfY0 == 0 && numberOfY1 == 0 {
        return throw("No data in either class. Cannot determine result.");
    }
    if numberOfY0 == 0 {
        return throw(format!("No data in class {}. Cannot determine result.", s(&me.columnHeaders[u(dependent1)].label)));
    }
    if numberOfY1 == 0 {
        return throw(format!("No data in class {}. Cannot determine result.", s(&me.columnHeaders[u(dependent2)].label)));
    }
    for ivar in 1..=numberOfFactors {
        meanX[u(ivar)] /= numberOfData as f64;
        for icell in 1..=numberOfCells {
            x[p(icell, 1 + ivar)] -= meanX[u(ivar)];
        }
    }
    for icell in 1..=numberOfCells {
        for ivar in 1..=numberOfFactors {
            stdevX[u(ivar)] = fma(x[p(icell, 1 + ivar)] * x[p(icell, 1 + ivar)], (y0[u(icell)] + y1[u(icell)]), stdevX[u(ivar)]);
        }
    }
    for ivar in 1..=numberOfFactors {
        stdevX[u(ivar)] = sqrt(stdevX[u(ivar)] / numberOfData as f64);
        for icell in 1..=numberOfCells {
            x[p(icell, 1 + ivar)] /= stdevX[u(ivar)];
        }
    }
    thee.intercept = log(numberOfY1 as f64 / numberOfY0 as f64);
    for ivar in 1..=numberOfFactors {
        let parm = &mut thee.parameters.at[u(ivar)];
        parm.value = 0.0;
    }
    let mut iteration = 1;

    while iteration <= 100 {
        previousLogLikelihood = logLikelihood;
        for ivar in 0..=numberOfFactors {
            for jvar in ivar..=numberOfParameters {
                smallMatrix[p(1 + ivar, 1 + jvar)] = 0.0;
            }
        }
        logLikelihood = 0.0;
        for icell in 1..=numberOfCells {
            let mut fittedLogit = thee.intercept;
            let mut fittedP = 0.0;
            let mut fittedQ = 0.0;
            let mut fittedLogP = 0.0;
            let mut fittedLogQ = 0.0;
            let mut fittedPQ = 0.0;
            let mut fittedVariance = 0.0;
            for ivar in 1..=numberOfFactors {
                let parm = &mut thee.parameters.at[u(ivar)];
                fittedLogit = fma(parm.value, x[p(icell, 1 + ivar)], fittedLogit);
            }
            if fittedLogit > 15.0 {
                fittedLogP = -exp(-fittedLogit);
                fittedLogQ = -fittedLogit;
                fittedPQ = exp(-fittedLogit);
                fittedP = exp(fittedLogP);
                fittedQ = 1.0 - fittedP;
            } else if fittedLogit < -15.0 {
                fittedLogP = fittedLogit;
                fittedLogQ = -exp(fittedLogit);
                fittedPQ = exp(fittedLogit);
                fittedP = exp(fittedLogP);
                fittedQ = 1.0 - fittedP;
            } else {
                fittedP = 1.0 / (1.0 + exp(-fittedLogit));
                fittedLogP = log(fittedP);
                fittedQ = 1.0 - fittedP;
                fittedLogQ = log(fittedQ);
                fittedPQ = fittedP * fittedQ;
            }
            logLikelihood = fma(-2.0, fma(y1[u(icell)], fittedLogP, y0[u(icell)] * fittedLogQ), logLikelihood);
            fittedVariance = fittedPQ * (y0[u(icell)] + y1[u(icell)]);
            for ivar in 0..=numberOfFactors {
                smallMatrix[p(1 + ivar, 1 + numberOfParameters)] = fma(x[p(icell, 1 + ivar)], fma(y1[u(icell)], fittedQ, -(y0[u(icell)] * fittedP)), smallMatrix[p(1 + ivar, 1 + numberOfParameters)]);
                for jvar in ivar..=numberOfFactors {
                    smallMatrix[p(1 + ivar, 1 + jvar)] = fma(x[p(icell, 1 + ivar)] * x[p(icell, 1 + jvar)], fittedVariance, smallMatrix[p(1 + ivar, 1 + jvar)]);
                }
            }
        }
        if fabs(logLikelihood - previousLogLikelihood) < 1e-11 {
            break;
        }
        for ivar in 1..=numberOfFactors {
            for jvar in 0..ivar {
                smallMatrix[p(1 + ivar, 1 + jvar)] = smallMatrix[p(1 + jvar, 1 + ivar)];
            }
        }
        for ivar in 0..=numberOfFactors {
            let pivot = smallMatrix[p(1 + ivar, 1 + ivar)];
            smallMatrix[p(1 + ivar, 1 + ivar)] = 1.0;
            for jvar in 0..=numberOfParameters {
                smallMatrix[p(1 + ivar, 1 + jvar)] /= pivot;
            }
            for jvar in 0..=numberOfFactors {
                if jvar != ivar {
                    let temp = smallMatrix[p(1 + jvar, 1 + ivar)];
                    smallMatrix[p(1 + jvar, 1 + ivar)] = 0.0;
                    for kvar in 0..=numberOfParameters {
                        smallMatrix[p(1 + jvar, 1 + kvar)] = fma(-temp, smallMatrix[p(1 + ivar, 1 + kvar)], smallMatrix[p(1 + jvar, 1 + kvar)]);
                    }
                }
            }
        }
        thee.intercept += smallMatrix[p(1 + 0, 1 + numberOfParameters)];
        for ivar in 1..=numberOfFactors {
            let parm = &mut thee.parameters.at[u(ivar)];
            parm.value += smallMatrix[p(1 + ivar, 1 + numberOfParameters)];
        }
        iteration += 1;
    }
    if iteration > 100 {
        Melder_warning("Logistic regression has not converged in 100 iterations. The results are unreliable.");
    }
    for ivar in 1..=numberOfFactors {
        let parm = &mut thee.parameters.at[u(ivar)];
        parm.value /= stdevX[u(ivar)];
        thee.intercept = fma(-parm.value, meanX[u(ivar)], thee.intercept);
    }
    Ok(thee)
}
pub fn Table_to_LogisticRegression(me: &mut Table, factors_columnNames: &[String], dependent1_columnName: &str, dependent2_columnName: &str) -> R<LogisticRegression> {
    (|| -> R<LogisticRegression> {
        let factors_columnNumbers = Table_columnNamesToNumbers(me, factors_columnNames)?;
        let dependent1_columnNumber = Table_columnNameToNumber_e(me, dependent1_columnName)?;
        let dependent2_columnNumber = Table_columnNameToNumber_e(me, dependent2_columnName)?;
        let thee = _Table_to_LogisticRegression(me, &factors_columnNumbers, dependent1_columnNumber, dependent2_columnNumber)?;
        Ok(thee)
    })().context(|| format!("{}: logistic regression not performed.", messageName(me)))
}

