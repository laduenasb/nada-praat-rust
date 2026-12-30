// SPDX-License-Identifier: GPL-3.0-or-later
//! stat/Regression.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Regression_init(me: &Regression) {

}
pub fn Regression_addParameter(me: &mut Regression, label: &str, minimum: f64, maximum: f64, value: f64) -> R<()> {
    (|| -> R<()> {
        let mut thee = RegressionParameter::default();
        thee.label = Some(label.to_string());
        thee.minimum = minimum;
        thee.maximum = maximum;
        thee.value = value;
        me.parameters.at.push(thee);
        Ok(())
    })().context(|| format!("{}: parameter not added.", messageName(me)))
}
pub fn Regression_getFactorIndexFromFactorName_e(me: &Regression, factorName: &str) -> R<i64> {
    for iparm in 1..=me.parameters.at.len() as i64 {
        let parm = &me.parameters.at[u(iparm)];
        if factorName == s(&parm.label) {
            return Ok(iparm);
        }
    }
    throw(format!("{} has no parameter named \"{}\".", messageName(me), factorName))
}
pub fn LinearRegression_create() -> R<LinearRegression> {
    (|| -> R<LinearRegression> {
        let me = LinearRegression::default();
        Regression_init(&me);
        Ok(me)
    })().context(|| "LinearRegression not created.".into())
}
pub fn Table_to_LinearRegression(me: &mut Table) -> R<LinearRegression> {
    (|| -> R<LinearRegression> {
        let numberOfIndependentVariables = me.numberOfColumns - 1;
        let numberOfParameters = me.numberOfColumns;
        if numberOfParameters < 1 {
            return throw("Not enough columns (has to be more than 1).");
        }
        let numberOfCells = me.rows.at.len() as i64;
        if numberOfCells == 0 {
            return throw("Not enough rows (0).");
        }
        if numberOfCells < numberOfParameters {
            Melder_warning("Solution is not unique (more parameters than cases).");
        }
        let mut u_ = MAT::zero((numberOfCells) as usize, (numberOfParameters) as usize);
        let mut b = vec![0.0; (numberOfCells) as usize];
        let mut thee = LinearRegression_create()?;
        for ivar in 1..=numberOfIndependentVariables {
            let minimum = Table_getMinimum(me, ivar)?;
            let maximum = Table_getMaximum(me, ivar)?;
            Regression_addParameter(&mut thee, s(&me.columnHeaders[u(ivar)].label), minimum, maximum, 0.0)?;
        }
        for icell in 1..=numberOfCells {
            for ivar in 1..numberOfParameters {
                u_[p(icell, ivar)] = Table_getNumericValue_a(me, icell, ivar);
            }
            u_[p(icell, numberOfParameters)] = 1.0;
            b[u(icell)] = Table_getNumericValue_a(me, icell, me.numberOfColumns);
        }
        let x = solve_VEC(&u_, &b, NUMeps * numberOfCells as f64)?;
        thee.intercept = x[u(numberOfParameters)];
        for ivar in 1..=numberOfIndependentVariables {
            let parm = &mut thee.parameters.at[u(ivar)];
            parm.value = x[u(ivar)];
        }
        Ok(thee)
    })().context(|| format!("{}: linear regression not performed.", messageName(me)))
}

