// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/Formula.cpp (Paul Boersma): Formula_run, la máquina de pila, y las operaciones y funciones que no dependen de objetos ni ventanas.
use crate::{formula::*, puente as p, simbolos::*, IntRef, Melder_iround, Obj, Praat, MAT};
use praat_melder::{alloc, ftoa, throw, Context, MelderError, R};
use std::rc::Rc;

#[macro_export]
macro_rules! req { ($c:expr, $($f:tt)*) => { if !($c) { return praat_melder::throw(format!($($f)*)); } }; }
pub use req;

/// Stackel: un elemento de la pila.
#[derive(Clone, Debug)]
pub enum Stackel { Numero(f64), Texto(String), Vector(Rc<Vec<f64>>), Matriz(Rc<MAT>), Textos(Rc<Vec<String>>), Variable(VarRef), Objeto(Obj) }
use Stackel::*;
impl Default for Stackel { fn default() -> Self { Numero(0.0) } }
impl Stackel {
    pub fn whichText(&self) -> &'static str {
        match self {
            Numero(_) => "a number", Vector(_) => "a numeric vector", Matriz(_) => "a numeric matrix", Texto(_) => "a string",
            Textos(_) => "a string vector", Objeto(_) => "an object", Variable(_) => "???",
        }
    }
    /// El código numérico `which` (los mensajes de quantile lo muestran sin traducir).
    fn which(&self) -> i32 { match self { Numero(_) => 0, Texto(_) => 1, Vector(_) => 2, Matriz(_) => 3, Textos(_) => 6, Variable(_) => -1, Objeto(_) => -2 } }
    /// Como escribe MelderInfo_write un argumento de writeInfo, appendFile, exitScript…
    pub fn como_texto(&self) -> String {
        match self {
            Numero(x) => ftoa::double(*x),
            Texto(s) => s.clone(),
            Vector(v) => v.iter().map(|&x| ftoa::double(x)).collect::<Vec<_>>().join(" "),
            Matriz(m) => (1..=m.nrow).map(|i| m.row(i).iter().map(|&x| ftoa::double(x)).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n"),
            Textos(v) => v.join(" "),
            _ => String::new(),
        }
    }
}
impl From<Resultado> for Stackel {
    fn from(r: Resultado) -> Self { match r { Resultado::Numero(x) => Numero(x), Resultado::Texto(s) => Texto(s), Resultado::Vector(v) => Vector(v), Resultado::Matriz(m) => Matriz(m), Resultado::Textos(t) => Textos(t) } }
}
/// isdefined: finito.
pub fn def(x: f64) -> bool { x.is_finite() }
pub fn NUMequal(x: f64, y: f64) -> bool { if def(x) { def(y) && x == y } else { !def(y) } }
fn vec_equal(x: &[f64], y: &[f64]) -> bool { x.len() == y.len() && x.iter().zip(y).all(|(&a, &b)| NUMequal(a, b)) }
pub fn d(x: f64) -> String { ftoa::double(x) }
fn transpuesta(m: &MAT) -> MAT { let mut r = MAT::zero(m.ncol, m.nrow); for i in 1..=m.nrow { for j in 1..=m.ncol { r[(j, i)] = m[(i, j)]; } } r }
const INT54_MAX: f64 = 9007199254740991.0;

/// Tamaño pedido por el guion; con uno negativo Praat se cierra (Melder_assert en melder_tensor.h).
fn tamano(x: f64) -> R<usize> {
    let n = Melder_iround(x)?;
    req!(n >= 0, "Assertion failed: negative vector size (Praat itself would crash here).");
    Ok(n as usize)
}
/// Los textos de los tres operadores que comparten do_add, do_sub y do_mul.
struct Operador { f: fn(f64, f64) -> f64, ing: &'static str }
const SUMA: Operador = Operador { f: |x, y| x + y, ing: "adding" };
const RESTA: Operador = Operador { f: |x, y| x - y, ing: "subtracting" };
const PRODUCTO: Operador = Operador { f: |x, y| x * y, ing: "multiplying" };

type F1 = fn(f64) -> R<f64>;
type F2 = fn(f64, f64) -> R<f64>;

impl Praat {
    pub fn pop(&mut self) -> Stackel { self.pila.pop().unwrap_or_default() }
    fn mete(&mut self, x: Stackel) -> R<()> {
        if self.pila.len() >= Formula_MAXIMUM_STACK_SIZE { return throw("Formula: stack overflow. Please simplify your formulas."); }
        self.pila.push(x);
        Ok(())
    }
    pub fn pushNumber(&mut self, x: f64) -> R<()> { self.mete(Numero(if def(x) { x } else { f64::NAN })) }
    pub fn pushString(&mut self, x: impl Into<String>) -> R<()> { self.mete(Texto(x.into())) }
    fn pushVec(&mut self, x: Vec<f64>) -> R<()> { self.mete(Vector(Rc::new(x))) }
    fn pushMat(&mut self, x: MAT) -> R<()> { self.mete(Matriz(Rc::new(x))) }
    fn pushStrvec(&mut self, x: Vec<String>) -> R<()> { self.mete(Textos(Rc::new(x))) }
    pub fn pushObject(&mut self, x: Obj) -> R<()> { self.mete(Objeto(x)) }
    fn pushBool(&mut self, x: bool) -> R<()> { self.pushNumber(x as i32 as f64) }
    /// El número de argumentos, que el analizador deja encima de ellos.
    pub fn narg(&mut self) -> f64 { if let Numero(x) = self.pop() { x } else { 0.0 } }
    /// `stackPointer -= n`: los n argumentos, en orden.
    pub fn args(&mut self) -> R<Vec<Stackel>> {
        let n = Melder_iround(self.narg())?.max(0) as usize;
        Ok(self.pila.split_off(self.pila.len().saturating_sub(n)))
    }
    /// Nombre de la función en curso.
    pub fn nombre(&self) -> &'static str { self.parse.get(self.programPointer as usize).map_or("", |i| NOMBRES[i.symbol as usize]) }

    pub fn Formula_run(&mut self, row: i64, col: i64) -> R<Resultado> {
        self.programPointer = 1;
        self.pila.clear();
        let r = self.corre(row, col);
        self.pila.clear();
        r.map_err(|e| if e.0.contains("Script exited.") { e } else { MelderError(format!("{}\nFormula not run.", e.0)) })
    }
    fn corre(&mut self, row: i64, col: i64) -> R<Resultado> {
        while self.programPointer <= self.numberOfInstructions {
            self.instruccion(row, col)?;
            self.programPointer += 1;
        }
        // En el original, una pila que no acaba en 1 cierra el programa.
        req!(self.pila.len() == 1, "Formula: stackpointer ends at {} instead of 1.", self.pila.len());
        let x = self.pop();
        let t = self.theExpressionType[self.theLevel];
        let hay = |x: &Stackel| match x { Numero(_) => "numeric", Texto(_) => "string", Vector(_) => "vector", Matriz(_) => "matrix", _ => "string vector" };
        let falla = |esperado: &str| throw(format!("Found a {} expression instead of a {esperado} expression.", hay(&x)));
        match (t, &x) {
            (EXPRESSION_TYPE_NUMERIC, Numero(_)) | (EXPRESSION_TYPE_STRING, Texto(_)) | (EXPRESSION_TYPE_NUMERIC_VECTOR, Vector(_))
            | (EXPRESSION_TYPE_NUMERIC_MATRIX, Matriz(_)) | (EXPRESSION_TYPE_STRING_ARRAY, Textos(_)) => {}
            (EXPRESSION_TYPE_NUMERIC, _) => return falla("numeric"),
            (EXPRESSION_TYPE_STRING, Numero(v)) => return throw(format!("Found a numeric expression (value {}) instead of a string expression.", d(*v))),
            (EXPRESSION_TYPE_STRING, _) => return falla("string"),
            (EXPRESSION_TYPE_NUMERIC_VECTOR, Textos(_)) => return falla("numeric vector"),
            (EXPRESSION_TYPE_NUMERIC_VECTOR, _) => return falla("vector"),
            (EXPRESSION_TYPE_NUMERIC_MATRIX, Textos(_)) => return falla("numeric matrix"),
            (EXPRESSION_TYPE_NUMERIC_MATRIX, _) => return falla("matrix"),
            (EXPRESSION_TYPE_STRING_ARRAY, _) => return falla("string vector"),
            _ => {}
        }
        Ok(match x {
            Numero(x) => Resultado::Numero(x), Texto(x) => Resultado::Texto(x), Vector(x) => Resultado::Vector(x), Matriz(x) => Resultado::Matriz(x), Textos(x) => Resultado::Textos(x),
            x => return throw(format!("Don't know yet how to write {}.", x.whichText())),
        })
    }

    fn salta(&mut self) { self.programPointer = self.parse[self.programPointer as usize].label() - self.theOptimize as i64; }
    /// La carpeta actual de Praat es la del proceso y sus errores citan la ruta sin completar.
    fn nombres_de_archivo(&mut self, patron: &str, f: fn(&str) -> R<Vec<String>>) -> R<()> {
        let v = f(&self.relativePathToFile(patron)?).map_err(|e| MelderError(e.0.replace(&format!("{}\\", self.carpeta), "")))?;
        self.pushStrvec(v)
    }
    fn condicion(&mut self, valor: bool) -> R<()> {
        match self.pop() {
            Numero(x) => { if (x != 0.0) == valor { self.salta(); } Ok(()) }
            x => throw(format!("A condition between “if” and “then” should be a number, not {}.", x.whichText())),
        }
    }

