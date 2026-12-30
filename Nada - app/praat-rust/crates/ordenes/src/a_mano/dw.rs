// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/praat_David_init.cpp y LPC/praat_LPC_init.cpp (David Weenink): las órdenes que necesitan la clase de verdad del objeto, listas o el intérprete.
use super::*;
use praat_numeros::dcomplex;
use praat_objetos::{clases::*, thing::Data};
type Extremos = (f64, f64, f64, f64);
/// FunctionSeries con sus métodos virtuales.
fn serie(o: &dyn Data, x: Option<f64>, a: f64, b: f64) -> R<(f64, Extremos)> {
    let y = o.as_any();
    macro_rules! mira { ($($c:ident)*) => { $(if let Some(m) = y.downcast_ref::<$c>() { return Ok(if let Some(x) = x { (alg::FunctionSeries_evaluate(m, x), (0.0, 0.0, 0.0, 0.0)) } else { (0.0, alg::FunctionSeries_getExtrema(m, a, b)?) }) })* } }
    mira!(Polynomial LegendreSeries ChebyshevSeries MSpline ISpline);
    throw(format!("Pendiente de traducir: valores de {}", o.class_info().name))
}
fn covarianzas(c: &Ctx) -> Vec<Covariance> { c.todos::<Covariance>().iter().map(|o| ver::<Covariance>(&o.0).clone()).collect() }
pub fn apunta(t: &mut Tabla) {
    // EditDistanceTable.cpp, MixingMatrix.cpp, ICA.cpp y praat_BSS_init.cpp (David Weenink).
    t.insert("CREATE_ONE__EditCostsTable_createEmpty", |c| {
        let a = &c.a;
        let nr = a.i("numberOfTargetSymbols").max(0).saturating_add(2);
        let nc = a.i("numberOfSourceSymbols").max(0).saturating_add(2);
        let mut m = EditCostsTable::default();
        hay_sitio(nr.saturating_mul(nc)).and_then(|_| TableOfReal_init(&mut m, nr, nc))
            .context(|| "EditCostsTable not created.".into())?;
        c.nuevo(m, &a.s("name").to_string())
    });
    t.insert("CREATE_ONE__MixingMatrix_createSimple", |c| {
        let a = &c.a;
        let (nr, nc) = (a.i("numberOfOutputs"), a.i("numberOfInputs"));
        let mut m = MixingMatrix::default();
        (|| {
            let v: Vec<_> = a.s("mixingCoefficients_string").split_whitespace().collect();
            let n = nc.saturating_mul(nr);
            if v.len() as i64 != n { return throw(format!("The number of mixing coefficients ({}) should equal the number of cells ({n}) in the mixing matrix.", v.len())) }
            TableOfReal_init(&mut m, nr, nc)?;
            let i = Default::default();
            for (cell, x) in m.data.cells.iter_mut().zip(v) { *cell = c.p.Interpreter_numericExpression(&i, x)?; }
            Ok(())
        })().context(|| "MixingMatrix not created.".into())?;
        c.nuevo(m, &a.s("name").to_string())
    });
    t.insert("CREATE_ONE__CrossCorrelationTable_createSimple", |c| {
        let a = &c.a;
        let mut m = CrossCorrelationTable::default();
        (|| {
            let mut v = a.s("crosscorrelations_string").split_whitespace();
            let centroid = a.s("centroid_string").split_whitespace();
            let n = centroid.clone().count();
            if v.clone().count() != n * (n + 1) / 2 {
                return throw(r#"The number of matrix elements and the number of centroid elements should agree. There should be "d(d+1)/2" matrix values and "d" centroid values."#)
            }
            TableOfReal_init(&mut m, n as i64, n as i64).context(|| "CrossCorrelationTable not created.".into())?;
            let i = Default::default();
            for row in 1..=n {
                for col in row..=n {
                    let x = c.p.Interpreter_numericExpression(&i, v.next().unwrap())?;
                    m.data[(row, col)] = x;
                    m.data[(col, row)] = x;
                }
            }
            for x in centroid { m.centroid.push(c.p.Interpreter_numericExpression(&i, x)?); }
            m.numberOfObservations = a.i("numberOfSamples") as f64;
            Ok(())
        })().context(|| "CrossCorrelationTable not created.".into())?;
        c.nuevo(m, &a.s("name").to_string())
    });
    // Matrix_formula sobre el objeto de la lista.
    macro_rules! formulas { ($($n:literal $c:ident)*) => { $(t.insert($n, |c| formulas::cada::<$c>(c, formulas::matriz));)* } }
    formulas!("MODIFY_CPP_formula" CPP "MODIFY_EACH__PowerCepstrum_formula" PowerCepstrum "MODIFY__EACH_WEAK__PowerCepstrogram_formula" PowerCepstrogram "MODIFY_ActivationList_formula" ActivationList "MODIFY_PatternList_formula" PatternList);
    t.insert("MODIFY_ExcitationList_formula", |c| {
        formulas::cada::<ExcitationList>(c, |c, o, f| {
            let n = ver::<ExcitationList>(o).items.len();
            for j in 0..n {
                let x: Obj = std::rc::Rc::new(std::cell::RefCell::new(ver::<ExcitationList>(o).items[j].data_copy()));
                let r = formulas::matriz(c, &x, f);
                cambia::<ExcitationList>(o).items[j] = x.borrow().data_copy();
                r?;
            }
            Ok(())
        })
    });
    macro_rules! series { ($($n:literal $k:tt $u:literal)*) => { $(t.insert($n, |c| { let (a, b) = (c.a.r("xmin"), c.a.r("xmax")); let o = c.uno::<FunctionSeries>().0; let r = serie(&**o.borrow(), None, a, b)?.1 .$k; c.real(r, $u); Ok(()) });)* } }
    series!("QUERY_ONE_FOR_REAL__FunctionSeries_getMaximum" 3 " (maximum)" "QUERY_ONE_FOR_REAL__FunctionSeries_getMinimum" 1 " (minimum)" "QUERY_ONE_FOR_REAL__FunctionSeries_getXOfMaximum" 2 " (x of maximum)" "QUERY_ONE_FOR_REAL__FunctionSeries_getXOfMinimum" 0 " (x of minimum)");
    t.insert("QUERY_ONE_FOR_REAL__FunctionSeries_getValue", |c| { let x = c.a.r("x"); let o = c.uno::<FunctionSeries>().0; let r = serie(&**o.borrow(), Some(x), 0.0, 0.0)?.0; c.real(r, ""); Ok(()) });
    t.insert("INFO_ONE__Polynomial_evaluate_z", |c| {
        let z = dcomplex(c.a.r("x"), c.a.r("y")); let o = c.uno::<Polynomial>().0; let r = alg::Polynomial_evaluate_z(&ver::<Polynomial>(&o), z);
        c.informa(&(praat_melder::ftoa::dcomplex((r.re, r.im)) + "\n")); Ok(())
    });
    t.insert("COMPLEX_Roots_getRoot", |c| { let n = c.a.i("rootNumber"); let o = c.uno::<Roots>().0; let r = alg::Roots_getRoot(&ver::<Roots>(&o), n)?; c.informa(&praat_melder::ftoa::dcomplex((r.re, r.im))); Ok(()) });
    t.insert("QUERY_ONE_FOR_INTEGER__FunctionSeries_getDegree", |c| { let o = c.uno::<FunctionSeries>().0; let n = o.borrow().as_any().downcast_ref::<ISpline>().map(|x| x.degree).or_else(|| o.borrow().as_any().downcast_ref::<MSpline>().map(|x| x.degree)).unwrap_or_else(|| ver::<FunctionSeries>(&o).numberOfCoefficients - 1); c.entero(n, ""); Ok(()) });
    // Data_copy conserva la clase de verdad.
    t.insert("CONVERT_EACH_TO_ONE__Spline_scaleX", |c| {
        let (a, b) = (c.a.r("xmin"), c.a.r("xmax")); if !(a < b) { return throw("\"Xmin\" should be smaller than \"Xmax\".") }
        for (o, n) in c.todos::<Spline>() { let mut r = o.borrow().data_copy(); alg::Spline_scaleX(<Spline as crate::clases::Clase>::de_mut(&mut *r).unwrap(), a, b); c.nuevo_caja(r, &format!("{n}_scaleX"))? } Ok(())
    });
    t.insert("CONVERT_EACH_TO_ONE__AffineTransform_invert", |c| { for (o, n) in c.todos::<AffineTransform>() {
        let r: Box<dyn Data> = if let Some(x) = o.borrow().as_any().downcast_ref::<Procrustes>() { Box::new(alg::Procrustes_invert(x)) } else { Box::new(alg::AffineTransform_invert(&*ver::<AffineTransform>(&o))?) };
        c.nuevo_caja(r, &format!("{n}_inv"))?
    } Ok(()) });
    // Un índice fuera de la fila cae en la vecina, como en Praat, mientras siga dentro de la matriz.
    fn casilla(me: &DTW, x: f64, y: f64) -> R<usize> { let (f, k) = (Matrix_yToNearestRow(me, y)?, Matrix_xToNearestColumn(me, x)?); let i = (f - 1) * me.nx + k - 1; if i >= 0 && (i as usize) < me.z.cells.len() { Ok(i as usize) } else { throw("DTW: esa casilla queda fuera de la memoria de la matriz (Praat lee ahí cualquier cosa).") } }
    t.insert("QUERY_ONE_FOR_REAL__DTW_getDistanceValue", |c| { let (x, y) = (c.a.r("xTime"), c.a.r("yTime")); let o = c.uno::<DTW>().0; let r = { let me = ver::<DTW>(&o); if x >= me.xmin && x <= me.xmax && y >= me.ymin && y <= me.ymax { me.z.cells[casilla(&me, x, y)?] } else { undefined } }; c.real(r, &format!(" (distance at ({}, {}))", d(x), d(y))); Ok(()) });
    t.insert("MODIFY_DTW_setDistanceValue", |c| {
        let (x, y, v) = (c.a.r("xTime"), c.a.r("yTime"), c.a.r("newDistance"));
        if v < 0.0 { return throw("Distances cannot be negative.") }
        c.modifica_cada::<DTW>(|_, o| {
            let mut me = cambia::<DTW>(o);
            if x < me.xmin || x > me.xmax { return throw("Time at x outside domain.") }
            if y < me.ymin || y > me.ymax { return throw("Time at y outside domain.") }
            let i = casilla(&me, x, y)?;
            me.z.cells[i] = v;
            Ok(())
        })
    });
    // Categories
    crate::modifica!(t, "MODIFY_Categories_appendCategory", Categories, |me, a| {
        alg::OrderedOfString_append(&mut me.items, a.s("category"));
    });
    t.insert("QUERY_ONE_FOR_INTEGER__Categories_getNumberOfCategories", |c| { let o = c.uno::<Categories>().0; let n = ver::<Categories>(&o).items.len(); c.entero(n as i64, " categories"); Ok(()) });
    t.insert("QUERY_TWO_FOR_REAL__Categories_getNumberOfDifferences", |c| { let (a, b) = c.dos::<Categories>(); let r = alg::OrderedOfString_getNumberOfDifferences(&ver::<Categories>(&a.0).items, &ver::<Categories>(&b.0).items)?; c.real(r as f64, " differences"); Ok(()) });
    t.insert("QUERY_TWO_FOR_REAL__Categories_getFractionDifferent", |c| { let (a, b) = c.dos::<Categories>(); let r = alg::OrderedOfString_getFractionDifferent(&ver::<Categories>(&a.0).items, &ver::<Categories>(&b.0).items)?; c.real(r, " (fraction different)"); Ok(()) });
    t.insert("CONVERT_TWO_TO_ONE__Categories_join", |c| { let (a, b) = c.dos::<Categories>(); let mut r = Categories::default(); r.items = alg::OrderedOfString_joinItems(&ver::<Categories>(&a.0).items, &ver::<Categories>(&b.0).items)?; c.nuevo(r, &format!("{}_{}", a.1, b.1)) });
    crate::modifica!(t, "MODIFY_EACH__Categories_permuteItems_inplace", Categories, |me, _a| {
        alg::Collection_permuteItems_inplace(&mut me.items)?;
    });
    // Índices y listas
    t.insert("QUERY_ONE_FOR_INTEGER__Index_getNumberOfClasses", |c| { let o = c.uno::<Index>().0; let n = ver::<Index>(&o).classes.as_ref().map_or(0, |k| k.items.len()); c.entero(n as i64, " (number of classes)"); Ok(()) });
    t.insert("CONVERT_EACH_TO_ONE__Index_extractPart", |c| { let (a, b) = (c.a.i("fromItem"), c.a.i("toItem")); for (o, n) in c.todos::<Index>() {
        let r: Box<dyn Data> = if let Some(x) = o.borrow().as_any().downcast_ref::<StringsIndex>() { Box::new(alg::Index_extractPart(x, |x| &mut x.base, a, b)?) } else { Box::new(alg::Index_extractPart(&*ver::<Index>(&o), |x| x, a, b)?) };
        c.nuevo_caja(r, &format!("{n}_part"))?
    } Ok(()) });
    t.insert("CONVERT_TWO_TO_ONE__ExcitationList_append", |c| { let (a, b) = c.dos::<ExcitationList>(); let mut r = ver::<ExcitationList>(&a.0).clone(); for x in &ver::<ExcitationList>(&b.0).items { r.items.push(x.data_copy()) } c.nuevo(r, "appended") });
    t.insert("INFO_NONE__Covariances_reportEquality", |c| {
        let v = covarianzas(c); let l: Vec<&Covariance> = v.iter().collect(); let mut s = String::from("Difference between covariance matrices:\n");
        for (k, n) in [(1, "bartlett"), (2, "wald")] { let (p, x, g) = alg::Covariances_equality(&l, k)?; s += &format!("Significance of difference ({n}) = {}\nChi-squared ({n}) = {}\nDegrees of freedom ({n}) = {}\n", d(p), d(x), d(g)) }
        c.informa(&s); Ok(())
    });
    t.insert("CREATE_ONE__Covariances_to_CovarianceList", |c| { let mut l = CovarianceList::default(); for x in covarianzas(c) { l.items.push(Box::new(x)) } let n = l.items.len(); c.nuevo(l, &format!("List_of_{n}")) });
    // Órdenes con ventana Info.
    macro_rules! w { ($($x:tt)*) => { MelderInfo_writeLine(&format!($($x)*)) } }
    macro_rules! informe { ($n:literal $c:ident |$ctx:ident, $me:ident| $b:block) => { t.insert($n, |$ctx| { let o_ = $ctx.uno::<$c>().0; let $me = &mut *cambia::<$c>(&o_); MelderInfo_open(); $b $ctx.informa(&info_escrita()); Ok(()) }); } }
    informe!("INFO_ONE__DataModeler_reportChiSquared" DataModeler |c, me| {
        w!("Chi squared test:");
        w!("{}", match me.weighData { kDataModelerWeights::EQUAL_WEIGHTS => "Standard deviation is estimated from the data.", kDataModelerWeights::ONE_OVER_SIGMA => "Sigmas are used as estimate for local standard deviations.", kDataModelerWeights::RELATIVE_ => "1/Q's are used as estimate for local standard deviations.", _ => "Sqrt sigmas are used as estimate for local standard deviations." });
        let (x, p, g) = alg::DataModeler_getChiSquaredQ(me)?; w!("Chi squared = {}", d(x)); w!("Probability = {}", d(p)); w!("Number of degrees of freedom = {}", d(g));
    });
    informe!("INFO_ONE__FormantModeler_reportChiSquared" FormantModeler |c, me| {
        let n = me.trackmodelers.at.len() as i64; w!("Chi squared tests for individual models of each of {n} formant track:");
        w!("{}", match me.weighFormants { kFormantModelerWeights::EQUAL_WEIGHTS => "Standard deviation is estimated from the data.", kFormantModelerWeights::ONE_OVER_BANDWIDTH => "\tBandwidths are used as estimate for local standard deviations.", kFormantModelerWeights::Q_FACTOR => "\t1/Q's are used as estimate for local standard deviations.", _ => "\tSquare root of bandwidths are used as estimate for local standard deviations." });
        for i in 1..=n { let (x, p, g) = alg::FormantModeler_getChiSquaredQ(me, i, i)?; w!("Formant track {i}:"); w!("\tChi squared (F{i}) = {}", d(x)); w!("\tProbability (F{i}) = {}", d(p)); w!("\tNumber of degrees of freedom (F{i}) = {}", d(g)) }
        let (x, p, g) = alg::FormantModeler_getChiSquaredQ(me, 1, n)?; w!("Chi squared test for the complete model with {n} formants:"); w!("\tChi squared = {}", d(x)); w!("\tProbability = {}", d(p)); w!("\tNumber of degrees of freedom = {}", d(g));
    });
    informe!("INFO_ONE__Discriminant_reportEqualityOfCovarianceMatrices" Discriminant |c, me| {
        let l: Vec<Covariance> = me.groups.as_ref().unwrap().items.iter().map(|x| alg::SSCP_to_Covariance(<SSCP as crate::clases::Clase>::de(&**x).unwrap(), 1)).collect();
        let (p, x, g) = alg::Covariances_equality(&l.iter().collect::<Vec<_>>(), 2)?;
        w!("Wald test for equality of covariance matrices:"); w!("Chi squared: {}", d(x)); w!("Significance: {}", d(p)); w!("Degrees of freedom: {}", d(g)); w!("Number of matrices: {}", l.len());
    });
    t.insert("INFO_TWO__Covariances_reportMultivariateMeanDifference", |c| {
        let e = c.a.b("covariancesAreEqual"); let (a, b) = c.dos::<Covariance>(); let (x, y) = (ver::<Covariance>(&a.0).clone(), ver::<Covariance>(&b.0).clone()); MelderInfo_open();
        let r = alg::Covariances_getMultivariateCentroidDifference(&x, &y, e)?;
        w!("Under the assumption that the two covariances are{}equal:", if e { " " } else { " not " }); w!("Difference between multivariate means: {}", d(r.dif)); w!("Fisher's F: {}", d(r.fisher)); w!("Significance from zero: {}", d(r.prob));
        w!("Degrees of freedom 1: {}", d(r.ndof1)); w!("Degrees of freedom 2: {}", d(r.ndof2)); w!("Number of observations 1: {}", d(x.numberOfObservations)); w!("Number of observations 2: {}", d(y.numberOfObservations)); w!("Number of variables: {}", x.numberOfRows);
        c.informa(&info_escrita()); Ok(())
    });
    t.insert("INFO_TWO__TableOfReal_reportEqualityOfCovariances", |c| {
        let (n, k) = (c.a.i("numberOfPermutations"), c.a.b("useCorrelation")); let (a, b) = c.dos::<TableOfReal>();
        let p = alg::TableOfReal_testEqualityOfCovariances(&mut *cambia::<TableOfReal>(&a.0), &mut *cambia::<TableOfReal>(&b.0), n, k)?; c.informa(&format!("{} (probability from {n} permutations).\n", d(p))); Ok(())
    });
    informe!("INFO_ONE__TableOfReal_reportMultivariateNormality" TableOfReal |c, me| {
        let r = alg::TableOfReal_normalityTest_BHEP(me, c.a.r("smoothing"))?;
        w!("Baringhaus–Henze–Epps–Pulley normality test:"); w!("Significance of normality: {}", d(r.prob)); w!("BHEP statistic: {}", d(r.tnb)); w!("Lognormal mean: {}", d(r.lnmu)); w!("Lognormal variance: {}", d(r.lnvar)); w!("Smoothing: {}", d(r.beta)); w!("Sample size: {}", me.numberOfRows); w!("Number of variables: {}", me.numberOfColumns);
        if r.singular { w!("(Attention: the covariance matrix was singular!)") }
    });
    informe!("INFO_ONE__Table_reportRobustStatistics" Table |c, me| {
        let k = Table_columnNameToNumber_e(me, c.a.s("columnLabel"))?; let (l, s) = alg::Table_reportHuberMStatistics(me, k, c.a.r("k_stdev"), c.a.r("tolerance"), c.a.i("maximumNumberOfiterations"))?; w!("Location: {}", d(l)); w!("Scale: {}", d(s));
    });
    t.insert("INFO_ONE__Table_reportOneWayAnova", |c| {
        let (x, y) = (c.a.s("dataColumn_string").to_string(), c.a.s("factor_string").to_string()); let (o, n) = c.uno::<Table>();
        let mut r = { let me = &mut *cambia::<Table>(&o); let k = Table_columnNameToNumber_e(me, &y)?; let j = Table_columnNameToNumber_e(me, &x)?; alg::Table_getOneWayAnalysisOfVarianceF(me, j, k)? };
        MelderInfo_open(); w!("One-way analysis of \"{x}\" by \"{y}\".\n"); MelderInfo_write(&alg::Table_printAsAnovaTable(&mut r.anova)); w!("\nMeans:\n"); MelderInfo_write(&alg::print_means(&mut r.means));
        c.informa(&info_escrita());
        if c.a.b("wantMeans") { c.nuevo(r.means, &format!("{n}_groupMeans"))? } if c.a.b("wantDifferencesBetweenMeans") { c.nuevo(r.meansDiff, &format!("{n}_meansDiff"))? } if c.a.b("wantTukeyPostHoc") { c.nuevo(r.meansDiffProbabilities, &format!("{n}_meansDiffP"))? }
        c.devuelve(ReturnType::STRING_); Ok(())
    });
    t.insert("INFO_ONE__Table_reportTwoWayAnova", |c| {
        let (x, y, z) = (c.a.s("dataColumn_string").to_string(), c.a.s("firstFactor_string").to_string(), c.a.s("secondFactor_string").to_string()); let (o, n) = c.uno::<Table>();
        let (mut a, mut m, mut s) = { let me = &mut *cambia::<Table>(&o); let k = Table_columnNameToNumber_e(me, &y)?; let l = Table_columnNameToNumber_e(me, &z)?; let j = Table_columnNameToNumber_e(me, &x)?; alg::Table_getTwoWayAnalysisOfVarianceF(me, j, k, l)? };
        MelderInfo_open(); w!("Two-way analysis of \"{x}\" by \"{y}\" and \"{z}\".\n"); MelderInfo_write(&alg::Table_printAsAnovaTable(&mut a)); w!("\nMeans:\n"); MelderInfo_write(&alg::Table_printAsMeansTable(&mut m)); w!("\nCell sizes:\n"); MelderInfo_write(&alg::Table_printAsMeansTable(&mut s));
        c.informa(&info_escrita());
        if c.a.b("wantMeans") { c.nuevo(m, &format!("{n}_groupMeans"))? }
        c.devuelve(ReturnType::STRING_); Ok(())
    });
    informe!("INFO_ONE__Table_reportOneWayKruskalWallis" Table |c, me| {
        let (x, y) = (c.a.s("dataColumn_string"), c.a.s("factor_string")); let k = Table_columnNameToNumber_e(me, y)?; let j = Table_columnNameToNumber_e(me, x)?; let (mut r, p, q, g) = alg::Table_getOneWayKruskalWallis(me, j, k)?;
        w!("One-way Kruskal-Wallis of \"{x}\" by \"{y}\".\n"); w!("Chi squared: {}", d(q)); w!("Degrees of freedom: {}", d(g)); w!("Probability: {}", d(p)); w!("\nMeans:\n"); MelderInfo_write(&alg::print_means(&mut r));
    });
    // Table con una condición.
    fn filas(c: &mut Ctx, o: &Obj, q: &str) -> R<Vec<i64>> {
        let me = copia(&*ver::<Table>(o)); formulas::compila(c, Some(o), q, formula::EXPRESSION_TYPE_NUMERIC)?;
        alg::Table_listRowNumbersWhere(&me, |i| formulas::celda(c, i, 1))
    }
    fn extrae(c: &mut Ctx, o: &Obj, q: &str) -> R<Table> {
        let v = filas(c, o, q); let me = copia(&*ver::<Table>(o)); let v = v.context(|| format!("{}: no Table could be extracted.", messageName(&me)))?;
        let mut k = 0; alg::Table_extractRowsWhere(&me, |i| { let si = v.get(k) == Some(&i); if si { k += 1 } Ok(if si { 1.0 } else { 0.0 }) })
    }
    t.insert("QUERY_ONE_FOR_INTEGER__Table_getNumberOfRowsWhere", |c| { let q = c.a.s("formula").to_string(); let o = c.uno::<Table>().0; let n = filas(c, &o, &q)?.len(); c.entero(n as i64, ""); Ok(()) });
    t.insert("QUERY_ONE_FOR_REAL_VECTOR__Table_listRowNumbersWhere", |c| { let q = c.a.s("condition").to_string(); let o = c.uno::<Table>().0; let v = filas(c, &o, &q)?; c.vector(v.iter().map(|x| *x as f64).collect()); Ok(()) });
    t.insert("CONVERT_EACH_TO_ONE__Table_extractRowsWhere", |c| { let q = c.a.s("condition").to_string(); for (o, n) in c.todos::<Table>() { let x = extrae(c, &o, &q)?; c.nuevo(x, &format!("{n}_formula"))? } Ok(()) });
    t.insert("CONVERT_EACH_TO_ONE__Table_extractRowsMahalanobisWhere", |c| {
        let q = c.a.s("condition").to_string(); let (l, w, s, f) = (c.a.t("dataColumnNames").to_vec(), kMelder_number(c.a.i("which") as i32), c.a.r("numberOfSigmas"), c.a.s("factorColumnName").to_string());
        for (o, n) in c.todos::<Table>() {
            let k = Table_columnNamesToNumbers(&ver::<Table>(&o), &l)?; let j = Table_columnNameToNumber_0(&ver::<Table>(&o), &f); let mut x = extrae(c, &o, &q)?;
            if x.rows.at.is_empty() { return throw::<()>("No row matches criterion.").context(|| format!("{}: no Table could be extracted.", messageName(&*ver::<Table>(&o)))) }
            let r = alg::Table_extractMahalanobis(&mut x, &k, w, s, j)?; c.nuevo(r, &format!("{n}_mahalanobis"))?
        }
        Ok(())
    });
    t.insert("CONVERT_EACH_TO_ONE__TableOfReal_to_PatternList_and_Categories", |c| {
        let (a, b, e, f) = (c.a.i("fromRow"), c.a.i("toRow"), c.a.i("fromColumn"), c.a.i("toColumn"));
        for (o, n) in c.todos::<TableOfReal>() { let (p, k) = alg::TableOfReal_to_PatternList_and_Categories(&ver::<TableOfReal>(&o), a, b, e, f)?; c.nuevo(p, &n)?; c.nuevo(k, &n)? }
        Ok(())
    });
    t.insert("MODIFY_ALL__Eigens_alignEigenvectors", |c| {
        let objetos = c.todos::<Eigen>();
        let mut eigens: Vec<Eigen> = objetos.iter().map(|(o, _)| ver::<Eigen>(o).clone()).collect();
        alg::Eigens_alignEigenvectors(&mut eigens)?;
        for ((o, _), eigen) in objetos.iter().zip(eigens).skip(1) {
            cambia::<Eigen>(o).eigenvectors.cells.copy_from_slice(&eigen.eigenvectors.cells);
        }
        for (o, _) in &objetos {
            avisa_cambio(c, o);
        }
        Ok(())
    });
    t.insert("QUERY_ONE_FOR_REAL__Roots_getRealPartOfRoot", |c| { let n = c.a.i("rootNumber"); let o = c.uno::<Roots>().0; let r = alg::Roots_getRoot(&ver::<Roots>(&o), n)?; c.real(r.re, ""); Ok(()) });
    t.insert("QUERY_ONE_FOR_REAL__Roots_getImaginaryPartOfRoot", |c| { let n = c.a.i("rootNumber"); let o = c.uno::<Roots>().0; let r = alg::Roots_getRoot(&ver::<Roots>(&o), n)?; c.real(r.im, " i"); Ok(()) });
    macro_rules! suave { ($n:literal $lim:expr) => { t.insert($n, |c| {
        let l: fn(&Ctx) -> Option<alg::Limites> = $lim; let l = l(c); let (a, b) = (c.a.r("fromTime"), c.a.r("toTime")); let v = c.todos::<Formant>(); let f: Vec<Formant> = v.iter().map(|x| ver::<Formant>(&x.0).clone()).collect();
        let i = alg::Formants_getSmoothestInInterval(&f.iter().collect::<Vec<_>>(), a, b, c.a.i("numberOfFormantTracks"), c.a.i("order") + 1, c.a.r("numberOfSigmas"), c.a.r("power"), l)?;
        let r = alg::Formant_extractPart(&f[u(i)], a, b)?; c.nuevo(r, &format!("{}_part", v[u(i)].1))
    }); } }
    suave!("COMBINE_ALL_TO_ONE__Formants_extractSmoothestPart" |_| None);
    suave!("COMBINE_ALL_TO_ONE__Formants_extractSmoothestPart_constrained" |c| Some((c.a.r("minimumF1"), c.a.r("maximumF1"), c.a.r("minimumF2"), c.a.r("maximumF2"), c.a.r("minimumF3"))));
}
