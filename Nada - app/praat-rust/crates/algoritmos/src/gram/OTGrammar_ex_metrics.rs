// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/OTGrammar_ex_metrics.cpp (Paul Boersma 2001-2020). Los patrones, las marcas y el cambio de letras sirven también para OTMulti_ex_metrics.
use super::OTGrammar::*;
use crate::comun::*;
use praat_objetos::clases::*;
use praat_objetos::enums::kOTGrammar_createMetricsGrammar_initialRanking as Inicial;

pub(super) const constraintNames: [&str; 22] = ["WSP", "FtNonfinal", "Iambic", "Parse", "FootBin", "WFL", "WFR", "Main-L", "Main-R", "AFL", "AFR", "Nonfinal",
    "Trochaic", "FtBimor", "FtBisyl", "Peripheral", "MainNonfinal", "HeadNonfinal", "*Clash", "*Lapse", "WeightByPosition", "*C\\mu"];
const SYLLABLE: [&str; 12] = ["L", "L1", "L2", "H", "H1", "H2", "K", "K1", "K2", "J", "J1", "J2"];
const SIN_SECUNDARIO: [&str; 12] = ["L", "L1", "L", "H", "H1", "H", "K", "K1", "K", "J", "J1", "J"];

/// La forma subyacente de unos pesos (1: L o cv, 2: H o cv:, 3: cvc).
pub(super) fn subyacente(pesos: &[usize], includeCodas: bool) -> String {
    let s: Vec<&str> = pesos.iter().map(|p| if includeCodas { ["cv", "cv:", "cvc"][p - 1] } else { ["L", "H"][p - 1] }).collect();
    format!("|{}|", s.join(if includeCodas { "." } else { " " }))
}
/// Todas las parejas (estructura con pies entre barras, forma abierta entre corchetes) de unos pesos, en el orden de Praat.
pub(super) fn candidatos(pesos: &[usize], secundario: bool, mut pon: impl FnMut(String, String)) {
    let n = pesos.len();
    for mainStressed in 0..n {
        for combinacion in 0..1u32 << (n - 1) {
            let mut stress = vec![0; n];
            stress[mainStressed] = 1;
            for (k, i) in (0..n).filter(|i| *i != mainStressed).enumerate() { if combinacion >> (n - 2 - k) & 1 == 1 { stress[i] = 2 } }
            path(&stress, 0, vec![false; n], vec![false; n], &mut |izq, der| fillSurfaceWeightPattern(pesos, &stress, izq, der, secundario, &mut pon));
        }
    }
}
fn path(stress: &[usize], s: usize, mut izq: Vec<bool>, mut der: Vec<bool>, pon: &mut dyn FnMut(&[bool], &[bool])) {
    let n = stress.len();
    if s == n { return pon(&izq, &der) }
    path(stress, s + 1, izq.clone(), der.clone(), pon);
    if stress[s] == 0 && s + 1 < n && stress[s + 1] != 0 {
        izq[s + 1] = true;
        der[s] = true;
        path(stress, s + 1, izq.clone(), der.clone(), pon);
        izq[s + 1] = false;
        der[s] = false;
    }
    if stress[s] == 0 && s > 0 && stress[s - 1] != 0 && !izq[s - 1] {
        der[s - 1] = true;
        izq[s] = true;
        path(stress, s + 1, izq, der, pon);
    }
}
fn fillSurfaceWeightPattern(pesos: &[usize], stress: &[usize], izq: &[bool], der: &[bool], secundario: bool, pon: &mut impl FnMut(String, String)) {
    // Una sílaba cvc sale como K o como J; las sílabas sexta y séptima son siempre L.
    let n = pesos.len();
    let dobles: Vec<usize> = (0..n.min(5)).filter(|i| pesos[*i] == 3).collect();
    for combinacion in 0..1u32 << dobles.len() {
        let mut peso: Vec<usize> = (0..n).map(|i| if i < 5 { pesos[i] } else { 1 }).collect();
        for (k, i) in dobles.iter().enumerate() { if combinacion >> (dobles.len() - 1 - k) & 1 == 1 { peso[*i] = 4 } }
        let cual = |i: usize| stress[i] + 3 * (peso[i] - 1);
        let pies: Vec<String> = (0..n).map(|i| format!("{}{}{}", if der[i] || !izq[i] && stress[i] != 0 { "(" } else { "" }, SYLLABLE[cual(i)], if izq[i] || !der[i] && stress[i] != 0 { ")" } else { "" })).collect();
        let abierta: Vec<&str> = (0..n).map(|i| if secundario { SYLLABLE } else { SIN_SECUNDARIO }[cual(i)]).collect();
        pon(format!("/{}/", pies.join(" ")), format!("[{}]", abierta.join(" ")));
    }
}
fn isHeavy(s: char) -> bool { s == 'H' || s == 'J' }
fn isLight(s: char) -> bool { s == 'L' || s == 'K' }
fn isSyllable(s: char) -> bool { isHeavy(s) || isLight(s) }
fn isStress(s: char) -> bool { s == '1' || s == '2' }
pub(super) fn computeViolationMarks(forma: &str) -> Vec<integer> {
    let c: Vec<char> = forma.chars().collect();
    let first = c.iter().position(|x| *x == '/').unwrap();
    let last = first + 1 + c[first + 1..].iter().position(|x| *x == '/').unwrap();
    let dentro = first + 1..last;
    let cuenta = |f: &dyn Fn(usize) -> bool| dentro.clone().filter(|p| f(*p)).count() as integer;
    let silabas = |desde: usize, hasta: usize| (desde..hasta).filter(|p| isSyllable(c[*p])).count() as integer;
    let abre: Vec<usize> = dentro.clone().filter(|p| c[*p] == '(').collect();
    let cierra: Vec<usize> = dentro.clone().filter(|p| c[*p] == ')').collect();
    let (mut depth, mut parse, mut peripheral) = (0, 0, 0);
    for p in dentro.clone() {
        if c[p] == '(' { depth += 1 } else if c[p] == ')' { depth -= 1 } else if isSyllable(c[p]) && depth != 1 {
            parse += 1;
            if p != first + 1 && p != last - 1 { peripheral += 1 }
        }
    }
    let principal = first + c[first..].iter().position(|x| *x == '1').unwrap();
    let izquierda = c[..principal].iter().rposition(|x| *x == '(').unwrap();
    let derecha = principal + c[principal..].iter().position(|x| *x == ')').unwrap();
    let final_ = c[last - 1] == ')';
    let ultimo = |acaba: bool| acaba && c[..last - 1].iter().rev().find(|x| isStress(**x)) == Some(&'1');
    let bimoraico = |a: &&usize| { let peso: usize = c[**a..].iter().take_while(|x| **x != ')').map(|x| if isHeavy(*x) { 2 } else if isLight(*x) { 1 } else { 0 }).sum(); peso != 2 };
    let (mut lapse, mut sin) = (0, 0);
    for p in dentro.clone().filter(|p| isSyllable(c[*p])) { if isStress(c[p + 1]) { sin = 0 } else { sin += 1; if sin > 2 { lapse += 1 } } }
    vec![
        cuenta(&|p| isHeavy(c[p]) && !isStress(c[p + 1])),
        cuenta(&|p| isStress(c[p]) && c[p + 1] == ')'),
        cuenta(&|p| isStress(c[p]) && c[p + 1] != ')'),
        parse,
        cuenta(&|p| isLight(c[p]) && c[p - 1] == '(' && isStress(c[p + 1]) && c[p + 2] == ')'),
        (c[first + 1] != '(') as integer,
        !final_ as integer,
        silabas(first + 1, izquierda),
        silabas(derecha, last),
        abre.iter().map(|p| silabas(first + 1, *p)).sum(),
        cierra.iter().map(|p| silabas(*p, last)).sum(),
        final_ as integer,
        cuenta(&|p| isStress(c[p]) && c[p - 2] != '('),
        abre.iter().filter(bimoraico).count() as integer,
        cuenta(&|p| isSyllable(c[p]) && c[p - 1] == '(' && isStress(c[p + 1]) && c[p + 2] == ')'),
        peripheral,
        ultimo(final_) as integer,
        if final_ && c[last - 2] == '1' { 2 } else { ultimo(final_) as integer },
        cuenta(&|p| isStress(c[p]) && (p + 1..last).find(|q| isSyllable(c[*q])).map_or(false, |q| isStress(c[q + 1]))),
        lapse,
        cuenta(&|p| c[p] == 'K'),
        cuenta(&|p| c[p] == 'J'),
    ]
}
/// Cambia las letras de los pesos por sílabas; a partir de la primera barra, en la notación abstracta.
pub(super) fn replaceOutput(forma: &str) -> String {
    let c: Vec<char> = forma.chars().collect();
    let hay = |i: usize| c.get(i).copied().unwrap_or('\0');
    let (mut abstract_, mut q) = (false, String::new());
    for (i, x) in c.iter().copied().enumerate() {
        if x == ' ' { q.push(if i > 0 && c[i - 1] == ']' || hay(i + 1) == '/' { ' ' } else { '.' }) }
        else if isSyllable(x) {
            q.push('c');
            if abstract_ {
                q.push('V');
                if isStress(hay(i + 1)) { q.push(c[i + 1]) }
                match x { 'L' => {} 'H' => q.push('V'), 'K' => q.push('c'), _ => q.push('C') }
            } else {
                q.push('v');
                match x { 'L' => {} 'H' => q.push(':'), _ => q.push('c') }
            }
        } else if isStress(x) && abstract_ {} else { if x == '/' { abstract_ = true } q.push(x) }
    }
    q
}
/// Los pesos de cada tablero, en orden.
pub(super) fn pesos_de_los_tableros(includeCodas: bool) -> Vec<Vec<usize>> {
    let maximo = if includeCodas { 3usize } else { 2 };
    (2..=7usize).flat_map(|n| { let cuantos = if n > 5 { 1 } else { maximo.pow(n as u32) }; (0..cuantos).map(move |k| (0..n).map(|i| if n > 5 { 1 } else { k / maximo.pow((n - 1 - i) as u32) % maximo + 1 }).collect()) }).collect()
}
pub(super) fn posicion_inicial(i: usize, inicial: Inicial) -> f64 {
    match constraintNames[i] {
        "FtNonfinal" | "Iambic" if inicial >= Inicial::FOOT_FORM_HIGH => 101.0,
        "Trochaic" if inicial >= Inicial::FOOT_FORM_HIGH => -1e9,
        "WSP" if inicial == Inicial::WSP_HIGH => 102.0,
        _ => 100.0,
    }
}
/// Las restricciones que hay que quitar, en el orden de Praat.
pub(super) fn sobran(trochaicityConstraint: integer, includeFootBimoraic: bool, includeFootBisyllabic: bool, includePeripheral: bool, nonfinalityConstraint: integer, includeClashAndLapse: bool, includeCodas: bool) -> Vec<&'static str> {
    let mut v = vec![if trochaicityConstraint == 1 { "Trochaic" } else { "FtNonfinal" }];
    if !includeFootBimoraic { v.push("FtBimor") }
    if !includeFootBisyllabic { v.push("FtBisyl") }
    if !includePeripheral { v.push("Peripheral") }
    v.extend(match nonfinalityConstraint { 1 => ["MainNonfinal", "HeadNonfinal"], 2 => ["HeadNonfinal", "Nonfinal"], _ => ["MainNonfinal", "Nonfinal"] });
    if !includeClashAndLapse { v.extend(["*Clash", "*Lapse"]) }
    if !includeCodas { v.extend(["WeightByPosition", "*C\\mu"]) }
    v
}
#[allow(clippy::too_many_arguments)]
pub fn OTGrammar_create_metrics(equal_footForm_wsp: Inicial, trochaicityConstraint: integer, includeFootBimoraic: bool, includeFootBisyllabic: bool, includePeripheral: bool, nonfinalityConstraint: integer, overtFormsHaveSecondaryStress: bool, includeClashAndLapse: bool, includeCodas: bool) -> R<OTGrammar> {
    (|| {
        let mut me = OTGrammar::default();
        me.constraints = (0..22).map(|i| OTGrammarConstraint { name: Some(constraintNames[i].into()), ranking: posicion_inicial(i, equal_footForm_wsp), plasticity: 1.0, ..Default::default() }).collect();
        me.numberOfConstraints = 22;
        for pesos in pesos_de_los_tableros(includeCodas) {
            let mut t = OTGrammarTableau { input: Some(subyacente(&pesos, includeCodas)), ..Default::default() };
            candidatos(&pesos, overtFormsHaveSecondaryStress, |pies, abierta| {
                let output = format!("{abierta} \\-> {pies}");
                t.candidates.push(OTGrammarCandidate { marks: computeViolationMarks(&output), output: Some(output), numberOfConstraints: 22, ..Default::default() });
            });
            t.numberOfCandidates = t.candidates.len() as integer;
            me.tableaus.push(t);
        }
        me.numberOfTableaus = me.tableaus.len() as integer;
        OTGrammar_checkIndex(&mut me)?;
        OTGrammar_newDisharmonies(&mut me, 0.0)?;
        for x in sobran(trochaicityConstraint, includeFootBimoraic, includeFootBisyllabic, includePeripheral, nonfinalityConstraint, includeClashAndLapse, includeCodas) { OTGrammar_removeConstraint(&mut me, x)? }
        if includeCodas { for c in me.tableaus.iter_mut().flat_map(|t| &mut t.candidates) { c.output = c.output.as_deref().map(replaceOutput) } }
        Ok(me)
    })().context(|| "Metrics grammar not created.".into())
}