    fn instruccion(&mut self, row: i64, col: i64) -> R<()> {
        let k = self.programPointer as usize;
        let symbol = self.parse[k].symbol;
        macro_rules! tensores {
            ($base:ident, $n:literal, $f:expr, $m:literal) => {{ let f: F1 = $f; match symbol - $base { 0 => self.fun_num($n, f, $m), 1 => self.fun_vec($n, f), _ => self.fun_mat($n, f) } }};
        }
        let triple = |b: i64, s: i64| (b..=b + 2).contains(&s); // el número, su vector y su matriz van seguidos
        const ABS2: i64 = ABS_ + 2;
        match symbol {
            NUMBER_ => { let x = self.parse[k].number(); self.pushNumber(x) }
            STOPWATCH_ => { let x = self.cronometro(); self.pushNumber(x) }
            ROW_ => self.pushNumber(row as f64),
            COL_ => self.pushNumber(col as f64),
            X_ | Y_ => self.do_x_y(symbol == X_, row, col),
            NOT_ => match self.pop() {
                Numero(x) => self.pushNumber(if !def(x) { f64::NAN } else if x == 0.0 { 1.0 } else { 0.0 }),
                x => throw(format!("Cannot negate (“not”) {}.", x.whichText())),
            },
            EQ_ | NE_ => self.do_eq(symbol == EQ_),
            LE_ => self.compara("<=", |o| o.is_le(), true),
            LT_ => self.compara("<", |o| o.is_lt(), false),
            GE_ => self.compara(">=", |o| o.is_ge(), true),
            GT_ => self.compara(">", |o| o.is_gt(), false),
            ADD_ => self.do_add(),
            SUB_ => self.do_sub(),
            MUL_ => self.do_mul(),
            RDIV_ => self.do_rdiv(),
            IDIV_ | MOD_ => { // mod va fundido (FMA) en Praat.exe: pruebas/cifras.praat
                let (y, x) = (self.pop(), self.pop());
                if let (Numero(x), Numero(y)) = (&x, &y) { return self.pushNumber(if symbol == IDIV_ { (x / y).floor() } else { (-(x / y).floor()).mul_add(*y, *x) }); }
                throw(format!("Cannot divide (“{}”) {} by {}.", NOMBRES[symbol as usize], x.whichText(), y.whichText()))
            }
            MINUS_ => {
                let x = match self.pop() {
                    Numero(x) => Numero(-x),
                    Vector(mut v) => { Rc::make_mut(&mut v).iter_mut().for_each(|x| *x = -*x); Vector(v) }
                    Matriz(mut m) => { Rc::make_mut(&mut m).cells.iter_mut().for_each(|x| *x = -*x); Matriz(m) }
                    x => return throw(format!("Cannot take the opposite (-) of {}.", x.whichText())),
                };
                self.mete(x)
            }
            POWER_ => {
                let (y, x) = (self.pop(), self.pop());
                match (&x, &y) {
                    (Numero(x), Numero(y)) => { let r = if !def(*x) || !def(*y) { f64::NAN } else { p::pow(*x, *y)? }; self.pushNumber(r) }
                    (Vector(v), Numero(y)) => self.pushVec(p::power_VEC(v, *y)?),
                    (Matriz(m), Numero(y)) => self.pushMat(p::power_MAT(m, *y)?),
                    _ => throw(format!("Cannot exponentiate (^) {} to {}.", x.whichText(), y.whichText())),
                }
            }
            SQR_ => match self.pop() {
                Numero(x) => self.pushNumber(if def(x) { x * x } else { f64::NAN }),
                Vector(v) => self.pushVec(p::power_VEC(&v, 2.0)?),
                Matriz(m) => self.pushMat(p::power_MAT(&m, 2.0)?),
                x => throw(format!("Cannot take the square (^ 2) of {}.", x.whichText())),
            },
            // Funciones de una variable.
            ABS_..=ABS2 => tensores!(ABS_, "abs", p::fabs, "Cannot take the absolute value (abs) of "),
            o if triple(ROUND_, o) => tensores!(ROUND_, "round", |x| Ok((x + 0.5).floor()), "Cannot round "),
            o if triple(FLOOR_, o) => tensores!(FLOOR_, "floor", |x| Ok(x.floor()), "Cannot round down (floor) "),
            o if triple(CEILING_, o) => tensores!(CEILING_, "ceiling", |x| Ok(x.ceil()), "Cannot round up (ceiling) "),
            o if triple(RECTIFY_, o) => tensores!(RECTIFY_, "rectify", |x| Ok(if x < 0.0 { 0.0 } else { x }), "Cannot rectify "),
            o if triple(SQRT_, o) => tensores!(SQRT_, "sqrt", p::sqrt, "Cannot take the square root (sqrt) of "),
            o if triple(SIN_, o) => tensores!(SIN_, "sin", p::sin, "Cannot take the sine (sin) of "),
            o if triple(COS_, o) => tensores!(COS_, "cos", p::cos, "Cannot take the cosine (cos) of "),
            o if triple(TAN_, o) => tensores!(TAN_, "tan", p::tan, "Cannot take the tangent (tan) of "),
            o if triple(ARCSIN_, o) => tensores!(ARCSIN_, "arcsin", p::asin, "Cannot take the arcsine (arcsin) of "),
            o if triple(ARCCOS_, o) => tensores!(ARCCOS_, "arccos", p::acos, "Cannot take the arccosine (arccos) of "),
            o if triple(ARCTAN_, o) => tensores!(ARCTAN_, "arctan", p::atan, "Cannot take the arctangent (arctan) of "),
            o if triple(EXP_, o) => tensores!(EXP_, "exp", p::exp, "Cannot exponentiate (exp) "),
            o if triple(SINH_, o) => tensores!(SINH_, "sinh", p::sinh, "Cannot take the hyperbolic sine (sinh) of "),
            o if triple(COSH_, o) => tensores!(COSH_, "cosh", p::cosh, "Cannot take the hyperbolic cosine (cosh) of "),
            o if triple(TANH_, o) => tensores!(TANH_, "tanh", p::tanh, "Cannot take the hyperbolic tangent (tanh) of "),
            o if triple(ARCSINH_, o) => tensores!(ARCSINH_, "arcsinh", p::asinh, "Cannot take the hyperbolic arcsine (arcsinh) of "),
            o if triple(ARCCOSH_, o) => tensores!(ARCCOSH_, "arccosh", p::acosh, "Cannot take the hyperbolic arccosine (arccosh) of "),
            o if triple(ARCTANH_, o) => tensores!(ARCTANH_, "arctanh", p::atanh, "Cannot take the hyperbolic arctangent (arctanh) of "),
            o if triple(SIGMOID_, o) => tensores!(SIGMOID_, "sigmoid", p::NUMsigmoid, "Cannot take the sigmoid of "),
            o if triple(INV_SIGMOID_, o) => tensores!(INV_SIGMOID_, "invSigmoid", p::NUMinvSigmoid, "Cannot take the inverse sigmoid of "),
            o if triple(LOG2_, o) => tensores!(LOG2_, "log2", |x| Ok(p::log(x)? * std::f64::consts::LOG2_E), "Cannot take the base-2 logarithm (log2) of "),
            o if triple(LN_, o) => tensores!(LN_, "ln", p::log, "Cannot take the natural logarithm (ln) of "),
            o if triple(LOG10_, o) => tensores!(LOG10_, "log10", p::log10, "Cannot take the base-10 logarithm (log10) of "),
            SINC_ => self.do_function_n_n(p::NUMsinc),
            SINCPI_ => self.do_function_n_n(p::NUMsincpi),
            SOFTMAX_VEC_ => match self.pop() {
                Vector(v) => self.pushVec(p::softmax_VEC(&v)?),
                x => throw(format!("The function softmax# requires a numeric vector argument, not {}.", x.whichText())),
            },
            SOFTMAX_PER_ROW_MAT_ => match self.pop() {
                Matriz(m) => {
                    let mut r = MAT::zero(m.nrow, m.ncol);
                    for i in 1..=m.nrow { r.row_mut(i).copy_from_slice(&p::softmax_VEC(m.row(i))?); }
                    self.pushMat(r)
                }
                x => throw(format!("The function softmaxPerRow## requires a numeric matrix argument, not {}.", x.whichText())),
            },
            ERF_ => self.do_function_n_n(|x| Ok(1.0 - p::NUMerfcc(x)?)),
            ERFC_ => self.do_function_n_n(p::NUMerfcc),
            GAUSS_P_ => self.do_function_n_n(p::NUMgaussP),
            GAUSS_Q_ => self.do_function_n_n(p::NUMgaussQ),
            INV_GAUSS_Q_ => self.do_function_n_n(p::NUMinvGaussQ),
            RANDOM_BERNOULLI_ => self.do_function_n_n(p::NUMrandomBernoulli_real),
            RANDOM_BERNOULLI_VEC_ => match self.pop() {
                Vector(v) => { let r = v.iter().map(|&x| p::NUMrandomBernoulli_real(x)).collect::<R<Vec<_>>>()?; self.pushVec(r) }
                x => throw(format!("The function {} requires a numeric vector argument, not {}.", self.nombre(), x.whichText())),
            },
            RANDOM_POISSON_ => self.do_function_n_n(p::NUMrandomPoisson),
            LN_GAMMA_ => self.do_function_n_n(p::NUMlnGamma),
            HERTZ_TO_BARK_ => self.do_function_n_n(p::NUMhertzToBark),
            BARK_TO_HERTZ_ => self.do_function_n_n(p::NUMbarkToHertz),
            PHON_TO_DIFFERENCE_LIMENS_ => self.do_function_n_n(p::NUMphonToDifferenceLimens),
            DIFFERENCE_LIMENS_TO_PHON_ => self.do_function_n_n(p::NUMdifferenceLimensToPhon),
            HERTZ_TO_MEL_ => self.do_function_n_n(p::NUMhertzToMel),
            MEL_TO_HERTZ_ => self.do_function_n_n(p::NUMmelToHertz),
            HERTZ_TO_SEMITONES_ => self.do_function_n_n(p::NUMhertzToSemitones),
            SEMITONES_TO_HERTZ_ => self.do_function_n_n(p::NUMsemitonesToHertz),
            ERB_ => self.do_function_n_n(p::NUMerb),
            HERTZ_TO_ERB_ => self.do_function_n_n(p::NUMhertzToErb),
            ERB_TO_HERTZ_ => self.do_function_n_n(p::NUMerbToHertz),
            SUM_ => self.resume_datos("the sum", p::NUMsum, Some(p::NUMsum_MAT)),
            MEAN_ => self.resume_datos("the mean", p::NUMmean, Some(p::NUMmean_MAT)),
            STDEV_ => self.resume_datos("the standard deviation", p::NUMstdev, Some(p::NUMstdev_MAT)),
            CENTER_ => self.resume_datos("the center", p::NUMcenterOfGravity, None),
            RANDOM_IMAX_ => self.resume_datos("a random imax", |v| Ok(p::NUMrandomImax(v)? as f64), None),
            EVALUATE_ | EVALUATE_NOCHECK_ | EVALUATE_STR_ | EVALUATE_NOCHECK_STR_ => self.do_evaluate(symbol),
            // Funciones de dos variables.
            ARCTAN2_ => self.do_function_dd_d(p::atan2),
            RANDOM_UNIFORM_ => self.do_function_dd_d(p::NUMrandomUniform),
            RANDOM_INTEGER_ => self.do_function_dd_d(entero_dd),
            RANDOM_GAUSS_ => self.do_function_dd_d(p::NUMrandomGauss),
            RANDOM_BINOMIAL_ => self.do_function_dd_d(|x, y| p::NUMrandomBinomial_real(x, Melder_iround(y)?)),
            RANDOM_GAMMA_ => self.do_function_dd_d(p::NUMrandomGamma),
            CHI_SQUARE_P_ => self.do_function_dd_d(p::NUMchiSquareP),
            CHI_SQUARE_Q_ => self.do_function_dd_d(p::NUMchiSquareQ),
            INCOMPLETE_GAMMAP_ => self.do_function_dd_d(p::NUMincompleteGammaP),
            INV_CHI_SQUARE_Q_ => self.do_function_dd_d(p::NUMinvChiSquareQ),
            STUDENT_P_ => self.do_function_dd_d(p::NUMstudentP),
            STUDENT_Q_ => self.do_function_dd_d(p::NUMstudentQ),
            INV_STUDENT_Q_ => self.do_function_dd_d(p::NUMinvStudentQ),
            BETA_ => self.do_function_dd_d(p::NUMbeta),
            BETA2_ => self.do_function_dd_d(p::NUMbeta2),
            BESSEL_I_ => self.do_function_dd_d(|x, y| p::NUMbesselI(Melder_iround(x)?, y)),
            BESSEL_K_ => self.do_function_dd_d(|x, y| p::NUMbesselK(Melder_iround(x)?, y)),
            LN_BETA_ => self.do_function_dd_d(p::NUMlnBeta),
            SOUND_PRESSURE_TO_PHON_ => self.do_function_dd_d(p::NUMsoundPressureToPhon),
            OBJECTS_ARE_IDENTICAL_ => self.do_objects_are_identical(),
            // Funciones de tres variables.
            FISHER_P_ => self.do_function_ddd_d(p::NUMfisherP),
            FISHER_Q_ => self.do_function_ddd_d(p::NUMfisherQ),
            INV_FISHER_Q_ => self.do_function_ddd_d(|q, a, b| {
                if crate::gsl_fdistinv::MELDER_DEBUG.get() != 29 || q <= 0.0 || q > 1.0 || a < 1.0 || b < 1.0 { return p::NUMinvFisherQ(q, a, b) }
                let x = crate::gsl_fdistinv::gsl_cdf_fdist_Qinv(q, a, b);
                Ok(if x.is_finite() { x } else { f64::NAN })
            }),
            BINOMIAL_P_ => self.do_function_ddd_d(p::NUMbinomialP),
            BINOMIAL_Q_ => self.do_function_ddd_d(p::NUMbinomialQ),
            INCOMPLETE_BETA_ => self.do_function_ddd_d(p::NUMincompleteBeta),
            INV_BINOMIAL_P_ => self.do_function_ddd_d(p::NUMinvBinomialP),
            INV_BINOMIAL_Q_ => self.do_function_ddd_d(p::NUMinvBinomialQ),
            // Funciones con número variable de argumentos.
            DO_ | DOSTR_ => self.do_do(symbol == DOSTR_),
            WRITE_INFO_ | WRITE_INFO_LINE_ | APPEND_INFO_ | APPEND_INFO_LINE_ => {
                let args = self.args()?;
                if symbol == WRITE_INFO_ || symbol == WRITE_INFO_LINE_ { self.MelderInfo_open(); }
                for a in &args { let t = a.como_texto(); self.MelderInfo_write(&t); }
                if symbol == WRITE_INFO_LINE_ || symbol == APPEND_INFO_LINE_ { self.MelderInfo_write("\n"); }
                self.MelderInfo_drain();
                self.pushNumber(1.0)
            }
            WRITE_FILE_ | WRITE_FILE_LINE_ | APPEND_FILE_ | APPEND_FILE_LINE_ => self.do_writeFile(symbol),
            PAUSE_SCRIPT_ => {
                self.fuera_de_manuales()?;
                let args = self.args()?;
                let texto = if args.is_empty() { "...".into() } else { args.iter().map(|a| a.como_texto()).collect::<String>() };
                self.anfitrion.pausas().pauseScript(&self.pausa(), &texto)?;
                self.pushNumber(1.0)
            }
            EXIT_SCRIPT_ => { let args = self.args()?; throw(format!("{}\nScript exited.", args.iter().map(|a| a.como_texto()).collect::<String>())) }
            RUN_SCRIPT_ | RUN_SCRIPT_WITH_FORM_ | RUN_NOTEBOOK_ => self.do_runScript(symbol),
            RUN_SYSTEM_ | RUN_SYSTEM_STR_ | RUN_SYSTEM_NOCHECK_ | RUN_SUBPROCESS_ | RUN_SUBPROCESS_STR_ => self.do_runSystem(symbol),
            MIN_ => self.do_min_max("min", "min", "minimum", p::NUMmin_u),
            MIN_E_ => self.do_min_max("min_e", "min_e", "minimum", p::NUMmin_e),
            MIN_IGNORE_UNDEFINED_ => self.do_min_max("min_removeUndefined", "min_removeUndefined", "minimum", p::NUMmin_removeUndefined_u),
            MAX_ => self.do_min_max("max", "max_removeUndefined", "maximum", p::NUMmax_u), // el nombre equivocado es del original
            MAX_E_ => self.do_min_max("max_e", "max_e", "maximum", p::NUMmax_e),
            MAX_IGNORE_UNDEFINED_ => self.do_min_max("max_removeUndefined", "max_removeUndefined", "maximum", p::NUMmax_removeUndefined_u),
            IMIN_ | IMIN_E_ | IMIN_IGNORE_UNDEFINED_ => self.do_imin_imax("imin", |x, y| x < y),
            IMAX_ | IMAX_E_ | IMAX_IGNORE_UNDEFINED_ => self.do_imin_imax("imax", |x, y| x > y),
            QUANTILE_ => {
                let n = self.narg();
                req!(n == 2.0, "The function “quantile” requires two arguments, not {}.", d(n));
                let q = self.pop();
                let Numero(q) = q else { return throw(format!("The second argument to “quantile” should be a number, not {}.", q.which())) };
                let v = self.pop();
                let Vector(v) = v else { return throw(format!("The first argument to “quantile” should be a numeric vector, not {}.", v.which())) };
                self.pushNumber(p::NUMquantile(&v, q)?)
            }
            NORM_ => {
                let n = self.narg();
                req!(n == 1.0 || n == 2.0, "The function “norm” requires one or two arguments.");
                let mut power = 2.0;
                if n == 2.0 { match self.pop() { Numero(x) => power = x, x => return throw(format!("The second argument to “norm” should be a number, not {}.", x.whichText())) } }
                match self.pop() {
                    Vector(v) => self.pushNumber(p::NUMnorm(&v, power)?),
                    Matriz(m) => self.pushNumber(p::NUMnorm_MAT(&m, power)?),
                    x => throw(format!("Cannot compute the norm of {}.", x.whichText())),
                }
            }
            ZERO_VEC_ => self.do_zero_VEC(),
            ZERO_MAT_ => self.do_zero_MAT(),
            LINEAR_VEC_ => self.do_linear_VEC(),
            TO_VEC_ => {
                req!(self.narg() == 1.0, "The function to#() requires one argument.");
                match self.pop() { Numero(x) => { if def(x) { tamano(x)?; } self.pushVec(p::to_VEC(x)?) }, x => throw(format!("In the function “to#”, the argument should be a number, not {}.", x.whichText())) }
            }
            FROM_TO_VEC_ => { let a = self.numeros(&["", ""])?; self.pushVec(p::from_to_VEC(a[0], a[1])?) }
            FROM_TO_BY_VEC_ => { let a = self.numeros(&["", "", " (the step)"])?; self.pushVec(p::from_to_by_VEC(a[0], a[1], a[2])?) }
            FROM_TO_COUNT_VEC_ => { let a = self.numeros(&["", "", " (the count)"])?; self.pushVec(p::from_to_count_VEC(a[0], a[1], Melder_iround(a[2])?)?) }
            BETWEEN_BY_VEC_ => { let a = self.numeros(&["", "", " (the step)"])?; self.pushVec(p::between_by_VEC(a[0], a[1], a[2])?) }
            BETWEEN_COUNT_VEC_ => { let a = self.numeros(&["", "", " (the count)"])?; self.pushVec(p::between_count_VEC(a[0], a[1], Melder_iround(a[2])?)?) }
            SORT_VEC_ => self.vec_vec(p::sort_e_VEC),
            SORT_REMOVE_UNDEFINED_VEC_ => self.vec_vec(p::sort_removeUndefined_VEC),
            SHUFFLE_VEC_ => self.vec_vec(p::shuffle_VEC),
            SORT_STRVEC_ => self.strvec_strvec(p::sort_STRVEC),
            SORT_NUMBER_AWARE_STRVEC_ => self.strvec_strvec(p::sort_numberAware_STRVEC),
            SHUFFLE_STRVEC_ => self.strvec_strvec(p::shuffle_STRVEC),
            RANDOM_UNIFORM_VEC_ => self.do_function_VECdd_d(p::NUMrandomUniform, false),
            RANDOM_GAUSS_VEC_ => self.do_function_VECdd_d(p::NUMrandomGauss, false),
            RANDOM_GAMMA_VEC_ => self.do_function_VECdd_d(p::NUMrandomGamma, false),
            RANDOM_INTEGER_VEC_ => self.do_function_VECdd_d(entero_dd, true),
            RANDOM_UNIFORM_MAT_ => self.do_function_MATdd_d(p::NUMrandomUniform, false),
            RANDOM_GAUSS_MAT_ => self.do_function_MATdd_d(p::NUMrandomGauss, false),
            RANDOM_GAMMA_MAT_ => self.do_function_MATdd_d(p::NUMrandomGamma, false),
            RANDOM_INTEGER_MAT_ => self.do_function_MATdd_d(entero_dd, true),
            SOLVE_SPARSE_VEC_ => self.do_solveSparse_VEC(),
            SOLVE_NONNEGATIVE_VEC_ => self.do_solveNonnegative_VEC(),
            PEAKS_MAT_ => {
                req!(self.narg() == 4.0, "The function peaks## requires four arguments (vector, edges, interpolation, sortByHeight).");
                let mut a = [0.0; 3];
                for (i, n) in [(2, "fourth"), (1, "third"), (0, "second")] {
                    match self.pop() { Numero(x) => a[i] = x, x => return throw(format!("The {n} argument to peaks## should be a number, not {}.", x.whichText())) }
                    if i == 1 { a[1] = Melder_iround(a[1])? as f64; }
                }
                match self.pop() {
                    Vector(v) => self.pushMat(p::peaks_MAT(&v, a[0] != 0.0, a[1] as i64, a[2] != 0.0)?),
                    x => throw(format!("The first argument to peaks## should be a numeric vector, not {}.", x.whichText())),
                }
            }
            SIZE_ => {
                req!(self.narg() == 1.0, "The function “size” requires one (vector) argument.");
                match self.pop() { Vector(v) => self.pushNumber(v.len() as f64), Textos(v) => self.pushNumber(v.len() as f64), x => throw(format!("The function size requires a vector argument, not {}.", x.whichText())) }
            }
            NUMBER_OF_ROWS_ | NUMBER_OF_COLUMNS_ => {
                req!(self.narg() == 1.0, "The function “{}” requires one argument, namely a matrix.", self.nombre());
                match self.pop() { Matriz(m) => self.pushNumber(if symbol == NUMBER_OF_ROWS_ { m.nrow } else { m.ncol } as f64), x => throw(format!("The function {} requires a matrix argument, not {}.", self.nombre(), x.whichText())) }
            }
            COMBINE_VEC_ => {
                let mut r = Vec::new();
                for a in self.args()? { match a { Numero(x) => r.push(x), Vector(v) => r.extend_from_slice(&v), Matriz(m) => r.extend_from_slice(&m.cells), a => return throw(format!("The function “combine#” only takes numbers, vectors and matrices, not {}.", a.whichText())) } }
                self.pushVec(r)
            }
            BLAKE3_VEC_ => {
                let n = self.narg();
                req!(n == 1.0, "The function “blake3#” requires exactly one argument (namely a vector, matrix or string), not the {} given.", d(n));
                match self.pop() {
                    Vector(v) => self.pushVec(p::blake3_VEC(&v)?), Matriz(m) => self.pushVec(p::blake3_VEC_MAT(&m)?), Texto(s) => self.pushVec(p::blake3_VEC_STR(&s)?),
                    x => throw(format!("The argument of the function “blake3#” should be a vector, a matrix or a string, not {}.", x.whichText())),
                }
            }
            PART_VEC_ => self.do_part_VEC(),
            PART_MAT_ => self.do_part_MAT(),
            RANDOM__INITIALIZE_WITH_SEED_UNSAFELY_BUT_PREDICTABLY_ => {
                let n = self.narg();
                req!(n == 1.0, "The function “random_initializeWithSeedUnsafelyButPredictably” requires 1 argument (the seed), not {}.", d(n));
                match self.pop() {
                    Numero(seed) => {
                        req!(!(seed < 0.0 || seed > INT54_MAX), "For the function “random_initializeWithSeedUnsafelyButPredictably”, the seed should be between 0 and {}.", d(INT54_MAX));
                        p::NUMrandom_initializeWithSeedUnsafelyButPredictably(seed.round() as u64)?;
                    }
                    x => return throw(format!("The function “hash” requires a string, not {}.", x.whichText())), // "hash": descuido del original
                }
                self.pushNumber(1.0)
            }
            RANDOM__INITIALIZE_SAFELY_AND_UNPREDICTABLY_ => {
                let n = self.narg();
                req!(n == 0.0, "The function “random_initializeSafelyAndUnpredictably” requires 0 arguments, not {}.", d(n));
                p::NUMrandom_initializeSafelyAndUnpredictably()?;
                self.pushNumber(1.0)
            }
            HASH_ => { let s = self.un_texto()?; self.pushNumber(p::NUMhashString(&s)? as f64) }
            HEX_STR_ | UNHEX_STR_ => {
                let (f, nombre): (fn(&str, u64) -> R<String>, _) = if symbol == HEX_STR_ { (p::hex_STR, "hex$") } else { (p::unhex_STR, "unhex$") };
                let n = self.narg();
                if n == 1.0 {
                    match self.pop() { Texto(s) => self.pushString(f(&s, 0)?), s => throw(format!("The function “{nombre}” requires a string, not {}.", s.whichText())) }
                } else if n == 2.0 {
                    let (k, s) = (self.pop(), self.pop());
                    if let (Texto(s), Numero(k)) = (&s, &k) { return self.pushString(f(s, k.round() as u64)?); }
                    throw(format!("The function “{nombre}” requires a string and a number, not {}.", s.whichText()))
                } else { throw(format!("The function “{nombre}” requires 1 or 2 arguments, not {}.", d(n))) }
            }
            EMPTY_STRVEC_ => {
                req!(self.narg() == 1.0, "The function “empty$#” requires one argument, namely the number of elements.");
                match self.pop() {
                    Numero(n) => { let n = Melder_iround(n)?; drop(alloc::newVECzero::<u64>(n)?); self.pushStrvec(alloc::newVECzero(n)?) }
                    x => throw(format!("The argument of the function “empty$#” should be a number (namely the number of elements), not {}.", x.whichText())),
                }
            }
            READ_LINES_FROM_FILE_STRVEC_ => { let s = self.un_archivo("the file pattern", "the file pattern")?; let s = self.relativePathToFile(&s)?; let r = self.readLinesFromFile_STRVEC(&s)?; self.pushStrvec(r) }
            FILE_NAMES_STRVEC_ => { let s = self.un_archivo("the file pattern", "the file path and pattern")?; self.nombres_de_archivo(&s, p::fileNames_STRVEC) }
            FOLDER_NAMES_STRVEC_ => { let s = self.un_archivo("the file pattern", "the folder path")?; self.nombres_de_archivo(&s, p::folderNames_STRVEC) }
            FILE_NAMES_CASE_INSENSITIVE_STRVEC_ => { let s = self.un_archivo("the file pattern", "the file path and pattern")?; self.nombres_de_archivo(&s, p::fileNames_caseInsensitive_STRVEC) }
            FOLDER_NAMES_CASE_INSENSITIVE_STRVEC_ => { let s = self.un_archivo("the file pattern", "the folder path")?; self.nombres_de_archivo(&s, p::folderNames_caseInsensitive_STRVEC) }
            SPLIT_BY_WHITESPACE_STRVEC_ => {
                req!(self.narg() == 1.0, "The function “splitByWhitespace$#” requires one argument, namely the string to split.");
                match self.pop() { Texto(s) => self.pushStrvec(p::splitByWhitespace_STRVEC(&s)?), x => throw(format!("The argument of the function “splitByWhitespace$#” should be a string, not {}.", x.whichText())) }
            }
            SPLIT_BY_STRVEC_ => {
                req!(self.narg() == 2.0, "The function “splitBy$#” requires two arguments, namely the string to split and the separator.");
                let (sep, s) = (self.pop(), self.pop());
                let Texto(s) = s else { return throw(format!("The first argument of the function “splitBy$#” should be a string, not {}.", s.whichText())) };
                let Texto(sep) = sep else { return throw("The second argument of the function “splitBy$#” (the separator) should be a string, not a string.") }; // el original nombra el otro argumento
                self.pushStrvec(p::splitBy_STRVEC(&s, &sep)?)
            }
            LOWER_CASE_STR_ => { let s = self.un_texto()?; self.pushString(p::lowerCase_STR(&s)?) }
            LOWER_CAMEL_CASE_STR_ => { let s = self.un_texto()?; self.pushString(p::lowerCamelCase_STR(&s)?) }
            LOWER_SNAKE_CASE_STR_ => { let s = self.un_texto()?; self.pushString(p::lowerSnakeCase_STR(&s)?) }
            UPPER_CASE_STR_ => { let s = self.un_texto()?; self.pushString(p::upperCase_STR(&s)?) }
            UPPER_CAMEL_CASE_STR_ => { let s = self.un_texto()?; self.pushString(p::upperCamelCase_STR(&s)?) }
            UPPER_SNAKE_CASE_STR_ => { let s = self.un_texto()?; self.pushString(p::upperSnakeCase_STR(&s)?) }
            VEC_CELL_ | STRVEC_CELL_ => {
                let v = self.parse[k].variable();
                let v = v.borrow();
                let n = if symbol == VEC_CELL_ { v.numericVectorValue.len() } else { v.stringArrayValue.len() };
                let i = indice(self.pop(), "vector", "element", "index", n, "element", "elements")?;
                if symbol == VEC_CELL_ { self.pushNumber(v.numericVectorValue[i - 1]) } else { self.pushString(v.stringArrayValue[i - 1].as_str()) }
            }
            MAT_CELL_ => {
                let v = self.parse[k].variable();
                let v = v.borrow();
                let m = &v.numericMatrixValue;
                let c = indice(self.pop(), "matrix", "column", "column index", m.ncol, "column", "columns")?;
                let r = indice(self.pop(), "matrix", "row", "row index", m.nrow, "row", "rows")?;
                self.pushNumber(m[(r, c)])
            }
            INDEXED_NUMERIC_VARIABLE_ | INDEXED_STRING_VARIABLE_ => {
                let args = self.args()?;
                req!(!args.is_empty(), "Indexed variables require at least one index.");
                let mut nombre = format!("{}[", self.parse[k].string());
                for (i, a) in args.iter().enumerate() {
                    match a { Numero(x) => nombre += &d(*x), Texto(s) => nombre += &format!("\"{s}\""), a => return throw(format!("In indexed variables, the index should be a number or a string, not {}.", a.whichText())) }
                    nombre.push(if i + 1 == args.len() { ']' } else { ',' });
                }
                let Some(v) = self.interprete().borrow().hasVariable(&nombre) else { return throw(format!("Undefined indexed variable «{nombre}».")) };
                let v = v.borrow();
                if symbol == INDEXED_NUMERIC_VARIABLE_ { self.pushNumber(v.numericValue) } else { self.pushString(v.stringValue.as_str()) }
            }
            LENGTH_ => { let s = self.texto1()?; self.pushNumber(s.chars().count() as f64) }
            STRING_TO_NUMBER_ => { let s = self.texto1()?; self.pushNumber(ftoa::atof(&s)) }
            FILE_READABLE_ => { let s = self.texto1()?; let f = self.relativePathToFile(&s)?; self.pushBool(self.anfitrion.archivo_legible(&f)) }
            FOLDER_EXISTS_ => { let s = self.texto1()?; let f = self.relativePathToFolder(&s)?; self.pushBool(self.anfitrion.carpeta_existe(&f)) }
            TRY_TO_WRITE_FILE_ | TRY_TO_APPEND_FILE_ => {
                self.fuera_de_manuales()?;
                let s = self.texto1()?;
                let f = self.relativePathToFile(&s)?;
                let anexa = symbol == TRY_TO_APPEND_FILE_;
                self.Melder_checkTrust(&format!("try to {} to the file\n“{f}”", if anexa { "append" } else { "write" }))?;
                self.pushBool(self.anfitrion.prueba_a_escribir(&f, anexa))
            }
            DATE_STR_ => self.pushString(p::date_STR()?),
            DATE_UTC_STR_ => self.pushString(p::date_utc_STR()?),
            DATE_ISO_STR_ => self.pushString(p::date_iso_STR()?),
            DATE_UTC_ISO_STR_ => self.pushString(p::date_utc_iso_STR()?),
            DATE_VEC_ => self.pushVec(p::date_VEC()?),
            DATE_UTC_VEC_ => self.pushVec(p::date_utc_VEC()?),
            INFO_STR_ => { let s = self.Melder_getInfo().to_string(); self.pushString(s) }
            LEFT_STR_ | RIGHT_STR_ => {
                let (f, nombre): (fn(&str, i64) -> R<String>, _) = if symbol == LEFT_STR_ { (p::left_STR, "left$") } else { (p::right_STR, "right$") };
                let n = self.narg();
                if n == 1.0 {
                    if let Texto(s) = self.pop() { return self.pushString(f(&s, 1)?); }
                    throw(format!("The function “{nombre}” requires a string (or a string and a number)."))
                } else if n == 2.0 {
                    let (n, s) = (self.pop(), self.pop());
                    if let (Texto(s), Numero(n)) = (&s, &n) { return self.pushString(f(s, Melder_iround(*n)?)?); }
                    throw(format!("The function “{nombre}” requires a string and a number (or a string only)."))
                } else { throw(format!("The function “{nombre}” requires one or two arguments: a string and optionally a number.")) }
            }
            MID_STR_ => {
                let n = self.narg();
                if n == 2.0 {
                    let (i, s) = (self.pop(), self.pop());
                    if let (Texto(s), Numero(i)) = (&s, &i) { return self.pushString(p::mid_STR(s, Melder_iround(*i)?, 1)?); }
                    throw("The function “mid$” requires a string and a number (or two).")
                } else if n == 3.0 {
                    let (n, i, s) = (self.pop(), self.pop(), self.pop());
                    if let (Texto(s), Numero(i), Numero(n)) = (&s, &i, &n) { return self.pushString(p::mid_STR(s, Melder_iround(*i)?, Melder_iround(*n)?)?); }
                    throw("The function “mid$” requires a string and two numbers (or one).")
                } else { throw("The function “mid$” requires two or three arguments.") }
            }
            PAD_LEFT_STR_ => self.do_pad(p::padLeft_STR),
            PAD_RIGHT_STR_ => self.do_pad(p::padRight_STR),
            PAD_OR_TRUNCATE_LEFT_STR_ => self.do_pad(p::padOrTruncateLeft_STR),
            PAD_OR_TRUNCATE_RIGHT_STR_ => self.do_pad(p::padOrTruncateRight_STR),
            TRUNCATE_LEFT_STR_ | TRUNCATE_RIGHT_STR_ => {
                let nombre = self.nombre();
                if self.narg() != 2.0 { return throw(format!("The function “{nombre}” requires two arguments: a string and a number (the desired width).")); }
                let (w, s) = (self.pop(), self.pop());
                if let (Texto(s), Numero(w)) = (&s, &w) { let w = Melder_iround(*w)?; return self.pushString(if symbol == TRUNCATE_LEFT_STR_ { p::truncateLeft_STR(s, w)? } else { p::truncateRight_STR(s, w)? }); }
                throw(format!("The two arguments to “{nombre}” should be a string and a number (the desired width), not {} and {}.", s.whichText(), w.whichText()))
            }
            UNICODE_TO_BACKSLASH_TRIGRAPHS_STR_ | BACKSLASH_TRIGRAPHS_TO_UNICODE_STR_ => match self.pop() {
                Texto(s) => self.pushString(if symbol == UNICODE_TO_BACKSLASH_TRIGRAPHS_STR_ { p::Longchar_genericize(&s)? } else { p::Longchar_nativize(&s, false)? }),
                x => throw(format!("The function “unicodeToBackslashTrigraphs$” requires a string, not {}.", x.whichText())), // el mismo nombre en las dos
            },
            ENVIRONMENT_STR_ => { let s = self.texto1()?; self.pushString(std::env::var_os(&s).map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()) }
            INDEX_ | RINDEX_ | INDEX_CASE_INSENSITIVE_ | RINDEX_CASE_INSENSITIVE_ => self.do_index(symbol),
            STARTS_WITH_ | STARTS_WITH_CASE_INSENSITIVE_ | ENDS_WITH_ | ENDS_WITH_CASE_INSENSITIVE_ => {
                let (s, t) = self.dos_textos()?;
                let r = match symbol { STARTS_WITH_ => p::startsWith(&s, &t, true), STARTS_WITH_CASE_INSENSITIVE_ => p::startsWith(&s, &t, false), ENDS_WITH_ => p::endsWith(&s, &t, true), _ => p::endsWith(&s, &t, false) }?;
                self.pushBool(r)
            }
            INDEX_REGEX_ | RINDEX_REGEX_ => {
                let (s, t) = self.dos_textos()?;
                match p::index_regex(&s, &t, symbol == RINDEX_REGEX_)? { Ok(i) => self.pushNumber(i as f64), Err(m) => throw(format!("index_regex(): {m}.")) }
            }
            EXTRACT_NUMBER_ => self.do_extractNumber(),
            EXTRACT_WORD_STR_ => self.do_extractText_STR(true),
            EXTRACT_LINE_STR_ => self.do_extractText_STR(false),
            REPLACE_STR_ | REPLACE_REGEX_STR_ => {
                let (x, u, t, s) = (self.pop(), self.pop(), self.pop(), self.pop());
                let (Texto(s), Texto(t), Texto(u), Numero(x)) = (s, t, u, x) else { return throw(format!("The function “{}” requires three strings and a number.", self.nombre())) };
                if symbol == REPLACE_STR_ { return self.pushString(p::replace_STR(&s, &t, &u, Melder_iround(x)?)?); }
                match p::replace_regex_STR(&s, &t, &u, Melder_iround(x)?)? { Ok(r) => self.pushString(r), Err(m) => throw(format!("replace_regex$(): {m}.")) }
            }
            STRING_STR_ => { let x = self.numero1()?; self.pushString(d(x)) }
            HORIZONTAL_STR_ | VERTICAL_STR_ => match self.pop() {
                Textos(v) => self.pushString(if symbol == HORIZONTAL_STR_ { p::horizontal_STR(&v)? } else { p::vertical_STR(&v)? }),
                _ => throw(format!("The function “{}” requires a string array.", self.nombre())),
            },
            NUMBERS_VEC_ => match self.pop() {
                Textos(v) => self.pushVec(v.iter().map(|s| ftoa::atof(s)).collect()),
                x => throw(format!("The function “numbers#” requires a string array, not {}.", x.whichText())),
            },
            SLEEP_ => { let x = self.numero1()?; if x > 0.0 { std::thread::sleep(std::time::Duration::from_secs_f64(x)); } self.pushNumber(1.0) }
            UNICODE_ => match self.pop() { Texto(s) => self.pushNumber(s.chars().next().map_or(0.0, |c| c as u32 as f64)), x => throw(format!("The function “unicode” requires a character, not {}.", x.whichText())) },
            UNICODE_STR_ => {
                let x = self.numero1()?;
                req!(x >= 0.0 && x < 2097152.0, "A unicode number cannot be greater than 2097151.");
                req!(!(55296.0..=57343.0).contains(&x), "A unicode number cannot lie between 0xD800 and 0xDFFF. Those are “surrogates”.");
                if x < 1.0 { return self.pushString(""); }
                match char::from_u32(x as u32) { Some(c) => self.pushString(c), None => throw(format!("Pendiente de traducir: unicode$ ({}), fuera de Unicode.", d(x))) }
            }
            FIXED_STR_ => {
                let (n, x) = (self.pop(), self.pop());
                let r = match (&x, &n) {
                    (Numero(x), Numero(n)) => ftoa::fixed(*x, Melder_iround(*n)?),
                    (Vector(v), Numero(n)) => { let n = Melder_iround(*n)?; v.iter().map(|&x| ftoa::fixed(x, n) + "\n").collect() }
                    (Matriz(m), Numero(n)) => {
                        let n = Melder_iround(*n)?;
                        // Melder_fixed omite también los separadores de una matriz sin celdas.
                        if m.nrow == 0 || m.ncol == 0 {
                            String::new()
                        } else {
                            (1..=m.nrow)
                                .map(|i| m.row(i).iter().map(|&x| ftoa::fixed(x, n)).collect::<Vec<_>>().join(" "))
                                .collect::<Vec<_>>()
                                .join("\n")
                        }
                    }
                    _ => return throw(format!("The function “fixed$” requires a number or a vector or a matrix, and a number (the precision), not {} and {}.", x.whichText(), n.whichText())),
                };
                self.pushString(r)
            }
            PERCENT_STR_ | GRAPHICAL_PERCENT_STR_ | HEXADECIMAL_STR_ => {
                let (n, x) = (self.pop(), self.pop());
                let (Numero(v), Numero(n)) = (&x, &n) else { return throw(format!("The function “{}” requires two numbers (value and precision), not {} and {}.", self.nombre(), x.whichText(), n.whichText())) };
                let r = match symbol { PERCENT_STR_ => ftoa::percent(*v, Melder_iround(*n)?), GRAPHICAL_PERCENT_STR_ => ftoa::graphical_percent(*v, Melder_iround(*n)?), _ => ftoa::hexadecimal(Melder_iround(*v)?, Melder_iround(*n)?) };
                self.pushString(r)
            }
            BIG_INTEGER_STR_ => {
                let x = self.numero1()?;
                req!(!(x < -INT54_MAX || x > INT54_MAX), "bigInteger(): the number {} cannot be represented precisely as an integer.", d(x));
                self.pushString(ftoa::big_integer(if x.is_nan() { i64::MIN } else { x as i64 }))
            }
            HALF_STR_ => { let x = self.numero1()?; self.pushString(ftoa::half(x)) }
            GRAPHICAL_HALF_STR_ => { let x = self.numero1()?; self.pushString(ftoa::graphical_half(x)) }
            SINGLE_STR_ => { let x = self.numero1()?; self.pushString(ftoa::single(x)) }
            GRAPHICAL_SINGLE_STR_ => { let x = self.numero1()?; self.pushString(ftoa::graphical_single(x)) }
            DOUBLE_STR_ => { let x = self.numero1()?; self.pushString(d(x)) }
            GRAPHICAL_DOUBLE_STR_ => { let x = self.numero1()?; self.pushString(ftoa::graphical_double(x)) }
            NATURAL_LOGARITHM_STR_ => { let x = self.numero1()?; self.pushString(ftoa::natural_logarithm(x)) }
            GRAPHICAL_NATURAL_LOGARITHM_STR_ => { let x = self.numero1()?; self.pushString(ftoa::graphical_natural_logarithm(x)) }
            DELETE_FILE_ => {
                self.fuera_de_manuales()?;
                let s = self.texto1()?;
                let f = self.relativePathToFile(&s)?;
                self.Melder_checkTrust(&format!("delete the file\n“{f}”"))?;
                self.anfitrion.borra_archivo(&f)?;
                self.pushNumber(1.0)
            }
            MOVE_AND_OR_RENAME_FILE_ => {
                self.fuera_de_manuales()?;
                let (to, from) = (self.pop(), self.pop());
                let (Texto(a), Texto(b)) = (&from, &to) else { return throw(format!("The function “moveAndOrRenameFile” requires two strings, not {} and {}.", from.whichText(), to.whichText())) };
                let (a, b) = (self.relativePathToFile(a)?, self.relativePathToFile(b)?);
                self.Melder_checkTrust(&format!("move or rename the file\n“{a}” to “{b}”"))?;
                self.anfitrion.mueve_archivo(&a, &b)?;
                self.pushNumber(1.0)
            }
            CREATE_FOLDER_ | CREATE_DIRECTORY_ => {
                self.fuera_de_manuales()?;
                let s = self.texto1()?;
                let f = self.relativePathToFolder(&s)?;
                if !self.anfitrion.carpeta_existe(&f) {
                    self.Melder_checkTrust(&format!("create the {}\n“{f}”", if symbol == CREATE_FOLDER_ { "folder" } else { "directory" }))?;
                    self.anfitrion.crea_carpeta(&f)?;
                }
                self.pushNumber(1.0)
            }
            SET_WORKING_DIRECTORY_ => {
                let s = self.texto1()?;
                let f = crate::normaliza(&self.relativePathToFolder(&s)?);
                req!(self.anfitrion.carpeta_existe(&f), "Cannot find folder “{f}” (Praat itself would crash here).");
                self.pon_carpeta(f.clone());
                self.interprete().borrow_mut().workingDirectory = f;
                self.pushNumber(1.0)
            }
            VARIABLE_EXISTS_ => { let s = self.texto1()?; let r = self.interprete().borrow().hasVariable(&s).is_some(); self.pushBool(r) }
            READ_FILE_ | READ_FILE_STR_ | READ_FILE_VEC_ | READ_FILE_MAT_ => {
                let s = match self.pop() { Texto(s) => s, x => return throw(format!("The function “{}” requires a string (a file name), not {}.", self.nombre(), x.whichText())) };
                let f = self.relativePathToFile(&s)?;
                let t = self.MelderFile_readText(&f)?;
                match symbol { READ_FILE_ => self.pushNumber(ftoa::atof(&t)), READ_FILE_STR_ => self.pushString(t), READ_FILE_VEC_ => self.pushVec(p::splitByWhitespace_VEC(&t)?), _ => self.pushMat(p::splitByLinesAndWhitespace_MAT(&t)?) }
            }
            // Funciones de matrices.
            ROW_VEC_ | COL_VEC_ => {
                let (fila, a, b) = if symbol == ROW_VEC_ { (true, "row", "row") } else { (false, "col", "column") };
                let (n, m) = (self.pop(), self.pop());
                let (Matriz(m), Numero(n)) = (&m, &n) else { return throw(format!("The function “{a}#” requires a matrix and a {b} number, not {} and {}.", m.whichText(), n.whichText())) };
                let (n, max) = (Melder_iround(*n)?, if fila { m.nrow } else { m.ncol });
                req!(n >= 1 && n <= max as i64, "In the function “{a}#”, the {b} number should be between 1 and {max}.");
                let n = n as usize;
                self.pushVec(if fila { m.row(n).to_vec() } else { (1..=m.nrow).map(|i| m[(i, n)]).collect() })
            }
            INNER_ | CORRELATION_ | OUTER_MAT_ => {
                let (y, x) = (self.pop(), self.pop());
                let (Vector(a), Vector(b)) = (&x, &y) else { return throw(format!("The function “{}” requires two vectors, not {} and {}.", self.nombre(), x.whichText(), y.whichText())) };
                match symbol { INNER_ => { let n = a.len().min(b.len()); self.pushNumber(p::NUMinner(&a[..n], &b[..n])?) }, CORRELATION_ => self.pushNumber(p::NUMcorrelation(a, b)?), _ => self.pushMat(p::outer_MAT(a, b)?) }
            }
            MUL_VEC_ => {
                let (y, x) = (self.pop(), self.pop());
                match (&x, &y) {
                    (Vector(v), Matriz(m)) => {
                        req!(m.nrow == v.len(), "In the function “mul#”, the dimension of the vector and the number of rows of the matrix should be equal, not {} and {}", v.len(), m.nrow);
                        self.pushVec(p::mul_VEC_vm(v, m)?)
                    }
                    (Matriz(m), Vector(v)) => {
                        req!(m.ncol == v.len(), "In the function “mul#”, the number of columns of the matrix and the dimension of the vector should be equal, not {} and {}.", m.ncol, v.len());
                        self.pushVec(p::mul_VEC_mv(m, v)?)
                    }
                    _ => throw(format!("The function “mul#” requires a vector and a matrix, not {} and {}.", x.whichText(), y.whichText())),
                }
            }
            MUL_MAT_ | MUL_METAL_MAT_ | MUL_FAST_MAT_ | MUL_TN_MAT_ | MUL_NT_MAT_ | MUL_TT_MAT_ => {
                let (y, x) = (self.pop(), self.pop());
                let (Matriz(a), Matriz(b)) = (&x, &y) else { return throw(format!("The function “{}” requires two matrices, not {} and {}.", self.nombre(), x.whichText(), y.whichText())) };
                // Los mensajes de mul_metal## y mul_nt## nombran otra función, como en el original.
                let (nombre, ta, tb) = match symbol { MUL_FAST_MAT_ => ("mul_fast##", false, false), MUL_TN_MAT_ => ("mul_tn##", true, false), MUL_NT_MAT_ => ("mul_tn##", false, true), MUL_TT_MAT_ => ("mul_tt##", true, true), _ => ("mul##", false, false) };
                let (na, nb) = (if ta { a.nrow } else { a.ncol }, if tb { b.ncol } else { b.nrow });
                req!(na == nb, "In the function “{nombre}”, the number of {} of the first matrix and the number of {} of the second matrix should be equal, not {na} and {nb}.",
                    if ta { "rows" } else { "columns" }, if tb { "columns" } else { "rows" });
                let r = match symbol {
                    MUL_MAT_ => p::_mul_allowAllocation_MAT_out(a, b), MUL_METAL_MAT_ => p::MATmul_forceMetal_(a, b), MUL_FAST_MAT_ => p::mul_fast_MAT(a, b),
                    MUL_TN_MAT_ => p::mul_allowAllocation_MAT(&transpuesta(a), b), MUL_NT_MAT_ => p::mul_allowAllocation_MAT(a, &transpuesta(b)), _ => p::mul_allowAllocation_MAT(&transpuesta(a), &transpuesta(b)),
                }?;
                self.pushMat(r)
            }
            TRANSPOSE_MAT_ | ROW_SUMS_VEC_ | COLUMN_SUMS_VEC_ => match self.pop() {
                Matriz(m) => match symbol { TRANSPOSE_MAT_ => self.pushMat(transpuesta(&m)), ROW_SUMS_VEC_ => self.pushVec(p::rowSums_VEC(&m)?), _ => self.pushVec(p::columnSums_VEC(&m)?) },
                x => throw(format!("The function “{}” requires a matrix, not {}.", self.nombre(), x.whichText())),
            },
            REPEAT_VEC_ => {
                let (n, x) = (self.pop(), self.pop());
                if let (Vector(v), Numero(n)) = (&x, &n) { let veces = Melder_iround(*n)?; if veces.saturating_mul(v.len() as i64) < 0 { return Err(praat_melder::error::_private_Melder_assert("melder_tensor.h", 214, "givenSize >= 0")); } let mut r = alloc::newVECraw::<f64>(veces.saturating_mul(v.len() as i64))?; for (x, y) in r.iter_mut().zip(v.iter().cycle()) { *x = *y } return self.pushVec(r); }
                throw(format!("The function “repeat#” requires a vector and a number, not {} and {}.", x.whichText(), n.whichText()))
            }
            ROW_INNERS_VEC_ => {
                let (y, x) = (self.pop(), self.pop());
                let (Matriz(a), Matriz(b)) = (&x, &y) else { return throw(format!("The function “rowInners#” requires two matrices, not {} and {}.", x.whichText(), y.whichText())) };
                req!(a.nrow == b.nrow && a.ncol == b.ncol, "In the function rowInners#, the two matrices should have the same shape, not {}x{} and {}x{}", a.nrow, a.ncol, b.nrow, b.ncol);
                self.pushVec(p::rowInners_VEC(a, b)?)
            }
            SOLVE_VEC_ => {
                let (y, x) = (self.pop(), self.pop());
                let (Matriz(a), Vector(b)) = (&x, &y) else { return throw(format!("The function “solve#” requires a matrix and a vector, not {} and {}.", x.whichText(), y.whichText())) };
                req!(a.nrow == b.len(), "In the function “solve#”, the number of rows of the matrix and the dimension of the vector should be equal, not {} and {}", a.nrow, b.len());
                self.pushVec(p::solve_VEC(a, b, f64::EPSILON * b.len() as f64)?)
            }
            SOLVE_MAT_ => {
                let (y, x) = (self.pop(), self.pop());
                let (Matriz(a), Matriz(b)) = (&x, &y) else { return throw(format!("The function “solve##” requires two matrices, not {} and {}.", x.whichText(), y.whichText())) };
                req!(a.nrow == b.nrow, "In the function “solve##”, the two matrices should have the same number of rows, not {} and {}", a.nrow, b.nrow);
                self.pushMat(p::solve_MAT(a, b, f64::EPSILON * a.nrow as f64 * a.ncol as f64)?)
            }
            SOLVE_WEAKLYCONSTRAINED_VEC_ => {
                let (del, alp, y, x) = (self.pop(), self.pop(), self.pop(), self.pop());
                let (Matriz(a), Vector(b), Numero(alpha), Numero(delta)) = (&x, &y, &alp, &del) else {
                    return throw(format!("The function “solveWeaklyConstrained#” requires a matrix, a vector, and two numbers not {}, {}, {} and {}.", x.whichText(), y.whichText(), alp.whichText(), del.whichText()));
                };
                req!(a.nrow == b.len(), "In the function “solveWeaklyConstrained#”, the number of rows of the matrix and the dimension of the vector should be equal, not {} and {}", a.nrow, b.len());
                req!(*alpha >= 0.0, "Argument 3, the weight coefficient of the penalty function should not be negative.");
                req!(*delta >= 0.0, "Argument 4, the squared length of the solution vector should not be negative.");
                self.pushVec(p::solveWeaklyConstrainedLinearRegression_VEC(a, b, *alpha, *delta)?)
            }
            TENSOR_LITERAL_ => self.do_tensorLiteral(),
            TENSOR_LITERAL_CELL_ => self.do_tensorLiteralCell(),
            // Flujo.
            TRUE_ => self.pushNumber(1.0),
            FALSE_ => self.pushNumber(0.0),
            IFTRUE_ => self.condicion(true),
            IFFALSE_ => self.condicion(false),
            GOTO_ => { self.salta(); Ok(()) }
            LABEL_ => Ok(()),
            VARIABLE_REFERENCE_ => { let v = self.parse[k].variable(); self.mete(Variable(v)) }
            DECREMENT_AND_ASSIGN_ => {
                let (x, v) = (self.pop(), self.pop());
                if let (Numero(x), Variable(v)) = (x, &v) { v.borrow_mut().numericValue = x - 1.0; }
                self.mete(v)
            }
            INCREMENT_GREATER_GOTO_ => {
                let n = self.pila.len();
                if let [Variable(v), Numero(fin)] = &self.pila[n.saturating_sub(2)..] {
                    let mut v = v.borrow_mut();
                    v.numericValue += 1.0;
                    if v.numericValue > *fin { drop(v); self.salta(); }
                    return Ok(());
                }
                throw("Assertion failed: sumOver.") // Melder_assert del original
            }
            ADD_3DOWN_ => {
                let x = self.pop();
                let n = self.pila.len();
                if let (Numero(x), Some(Numero(s))) = (x, self.pila.get_mut(n.wrapping_sub(3))) { *s += x; return Ok(()); }
                throw("Assertion failed: sumOver.")
            }
            POP_2_ => { self.pop(); self.pop(); Ok(()) }
            STRING_ => { let s = self.parse[k].string().to_string(); self.pushString(s) }
            NUMERIC_VARIABLE_ => { let v = self.parse[k].variable(); let x = v.borrow().numericValue; self.pushNumber(x) }
            NUMERIC_VECTOR_VARIABLE_ => { let v = self.parse[k].variable(); let x = v.borrow().numericVectorValue.clone(); self.mete(Vector(x)) }
            NUMERIC_MATRIX_VARIABLE_ => { let v = self.parse[k].variable(); let x = v.borrow().numericMatrixValue.clone(); self.mete(Matriz(x)) }
            STRING_VARIABLE_ => { let v = self.parse[k].variable(); let x = v.borrow().stringValue.clone(); self.pushString(x) }
            STRING_ARRAY_VARIABLE_ => { let v = self.parse[k].variable(); let x = v.borrow().stringArrayValue.clone(); self.mete(Textos(x)) }
            _ => self.instruccion2(symbol, row, col),
        }
    }

