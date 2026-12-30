// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/praat_gram.cpp (Paul Boersma): Network, donde praat-algoritmos agrupa los argumentos.
use super::*;
use alg::{AjustesRed, ColumnasRed};
use praat_objetos::{clases::*, enums::kNetwork_activityClippingRule};
fn ajustes(c: &Ctx) -> AjustesRed {
    let r = |x: &str| c.a.r(x);
    AjustesRed { spreadingRate: r("spreadingRate"), activityClippingRule: kNetwork_activityClippingRule(c.a.i("activityClippingRule") as i32), minimumActivity: r("minimumActivity"), maximumActivity: r("maximumActivity"),
        activityLeak: r("activityLeak"), learningRate: r("learningRate"), minimumWeight: r("minimumWeight"), maximumWeight: r("maximumWeight"), weightLeak: r("weightLeak") }
}
fn tabla_de_nodos(c: &Ctx, me: &Network) -> R<Table> {
    let (b, i) = (|x: &str| c.a.b(x), |x: &str| c.a.i(x));
    alg::Network_nodes_downto_Table(me, i("fromNodeNumber"), i("toNodeNumber"), ColumnasRed { includeNodeNumbers: b("includeNodeNumbers"), includeX: b("includeX"), includeY: b("includeY"), positionDecimals: i("positionDecimals"),
        includeClamped: b("includeClamped"), includeActivity: b("includeActivity"), includeExcitation: b("includeExcitation"), activityDecimals: i("activityDecimals") })
}
fn rectangulo(c: &mut Ctx, f: fn(AjustesRed, i64, i64, bool, f64, f64) -> Network) -> R<()> {
    let (nr, nc) = (c.a.i("numberOfRows"), c.a.i("numberOfColumns"));
    let r = f(ajustes(c), nr, nc, c.a.b("bottomRowClamped"), c.a.r("minimumInitialWeight"), c.a.r("maximumInitialWeight"));
    c.nuevo(r, &format!("rectangle_{nr}_{nc}"))
}
pub fn apunta(t: &mut Tabla) {
    apunta_ot(t);
    t.insert("CREATE_ONE__Create_empty_Network", |c| { let n = c.a.s("name").to_string(); let r = |x: &str| c.a.r(x); let r = alg::Network_create(ajustes(c), r("fromX"), r("toX"), r("fromY"), r("toY"), 0, 0); c.nuevo(r, &n) });
    t.insert("CREATE_ONE__Create_rectangular_Network", |c| rectangulo(c, alg::Network_create_rectangle));
    t.insert("CREATE_ONE__Create_rectangular_Network_vertical", |c| rectangulo(c, alg::Network_create_rectangle_vertical));
    t.insert("CONVERT_EACH_TO_ONE__Network_nodes_downto_Table", |c| { for (o, n) in c.todos::<Network>() { let r = tabla_de_nodos(c, &ver::<Network>(&o))?; c.nuevo(r, &n)? } Ok(()) });
    t.insert("INFO_ONE__Network_listNodes", |c| {
        let (o, _) = c.uno::<Network>(); let me = ver::<Network>(&o);
        let r = tabla_de_nodos(c, &me).context(|| format!("{}: not listed.", messageName(&*me)))?;
        Table_list(&r, false); c.informa(&info_escrita()); Ok(())
    });
    t.insert("MODIFY_EACH_WEAK__Network_formula_activities", |c| {
        let (a, b, f) = (c.a.i("fromNode"), c.a.i("toNode"), c.a.s("formula").to_string());
        c.modifica_cada::<Network>(|c, o| {
            let mut m: Option<Obj> = None;
            alg::Network_formula_activities(&mut cambia::<Network>(o), a, b, |icol, n| {
                if m.is_none() {
                    let q: Obj = std::rc::Rc::new(std::cell::RefCell::new(Box::new(Matrix_create(0.5, n as f64 + 0.5, n, 1.0, 1.0, 1.0, 1.0, 1, 1.0, 1.0)?) as Box<dyn praat_objetos::thing::Data>));
                    formulas::compila(c, Some(&q), &f, formula::EXPRESSION_TYPE_NUMERIC)?; m = Some(q);
                }
                let x = formulas::celda(c, 1, icol)?; cambia::<Matrix>(m.as_ref().unwrap()).z[p(1, icol)] = x; Ok(x)
            })
        })
    });
}
// OTGrammar: aprender.
fn regla(c: &Ctx) -> praat_objetos::enums::kOTGrammar_rerankingStrategy { praat_objetos::enums::kOTGrammar_rerankingStrategy(c.a.i("updateRule") as i32) }
/// MODIFY_FIRST_OF_ONE_WEAK_AND_ONE_WITH_HISTORY (sys/praatM.h).
fn con_historia<T: praat_objetos::thing::Data>(c: &mut Ctx, objeto: &Obj, nombre: &str, r: R<()>, h: Option<T>) -> R<()> {
    if let Err(e) = r {
        avisa_cambio(c, objeto);
        Melder_flushError(&e.0.replacen("TableOfReal not created.\n", "", 1));
    }
    if let Some(h) = h { c.nuevo(h, nombre)? }
    avisa_cambio(c, objeto);
    Ok(())
}
fn distribuciones(c: &mut Ctx, virtual_: bool, parcial: bool, correcta: i64) -> R<()> {
    let (o, n) = c.uno::<OTGrammar>(); let (y, _) = c.uno::<Distributions>(); let mut h = None;
    let r = alg::OTGrammar_Distributions_learnFromPartialOutputs(&mut cambia::<OTGrammar>(&o), &ver::<Distributions>(&y), c.a.i("columnNumber"), c.a.r("evaluationNoise"), regla(c), c.a.b("honourLocalRankings"), c.a.r("initialPlasticity"),
        c.a.i("replicationsPerPlasticity"), c.a.r("plasticityDecrement"), c.a.i("numberOfPlasticities"), c.a.r("relativePlasticitySpreading"), c.a.i("numberOfChews"), c.a.i("storeHistoryEvery"), &mut h, virtual_, parcial, correcta);
    con_historia(c, &o, &n, r, h)
}
pub fn apunta_ot(t: &mut Tabla) {
    t.insert("INFO_ONE__OTGrammar_getInterpretiveParse", |c| {
        let (o, _) = c.uno::<OTGrammar>(); let me = ver::<OTGrammar>(&o);
        let (i, j) = alg::OTGrammar_getInterpretiveParse(&me, c.a.s("partialOutput"))?; let q = &me.tableaus[u(i)];
        c.informa(&format!("Best input = {i}: {}\nBest output = {j}: {}", s(&q.input), s(&q.candidates[u(j)].output))); Ok(())
    });
    t.insert("MODIFY_FIRST_OF_ONE_WEAK_AND_ONE_WITH_HISTORY__OTGrammar_Strings_learnFromPartialOutputs", |c| {
        let (o, n) = c.uno::<OTGrammar>(); let (y, _) = c.uno::<Strings>(); let mut h = None;
        let r = alg::OTGrammar_learnFromPartialOutputs(&mut cambia::<OTGrammar>(&o), &ver::<Strings>(&y), c.a.r("evaluationNoise"), regla(c), c.a.b("honourLocalRankings"), c.a.r("plasticity"), c.a.r("relativePlasticitySpreading"), c.a.i("numberOfChews"), c.a.i("storeHistoryEvery"), &mut h);
        con_historia(c, &o, &n, r, h)
    });
    t.insert("MODIFY_FIRST_OF_ONE_WEAK_AND_ONE_WITH_HISTORY__OTGrammar_Distributions_learnFromPartialOutputs", |c| distribuciones(c, false, false, 0));
    t.insert("MODIFY_FIRST_OF_ONE_WEAK_AND_ONE_WITH_HISTORY__OTGrammar_Distributions_learnFromPartialOutputs_rrip", |c| distribuciones(c, true, true, 0));
    t.insert("MODIFY_FIRST_OF_ONE_WEAK_AND_ONE_WITH_HISTORY__OTGrammar_Distributions_learnFromPartialOutputs_eip", |c| distribuciones(c, true, true, 1000));
    t.insert("MODIFY_FIRST_OF_ONE_WEAK_AND_ONE_WITH_HISTORY__OTGrammar_Distributions_learnFromPartialOutputs_wrip", |c| distribuciones(c, true, true, 1));
    t.insert("MODIFY_FIRST_OF_ONE_WEAK_AND_ONE_WITH_HISTORY__OTMulti_PairDistribution_learn", |c| {
        let (o, n) = c.uno::<OTMulti>(); let (y, _) = c.uno::<PairDistribution>(); let mut h = None;
        let (cada, datos) = (c.a.i("storeHistoryEvery"), c.a.i("numberOfPlasticities").wrapping_mul(c.a.i("replicationsPerPlasticity")));
        if cada != 0 && 1 + datos / cada < 1 {   // OTMulti_createHistory, con un número negativo
            let e = format!("Table: the requested row number (1) exceeds my number of rows (0).\nTable: numeric value not set.\n{0}: history not created.\n{0} & {1}: learning from partial pairs not completed.", formulas::nombre(&o), formulas::nombre(&y));
            return con_historia(c, &o, &n, Err(praat_melder::MelderError(e)), h)
        }
        let r = alg::OTMulti_PairDistribution_learn(&mut cambia::<OTMulti>(&o), &ver::<PairDistribution>(&y), c.a.r("evaluationNoise"), regla(c), c.a.i("direction"), c.a.r("initialPlasticity"),
            c.a.i("replicationsPerPlasticity"), c.a.r("plasticityDecrement"), c.a.i("numberOfPlasticities"), c.a.r("relativePlasticitySpreading"), c.a.i("storeHistoryEvery"), &mut h);
        con_historia(c, &o, &n, r, h)
    });
    t.insert("INFO_ONE_AND_ONE__OTGrammar_Distributions_listObligatoryRankings", |c| {
        let (o, _) = c.uno::<OTGrammar>(); let (y, _) = c.uno::<Distributions>(); let mut x = String::new();
        let r = alg::OTGrammar_Distributions_listObligatoryRankings(&mut cambia::<OTGrammar>(&o), &ver::<Distributions>(&y), c.a.i("columnNumber"), &mut x); c.informa(&x); r
    });
    t.insert("INFO_ONE_AND_ONE__OTGrammar_PairDistribution_listObligatoryRankings", |c| {
        let (o, _) = c.uno::<OTGrammar>(); let (y, _) = c.uno::<PairDistribution>(); let mut x = String::new();
        let r = alg::OTGrammar_PairDistribution_listObligatoryRankings(&mut cambia::<OTGrammar>(&o), &ver::<PairDistribution>(&y), &mut x); c.informa(&x); r
    });
}
