// SPDX-License-Identifier: GPL-3.0-or-later
//! Órdenes de dwtools/praat_MDS_init.cpp, praat_David_init.cpp, praat_HMM_init.cpp y FFNet/praat_FFNet_init.cpp (David Weenink) cuya función devuelve
//! en praat-algoritmos una tupla o pide algo que el generador no sabe dar.
use super::*;
use praat_algoritmos::comun::require;
use crate::clases::Clase;
use praat_objetos::{clases::*, enums::*, thing::Data};
use std::{cell::RefCell, rc::{Rc, Weak}};
/// Todos los objetos de una clase, como lista de referencias en `$l`.
macro_rules! lista { ($c:ident $t:ident $l:ident) => { let os_ = $c.todos::<$t>(); let rs_: Vec<_> = os_.iter().map(|o| ver::<$t>(&o.0)).collect(); let $l: Vec<&$t> = rs_.iter().map(|r| &**r).collect(); } }
type Par = (Configuration, Salience);
fn pone(c: &mut Ctx, (a, b): Par, nombre: &str, pesos: bool) -> R<()> { c.nuevo(a, nombre)?; if pesos { c.nuevo(b, nombre)? } Ok(()) }
/// La orden antigua («old») siempre informa y siempre da los pesos.
fn indscal_viejo(c: &mut Ctx) -> R<()> { indscal_(c, true, true) }
fn indscal(c: &mut Ctx) -> R<()> { let (p, i) = (c.a.b("wantSalience"), c.a.b("showProgressInfo")); indscal_(c, p, i) }
fn indscal_(c: &mut Ctx, pesos: bool, informa: bool) -> R<()> {
    let r = { lista!(c Distance l); let (n, t, i, k) = (c.a.b("normalizeScalarProducts"), c.a.r("tolerance"), c.a.i("maximumNumberOfIterations"), c.a.i("numberOfRepetitions"));
        let r = alg::DistanceList_to_Configuration_indscal(&l, c.a.i("numberOfDimensions"), n, t, i, k).map_err(|e| praat_melder::MelderError(e.0.replace("DistanceList: ", "Ordered: ")))?;
        if informa && k == 1 { let (x, y) = alg::DistanceList_to_Configuration_ytl(&l, c.a.i("numberOfDimensions"), n)?; DistanceList_Configuration_Salience_indscal(&l, &x, &y, n, t, i, true)?; }
        r };
    pone(c, r, "indscal", pesos)
}
/// my minimizer: en Praat va dentro del objeto FFNet (sin guardarse); aquí, al lado de cada objeto vivo.
type Guardado = (Weak<RefCell<Box<dyn Data>>>, Option<alg::Minimizer>);
thread_local! { static MINIMIZADORES: RefCell<Vec<Guardado>> = const { RefCell::new(Vec::new()) }; }
pub fn con_minimizador<T>(o: &Obj, f: impl FnOnce(&mut Option<alg::Minimizer>) -> T) -> T {
    let mut m = MINIMIZADORES.with(|v| { let mut v = v.borrow_mut(); v.retain(|x| x.0.strong_count() > 0); v.iter().position(|x| Weak::ptr_eq(&x.0, &Rc::downgrade(o))).map(|i| v.swap_remove(i).1) }).flatten();
    let r = f(&mut m);
    MINIMIZADORES.with(|v| v.borrow_mut().push((Rc::downgrade(o), m)));
    r
}
/// FFNet_PatternList_ActivationList.cpp, func y dfunc_optimized: como en praat-algoritmos, pero contando las llamadas para el mensaje final.
struct Aprendizaje<'a>(&'a mut FFNet, &'a PatternList, &'a ActivationList);
impl alg::Funcion for Aprendizaje<'_> {
    fn func(&mut self, p: &[f64]) -> R<f64> {
        let me = &mut *self.0; let mut p = p.iter();
        for (w, s) in me.w.iter_mut().zip(&me.wSelected) { if *s != 0 { if let Some(x) = p.next() { *w = *x } } }
        me.dw.fill(0.0);
        let mut fp = praat_numeros::largo::Largo::from(0.0);
        for i in 1..=me.numberOfPatterns as usize {
            alg::FFNet_propagate(me, self.1.z.row(i));
            fp += praat_numeros::largo::Largo::from(alg::FFNet_computeError(me, self.2.z.row(i)));
            alg::FFNet_computeDerivative(me);
            for (a, b) in me.dw.iter_mut().zip(&me.dwi) { *a += b }
        }
        Ok(fp.f64())
    }
    fn dfunc(&mut self, _p: &[f64], dp: &mut [f64]) {
        for (d, (x, _)) in dp.iter_mut().zip(self.0.dw.iter().zip(&self.0.wSelected).filter(|(_, s)| **s != 0)) { *d = *x }
    }
}
/// learnSD y learnSM. Praat se calla los errores de dimensiones: no aprende nada, pero el minimizador nuevo queda. `ritmo`: learningRate y momentum.
fn entrena(me: &mut FFNet, z: &mut Option<alg::Minimizer>, p: &PatternList, a: &ActivationList, n: i64, t: f64, ritmo: Option<(f64, f64)>, k: i32) {
    use alg::Metodo;
    let nuevo = !matches!((&*z, ritmo), (Some(alg::Minimizer { metodo: Metodo::SteepestDescent { .. }, .. }), Some(_)) | (Some(alg::Minimizer { metodo: Metodo::VDSmagt(_), .. }), None));
    if nuevo { let d = me.dimension as usize; *z = Some(if ritmo.is_some() { alg::SteepestDescentMinimizer_create(d) } else { alg::VDSmagtMinimizer_create(d) }) }
    let m = z.as_mut().unwrap();
    if let Some(r) = ritmo { m.metodo = Metodo::SteepestDescent { eta: r.0, momentum: r.1 } }
    let bien = me.numberOfInputs == p.nx && me.numberOfOutputs == a.nx && p.ny == a.ny && ![&p.z.cells, &a.z.cells].iter().any(|v| v.iter().any(|x| *x < 0.0 || *x > 1.0));
    if bien {
        me.numberOfPatterns = p.ny;
        alg::FFNet_setCostFunction(me, k);
        if nuevo { let w: Vec<f64> = me.w.iter().zip(&me.wSelected).filter(|(_, s)| **s != 0).map(|(w, _)| *w).collect(); alg::Minimizer_reset(m, &w) }
        alg::Minimizer_minimize(m, &mut Aprendizaje(me, p, a), n, t);
        if n > 0 && m.success { minimo(m) }
    }
    me.numberOfPatterns = 0;
}
fn aprende(c: &mut Ctx, lento: bool, categorias: bool) -> R<()> {
    let ((o, _), (p, _)) = (c.uno::<FFNet>(), c.uno::<PatternList>());
    let (n, t, k) = (c.a.i("maximumNumberOfEpochs"), c.a.r("tolerance"), c.a.i("costFunctionType") as i32);
    let ritmo = if lento { Some((c.a.r("learningRate"), c.a.r("momentum"))) } else { None };
    let (x, y) = if categorias { (None, Some(c.uno::<Categories>().0)) } else { (Some(c.uno::<ActivationList>().0), None) };
    con_minimizador(&o, |z| -> R<()> {
        let me = &mut *cambia::<FFNet>(&o); let p = &*ver::<PatternList>(&p);
        if let Some(a) = &x { entrena(me, z, p, &ver::<ActivationList>(a), n, t, ritmo, k); return Ok(()) }
        let a = &*ver::<Categories>(y.as_ref().unwrap());
        require(me.numberOfInputs == p.nx, || "The PatternList and the FFNet do not match.\nThe number of colums in the PatternList should equal the number of inputs in the FFNet.".into())?;
        require(p.ny == a.items.len() as i64, || "The PatternList and the categories do not match.\nThe number of rows in the PatternList should equal the number of categories.".into())?;
        require(alg::_PatternList_checkElements(p), || "All PatternList elements should be in the interval [0, 1].\nYou could use \"Formula...\" to scale the PatternList values first.".into())?;
        let a = alg::FFNet_Categories_to_ActivationList(me, a)?;
        entrena(me, z, p, &a, n, t, ritmo, k); Ok(())
    })?;
    avisa_cambio(c, &o);
    Ok(())
}
fn etiqueta(l: &Option<Box<HMMStateList>>, i: i64) -> String { l.as_ref().and_then(|l| l.items[u(i)].as_any().downcast_ref::<HMMState>()).map(|x| s(&x.label).to_string()).unwrap_or_default() }
pub fn apunta(t: &mut Tabla) {
    t.insert("CONVERT_ALL_TO_MULTIPLE__old_Distances_to_Configuration_indscal", indscal_viejo); t.insert("CONVERT_ALL_TO_MULTIPLE__Distances_to_Configuration_indscal", indscal);
    t.insert("CONVERT_ONE_AND_ALL_TO_MULTIPLE__Distance_Configuration_indscal", |c| {
        let r = { let q = c.uno::<Configuration>().0; let me = &*ver::<Configuration>(&q); lista!(c Distance l);
            alg::Salience_create(l.len() as i64, me.numberOfColumns).and_then(|w| DistanceList_Configuration_Salience_indscal(&l, me, &w, c.a.b("normalizeScalarProducts"), c.a.r("tolerance"), c.a.i("maximumNumberOfIterations"), true)).context(|| "No indscal performed.".into())? };
        pone(c, (r.0, r.1), "indscal", true)
    });
    t.insert("CONVERT_ONE_AND_ONE_AND_ALL_TO_MULTIPLE__Distance_Configuration_Salience_indscal", |c| {
        let r = { let (q, w) = (c.uno::<Configuration>().0, c.uno::<Salience>().0); lista!(c Distance l);
            let r = DistanceList_Configuration_Salience_indscal(&l, &ver::<Configuration>(&q), &ver::<Salience>(&w), c.a.b("normalizeScalarProducts"), c.a.r("tolerance"), c.a.i("maximumNumberOfIterations"), true)?; r };
        pone(c, (r.0, r.1), "indscal", true)
    });
    t.insert("QUERY_ONE_AND_ONE_FOR_REAL__Distance_Configuration_vaf", |c| {
        let r = { let q = c.uno::<Configuration>().0; lista!(c Distance l); let r = alg::DistanceList_Configuration_vaf(&l, &ver::<Configuration>(&q), c.a.b("normalizeScalarProducts"))?; r };
        c.real(r, " (variance accounted for)"); Ok(())
    });
    t.insert("QUERY_ONE_AND_ONE_AND_ALL_FOR_REAL__Distance_Configuration_Salience_vaf", |c| {
        let r = { let (q, w) = (c.uno::<Configuration>().0, c.uno::<Salience>().0); lista!(c Distance l); let r = alg::DistanceList_Configuration_Salience_vaf(&l, &ver::<Configuration>(&q), &ver::<Salience>(&w), c.a.b("normalizeScalarProducts"))?; r };
        c.real(r, " (variance accounted for)"); Ok(())
    });
    t.insert("QUERY_ONE_AND_ONE_AND_ALL_FOR_REAL__Dissimilarity_Configuration_Salience_vaf", |c| {
        let r = { let (q, w) = (c.uno::<Configuration>().0, c.uno::<Salience>().0); lista!(c Dissimilarity l);
            let r = alg::DissimilarityList_Configuration_Salience_vaf(&l, &ver::<Configuration>(&q), &ver::<Salience>(&w), kMDS_TiesHandling(c.a.i("tiesHandling") as i32), c.a.b("normalizeScalarProducts"))?; r };
        c.real(r, " (variance accounted for)"); Ok(())
    });
    t.insert("CONVERT_ALL_TO_MULTIPLE__Distances_to_Configuration_ytl", |c| {
        let r = { lista!(c Distance l); require(l.len() > 1, || "There should me more than one Distance selected.".into())?; alg::DistanceList_to_Configuration_ytl(&l, c.a.i("numberOfDimensions"), c.a.b("normalizeScalarProducts"))? };
        let w = c.a.b("wantSalience"); pone(c, r, "ytl", w)
    });
    t.insert("CONVERT_ALL_TO_MULTIPLE__ScalarProducts_to_Configuration_ytl", |c| {
        let r = { lista!(c ScalarProduct l); require(l.len() > 1, || "There should me more than one ScalarProduct selected.".into())?; alg::ScalarProductList_to_Configuration_ytl(&l, c.a.i("numberOfDimensions"))? };
        let w = c.a.b("wantSalience"); pone(c, r, "ytl", w)
    });
    t.insert("CONVERT_EACH_TO_ONE__Dissimilarity_to_Configuration_kruskal", |c| {
        for (o, n) in c.todos::<Dissimilarity>() {
            let r = Dissimilarity_to_Configuration_kruskal(&ver::<Dissimilarity>(&o), c.a.i("numberOfDimensions"), kMDS_TiesHandling(c.a.i("tiesHandling") as i32), kMDS_KruskalStress(c.a.i("stressMeasure") as i32), c.a.r("tolerance"), c.a.i("maximumNumberOfIterations"), c.a.i("numberOfRepetitions"))?;
            c.nuevo(r, &n)?;
        }
        Ok(())
    });
    t.insert("CONVERT_ONE_AND_ALL_LISTED_TO_ONE__Configuration_Weight_to_Similarity_cc", |c| {
        let r = { let w = c.uno::<Weight>().0; lista!(c Configuration l); let r = alg::ConfigurationList_to_Similarity_cc(&l, Some(&ver::<Weight>(&w)))?; r }; c.nuevo(r, "congruence")
    });
    t.insert("CREATE_MULTIPLE_INDSCAL_createCarrollWishExample", |c| { for x in alg::INDSCAL_createCarrollWishExample(c.a.r("noiseStandardDeviation"))? { c.nuevo(x, "")? } Ok(()) });
    // praat_David_init.cpp
    t.insert("CONVERT_EACH_TO_MULTIPLE_Matrix_eigen_complex", |c| { for (o, _) in c.todos::<Matrix>() { let (a, b) = alg::Matrix_Eigen_complex(&ver::<Matrix>(&o))?; c.nuevo(a, "eigenvectors")?; c.nuevo(b, "eigenvalues")? } Ok(()) });
    t.insert("CONVERT_EACH_TO_ONE__Categories_permuteItems", |c| { for (o, n) in c.todos::<Categories>() { let mut r = ver::<Categories>(&o).clone(); alg::Collection_permuteItems_inplace(&mut r.items)?; c.nuevo(r, &format!("{n}_perm"))? } Ok(()) });
    t.insert("CONVERT_TWO_TO_ONE__Matrix_solveMatrixEquation", |c| { let (a, b) = c.dos::<Matrix>(); let r = Matrix_solveMatrixEquation(&ver::<Matrix>(&a.0), &ver::<Matrix>(&b.0), c.a.r("tolerance"))?; c.nuevo(r, "solution") });
    t.insert("QUERY_ONE_FOR_REAL__Discriminant_getHomegeneityOfCovariances_box", |c| {
        let (o, _) = c.uno::<Discriminant>();
        let (p, chisq, ndof) = { let me = ver::<Discriminant>(&o); let g: Vec<&SSCP> = me.groups.as_ref().unwrap().items.iter().map(|x| SSCP::de(&**x).unwrap()).collect(); alg::SSCPList_getHomegeneityOfCovariances_box(&g)? };
        c.real(p, &format!(" (= probability, based on chisq = {} and ndf = {})", d(chisq), d(ndof))); Ok(())
    });
    t.insert("MODIFY_DTW_Polygon_findPathInside", |c| {
        let (dtw, poligono) = (c.uno::<DTW>().0, c.uno::<Polygon>().0);
        alg::DTW_Polygon_findPathInside(&mut cambia::<DTW>(&dtw), &ver::<Polygon>(&poligono), c.a.i("slopeConstraint"))?;
        avisa_cambio(c, &dtw);
        Ok(())
    });
    t.insert("MODIFY_DTW_findPath_bandAndSlope", |c| { c.modifica_cada::<DTW>(|c, o| {
        alg::DTW_findPath_bandAndSlope(&mut cambia::<DTW>(o), c.a.r("sakoeChibaBand"), c.a.i("slopeConstraint"))?;
        Ok(())
    }) });
    t.insert("QUERY_NONE_FOR_COMPLEX__Praat_getIncompleteGamma", |c| {
        let q = |x: &str| c.a.r(x); let r = praat_numeros::NUMincompleteGammaFunction(praat_numeros::dcomplex(q("reAlpha"), q("imAlpha")), praat_numeros::dcomplex(q("reX"), q("imX")));
        let t = praat_melder::ftoa::dcomplex((r.re, r.im)); c.informa(&t); Ok(())
    });
    t.insert("QUERY_ONE_FOR_INTEGER__Spline_getOrder", |c| {
        let (o, _) = c.uno::<Spline>(); let x = o.borrow(); let y = x.as_any();
        let r = if let Some(m) = y.downcast_ref::<MSpline>() { alg::MSpline_getOrder(m) } else if let Some(m) = y.downcast_ref::<ISpline>() { alg::ISpline_getOrder(m) } else { Spline::de(&**x).unwrap().degree };
        c.entero(r, " (order)"); Ok(())
    });
    // praat_HMM_init.cpp
    t.insert("QUERY_ONE_FOR_STRING__HMM_getSymbolLabel", |c| {
        let (o, _) = c.uno::<HMM>(); let me = ver::<HMM>(&o); let i = c.a.i("symbolNumber"); require(i <= me.numberOfObservationSymbols, || format!("\"Symbol number\" should not be larger than {}.", me.numberOfObservationSymbols))?;
        let t = me.observationSymbols.as_ref().and_then(|l| l.items[u(i)].as_any().downcast_ref::<HMMObservation>()).map(|x| s(&x.label).to_string()).unwrap_or_default(); c.informa(&t); Ok(())
    });
    t.insert("QUERY_ONE_FOR_STRING__HMM_getStateLabel", |c| {
        let (o, _) = c.uno::<HMM>(); let me = ver::<HMM>(&o); let i = c.a.i("stateNumber"); require(i <= me.numberOfStates, || format!("\"State number\" should not be larger than {}.", me.numberOfStates))?;
        c.informa(&etiqueta(&me.states, i)); Ok(())
    });
    t.insert("QUERY_TWO_FOR_REAL__HMM_HMM_getCrossEntropy", |c| {
        let (a, b) = c.dos::<HMM>(); let (n, q) = (c.a.i("observationLength"), c.a.b("symmetric"));
        let r = alg::HMM_HMM_getCrossEntropy(&mut cambia::<HMM>(&a.0), &mut cambia::<HMM>(&b.0), n, q)?;
        c.real(r, &format!(" ({}cross-entropy between models for observation length {n})", if q { "symmetric " } else { "" })); Ok(())
    });
    t.insert("MODIFY_FIRST_OF_ONE_AND_ALL__HMM_HMMObservationSequence_learn", |c| {
        let m = c.a.r("minimumProbability"); require(m >= 0.0 && m < 1.0, || "The minimum probability should be in [0, 1).".into())?;
        let (o, _) = c.uno::<HMM>(); lista!(c HMMObservationSequence l);
        let r = alg::HMM_HMMObservationSequenceBag_learn(&mut cambia::<HMM>(&o), &l, c.a.r("relativePrecision_log"), m)?;
        if c.a.b("showProgress") { for x in r { MelderInfo_writeLine(&x) } }
        avisa_cambio(c, &o);
        Ok(())
    });
    // praat_FFNet_init.cpp
    t.insert("CREATE_MULTIPLE__FFNet_createIrisExample", |c| { let (a, b, d) = alg::FFNet_createIrisExample(c.a.i("numberOfUnits1"), c.a.i("numberOfUnits2"))?; c.nuevo(a, "")?; c.nuevo(b, "")?; c.nuevo(d, "") });
    t.insert("MODIFY_FIRST_OF_ONE_AND_ONE_AND_ONE__FFNet_PatternList_ActivationList_learn", |c| aprende(c, false, false));
    t.insert("MODIFY_FIRST_OF_ONE_AND_ONE_AND_ONE__FFNet_PatternList_ActivationList_learnSlow", |c| aprende(c, true, false));
    t.insert("MODIFY_FIRST_OF_ONE_AND_ONE_AND_ONE__FFNet_PatternList_Categories_learn", |c| aprende(c, false, true));
    t.insert("MODIFY_FIRST_OF_ONE_AND_ONE_AND_ONE__FFNet_PatternList_Categories_learnSlow", |c| aprende(c, true, true));
    t.insert("QUERY_ONE_FOR_REAL__FFNet_getMinimum", |c| { let (o, _) = c.uno::<FFNet>(); let r = con_minimizador(&o, |m| alg::FFNet_getMinimum(m)); c.real(r, " (minimum)"); Ok(()) });
}