    // Comparaciones.
    fn do_eq(&mut self, igual: bool) -> R<()> {
        let (y, x) = (self.pop(), self.pop());
        let r = match (&x, &y) {
            (Numero(x), Numero(y)) => NUMequal(*x, *y),
            (Texto(x), Texto(y)) => x == y,
            (Vector(x), Vector(y)) => vec_equal(x, y),
            (Matriz(x), Matriz(y)) => x.nrow == y.nrow && x.ncol == y.ncol && vec_equal(&x.cells, &y.cells),
            (Textos(x), Textos(y)) => x == y,
            _ => return throw(format!("Cannot compare ({}) {} to {}.", if igual { "=" } else { "<>" }, x.whichText(), y.whichText())),
        };
        self.pushBool(r == igual)
    }
    /// `ambos`: resultado cuando los dos son indefinidos.
    fn compara(&mut self, signo: &str, f: fn(std::cmp::Ordering) -> bool, ambos: bool) -> R<()> {
        let (y, x) = (self.pop(), self.pop());
        let r = match (&x, &y) {
            (Numero(x), Numero(y)) => match (def(*x), def(*y)) { (true, true) => f(x.partial_cmp(y).unwrap()), (false, false) => ambos, _ => false },
            (Texto(x), Texto(y)) => f(x.cmp(y)),
            _ => return throw(format!("Cannot compare ({signo}) {} to {}.", x.whichText(), y.whichText())),
        };
        self.pushBool(r)
    }

    // Aritmética. Los números se escriben sin normalizar los infinitos, como en el original.
    /// Lo común a do_add, do_sub y do_mul; None si los tipos no encajan.
    fn operador(&mut self, x: Stackel, y: Stackel, op: Operador) -> R<Option<(Stackel, Stackel)>> {
        let f = op.f;
        let ing = op.ing;
        let r = match (x, y) {
            (Numero(x), Numero(y)) => Numero(f(x, y)),
            (Numero(x), Vector(mut y)) => { Rc::make_mut(&mut y).iter_mut().for_each(|y| *y = f(x, *y)); Vector(y) }
            (Numero(x), Matriz(mut y)) => { Rc::make_mut(&mut y).cells.iter_mut().for_each(|y| *y = f(x, *y)); Matriz(y) }
            (Vector(mut x), Numero(y)) => { Rc::make_mut(&mut x).iter_mut().for_each(|x| *x = f(*x, y)); Vector(x) }
            (Matriz(mut x), Numero(y)) => { Rc::make_mut(&mut x).cells.iter_mut().for_each(|x| *x = f(*x, y)); Matriz(x) }
            (Vector(mut x), Vector(y)) => {
                req!(x.len() == y.len(), "When {ing} vectors, their numbers of elements should be equal, instead of {} and {}.", x.len(), y.len());
                Rc::make_mut(&mut x).iter_mut().zip(y.iter()).for_each(|(x, &y)| *x = f(*x, y));
                Vector(x)
            }
            (Vector(x), Matriz(mut y)) => {
                req!(y.nrow == x.len(), "When {ing} a {}, the matrix’s number of rows should be equal to the vector’s size, instead of {} and {}.",
                    match ing { "adding" => "matrix to a vector", "subtracting" => "matrix from a vector", _ => "vector with a matrix" }, y.nrow, x.len());
                let m = Rc::make_mut(&mut y);
                for i in 1..=m.nrow { let xi = x[i - 1]; m.row_mut(i).iter_mut().for_each(|y| *y = f(xi, *y)); }
                Matriz(y)
            }
            (Matriz(mut x), Matriz(y)) => {
                req!(x.nrow == y.nrow, "When {ing} matrices, their numbers of rows should be equal, instead of {} and {}.", x.nrow, y.nrow);
                req!(x.ncol == y.ncol, "When {ing} matrices, their numbers of columns should be equal, instead of {} and {}.", x.ncol, y.ncol);
                Rc::make_mut(&mut x).cells.iter_mut().zip(&y.cells).for_each(|(x, &y)| *x = f(*x, y));
                Matriz(x)
            }
            (Matriz(mut x), Vector(y)) => {
                if x.ncol != y.len() {
                    let (n, c) = (y.len(), x.ncol);
                    return throw(match ing {
                        "adding" => format!("Cannot add a vector with {n} elements to a matrix with {c} columns. These numbers should be equal."),
                        "subtracting" => format!("Cannot subtract a vector with {n} elements from a matrix with {c} columns. These numbers should be equal."),
                        _ => format!("When multiplying a matrix with a vector, the vector’s size should be equal to the matrix’s number of columns, instead of {n} and {c}."),
                    });
                }
                let m = Rc::make_mut(&mut x);
                for i in 1..=m.nrow { m.row_mut(i).iter_mut().zip(y.iter()).for_each(|(x, &y)| *x = f(*x, y)); }
                Matriz(x)
            }
            (x, y) => return Ok(Some((x, y))),
        };
        self.mete(r)?;
        Ok(None)
    }
    fn do_add(&mut self) -> R<()> {
        let (y, x) = (self.pop(), self.pop());
        match self.operador(x, y, SUMA)? {
            None => Ok(()),
            Some((Texto(x), Texto(y))) => self.pushString(x + &y),
            Some((x, y)) => throw(format!("Cannot add {} to {}.", y.whichText(), x.whichText())),
        }
    }
    fn do_sub(&mut self) -> R<()> {
        let (y, x) = (self.pop(), self.pop());
        match self.operador(x, y, RESTA)? {
            None => Ok(()),
            Some((Texto(x), Texto(y))) => self.pushString(x.strip_suffix(y.as_str()).map(String::from).unwrap_or(x)),
            Some((x, y)) => throw(format!("Cannot subtract (-) {} from {}.", y.whichText(), x.whichText())),
        }
    }
    fn do_mul(&mut self) -> R<()> {
        let (y, x) = (self.pop(), self.pop());
        match self.operador(x, y, PRODUCTO)? { None => Ok(()), Some((x, y)) => throw(format!("Cannot multiply (*) {} by {}.", x.whichText(), y.whichText())) }
    }
    fn do_rdiv(&mut self) -> R<()> {
        let (y, x) = (self.pop(), self.pop());
        match (&x, &y) {
            (Numero(x), Numero(y)) => self.pushNumber(x / y),
            (Vector(a), Vector(b)) => {
                req!(a.len() == b.len(), "When dividing vectors, their numbers of elements should be equal, instead of {} and {}.", a.len(), b.len());
                self.pushVec(a.iter().zip(b.iter()).map(|(x, y)| x / y).collect())
            }
            (Vector(a), Numero(y)) => { req!(*y != 0.0, "Cannot divide (/) a numeric vector by zero."); self.pushVec(a.iter().map(|x| x / y).collect()) }
            _ => throw(format!("Cannot divide (/) {} by {}.", x.whichText(), y.whichText())),
        }
    }

    // Plantillas de funciones.
    fn fun_num(&mut self, n: &str, f: F1, m: &str) -> R<()> {
        match self.pop() {
            Numero(x) => self.pushNumber(f(x)?),
            Vector(_) => throw(format!("The function {n} requires a numeric argument, not a vector. Did you mean to use {n}# instead?")),
            Matriz(_) => throw(format!("The function {n} requires a numeric argument, not a matrix. Did you mean to use {n}## instead?")),
            x => throw(format!("{m}{}. The function {n} requires a numeric argument.", x.whichText())),
        }
    }
    fn fun_vec(&mut self, n: &str, f: F1) -> R<()> {
        match self.pop() {
            Vector(mut v) => { for x in Rc::make_mut(&mut v) { *x = if def(*x) { f(*x)? } else { f64::NAN }; } self.mete(Vector(v)) }
            x => throw(format!("The function {n}# requires a vector argument, not {}.", x.whichText())),
        }
    }
    fn fun_mat(&mut self, n: &str, f: F1) -> R<()> {
        match self.pop() {
            Matriz(mut v) => { for x in &mut Rc::make_mut(&mut v).cells { *x = if def(*x) { f(*x)? } else { f64::NAN }; } self.mete(Matriz(v)) }
            x => throw(format!("The function {n}## requires a matrix argument, not {}.", x.whichText())),
        }
    }
    fn do_function_n_n(&mut self, f: F1) -> R<()> {
        match self.pop() {
            Numero(x) => { let r = if def(x) { f(x)? } else { f64::NAN }; self.pushNumber(r) }
            x => throw(format!("The function {} requires a numeric argument, not {}.", self.nombre(), x.whichText())),
        }
    }
    fn do_function_dd_d(&mut self, f: F2) -> R<()> {
        let (y, x) = (self.pop(), self.pop());
        if let (Numero(x), Numero(y)) = (&x, &y) { let r = if def(*x) && def(*y) { f(*x, *y)? } else { f64::NAN }; return self.pushNumber(r); }
        throw(format!("The function {} requires two numeric arguments, not {} and {}.", self.nombre(), x.whichText(), y.whichText()))
    }
    fn do_function_ddd_d(&mut self, f: fn(f64, f64, f64) -> R<f64>) -> R<()> {
        let (z, y, x) = (self.pop(), self.pop(), self.pop());
        if let (Numero(x), Numero(y), Numero(z)) = (&x, &y, &z) { let r = if def(*x) && def(*y) && def(*z) { f(*x, *y, *z)? } else { f64::NAN }; return self.pushNumber(r); }
        throw(format!("The function {} requires three numeric arguments, not {}, {}, and {}.", self.nombre(), x.whichText(), y.whichText(), z.whichText()))
    }
    fn resume_datos(&mut self, que: &str, f: fn(&[f64]) -> R<f64>, g: Option<fn(&MAT) -> R<f64>>) -> R<()> {
        let x = self.pop();
        match (&x, g) {
            (Vector(v), _) => self.pushNumber(f(v)?),
            (Matriz(m), Some(g)) => self.pushNumber(g(m)?),
            _ => throw(format!("Cannot compute {que} of {}.", x.whichText())),
        }
    }
    /// `entera`: la versión para randomInteger# no comprueba el tercer argumento (en el original daría un número sin sentido).
    fn do_function_VECdd_d(&mut self, f: F2, _entera: bool) -> R<()> {
        req!(self.narg() == 3.0, "The function {} requires three arguments.", self.nombre());
        let (y, x, a) = (self.pop(), self.pop(), self.pop());
        let n = match &a { Numero(_) | Vector(_) if matches!((&x, &y), (Numero(_), Numero(_))) => Some(match &a { Numero(n) => tamano(*n)?, Vector(v) => v.len(), _ => 0 }), _ => None };
        if let (Some(n), Numero(x), Numero(y)) = (n, &x, &y) { let r = (0..n).map(|_| f(*x, *y)).collect::<R<Vec<_>>>()?; return self.pushVec(r); }
        throw(format!("The function {} requires either three numeric arguments, or one vector argument and two numeric arguments, not {}, {} and {}.", self.nombre(), a.whichText(), x.whichText(), y.whichText()))
    }
    fn do_function_MATdd_d(&mut self, f: F2, entera: bool) -> R<()> {
        let n = self.narg();
        let llena = |r: usize, c: usize, x: f64, y: f64| -> R<MAT> { Ok(MAT { nrow: r, ncol: c, cells: (0..r * c).map(|_| f(x, y)).collect::<R<Vec<_>>>()? }) };
        if entera { req!(n == 3.0, "The function {} requires three arguments.", self.nombre()); }
        if n == 3.0 {
            let (y, x, m) = (self.pop(), self.pop(), self.pop());
            if let (Matriz(m), Numero(x), Numero(y)) = (&m, &x, &y) { return self.pushMat(llena(m.nrow, m.ncol, *x, *y)?); }
            throw(format!("The function {} requires one matrix argument and two numeric arguments, not {}, {} and {}.", self.nombre(), m.whichText(), x.whichText(), y.whichText()))
        } else if n == 4.0 {
            let (y, x, c, r) = (self.pop(), self.pop(), self.pop(), self.pop());
            if let (Numero(r), Numero(c), Numero(x), Numero(y)) = (&r, &c, &x, &y) { return self.pushMat(llena(tamano(*r)?, tamano(*c)?, *x, *y)?); }
            throw(format!("The function {} requires four numeric arguments, not {}, {}, {} and {}.", self.nombre(), r.whichText(), c.whichText(), x.whichText(), y.whichText()))
        } else { throw(format!("The function {} requires three or four arguments.", self.nombre())) }
    }
    /// Todos los argumentos números; `que` completa "should be a number…" de cada uno.
    fn numeros(&mut self, que: &[&str]) -> R<Vec<f64>> {
        let (n, nombre) = (que.len(), self.nombre());
        req!(self.narg() == n as f64, "The function “{nombre}” requires {} arguments.", if n == 2 { "two" } else { "three" });
        let mut a: Vec<_> = (0..n).map(|_| self.pop()).collect();
        a.reverse();
        a.iter().enumerate().map(|(i, x)| match x { Numero(x) => Ok(*x), x => throw(format!("In the function “{nombre}”, the {} argument should be a number{}, not {}.", ["first", "second", "third"][i], que[i], x.whichText())) }).collect()
    }
    fn vec_vec(&mut self, f: fn(&[f64]) -> R<Vec<f64>>) -> R<()> {
        req!(self.narg() == 1.0, "The function “{}” requires one argument, namely a vector.", self.nombre());
        match self.pop() { Vector(v) => self.pushVec(f(&v)?), x => throw(format!("The argument of the function “{}” should be a numeric vector, not {}.", self.nombre(), x.whichText())) }
    }
    fn strvec_strvec(&mut self, f: fn(&[String]) -> R<Vec<String>>) -> R<()> {
        req!(self.narg() == 1.0, "The function “{}” requires one argument, namely a string array.", self.nombre());
        match self.pop() { Textos(v) => self.pushStrvec(f(&v)?), x => throw(format!("The argument of the function “{}” should be a string array, not {}.", self.nombre(), x.whichText())) }
    }
    fn un_archivo(&mut self, a: &str, b: &str) -> R<String> {
        req!(self.narg() == 1.0, "The function “{}” requires one argument, namely {a}.", self.nombre());
        match self.pop() { Texto(s) => Ok(s), x => throw(format!("The argument of the function “{}” should be a string (namely {b}), not {}.", self.nombre(), x.whichText())) }
    }
    /// Función con lista de argumentos que admite uno solo, un texto (lowerCase$, hash…).
    fn un_texto(&mut self) -> R<String> {
        let n = self.narg();
        req!(n == 1.0, "The function “{}” requires 1 argument, not {}.", self.nombre(), d(n));
        self.texto1()
    }
    fn texto1(&mut self) -> R<String> { match self.pop() { Texto(s) => Ok(s), x => throw(format!("The function “{}” requires a string, not {}.", self.nombre(), x.whichText())) } }
    fn numero1(&mut self) -> R<f64> { match self.pop() { Numero(x) => Ok(x), x => throw(format!("The function “{}” requires a number, not {}.", self.nombre(), x.whichText())) } }
    fn dos_textos(&mut self) -> R<(String, String)> {
        let (t, s) = (self.pop(), self.pop());
        match (s, t) { (Texto(s), Texto(t)) => Ok((s, t)), (s, t) => throw(format!("The function “{}” requires two strings, not {} and {}.", self.nombre(), s.whichText(), t.whichText())) }
    }
    fn do_pad(&mut self, f: fn(&str, i64, &str) -> R<String>) -> R<()> {
        let (n, nombre) = (self.narg(), self.nombre());
        if n == 2.0 {
            let (w, s) = (self.pop(), self.pop());
            if let (Texto(s), Numero(w)) = (&s, &w) { return self.pushString(f(s, Melder_iround(*w)?, " ")?); }
            throw(format!("The two arguments to “{nombre}” should be a string and a number (the desired width), not {} and {}.", s.whichText(), w.whichText()))
        } else if n == 3.0 {
            let (q, w, s) = (self.pop(), self.pop(), self.pop());
            if let (Texto(s), Numero(w), Texto(q)) = (&s, &w, &q) { return self.pushString(f(s, Melder_iround(*w)?, q)?); }
            throw(format!("The three arguments to “{nombre}” should be a string, a number (the desired width), and a string (the pad), not {}, {} and {}.", s.whichText(), w.whichText(), q.whichText()))
        } else { throw(format!("The function “{nombre}” requires two or three arguments (a string, a number, and an optional pad string).")) }
    }

    // Evaluación y órdenes.
    fn do_evaluate(&mut self, symbol: i64) -> R<()> {
        let texto = symbol == EVALUATE_STR_ || symbol == EVALUATE_NOCHECK_STR_;
        let nombre = self.nombre();
        let e = match self.pop() { Texto(s) => s, x => return throw(format!("The argument of the function “{nombre}” should be a string with a {} expression, not {}", if texto { "string" } else { "numeric" }, x.whichText())) };
        let i = self.interprete();
        let nocheck = symbol == EVALUATE_NOCHECK_ || symbol == EVALUATE_NOCHECK_STR_;
        if texto {
            let r = self.Interpreter_stringExpression(&i, &e);
            self.pushString(if nocheck { r.unwrap_or_default() } else { r? })
        } else {
            let r = self.Interpreter_numericExpression(&i, &e);
            self.pushNumber(if nocheck { r.unwrap_or(f64::NAN) } else { r? })
        }
    }
    pub fn fuera_de_manuales(&self) -> R<()> {
        if self.anfitrion.efectos_permitidos() { return Ok(()); }
        throw(format!("The function “{}” is not available inside manuals.", self.nombre().replace("runSystem_nocheck", "runSystem").replace("optionMenu", "optionmenu")))
    }
    fn do_do(&mut self, texto: bool) -> R<()> {
        let nombre = if texto { "do$" } else { "do" };
        let n = self.narg();
        if n < 1.0 { return throw(format!("The function “{nombre}” requires at least one argument, namely a menu command.")); }
        let n = Melder_iround(n)? as usize;
        let mut args = self.pila.split_off(self.pila.len().saturating_sub(n));
        let command = match args.remove(0) { Texto(s) => s, x => return throw(format!("The first argument of the function “{nombre}” should be a string, namely a menu command, and not {}.", x.whichText())) };
        let i = self.interprete();
        if let Some(editor) = self.editor_activo(&i) {
            let a = self.anfitrion.clone();
            let args = crate::anfitrion::Argumentos::Lista(&args);
            let (hecho, info) = self.desvia_info(if texto { "" } else { "\u{1}" }, |p| {
                a.ejecuta_orden_de_editor(p, &i, editor, &command, args)
            });
            hecho?;
            return if texto { self.pushString(info) } else { self.pushNumber(ftoa::atof(&info)) };
        }
        if !self.anfitrion.efectos_permitidos() && ["Save ", "Write ", "Append to ", "Quit"].iter().any(|x| command.starts_with(x)) {
            return throw("Commands that write files (including Quit) are not available inside manuals.");
        }
        let (r, info) = self.desvia_info(if texto { "" } else { "\u{1}" }, |s| {
            let a = s.anfitrion.clone();
            let args = crate::anfitrion::Argumentos::Lista(&args);
            Ok(a.praat_doAction(s, &command, args)? || a.praat_doMenuCommand(s, &command, args)?)
        });
        if !r? { return throw(format!("Command “{command}” not available for current selection.")); }
        if texto { return self.pushString(info); }
        if !info.starts_with('\u{1}') { return self.pushNumber(ftoa::atof(&info)); } // incluso --undefined--
        let sel: Vec<i64> = self.anfitrion.objetos().iter().filter(|o| o.seleccionado).map(|o| o.id).collect();
        self.pushNumber(if sel.len() == 1 { sel[0] as f64 } else { f64::NAN })
    }
    fn do_writeFile(&mut self, symbol: i64) -> R<()> {
        self.fuera_de_manuales()?;
        let args = self.args()?;
        let nombre = self.nombre();
        let f = match args.first() { Some(Texto(s)) => s, x => return throw(format!("The first argument of “{nombre}” should be a string (a file name), not {}.", x.map_or("a number", |x| x.whichText()))) };
        let mut texto: String = args[1..].iter().map(|a| a.como_texto()).collect();
        let linea = symbol == WRITE_FILE_LINE_ || symbol == APPEND_FILE_LINE_;
        if linea { texto.push('\n'); }
        let f = self.relativePathToFile(f)?;
        let anexa = symbol == APPEND_FILE_ || symbol == APPEND_FILE_LINE_;
        self.Melder_checkTrust(&format!("{} {} to the file\n“{f}”", if anexa { "append" } else { "save" }, if linea { "a line of text" } else { "some text" }))?;
        if anexa { self.anfitrion.anexa_texto(&f, &texto)?; } else { self.anfitrion.escribe_texto(&f, &texto)?; }
        self.pushNumber(1.0)
    }
    fn do_runScript(&mut self, symbol: i64) -> R<()> {
        let nombre = self.nombre();
        let n = Melder_iround(self.narg())?;
        if symbol == RUN_SCRIPT_WITH_FORM_ { req!(n == 1, "The function “{nombre}” requires precisely one argument, namely the file name."); }
        else { req!(n >= 1, "The function “{nombre}” requires at least one argument, namely the file name."); }
        let mut args = self.pila.split_off(self.pila.len().saturating_sub(n as usize));
        let nombre2 = if symbol == RUN_NOTEBOOK_ { "runNotebook" } else { "runScript" };
        let f = match args.remove(0) { Texto(s) => s, x => return throw(format!("The first argument to “{nombre2}” should be a string (the file name), not {}", x.whichText())) };
        self.theLevel += 1;
        if self.theLevel > MAXIMUM_NUMBER_OF_LEVELS {
            self.theLevel -= 1;
            // Con runScript el original no avisa aquí: lo hace la pila de intérpretes, con el nivel sin subir.
            if symbol != RUN_SCRIPT_ { return throw(format!("Cannot call {nombre}() more than {MAXIMUM_NUMBER_OF_LEVELS} levels deep.")); }
            let r = self.praat_runScript(&f, &args);
            self.theLevel -= 1;
            r?;
            return self.pushNumber(1.0);
        }
        let r = match symbol {
            RUN_SCRIPT_ => self.praat_runScript(&f, &args),
            RUN_SCRIPT_WITH_FORM_ => self.praat_runScriptWithForm(&f),
            _ => self.praat_runNotebook(&f),
        };
        self.theLevel -= 1;
        r?;
        self.pushNumber(1.0)
    }
    fn do_runSystem(&mut self, symbol: i64) -> R<()> {
        self.fuera_de_manuales()?;
        let nombre = self.nombre();
        let args = self.args()?;
        let solo_texto = |a: &Stackel| match a { Numero(x) => d(*x), Texto(s) => s.clone(), _ => String::new() };
        if symbol == RUN_SUBPROCESS_ || symbol == RUN_SUBPROCESS_STR_ {
            let Some(Texto(c)) = args.first() else { return throw(format!("The first argument to “{nombre}” should be a command name.")) };
            let a: Vec<String> = args[1..].iter().map(solo_texto).collect();
            self.Melder_checkTrust(&format!("run the subprocess command:\n“{c} {}”", a.join("˰")))?;
            let r = if self.asincrono > 0 { self.anfitrion.lanza(c, Some(&a)).map(|()| String::new()) } else { self.anfitrion.subproceso(c, &a) }.context(|| format!("Command “{c}” returned error status."))?;
            return if symbol == RUN_SUBPROCESS_ { self.pushNumber(1.0) } else { self.pushString(r) };
        }
        let texto: String = args.iter().map(solo_texto).collect();
        self.Melder_checkTrust(&format!("run the system command:\n“{texto}”"))?;
        let r = if self.asincrono > 0 { self.anfitrion.lanza(&texto, None).map(|()| String::new()) } else { self.anfitrion.sistema(&texto, symbol == RUN_SYSTEM_STR_) };
        if symbol == RUN_SYSTEM_NOCHECK_ { return self.pushNumber(1.0); }
        let s = if symbol == RUN_SYSTEM_STR_ { "$" } else { "" };
        let r = r.context(|| format!("System command <<{texto}>> returned error status;\nif you want to ignore this, use `runSystem_nocheck{s}` instead of `runSystem{s}`."))?;
        if symbol == RUN_SYSTEM_ { self.pushNumber(1.0) } else { self.pushString(r) }
    }

    fn do_min_max(&mut self, nombre: &str, mezcla: &str, que: &str, f: fn(&[f64]) -> R<f64>) -> R<()> {
        let n = self.narg();
        req!(n >= 1.0, "The function “{nombre}” requires at least one argument.");
        match self.pop() {
            Numero(ultimo) => {
                let mut v = vec![ultimo; Melder_iround(n)? as usize];
                for i in (0..v.len() - 1).rev() { match self.pop() { Numero(x) => v[i] = x, x => return throw(format!("The function “{mezcla}” cannot mix a numeric argument with {}.", x.whichText())) } }
                self.pushNumber(f(&v)?)
            }
            Vector(v) => { req!(n == 1.0, "The function “{nombre}” requires exactly one vector argument."); self.pushNumber(f(&v)?) }
            x => throw(format!("Cannot compute the {que} of {}.", x.whichText())),
        }
    }
    fn do_imin_imax(&mut self, que: &str, mejor: fn(f64, f64) -> bool) -> R<()> {
        let nombre = self.nombre();
        let n = self.narg();
        req!(n >= 1.0, "The function “{nombre}” requires at least one argument.");
        match self.pop() {
            Numero(mut m) => {
                let mut r = n;
                for j in (1..Melder_iround(n)?).rev() {
                    let x = match self.pop() { Numero(x) => x, x => return throw(format!("The function “{nombre}” cannot mix a numeric argument with {}.", x.whichText())) };
                    if !def(m) || !def(x) { m = f64::NAN; r = f64::NAN; } else if mejor(x, m) { m = x; r = j as f64; }
                }
                self.pushNumber(r)
            }
            Vector(v) => {
                req!(n == 1.0, "The function “{nombre}” requires exactly one vector argument.");
                let mut r = 0;
                for i in 1..v.len() { if mejor(v[i], v[r]) { r = i; } }
                self.pushNumber(r as f64 + 1.0)
            }
            x => throw(format!("Cannot compute the {que} of {}.", x.whichText())),
        }
    }
    fn do_zero_VEC(&mut self) -> R<()> {
        let rank = Melder_iround(self.narg())?;
        req!(rank >= 1, "The function “zero#” requires an argument.");
        req!(rank <= 1, "The function “zero#” cannot have more than one argument (consider using zero##).");
        let n = match self.pop() { Numero(x) => x, x => return throw(format!("In the function “zero#”, the number of elements should be a number, not {}.", x.whichText())) };
        req!(def(n), "In the function “zero#”, the number of elements is undefined.");
        req!(n >= 0.0, "In the function “zero#”, the number of elements should not be negative.");
        self.pushVec(alloc::newVECzero(Melder_iround(n)?)?)
    }
    fn do_zero_MAT(&mut self) -> R<()> {
        req!(Melder_iround(self.narg())? == 2, "The function “zero##” requires two arguments.");
        let mut lee = |que| match self.pop() { Numero(x) => Ok(x), x => throw(format!("In the function “zero##”, the number of {que} should be a number, not {}.", x.whichText())) };
        let c = lee("columns")?;
        let r = lee("rows")?;
        for (x, que) in [(r, "rows"), (c, "columns")] { req!(def(x), "In the function “zero##”, the number of {que} is undefined."); }
        for (x, que) in [(r, "rows"), (c, "columns")] { req!(x >= 0.0, "In the function “zero##”, the number of {que} should not be negative."); }
        self.pushMat(MAT::try_zero(Melder_iround(r)? as usize, Melder_iround(c)? as usize)?)
    }
    fn do_linear_VEC(&mut self) -> R<()> {
        let narg = Melder_iround(self.narg())?;
        req!(narg == 3 || narg == 4, "The function “linear#” requires three or four arguments.");
        let mut excludeEdges = false;
        if narg == 4 { match self.pop() { Numero(x) => excludeEdges = Melder_iround(x)? != 0, x => return throw(format!("In the function “linear#”, the edge exclusion flag (fourth argument) should be a number, not {}.", x.whichText())) } }
        let (n, b, a) = (self.pop(), self.pop(), self.pop());
        let Numero(a) = a else { return throw(format!("In the function “linear#”, the minimum (first argument) should be a number, not {}.", a.whichText())) };
        req!(def(a), "Undefined minimum in the function “linear#” (first argument).");
        let Numero(b) = b else { return throw(format!("In the function “linear#”, the maximum (second argument) should be a number, not {}.", b.whichText())) };
        req!(def(b), "Undefined maximum in the function “linear#” (second argument).");
        req!(b >= a, "Maximum ({}) smaller than minimum ({}) in function “linear#”.", d(b), d(a));
        let Numero(n) = n else { return throw(format!("In the function “linear#”, the number of steps (third argument) should be a number, not {}.", n.whichText())) };
        req!(def(n), "Undefined number of steps in the function “linear#” (third argument).");
        let n = Melder_iround(n)?;
        req!(n > 0, "In the function “linear#”, the number of steps (third argument) should be positive, not {n}.");
        let mut r = alloc::newVECraw::<f64>(n)?;
        for (i, x) in (1..=n).zip(r.iter_mut()) { *x = if excludeEdges { a + (i as f64 - 0.5) * (b - a) / n as f64 } else { a + (i - 1) as f64 * (b - a) / (n - 1) as f64 }; }
        if !excludeEdges { r[n as usize - 1] = b; } // sin error de redondeo
        self.pushVec(r)
    }
    fn do_part_VEC(&mut self) -> R<()> {
        let narg = self.narg() as i64;
        req!(narg == 3, "The function “part#” requires exactly three arguments (namely a vector, a starting index, and an end index), not the {narg} given.");
        let (l, f, v) = (self.pop(), self.pop(), self.pop());
        let Vector(v) = v else { return throw(format!("The first argument of the function “part#” should be a numeric vector, not {}.", v.whichText())) };
        let Numero(f) = f else { return throw(format!("The second argument of the function “part#” should be a number (the starting index), not {}.", f.whichText())) };
        let Numero(l) = l else { return throw(format!("The third argument of the function “part#” should be a number (the end index), not {}.", l.whichText())) };
        let f = limite(f, v.len(), "part#", "second", "the starting index", "elements")?;
        let l = limite(l, v.len(), "part#", "third", "the end index", "elements")?;
        self.pushVec(if l >= f { v[f - 1..l].to_vec() } else { vec![] })
    }
    fn do_part_MAT(&mut self) -> R<()> {
        let narg = self.narg() as i64;
        req!(narg == 5, "The function “part##” requires exactly five arguments (namely a matrix, a starting row, an end row, a starting column, and an end column), not the {narg} given..");
        let mut a: Vec<_> = (0..5).map(|_| self.pop()).collect();
        a.reverse();
        let Matriz(m) = &a[0] else { return throw(format!("The first argument of the function “part##” should be a numeric matrix, not {}.", a[0].whichText())) };
        let que = [("second", "the starting row"), ("third", "the end row"), ("fourth", "the starting column"), ("fifth", "the end column")];
        let mut x = [0.0; 4];
        for i in 0..4 { let Numero(v) = a[i + 1] else { return throw(format!("The {} argument of the function “part##” should be a number ({}), not {}.", que[i].0, que[i].1, a[i + 1].whichText())) }; x[i] = v; }
        let mut k = [0; 4];
        for i in 0..4 { let (n, u) = if i < 2 { (m.nrow, "rows") } else { (m.ncol, "columns") }; k[i] = limite(x[i], n, "part##", que[i].0, que[i].1, u)?; }
        let (r, c) = ((k[1] + 1).saturating_sub(k[0]), (k[3] + 1).saturating_sub(k[2]));
        if r == 0 || c == 0 { return self.pushMat(MAT::default()); }
        let mut t = MAT::zero(r, c);
        for i in 1..=r { t.row_mut(i).copy_from_slice(&m.row(k[0] + i - 1)[k[2] - 1..k[3]]); }
        self.pushMat(t)
    }
    fn do_index(&mut self, symbol: i64) -> R<()> {
        let (t, s) = (self.pop(), self.pop());
        let insensible = symbol == INDEX_CASE_INSENSITIVE_ || symbol == RINDEX_CASE_INSENSITIVE_;
        let ultimo = symbol == RINDEX_ || symbol == RINDEX_CASE_INSENSITIVE_;
        let busca = |s: &str, t: &str| -> R<Option<usize>> { if insensible { p::str32str_caseInsensitive(s, t) } else { Ok(s.find(t).map(|i| s[..i].chars().count())) } };
        match (&s, &t) {
            (Texto(s), Texto(t)) => {
                let mut r = busca(s, t)?;
                if ultimo {
                    if t.is_empty() { return self.pushNumber(s.chars().count() as f64); }
                    while let Some(i) = r {
                        let resto: String = s.chars().skip(i + 1).collect();
                        match busca(&resto, t)? { Some(j) => r = Some(i + 1 + j), None => break }
                    }
                }
                self.pushNumber(r.map_or(0.0, |i| i as f64 + 1.0))
            }
            (Textos(v), Texto(t)) => {
                let r = match (ultimo, insensible) { (false, false) => p::NUMfindFirst(v, t), (false, true) => p::NUMfindFirst_caseInsensitive(v, t), (true, false) => p::NUMfindLast(v, t), _ => p::NUMfindLast_caseInsensitive(v, t) }?;
                self.pushNumber(r as f64)
            }
            _ => throw(format!("The function “{}” requires two strings, not {} and {}.", self.nombre(), s.whichText(), t.whichText())),
        }
    }
    fn do_extractNumber(&mut self) -> R<()> {
        let (s, t) = self.dos_textos()?;
        let Some(i) = s.find(&t) else { return self.pushNumber(f64::NAN) };
        let resto = s[i + t.len()..].trim_start_matches(crate::kar::Melder_isHorizontalOrVerticalSpace);
        if resto.is_empty() || resto.starts_with("--undefined--") { return self.pushNumber(f64::NAN); }
        let mut c = resto.chars();
        let palabra: String = c.next().into_iter().chain(c.take_while(|&k| !crate::kar::Melder_isHorizontalOrVerticalSpace(k))).collect();
        if palabra.chars().count() > 100 { let corta: String = palabra.chars().take(100).collect(); return self.pushNumber(ftoa::atof(&corta)); }
        self.pushNumber(match palabra.split_once('/') { Some((a, b)) => ftoa::atof(a) / ftoa::atof(b), None => ftoa::atof(&palabra) })
    }
    fn do_extractText_STR(&mut self, singleWord: bool) -> R<()> {
        let (s, t) = self.dos_textos()?;
        let Some(i) = s.find(&t) else { return self.pushString("") };
        let resto = &s[i + t.len()..];
        let r: String = if singleWord { resto.trim_start_matches(crate::kar::Melder_isHorizontalOrVerticalSpace).chars().take_while(|&k| crate::kar::Melder_staysWithinInk(k)).collect() }
            else { resto.chars().take_while(|&k| crate::kar::Melder_staysWithinLine(k)).collect() };
        self.pushString(r)
    }
    fn do_solveSparse_VEC(&mut self) -> R<()> {
        let n = self.narg();
        req!(n == 6.0 || n == 7.0, "The function “solveSparse#” requires six or seven arguments.");
        let mut a: Vec<_> = (0..n as usize).map(|_| self.pop()).collect();
        a.reverse();
        let inicio = if n == 7.0 { Some(a.remove(2)) } else { None };
        let (Matriz(m), Vector(y), [Numero(nz), Numero(it), Numero(tol), Numero(info)], true) = (&a[0], &a[1], &a[2..6], matches!(inicio, None | Some(Vector(_)))) else {
            return throw(format!("The function “solveSparse#” requires a matrix, a vector, and four numbers, not {}, {}, {}, {}, {} and {}", a[0].whichText(), a[1].whichText(), a[2].whichText(), a[3].whichText(), a[4].whichText(), a[5].whichText()));
        };
        req!(m.ncol > m.nrow, "The number of columns should be larger than the number of rows (sparse!).");
        req!(y.len() == m.nrow, "The number of rows in the matrix should equal the size of the vector.");
        if let Some(Vector(x)) = &inicio {
            req!(x.len() == m.ncol, "The number of columns in the matrix should equal the size of start vector.");
        }
        let (nz, it, info) = (Melder_iround(*nz)?, Melder_iround(*it)?, Melder_iround(*info)?);
        if let Some(Vector(x)) = inicio {
            let mut xs = x.to_vec();
            p::VECsolveSparse_IHT(&mut xs, m, y, nz, it, *tol, info)?;
            return self.pushVec(xs);
        }
        self.pushVec(p::solveSparse_IHT_VEC(m, y, nz, it, *tol, info)?)
    }
    fn do_solveNonnegative_VEC(&mut self) -> R<()> {
        let n = self.narg();
        req!(n == 5.0 || n == 6.0, "The function “solveNonnegative#” requires five or six arguments.");
        let mut a: Vec<_> = (0..n as usize).map(|_| self.pop()).collect();
        a.reverse();
        let k = a.len();
        let ok = matches!((&a[0], &a[1], &a[k - 3..]), (Matriz(_), Vector(_), [Numero(_), Numero(_), Numero(_)])) && (k == 5 || matches!(a[2], Vector(_)));
        if !ok {
            let t: Vec<_> = a.iter().map(|x| x.whichText()).collect();
            return throw(format!("The function “solveNonnegative#” requires a matrix, a vector, {} three numbers, not {} and {}", if k == 6 { "a vector and" } else { "and" }, t[..k - 1].join(", "), t[k - 1]));
        }
        let (Matriz(m), Vector(y), [Numero(it), Numero(tol), Numero(info)]) = (&a[0], &a[1], &a[k - 3..]) else { unreachable!() };
        let (it, info) = (Melder_iround(*it)?, Melder_iround(*info)?);
        req!(m.nrow == y.len(), "The number of rows in the matrix should equal the size of the vector.");
        if let (6, Vector(x)) = (k, &a[2]) {
            req!(x.len() == m.ncol, "The size of start vector should equal the number of columns in the matrix.");
            let mut xs = x.to_vec();
            p::VECsolveNonnegativeLeastSquaresRegression(&mut xs, m, y, it, *tol, info)?;
            return self.pushVec(xs);
        }
        self.pushVec(p::solveNonnegativeLeastSquaresRegression_VEC(m, y, it, *tol, info)?)
    }
    fn do_tensorLiteral(&mut self) -> R<()> {
        let n = Melder_iround(self.narg())? as usize;
        if n == 0 { return self.pushVec(vec![]); }
        // El tipo lo decide el último elemento.
        match self.pop() {
            Numero(u) => {
                let mut r = vec![u; n];
                for i in (0..n - 1).rev() { match self.pop() { Numero(x) => r[i] = x, x => return throw(format!("The tensor elements have to be of the same type, not {} and a number.", x.whichText())) } }
                self.pushVec(r)
            }
            Vector(u) => {
                let mut r = MAT::zero(n, u.len());
                if !u.is_empty() { r.row_mut(n).copy_from_slice(&u); }
                for i in (1..n).rev() {
                    match self.pop() {
                        Vector(v) => { req!(v.len() == u.len(), "The vectors have to be of the same size, not {} and {}", v.len(), u.len()); if !u.is_empty() { r.row_mut(i).copy_from_slice(&v); } }
                        x => return throw(format!("The tensor elements have to be of the same type, not {} and a vector.", x.whichText())),
                    }
                }
                self.pushMat(r)
            }
            Texto(u) => {
                let mut r = vec![u; n];
                for i in (0..n - 1).rev() { match self.pop() { Texto(x) => r[i] = x, x => return throw(format!("The tensor elements have to be of the same type, not {} and a string.", x.whichText())) } }
                self.pushStrvec(r)
            }
            x => throw(format!("Cannot (yet?) create a tensor containing {}.", x.whichText())),
        }
    }
    fn do_tensorLiteralCell(&mut self) -> R<()> {
        let index = self.pop();
        let n = Melder_iround(self.narg())?;
        let mut r = self.pop();
        req!(matches!(r, Numero(_) | Texto(_)), "Cannot index matrix literals.");
        let Numero(i) = index else { return throw(format!("In vector indexing, the element index should be a number, not {}.", index.whichText())) };
        req!(def(i), "The element index is undefined.");
        let i = Melder_iround(i)?;
        req!(i >= 1, "Element index out of bounds. Your index is {i}, but the index can range only from 1 to {n}.");
        req!(i <= n, "Element index out of bounds. Your index is {i}, but there are only {n} elements.");
        let tipo = if matches!(r, Numero(_)) { "a number" } else { "a string" };
        for j in (1..n).rev() {
            let x = self.pop();
            req!(x.whichText() == tipo, "The tensor elements have to be of the same type, not {} and {tipo}.", x.whichText());
            if j == i { r = x; }
        }
        match r { Numero(x) => self.pushNumber(x), x => self.mete(x) }
    }

    // Interpreter_…Expression.
    pub fn Interpreter_anyExpression(&mut self, me: &IntRef, e: &str) -> R<Resultado> { self.expresion(me, e, EXPRESSION_TYPE_UNKNOWN) }
    // Un «evaluate» dentro de la fórmula cambia el programa y el tipo esperado (Praat no es reentrante):
    // el resultado llega en otro campo y el que se pide queda sin poner.
    pub fn Interpreter_numericExpression(&mut self, me: &IntRef, e: &str) -> R<f64> { Ok(if let Resultado::Numero(x) = self.expresion(me, e, EXPRESSION_TYPE_NUMERIC)? { x } else { f64::NAN }) }
    pub fn Interpreter_stringExpression(&mut self, me: &IntRef, e: &str) -> R<String> { Ok(if let Resultado::Texto(x) = self.expresion(me, e, EXPRESSION_TYPE_STRING)? { x } else { String::new() }) }
    pub fn expresion(&mut self, me: &IntRef, e: &str, tipo: i32) -> R<Resultado> {
        self.Formula_compile(Some(me), None, e, tipo, false)?;
        self.Formula_run(0, 0)
    }
}
fn entero_dd(x: f64, y: f64) -> R<f64> { Ok(p::NUMrandomInteger(Melder_iround(x)?, Melder_iround(y)?)? as f64) }
/// Índice de do_numericVectorElement y compañía.
fn indice(x: Stackel, donde: &str, que: &str, que2: &str, n: usize, uno: &str, varios: &str) -> R<usize> {
    let Numero(x) = x else { return throw(format!("In {donde} indexing, the {que2} should be a number, not {}.", x.whichText())) };
    req!(def(x), "The {que} index is undefined.");
    let i = Melder_iround(x)?;
    req!(i > 0, "In {donde} indexing, the {que} index should be positive.");
    let mayus = match que { "element" => "Element", "column" => "Column", _ => "Row" };
    req!(i <= n as i64, "{mayus} index out of bounds. Looking for {uno} {i}, but there are only {n} {varios}.");
    Ok(i as usize)
}
fn limite(x: f64, n: usize, f: &str, orden: &str, que: &str, u: &str) -> R<usize> {
    let i = Melder_iround(x)?;
    req!(i > 0, "The {orden} argument of the function “{f}” ({que}) should (after rounding) be a positive whole number, not {i}.");
    req!(i <= n as i64, "The {orden} argument of the function “{f}” ({que}) should (after rounding) be at most the number of {u} ({n}), not {i}.");
    Ok(i as usize)
}
