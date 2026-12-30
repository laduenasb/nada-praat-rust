// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/regularExp.cpp completo: el motor de expresiones regulares de Praat.
//! Autores: Henry Spencer (Universidad de Toronto), Mark Edel, Christopher Conrad, Eddy De Greef
//! y Steve Haehn (NEdit); adaptado a Praat por Paul Boersma y David Weenink.
//!
//! Los punteros `char32 *` son aquí índices: en el programa compilado, en la expresión o en el texto.
//! El texto lleva un cero final; fuera de él se lee 0 (véase PENDIENTE.md: Praat lee memoria ajena
//! cuando una expresión acaba en `\0` o `\x`).
use crate::kar::*;
use crate::str32::{a32, de32};
use praat_melder::{throw, R};

pub const NSUBEXP: usize = 50;
const MAGIC: u32 = 0o234;

const END: u32 = 1;
const BOL: u32 = 2;
const EOL: u32 = 3;
const BOWORD: u32 = 4;
const EOWORD: u32 = 5;
const NOT_BOUNDARY: u32 = 6;
const EXACTLY: u32 = 7;
const SIMILAR: u32 = 8;
const ANY_OF: u32 = 9;
const ANY_BUT: u32 = 10;
const ANY: u32 = 11;
const EVERY: u32 = 12;
const DIGIT: u32 = 13;
const NOT_DIGIT: u32 = 14;
const LETTER: u32 = 15;
const NOT_LETTER: u32 = 16;
const SPACE: u32 = 17;
const SPACE_NL: u32 = 18;
const NOT_SPACE: u32 = 19;
const NOT_SPACE_NL: u32 = 20;
const WORD_CHAR: u32 = 21;
const NOT_WORD_CHAR: u32 = 22;
const IS_DELIM: u32 = 23;
const NOT_DELIM: u32 = 24;
const STAR: u32 = 25;
const LAZY_STAR: u32 = 26;
const QUESTION: u32 = 27;
const LAZY_QUESTION: u32 = 28;
const PLUS: u32 = 29;
const LAZY_PLUS: u32 = 30;
const BRACE: u32 = 31;
const LAZY_BRACE: u32 = 32;
const NOTHING: u32 = 33;
const BRANCH: u32 = 34;
const BACK: u32 = 35;
const INIT_COUNT: u32 = 36;
const INC_COUNT: u32 = 37;
const TEST_COUNT: u32 = 38;
const BACK_REF: u32 = 39;
const BACK_REF_CI: u32 = 40;
const POS_AHEAD_OPEN: u32 = 43;
const NEG_AHEAD_OPEN: u32 = 44;
const LOOK_AHEAD_CLOSE: u32 = 45;
const POS_BEHIND_OPEN: u32 = 46;
const NEG_BEHIND_OPEN: u32 = 47;
const LOOK_BEHIND_CLOSE: u32 = 48;
const OPEN: u32 = 49;
const CLOSE: u32 = OPEN + NSUBEXP as u32;

const NEXT_PTR_SIZE: usize = 2;
const INDEX_SIZE: usize = 1;
const LENGTH_SIZE: usize = 4;
const NODE_SIZE: usize = 3;

const WORST: i32 = 0;
const HAS_WIDTH: i32 = 1;
const SIMPLE: i32 = 2;

const NO_PAREN: u32 = 0;
const PAREN: u32 = 1;
const NO_CAPTURE: u32 = 2;
const INSENSITIVE: u32 = 3;
const SENSITIVE: u32 = 4;
const NEWLINE: u32 = 5;
const NO_NEWLINE: u32 = 6;

const REG_INFINITY: u32 = 0;
const REG_ZERO: u32 = 0;
const REG_ONE: u32 = 1;

const CHECK_ESCAPE: i32 = 0;
const CHECK_CLASS_ESCAPE: i32 = 1;
const EMIT_NODE: i32 = 2;

const REGEX_START_OFFSET: usize = 3;
const MAX_COMPILED_SIZE: u64 = 32767;
/// `& Compute_Size`: destino ficticio de la primera pasada.
const COMPUTE: usize = 1 << 60;
const REGEX_RECURSION_LIMIT: i32 = 10000;

pub const REDFLT_STANDARD: i32 = 0;
pub const REDFLT_CASE_INSENSITIVE: i32 = 1;

/// Posiciones en el texto que se pasó a `ExecRE`. `None` es el puntero nulo.
#[derive(Clone, Debug)]
#[allow(non_camel_case_types)]
pub struct regexp {
    pub startp: [Option<usize>; NSUBEXP],
    pub endp: [Option<usize>; NSUBEXP],
    pub extentpBW: Option<usize>,
    pub extentpFW: Option<usize>,
    pub top_branch: i32,
    match_start: u32,
    anchor: u32,
    program: Vec<u32>,
}

#[derive(Clone, Copy, Default)]
struct LenRange { lower: i32, upper: i32 }

const DEFAULT_META_CHAR: [char; 13] = ['{', '.', '*', '+', '?', '[', '(', '|', ')', '^', '<', '>', '$'];

const fn c(kar: char) -> u32 { kar as u32 }
fn put_offset_l(v: i64) -> u32 { ((v >> 8) & 0o377) as u32 }
fn put_offset_r(v: i64) -> u32 { (v & 0o377) as u32 }
fn kar(k: u32) -> String { char::from_u32(k).filter(|&x| x != '\0').map(String::from).unwrap_or_default() }

/// `str32chr (codes, c)`: también encuentra el cero final.
fn str32chr(s: &str, k: u32) -> bool { k == 0 || s.chars().any(|x| x as u32 == k) }

fn literal_escape(k: u32) -> u32 {
    const VALID: &str = "abefnrtv()-[]<>{}.\\|^$*+?&";
    const VALUE: &str = "\x07\x08\x1B\x0C\n\r\t\x0B()-[]<>{}.\\|^$*+?&";
    VALID.chars().zip(VALUE.chars()).find(|x| x.0 as u32 == k).map_or(0, |x| x.1 as u32)
}

/// Devuelve el valor; si no es 0, `parse` queda en el último dígito. Si es 0 puede dejar un mensaje.
fn numeric_escape(k: u32, texto: &[u32], parse: &mut usize, error_text: &mut String) -> u32 {
    let (radix, width) = match k {
        x if x == c('0') => (8u32, 3),
        x if x == c('x') || x == c('X') => (16, 2),
        _ => return 0,
    };
    let digito = |i: usize| texto.get(i).and_then(|&x| char::from_u32(x)).and_then(|x| x.to_digit(radix));
    let mut scan = *parse + 1;
    let mut value = 0u32;
    let mut i = 0;
    while i < width {
        let Some(d) = digito(scan) else { break };
        value = value * radix + d;
        if value > 255 {
            value -= d;
            value /= radix;
            break;
        }
        scan += 1;
        i += 1;
    }
    if value == 0 {
        *error_text = if k == c('0') { "\\00 is an invalid octal escape".into() }
            else { format!("\\{}0 is an invalid hexadecimal escape", kar(k)) };
    } else {
        *parse = scan - 1;
    }
    value
}

struct Compilador<'a> {
    exp: &'a [u32],
    reg_parse: usize,
    total_paren: usize,
    num_braces: i32,
    closed_parens: i32,
    paren_has_width: i32,
    calcula: bool,
    prog: Vec<u32>,
    reg_size: u64,
    error: String,
    error_text: String,
    is_case_insensitive: bool,
    match_newline: bool,
    cuenta_con_llaves: bool,
}

impl Compilador<'_> {
    fn p(&self) -> u32 { self.pn(0) }
    fn pn(&self, n: usize) -> u32 { self.exp.get(self.reg_parse + n).copied().unwrap_or(0) }
    fn fail<T>(&mut self, m: impl Into<String>) -> Option<T> { self.error = m.into(); None }
    fn brace_char(&self) -> u32 { if self.cuenta_con_llaves { c('{') } else { c('*') } }
    fn is_quantifier(&self, k: u32) -> bool { k == c('*') || k == c('+') || k == c('?') || k == self.brace_char() }
    fn is_meta(&self, k: u32) -> bool {
        DEFAULT_META_CHAR[if self.cuenta_con_llaves { 0 } else { 1 }..].iter().any(|&x| x as u32 == k)
    }
    fn op(&self, p: usize) -> u32 { self.prog[p] }
    fn next_ptr(&self, p: usize) -> Option<usize> {
        if p >= COMPUTE { return None; }
        next_ptr(&self.prog, p)
    }

    fn chunk(&mut self, paren: u32, flag_param: &mut i32, range_param: &mut LenRange) -> Option<usize> {
        let mut ret_val: Option<usize> = None;
        let mut this_paren = 0;
        let mut first = true;
        let old_sensitive = self.is_case_insensitive;
        let old_newline = self.match_newline;
        let mut look_only = false;
        let mut emit_look_behind_bounds: Option<usize> = None;
        *flag_param = HAS_WIDTH;
        *range_param = LenRange::default();
        if paren == PAREN {
            if self.total_paren >= NSUBEXP { return self.fail(format!("number of ()'s > {NSUBEXP}")); }
            this_paren = self.total_paren;
            self.total_paren += 1;
            ret_val = Some(self.emit_node(OPEN + this_paren as u32));
        } else if paren == POS_AHEAD_OPEN || paren == NEG_AHEAD_OPEN {
            *flag_param = WORST;
            look_only = true;
            ret_val = Some(self.emit_node(paren));
        } else if paren == POS_BEHIND_OPEN || paren == NEG_BEHIND_OPEN {
            *flag_param = WORST;
            look_only = true;
            let r = self.emit_special(paren, 0, 0);
            ret_val = Some(r);
            emit_look_behind_bounds = Some(r + NODE_SIZE);
        } else if paren == INSENSITIVE { self.is_case_insensitive = true;
        } else if paren == SENSITIVE { self.is_case_insensitive = false;
        } else if paren == NEWLINE { self.match_newline = true;
        } else if paren == NO_NEWLINE { self.match_newline = false; }

        loop {
            let (mut flags_local, mut range_local) = (0, LenRange::default());
            let this_branch = self.alternative(&mut flags_local, &mut range_local)?;
            if first {
                first = false;
                *range_param = range_local;
                if ret_val.is_none() { ret_val = Some(this_branch); }
            } else if range_param.lower >= 0 {
                if range_local.lower >= 0 {
                    range_param.lower = range_param.lower.min(range_local.lower);
                    range_param.upper = range_param.upper.max(range_local.upper);
                } else {
                    *range_param = LenRange { lower: -1, upper: -1 };
                }
            }
            self.tail(ret_val.unwrap(), this_branch);
            if flags_local & HAS_WIDTH == 0 { *flag_param &= !HAS_WIDTH; }
            if self.p() != c('|') { break; }
            self.reg_parse += 1;
        }
        let ret_val = ret_val.unwrap();
        let ender = self.emit_node(match paren {
            PAREN => CLOSE + this_paren as u32,
            NO_PAREN => END,
            POS_AHEAD_OPEN | NEG_AHEAD_OPEN => LOOK_AHEAD_CLOSE,
            POS_BEHIND_OPEN | NEG_BEHIND_OPEN => LOOK_BEHIND_CLOSE,
            _ => NOTHING,
        });
        self.tail(ret_val, ender);
        let mut this_branch = Some(ret_val);
        while let Some(b) = this_branch {
            self.branch_tail(b, NODE_SIZE as isize, ender);
            this_branch = self.next_ptr(b);
        }
        if paren != NO_PAREN {
            let k = self.p();
            self.reg_parse += 1;
            if k != c(')') { return self.fail("missing right parenthesis ')'"); }
        } else if self.p() != 0 {
            return if self.p() == c(')') { self.fail("missing left parenthesis '('") } else { self.fail("junk on end") };
        }
        if let Some(b) = emit_look_behind_bounds {
            if range_param.lower < 0 { return self.fail("look-behind does not have a bounded size"); }
            if range_param.upper > 65535 { return self.fail("max. look-behind size is too large (>65535)"); }
            if !self.calcula {
                self.prog[b] = put_offset_l(range_param.lower as i64);
                self.prog[b + 1] = put_offset_r(range_param.lower as i64);
                self.prog[b + 2] = put_offset_l(range_param.upper as i64);
                self.prog[b + 3] = put_offset_r(range_param.upper as i64);
            }
        }
        if look_only { *range_param = LenRange::default(); }
        // ¿Un paréntesis seguido de un cuantificador que admite cero repeticiones?
        let mut zero_width = false;
        if paren == PAREN && this_paren <= 32 {
            self.closed_parens |= 1i32 << (this_paren - 1);
            if self.p() == c('?') || self.p() == c('*') {
                zero_width = true;
            } else if self.p() == c('{') && self.cuenta_con_llaves {
                if self.pn(1) == c(',') || self.pn(1) == c('}') {
                    zero_width = true;
                } else if self.pn(1) == c('0') {
                    let mut i = 2;
                    while self.pn(i) == c('0') { i += 1; }
                    if self.pn(i) == c(',') { zero_width = true; }
                }
            }
        }
        if *flag_param & HAS_WIDTH != 0 && paren == PAREN && !zero_width && this_paren <= 32 {
            self.paren_has_width |= 1i32 << (this_paren - 1);
        }
        self.is_case_insensitive = old_sensitive;
        self.match_newline = old_newline;
        Some(ret_val)
    }

    fn alternative(&mut self, flag_param: &mut i32, range_param: &mut LenRange) -> Option<usize> {
        *flag_param = WORST;
        *range_param = LenRange::default();
        let ret_val = self.emit_node(BRANCH);
        let mut chain: Option<usize> = None;
        while self.p() != c('|') && self.p() != c(')') && self.p() != 0 {
            let (mut flags_local, mut range_local) = (0, LenRange::default());
            let latest = self.piece(&mut flags_local, &mut range_local)?;
            *flag_param |= flags_local & HAS_WIDTH;
            if range_local.lower < 0 {
                *range_param = LenRange { lower: -1, upper: -1 };
            } else if range_param.lower >= 0 {
                range_param.lower = range_param.lower.wrapping_add(range_local.lower);
                range_param.upper = range_param.upper.wrapping_add(range_local.upper);
            }
            if let Some(ch) = chain { self.tail(ch, latest); }
            chain = Some(latest);
        }
        if chain.is_none() { self.emit_node(NOTHING); }
        Some(ret_val)
    }

    fn piece(&mut self, flag_param: &mut i32, range_param: &mut LenRange) -> Option<usize> {
        const N: isize = NODE_SIZE as isize;
        let mut min_max = [REG_ZERO, REG_INFINITY];
        let mut brace_present = false;
        let mut lazy = false;
        let mut comma_present = false;
        let mut digit_present = [0, 0];
        let (mut flags_local, mut range_local) = (0, LenRange::default());
        let ret_val = self.atom(&mut flags_local, &mut range_local)?;
        let mut op_code = self.p();
        if !self.is_quantifier(op_code) {
            *flag_param = flags_local;
            *range_param = range_local;
            return Some(ret_val);
        } else if op_code == c('{') {
            brace_present = true;
            self.reg_parse += 1;
            for i in 0..2 {
                while Melder_isAsciiDecimalNumber(self.p()) {
                    let d = self.p() - c('0');
                    if (min_max[i] == 6553 && d <= 5) || min_max[i] <= 6552 {
                        min_max[i] = min_max[i] * 10 + d;
                        self.reg_parse += 1;
                        digit_present[i] += 1;
                    } else {
                        let k = kar(self.p());
                        return if i == 0 { self.fail(format!("min operand of {{{}{k},???}} > 65535", min_max[0])) }
                            else { self.fail(format!("max operand of {{{},{}{k}}} > 65535", min_max[0], min_max[1])) };
                    }
                }
                if !comma_present && self.p() == c(',') {
                    comma_present = true;
                    self.reg_parse += 1;
                }
            }
            if digit_present[0] != 0 && min_max[0] == REG_ZERO && !comma_present {
                return self.fail("{0} is an invalid range");
            } else if digit_present[0] != 0 && min_max[0] == REG_ZERO && digit_present[1] != 0 && min_max[1] == REG_ZERO {
                return self.fail("{0,0} is an invalid range");
            } else if digit_present[1] != 0 && min_max[1] == REG_ZERO {
                return if digit_present[0] != 0 { self.fail(format!("{{{},0}} is an invalid range", min_max[0])) }
                    else { self.fail("{,0} is an invalid range") };
            }
            if !comma_present { min_max[1] = min_max[0]; }
            if self.p() != c('}') {
                return self.fail("{m,n} specification missing right '}'");
            } else if min_max[1] != REG_INFINITY && min_max[0] > min_max[1] {
                return self.fail(format!("{{{},{}}} is an invalid range", min_max[0], min_max[1]));
            }
        }
        self.reg_parse += 1;
        if self.p() == c('?') {
            lazy = true;
            self.reg_parse += 1;
        }
        if op_code == c('{') {
            if min_max[0] == REG_ZERO && min_max[1] == REG_INFINITY { op_code = c('*');
            } else if min_max[0] == REG_ONE && min_max[1] == REG_INFINITY { op_code = c('+');
            } else if min_max[0] == REG_ZERO && min_max[1] == REG_ONE { op_code = c('?');
            } else if min_max[0] == REG_ONE && min_max[1] == REG_ONE {
                *flag_param = flags_local;
                *range_param = range_local;
                return Some(ret_val);
            } else if self.num_braces > 255 {
                return self.fail("number of {m,n} constructs > 255");
            }
        }
        if op_code == c('+') { min_max[0] = REG_ONE; }
        if op_code == c('?') { min_max[1] = REG_ONE; }
        if flags_local & HAS_WIDTH == 0 {
            return if brace_present { self.fail(format!("{{{},{}}} operand could be empty", min_max[0], min_max[1])) }
                else { self.fail(format!("{} operand could be empty", kar(op_code))) };
        }
        *flag_param = if min_max[0] > REG_ZERO { WORST | HAS_WIDTH } else { WORST };
        if range_local.lower >= 0 && min_max[1] != REG_INFINITY {
            // `long` tiene 32 bits en Windows
            range_param.lower = range_local.lower.wrapping_mul(min_max[0] as i32);
            range_param.upper = range_local.upper.wrapping_mul(min_max[1] as i32);
        } else {
            *range_param = LenRange { lower: -1, upper: -1 };
        }
        let nb = self.num_braces as u32;
        let simple = flags_local & SIMPLE != 0;
        let r = ret_val;
        let ret_val = ret_val as isize;
        if op_code == c('*') && simple {
            self.insert(if lazy { LAZY_STAR } else { STAR }, r, 0, 0, 0);
        } else if op_code == c('+') && simple {
            self.insert(if lazy { LAZY_PLUS } else { PLUS }, r, 0, 0, 0);
        } else if op_code == c('?') && simple {
            self.insert(if lazy { LAZY_QUESTION } else { QUESTION }, r, 0, 0, 0);
        } else if op_code == c('{') && simple {
            self.insert(if lazy { LAZY_BRACE } else { BRACE }, r, min_max[0], min_max[1], 0);
        } else if (op_code == c('*') || op_code == c('+')) && lazy {
            let b = self.emit_node(BACK);
            self.tail(r, b);
            self.insert(BRANCH, r, 0, 0, 0);
            self.insert(NOTHING, r, 0, 0, 0);
            let next = self.emit_node(NOTHING);
            self.offset_tail(r, N, next);
            self.tail(r, next);
            self.insert(BRANCH, r, 0, 0, 0);
            self.tail(r, (ret_val + 2 * N) as usize);
            self.offset_tail(r, 3 * N, r);
            if op_code == c('+') {
                self.insert(NOTHING, r, 0, 0, 0);
                self.tail(r, (ret_val + 4 * N) as usize);
            }
        } else if op_code == c('*') {
            self.insert(BRANCH, r, 0, 0, 0);
            let b = self.emit_node(BACK);
            self.offset_tail(r, N, b);
            self.offset_tail(r, N, r);
            let b = self.emit_node(BRANCH);
            self.tail(r, b);
            let b = self.emit_node(NOTHING);
            self.tail(r, b);
        } else if op_code == c('+') {
            let next = self.emit_node(BRANCH);
            self.tail(r, next);
            let b = self.emit_node(BACK);
            self.tail(b, r);
            let b = self.emit_node(BRANCH);
            self.tail(next, b);
            let b = self.emit_node(NOTHING);
            self.tail(r, b);
        } else if op_code == c('?') && lazy {
            self.insert(BRANCH, r, 0, 0, 0);
            self.insert(NOTHING, r, 0, 0, 0);
            let next = self.emit_node(NOTHING);
            self.offset_tail(r, 2 * N, next);
            self.offset_tail(r, N, next);
            self.tail(r, next);
            self.insert(BRANCH, r, 0, 0, 0);
            self.tail(r, (ret_val + 2 * N) as usize);
        } else if op_code == c('?') {
            self.insert(BRANCH, r, 0, 0, 0);
            let b = self.emit_node(BRANCH);
            self.tail(r, b);
            let next = self.emit_node(NOTHING);
            self.tail(r, next);
            self.offset_tail(r, N, next);
        } else if op_code == c('{') && min_max[0] == min_max[1] {
            let b = self.emit_special(INC_COUNT, 0, nb);
            self.tail(r, b);
            let b = self.emit_special(TEST_COUNT, min_max[0], nb);
            self.tail(r, b);
            let b = self.emit_node(BACK);
            self.tail(b, r);
            let b = self.emit_node(NOTHING);
            self.tail(r, b);
            let next = self.insert(INIT_COUNT, r, 0, 0, nb);
            self.tail(r, next);
            self.num_braces += 1;
        } else if op_code == c('{') && lazy {
            if min_max[0] == REG_ZERO && min_max[1] != REG_INFINITY {
                let b = self.emit_special(INC_COUNT, 0, nb);
                self.tail(r, b);
                // Así en Praat: comprueba min_max [0], no [1]
                let next = self.emit_special(TEST_COUNT, min_max[0], nb);
                self.tail(r, next);
                self.insert(BRANCH, r, 0, 0, nb);
                self.insert(NOTHING, r, 0, 0, nb);
                self.insert(BRANCH, r, 0, 0, nb);
                let b = self.emit_node(BACK);
                self.tail(b, r);
                self.tail(r, (ret_val + 2 * N) as usize);
                let next = self.emit_node(NOTHING);
                self.offset_tail(r, N, next);
                self.offset_tail(r, 2 * N, next);
                self.offset_tail(r, 3 * N, next);
                let next = self.insert(INIT_COUNT, r, 0, 0, nb);
                self.tail(r, next);
            } else if min_max[0] > REG_ZERO && min_max[1] == REG_INFINITY {
                let b = self.emit_special(INC_COUNT, 0, nb);
                self.tail(r, b);
                let next = self.emit_special(TEST_COUNT, min_max[0], nb);
                self.tail(r, next);
                let b = self.emit_node(BACK);
                self.tail(b, r);
                let b = self.emit_node(BACK);
                self.tail(r, b);
                self.insert(BRANCH, r, 0, 0, 0);
                self.insert(NOTHING, r, 0, 0, 0);
                let next = self.emit_node(NOTHING);
                self.offset_tail(r, N, next);
                self.tail(r, next);
                self.insert(BRANCH, r, 0, 0, 0);
                self.tail(r, (ret_val + 2 * N) as usize);
                self.offset_tail(r, 3 * N, r);
                self.insert(INIT_COUNT, r, 0, 0, nb);
                self.tail(r, (ret_val + INDEX_SIZE as isize + 4 * N) as usize);
            } else {
                let b = self.emit_special(INC_COUNT, 0, nb);
                self.tail(r, b);
                let next = self.emit_special(TEST_COUNT, min_max[1], nb);
                self.tail(r, next);
                let next = self.emit_special(TEST_COUNT, min_max[0], nb);
                let b = self.emit_node(BACK);
                self.tail(b, r);
                let b = self.emit_node(BACK);
                self.tail(next, b);
                self.insert(BRANCH, r, 0, 0, 0);
                self.insert(NOTHING, r, 0, 0, 0);
                self.insert(BRANCH, r, 0, 0, 0);
                let next = self.emit_node(NOTHING);
                self.offset_tail(r, N, next);
                self.offset_tail(r, 2 * N, next);
                self.offset_tail(r, 3 * N, next);
                self.tail(r, (ret_val + 2 * N) as usize);
                self.offset_tail(next, -N, r);
                self.insert(INIT_COUNT, r, 0, 0, nb);
                self.tail(r, (ret_val + INDEX_SIZE as isize + 4 * N) as usize);
            }
            self.num_braces += 1;
        } else if op_code == c('{') {
            if min_max[0] == REG_ZERO && min_max[1] != REG_INFINITY {
                let b = self.emit_special(INC_COUNT, 0, nb);
                self.tail(r, b);
                let next = self.emit_special(TEST_COUNT, min_max[1], nb);
                self.tail(r, next);
                self.insert(BRANCH, r, 0, 0, 0);
                let b = self.emit_node(BACK);
                self.tail(b, r);
                let next = self.emit_node(BRANCH);
                self.tail(r, next);
                let b = self.emit_node(NOTHING);
                self.tail(next, b);
                self.offset_tail(r, N, next);
                let next = self.insert(INIT_COUNT, r, 0, 0, nb);
                self.tail(r, next);
            } else if min_max[0] > REG_ZERO && min_max[1] == REG_INFINITY {
                let b = self.emit_special(INC_COUNT, 0, nb);
                self.tail(r, b);
                let next = self.emit_special(TEST_COUNT, min_max[0], nb);
                self.tail(r, next);
                let b = self.emit_node(BACK);
                self.tail(b, r);
                self.insert(BRANCH, r, 0, 0, 0);
                let next = self.emit_node(BACK);
                self.tail(next, r);
                self.offset_tail(r, N, next);
                let b = self.emit_node(BRANCH);
                self.tail(r, b);
                let b = self.emit_node(NOTHING);
                self.tail(r, b);
                self.insert(INIT_COUNT, r, 0, 0, nb);
                self.tail(r, (ret_val + INDEX_SIZE as isize + 2 * N) as usize);
            } else {
                let b = self.emit_special(INC_COUNT, 0, nb);
                self.tail(r, b);
                let next = self.emit_special(TEST_COUNT, min_max[1], nb);
                self.tail(r, next);
                let next = self.emit_special(TEST_COUNT, min_max[0], nb);
                let b = self.emit_node(BACK);
                self.tail(b, r);
                let b = self.emit_node(BACK);
                self.tail(next, b);
                self.insert(BRANCH, r, 0, 0, 0);
                let next = self.emit_node(BRANCH);
                self.tail(r, next);
                self.offset_tail(next, -N, r);
                let next = self.emit_node(NOTHING);
                self.offset_tail(r, N, next);
                self.offset_tail(next, -N, next);
                self.insert(INIT_COUNT, r, 0, 0, nb);
                self.tail(r, (ret_val + INDEX_SIZE as isize + 2 * N) as usize);
            }
            self.num_braces += 1;
        } else {
            return self.fail("internal error #2, `piece'");
        }
        if self.is_quantifier(self.p()) {
            let k = kar(self.p());
            return if op_code == c('{') { self.fail(format!("nested quantifiers, {{m,n}}{k}")) }
                else { self.fail(format!("nested quantifiers, {}{k}", kar(op_code))) };
        }
        Some(r)
    }

    fn numeric_escape(&mut self) -> u32 {
        numeric_escape(self.p(), self.exp, &mut self.reg_parse, &mut self.error_text)
    }

    fn atom(&mut self, flag_param: &mut i32, range_param: &mut LenRange) -> Option<usize> {
        *flag_param = WORST;
        *range_param = LenRange::default();
        while self.p() == c('(') && self.pn(1) == c('?') && self.pn(2) == c('#') {
            self.reg_parse += 3;
            while self.p() != c(')') && self.p() != 0 { self.reg_parse += 1; }
            if self.p() == c(')') { self.reg_parse += 1; }
            if self.p() == c(')') || self.p() == c('|') || self.p() == 0 { return Some(self.emit_node(NOTHING)); }
        }
        let k = self.p();
        self.reg_parse += 1;
        match char::from_u32(k).unwrap_or('\u{FFFD}') {
            '^' => return Some(self.emit_node(BOL)),
            '$' => return Some(self.emit_node(EOL)),
            '<' => return Some(self.emit_node(BOWORD)),
            '>' => return Some(self.emit_node(EOWORD)),
            '.' => {
                let r = self.emit_node(if self.match_newline { EVERY } else { ANY });
                *flag_param |= HAS_WIDTH | SIMPLE;
                *range_param = LenRange { lower: 1, upper: 1 };
                return Some(r);
            }
            '(' => {
                let (mut flags_local, mut range_local) = (0, LenRange::default());
                let ret_val = if self.p() == c('?') {
                    self.reg_parse += 1;
                    let paren = match char::from_u32(self.p()).unwrap_or('\0') {
                        ':' => NO_CAPTURE,
                        '=' => POS_AHEAD_OPEN,
                        '!' => NEG_AHEAD_OPEN,
                        'i' => INSENSITIVE,
                        'I' => SENSITIVE,
                        'n' => NEWLINE,
                        'N' => NO_NEWLINE,
                        '<' => {
                            self.reg_parse += 1;
                            if self.p() == c('=') { POS_BEHIND_OPEN }
                            else if self.p() == c('!') { NEG_BEHIND_OPEN }
                            else {
                                let k = kar(self.p());
                                return self.fail(format!("invalid look-behind syntax, \"(?<{k}...)\""));
                            }
                        }
                        _ => {
                            let k = kar(self.p());
                            return self.fail(format!("invalid grouping syntax, \"(?{k}...)\""));
                        }
                    };
                    self.reg_parse += 1;
                    self.chunk(paren, &mut flags_local, &mut range_local)?
                } else {
                    self.chunk(PAREN, &mut flags_local, &mut range_local)?
                };
                *flag_param |= flags_local & HAS_WIDTH;
                *range_param = range_local;
                return Some(ret_val);
            }
            '\0' | '|' | ')' => return self.fail("internal error #3, `atom'"),
            '?' | '+' | '*' => return self.fail(format!("{} follows nothing", kar(k))),
            '{' => {
                if self.cuenta_con_llaves { return self.fail("{m,n} follows nothing"); }
                let r = self.emit_node(EXACTLY);
                self.emit_byte(c('{'));
                self.emit_byte(0);
                *range_param = LenRange { lower: 1, upper: 1 };
                return Some(r);
            }
            '[' => {
                let mut last_emit = 0u32;
                let ret_val;
                if self.p() == c('^') {
                    ret_val = self.emit_node(ANY_BUT);
                    self.reg_parse += 1;
                    if !self.match_newline { self.emit_byte(c('\n')); }
                } else {
                    ret_val = self.emit_node(ANY_OF);
                }
                if self.p() == c(']') || self.p() == c('-') {
                    last_emit = self.p();
                    self.emit_byte(last_emit);
                    self.reg_parse += 1;
                }
                while self.p() != 0 && self.p() != c(']') {
                    if self.p() == c('-') {
                        self.reg_parse += 1;
                        if self.p() == c(']') || self.p() == 0 {
                            self.emit_byte(c('-'));
                            last_emit = c('-');
                        } else {
                            let mut second_value = last_emit.wrapping_add(1);
                            let mut last_value;
                            if self.p() == c('\\') {
                                self.reg_parse += 1;
                                last_value = self.numeric_escape();
                                if last_value == 0 { last_value = literal_escape(self.p()); }
                                if last_value == 0 {
                                    let k = self.p();
                                    return if self.shortcut_escape(k, None, CHECK_CLASS_ESCAPE).is_some() {
                                        self.fail(format!("\\{} is not allowed as range operand", kar(k)))
                                    } else {
                                        self.fail(format!("\\{} is an invalid char class escape sequence", kar(k)))
                                    };
                                }
                            } else {
                                last_value = self.p();
                            }
                            if self.is_case_insensitive {
                                second_value = Melder_toLowerCase(second_value);
                                last_value = Melder_toLowerCase(last_value);
                            }
                            if second_value.wrapping_sub(1) > last_value { return self.fail("invalid [] range"); }
                            while second_value <= last_value {
                                self.emit_class_byte(second_value);
                                second_value += 1;
                            }
                            last_emit = last_value;
                            self.reg_parse += 1;
                        }
                    } else if self.p() == c('\\') {
                        self.reg_parse += 1;
                        let test = self.numeric_escape();
                        if test != 0 {
                            self.emit_class_byte(test);
                            last_emit = test;
                        } else {
                            let k = self.p();
                            let test = literal_escape(k);
                            if test != 0 {
                                self.emit_byte(test);
                                last_emit = test;
                            } else if self.shortcut_escape(k, None, CHECK_CLASS_ESCAPE).is_some() {
                                if self.pn(1) == c('-') {
                                    return self.fail(format!("\\{} not allowed as range operand", kar(k)));
                                }
                                // Praat prepara un mensaje pero no lo lanza: el escape se ignora
                                self.error_text = format!("Cannot have escape sequences such as \\{} inside a class", kar(k));
                            } else {
                                return self.fail(format!("\\{} is an invalid char class escape sequence", kar(k)));
                            }
                        }
                        self.reg_parse += 1;
                    } else {
                        let k = self.p();
                        self.emit_class_byte(k);
                        last_emit = k;
                        self.reg_parse += 1;
                    }
                }
                if self.p() != c(']') { return self.fail("missing right ']'"); }
                self.emit_byte(0);
                self.reg_parse += 1;
                *flag_param |= HAS_WIDTH | SIMPLE;
                *range_param = LenRange { lower: 1, upper: 1 };
                return Some(ret_val);
            }
            '\\' => {
                self.error_text.clear();
                let k = self.p();
                if let Some(r) = self.shortcut_escape(k, Some(flag_param), EMIT_NODE) {
                    self.reg_parse += 1;
                    *range_param = LenRange { lower: 1, upper: 1 };
                    return Some(r);
                } else if let Some(r) = self.back_ref(Some(flag_param), EMIT_NODE) {
                    self.reg_parse += 1;
                    *range_param = LenRange { lower: -1, upper: -1 };
                    return Some(r);
                }
                if !self.error_text.is_empty() {
                    let m = self.error_text.clone();
                    return self.fail(m);
                }
            }
            _ => {}
        }
        // `default:` texto literal
        self.reg_parse -= 1;
        let mut len = 0;
        let ret_val = self.emit_node(if self.is_case_insensitive { SIMILAR } else { EXACTLY });
        while self.p() != 0 && !self.is_meta(self.p()) {
            let parse_save = self.reg_parse;
            if self.p() == c('\\') {
                self.reg_parse += 1;
                self.error_text.clear();
                let test = self.numeric_escape();
                if test != 0 {
                    self.emit_byte(if self.is_case_insensitive { Melder_toLowerCase(test) } else { test });
                } else {
                    let k = self.p();
                    let test = literal_escape(k);
                    if test != 0 {
                        self.emit_byte(test);
                    } else if self.back_ref(None, CHECK_ESCAPE).is_some() || self.shortcut_escape(k, None, CHECK_ESCAPE).is_some() {
                        self.reg_parse -= 1;
                        break;
                    } else {
                        // Sin mensaje previo, Praat informa con un texto vacío
                        if !self.error_text.is_empty() {
                            self.error_text = format!("\\{} is an invalid escape sequence", kar(k));
                        }
                        let m = self.error_text.clone();
                        return self.fail(m);
                    }
                }
                self.reg_parse += 1;
            } else {
                let k = self.p();
                self.emit_byte(if self.is_case_insensitive { Melder_toLowerCase(k) } else { k });
                self.reg_parse += 1;
            }
            if self.is_quantifier(self.p()) && len > 0 {
                self.reg_parse = parse_save;
                if self.calcula { self.reg_size -= 1; } else { self.prog.pop(); }
                break;
            }
            len += 1;
        }
        if len <= 0 { return self.fail("internal error #4, `atom'"); }
        *flag_param |= HAS_WIDTH;
        if len == 1 { *flag_param |= SIMPLE; }
        *range_param = LenRange { lower: len, upper: len };
        self.emit_byte(0);
        Some(ret_val)
    }

    fn emit_node(&mut self, op_code: u32) -> usize {
        if self.calcula {
            self.reg_size += NODE_SIZE as u64;
            COMPUTE
        } else {
            let r = self.prog.len();
            self.prog.extend([op_code, 0, 0]);
            r
        }
    }
    fn emit_byte(&mut self, k: u32) {
        if self.calcula { self.reg_size += 1; } else { self.prog.push(k); }
    }
    fn emit_class_byte(&mut self, k: u32) {
        if self.is_case_insensitive && Melder_isLetter(k) {
            self.emit_byte(Melder_toLowerCase(k));
            self.emit_byte(Melder_toUpperCase(k));
        } else {
            self.emit_byte(k);
        }
    }
    fn emit_special(&mut self, op_code: u32, test_val: u32, index: u32) -> usize {
        let v = test_val as i64;
        let r = self.emit_node(op_code);
        if op_code == INC_COUNT || op_code == TEST_COUNT {
            self.emit_byte(index);
            if op_code == TEST_COUNT {
                self.emit_byte(put_offset_l(v));
                self.emit_byte(put_offset_r(v));
            }
        } else if op_code == POS_BEHIND_OPEN || op_code == NEG_BEHIND_OPEN {
            for k in [put_offset_l(v), put_offset_r(v), put_offset_l(v), put_offset_r(v)] { self.emit_byte(k); }
        }
        r
    }
    fn insert(&mut self, op: u32, insert_pos: usize, min: u32, max: u32, index: u32) -> usize {
        let mut nodo = vec![op, 0, 0];
        let (min, max) = (min as i64, max as i64);
        if op == BRACE || op == LAZY_BRACE {
            nodo.extend([put_offset_l(min), put_offset_r(min), put_offset_l(max), put_offset_r(max)]);
        } else if op == INIT_COUNT {
            nodo.push(index);
        }
        if self.calcula {
            self.reg_size += nodo.len() as u64;
            return COMPUTE;
        }
        let place = insert_pos + nodo.len();
        self.prog.splice(insert_pos..insert_pos, nodo);
        place
    }
    fn tail(&mut self, search_from: usize, point_to: usize) {
        if search_from >= COMPUTE { return; }
        let mut scan = search_from;
        while let Some(next) = self.next_ptr(scan) { scan = next; }
        let offset = if self.op(scan) == BACK { scan as i64 - point_to as i64 } else { point_to as i64 - scan as i64 };
        self.prog[scan + 1] = put_offset_l(offset);
        self.prog[scan + 2] = put_offset_r(offset);
    }
    fn offset_tail(&mut self, ptr: usize, offset: isize, val: usize) {
        if ptr >= COMPUTE { return; }
        self.tail((ptr as isize + offset) as usize, val);
    }
    fn branch_tail(&mut self, ptr: usize, offset: isize, val: usize) {
        if ptr >= COMPUTE || self.op(ptr) != BRANCH { return; }
        self.tail((ptr as isize + offset) as usize, val);
    }

    fn shortcut_escape(&mut self, k: u32, flag_param: Option<&mut i32>, emit: i32) -> Option<usize> {
        const CODES: &str = "ByYwWdDlLsS";
        let valid_codes = if emit == CHECK_CLASS_ESCAPE { &CODES[5..] } else { CODES };
        if !str32chr(valid_codes, k) { return None; }
        if emit == CHECK_ESCAPE || emit == CHECK_CLASS_ESCAPE { return Some(1); }
        let op = match char::from_u32(k).unwrap_or('\0') {
            'd' => DIGIT,
            'D' => NOT_DIGIT,
            'l' => LETTER,
            'L' => NOT_LETTER,
            's' => if self.match_newline { SPACE_NL } else { SPACE },
            'S' => if self.match_newline { NOT_SPACE_NL } else { NOT_SPACE },
            'w' => WORD_CHAR,
            'W' => NOT_WORD_CHAR,
            'y' => IS_DELIM,
            'Y' => NOT_DELIM,
            'B' => NOT_BOUNDARY,
            _ => return self.fail("internal error #8 `shortcut_escape'"),
        };
        let r = self.emit_node(op);
        if op != NOT_BOUNDARY {
            if let Some(f) = flag_param { *f |= HAS_WIDTH | SIMPLE; }
        }
        Some(r)
    }

    fn back_ref(&mut self, flag_param: Option<&mut i32>, emit: i32) -> Option<usize> {
        let k = self.p();
        if !Melder_isAsciiDecimalNumber(k) || k == c('0') { return None; }
        let paren_no = k - c('0');
        let bit = 1i32 << (paren_no - 1);
        if self.closed_parens & bit == 0 {
            self.error_text = format!("\\{paren_no} is an illegal back reference");
            return None;
        }
        if emit == EMIT_NODE {
            let r = self.emit_node(if self.is_case_insensitive { BACK_REF_CI } else { BACK_REF });
            self.emit_byte(paren_no);
            if self.paren_has_width & bit != 0 {
                if let Some(f) = flag_param { *f |= HAS_WIDTH; }
            }
            Some(r)
        } else if emit == CHECK_ESCAPE { Some(1) } else { None }
    }
}

fn get_offset(prog: &[u32], p: usize) -> usize {
    (((prog[p + 1] & 0o377) << 8) + (prog[p + 2] & 0o377)) as usize
}
fn next_ptr(prog: &[u32], p: usize) -> Option<usize> {
    let offset = get_offset(prog, p);
    if offset == 0 { return None; }
    Some(if prog[p] == BACK { p - offset } else { p + offset })
}

thread_local!(static CUENTA: std::cell::Cell<bool> = const { std::cell::Cell::new(true) });
pub fn EnableCountingQuantifier(is_enabled: bool) { CUENTA.with(|x| x.set(is_enabled)); }

/// `CompileRE`: en caso de error devuelve el texto de `errorText`.
pub fn CompileRE(exp: &str, defaultFlags: i32) -> Result<regexp, String> {
    let exp = a32(exp);
    let mut m = Compilador {
        exp: &exp, reg_parse: 0, total_paren: 1, num_braces: 0, closed_parens: 0, paren_has_width: 0,
        calcula: true, prog: Vec::new(), reg_size: 0, error: String::new(), error_text: String::new(),
        is_case_insensitive: false, match_newline: false, cuenta_con_llaves: CUENTA.with(|x| x.get()),
    };
    for pass in 1..=2 {
        m.is_case_insensitive = defaultFlags & REDFLT_CASE_INSENSITIVE != 0;
        m.match_newline = false;
        m.reg_parse = 0;
        m.total_paren = 1;
        m.num_braces = 0;
        m.closed_parens = 0;
        m.paren_has_width = 0;
        for k in [MAGIC, c('%'), c('%')] { m.emit_byte(k); }
        let (mut f, mut r) = (0, LenRange::default());
        if m.chunk(NO_PAREN, &mut f, &mut r).is_none() { return Err(m.error); }
        if pass == 1 {
            if m.reg_size >= MAX_COMPILED_SIZE { return Err(format!("regexp > {MAX_COMPILED_SIZE} bytes")); }
            m.calcula = false;
        }
    }
    debug_assert_eq!(m.reg_size, m.prog.len() as u64);
    m.prog[1] = m.total_paren as u32 - 1;
    m.prog[2] = m.num_braces as u32;
    let mut scan = REGEX_START_OFFSET;
    let (mut match_start, mut anchor) = (0, 0);
    let p = &m.prog;
    if next_ptr(p, scan).is_some_and(|x| p[x] == END) {
        scan += NODE_SIZE;
        if p[scan] == EXACTLY {
            match_start = p[scan + NODE_SIZE];
        } else if (PLUS..=LAZY_PLUS).contains(&p[scan]) {
            if p[scan + NODE_SIZE] == EXACTLY { match_start = p[scan + 2 * NODE_SIZE]; }
        } else if p[scan] == BOL {
            anchor += 1;
        }
    }
    Ok(regexp { startp: [None; NSUBEXP], endp: [None; NSUBEXP], extentpBW: None, extentpFW: None, top_branch: 0,
        match_start, anchor, program: m.prog })
}

pub fn CompileRE_throwable(expression: &str, defaultFlags: i32) -> R<regexp> {
    CompileRE(expression, defaultFlags).or_else(|m| throw(format!("Regular expression: {m} ({expression}).")))
}

/// Estado de la búsqueda: las variables estáticas del original.
struct Busca<'a> {
    prog: &'a [u32],
    /// El texto termina en 0.
    texto: &'a [u32],
    reg_input: usize,
    start_of_string: usize,
    end_of_string: Option<usize>,
    look_behind_to: usize,
    startp: [Option<usize>; NSUBEXP],
    endp: [Option<usize>; NSUBEXP],
    extent_fw: Option<usize>,
    extent_bw: Option<usize>,
    back_ref_start: [Option<usize>; 10],
    back_ref_end: [Option<usize>; 10],
    recursion_count: i32,
    recursion_limit: i32,
    recursion_limit_exceeded: bool,
    prev_is_bol: bool,
    succ_is_eol: bool,
    prev_is_delim: bool,
    succ_is_delim: bool,
    brace: Vec<u32>,
    total_paren: usize,
    top_branch: i32,
}

impl Busca<'_> {
    fn t(&self, p: usize) -> u32 { self.texto.get(p).copied().unwrap_or(0) }
    fn r(&self) -> u32 { self.t(self.reg_input) }
    fn at_end(&self, p: usize) -> bool { self.t(p) == 0 || self.end_of_string.is_some_and(|e| p >= e) }
    fn fin(&self) -> bool { self.at_end(self.reg_input) }
    /// `str32chr (operand, kar)` en el programa.
    fn clase(&self, mut p: usize, k: u32) -> bool {
        loop {
            if self.prog[p] == k { return true; }
            if self.prog[p] == 0 { return false; }
            p += 1;
        }
    }

    fn attempt(&mut self, string: usize) -> bool {
        self.reg_input = string;
        self.recursion_count = 0;
        self.extent_bw = Some(string);
        self.extent_fw = None;
        for i in 0..(self.total_paren + 1).min(NSUBEXP) {
            self.startp[i] = None;
            self.endp[i] = None;
        }
        let mut branch_index = 0;
        if self.matches(REGEX_START_OFFSET, Some(&mut branch_index)) {
            self.startp[0] = Some(string);
            self.endp[0] = Some(self.reg_input);
            self.top_branch = branch_index;
            true
        } else {
            false
        }
    }

    /// `match ()`
    fn matches(&mut self, prog: usize, branch_index_param: Option<&mut i32>) -> bool {
        self.recursion_count += 1;
        let r = if self.recursion_count > self.recursion_limit {
            self.recursion_limit_exceeded = true;
            false
        } else {
            self.matches_1(prog, branch_index_param)
        };
        self.recursion_count -= 1;
        r
    }

    fn delimitadores(&self) -> (bool, bool) {
        let prev = if self.reg_input == self.start_of_string { self.prev_is_delim }
            else { !Melder_isWordCharacter(self.t(self.reg_input - 1)) };
        let cur = if self.fin() { self.succ_is_delim } else { !Melder_isWordCharacter(self.r()) };
        (prev, cur)
    }

    fn matches_1(&mut self, prog: usize, mut branch_index_param: Option<&mut i32>) -> bool {
        let mut scan = prog;
        loop {
            let mut next = next_ptr(self.prog, scan);
            let op = self.prog[scan];
            let opnd = scan + NODE_SIZE;
            match op {
                BRANCH => {
                    if next.is_none_or(|n| self.prog[n] != BRANCH) {
                        next = Some(opnd);
                    } else {
                        let mut branch_index_local = 0;
                        let mut s = Some(scan);
                        while let Some(b) = s {
                            if self.prog[b] != BRANCH { break; }
                            let save = self.reg_input;
                            if self.matches(b + NODE_SIZE, None) {
                                if let Some(x) = &mut branch_index_param { **x = branch_index_local; }
                                return true;
                            }
                            if self.recursion_limit_exceeded { return false; }
                            branch_index_local += 1;
                            self.reg_input = save;
                            s = next_ptr(self.prog, b);
                        }
                        return false;
                    }
                }
                EXACTLY => {
                    if self.prog[opnd] != self.r() { return false; }
                    let len = self.prog[opnd..].iter().position(|&x| x == 0).unwrap();
                    if self.end_of_string.is_some_and(|e| self.reg_input + len > e) { return false; }
                    for i in 1..len {
                        if self.prog[opnd + i] != self.t(self.reg_input + i) { return false; }
                    }
                    self.reg_input += len;
                }
                SIMILAR => {
                    let mut o = opnd;
                    while self.prog[o] != 0 {
                        if self.fin() { return false; }
                        let k = self.r();
                        self.reg_input += 1;
                        if Melder_toLowerCase(k) != self.prog[o] { return false; }
                        o += 1;
                    }
                }
                BOL => {
                    let ok = if self.reg_input == self.start_of_string { self.prev_is_bol }
                        else { self.t(self.reg_input - 1) == c('\n') };
                    if !ok { return false; }
                }
                EOL => if !(self.r() == c('\n') || self.fin() && self.succ_is_eol) { return false; },
                BOWORD => {
                    let (prev, cur) = self.delimitadores();
                    if !(prev && !cur) { return false; }
                }
                EOWORD => {
                    let (prev, cur) = self.delimitadores();
                    if !(!prev && cur) { return false; }
                }
                NOT_BOUNDARY => {
                    let (prev, cur) = self.delimitadores();
                    if prev ^ cur { return false; }
                }
                IS_DELIM | NOT_DELIM | WORD_CHAR | NOT_WORD_CHAR | ANY | EVERY | DIGIT | NOT_DIGIT | LETTER | NOT_LETTER
                | SPACE | SPACE_NL | NOT_SPACE | NOT_SPACE_NL => {
                    if self.fin() || !simple(op, self.r()) { return false; }
                    self.reg_input += 1;
                }
                ANY_OF | ANY_BUT => {
                    if self.fin() || self.clase(opnd, self.r()) != (op == ANY_OF) { return false; }
                    self.reg_input += 1;
                }
                NOTHING | BACK => {}
                STAR | PLUS | QUESTION | BRACE | LAZY_STAR | LAZY_PLUS | LAZY_QUESTION | LAZY_BRACE => {
                    let n = next.unwrap();
                    let next_char = if self.prog[n] == EXACTLY { self.prog[n + NODE_SIZE] } else { 0 };
                    let mut next_op = opnd;
                    let lazy = matches!(op, LAZY_STAR | LAZY_PLUS | LAZY_QUESTION | LAZY_BRACE);
                    let (min, max) = match op {
                        STAR | LAZY_STAR => (0, u32::MAX),
                        PLUS | LAZY_PLUS => (1, u32::MAX),
                        QUESTION | LAZY_QUESTION => (0, 1),
                        _ => {
                            let min = get_offset(self.prog, scan + NEXT_PTR_SIZE) as u32;
                            let max = get_offset(self.prog, scan + 2 * NEXT_PTR_SIZE) as u32;
                            next_op = scan + 2 * NEXT_PTR_SIZE + NODE_SIZE;
                            (min, if max == 0 { u32::MAX } else { max })
                        }
                    };
                    let save = self.reg_input;
                    let mut num_matched = 0;
                    if lazy {
                        if min > 0 { num_matched = self.greedy(next_op, min as i32); }
                    } else {
                        num_matched = self.greedy(next_op, max as i32);
                    }
                    while min <= num_matched && num_matched <= max {
                        if next_char == 0 || next_char == self.r() {
                            if self.matches(n, None) { return true; }
                            if self.recursion_limit_exceeded { return false; }
                        }
                        if lazy {
                            if self.greedy(next_op, 1) == 0 { return false; }
                            num_matched += 1;
                        } else if num_matched > 0 {
                            num_matched -= 1;
                        } else if min == 0 {
                            break;
                        }
                        self.reg_input = save + num_matched as usize;
                    }
                    return false;
                }
                END => {
                    if self.extent_fw.is_none_or(|e| self.reg_input > e) { self.extent_fw = Some(self.reg_input); }
                    return true;
                }
                INIT_COUNT => self.brace[self.prog[opnd] as usize] = 0,
                INC_COUNT => {
                    let i = self.prog[opnd] as usize;
                    self.brace[i] = self.brace[i].wrapping_add(1);
                }
                TEST_COUNT => {
                    if self.brace[self.prog[opnd] as usize] < get_offset(self.prog, scan + NEXT_PTR_SIZE + INDEX_SIZE) as u32 {
                        next = Some(scan + NODE_SIZE + INDEX_SIZE + NEXT_PTR_SIZE);
                    }
                }
                BACK_REF | BACK_REF_CI => {
                    let paren_no = self.prog[opnd] as usize;
                    let (Some(captured), Some(finish)) = (self.back_ref_start[paren_no], self.back_ref_end[paren_no])
                        else { return false };
                    if captured > finish { return false; }
                    for p in captured..finish {
                        if self.fin() { return false; }
                        let (a, b) = (self.t(p), self.r());
                        self.reg_input += 1;
                        let igual = if op == BACK_REF_CI { Melder_toLowerCase(a) == Melder_toLowerCase(b) } else { a == b };
                        if !igual { return false; }
                    }
                }
                POS_AHEAD_OPEN | NEG_AHEAD_OPEN => {
                    let save = self.reg_input;
                    let saved_end = self.end_of_string.take();
                    let answer = self.matches(next.unwrap(), None);
                    if self.recursion_limit_exceeded { return false; }
                    if (op == POS_AHEAD_OPEN) != answer {
                        self.reg_input = save;
                        self.end_of_string = saved_end;
                        return false;
                    }
                    if self.extent_fw.is_none_or(|e| self.reg_input > e) { self.extent_fw = Some(self.reg_input); }
                    self.reg_input = save;
                    self.end_of_string = saved_end;
                    next = self.salta_ramas(opnd);
                }
                POS_BEHIND_OPEN | NEG_BEHIND_OPEN => {
                    let save = self.reg_input;
                    let saved_end = self.end_of_string;
                    self.end_of_string = Some(save);
                    let lower = get_offset(self.prog, scan + 2);
                    let upper = get_offset(self.prog, scan + 4);
                    let mut found = false;
                    for offset in lower..=upper {
                        if (save as isize - offset as isize) < self.look_behind_to as isize { break; }
                        self.reg_input = save - offset;
                        let answer = self.matches(next.unwrap(), None);
                        if self.recursion_limit_exceeded { return false; }
                        if answer && self.reg_input == save {
                            found = true;
                            if self.extent_bw.is_none_or(|e| e > save - offset) { self.extent_bw = Some(save - offset); }
                            break;
                        }
                    }
                    self.reg_input = save;
                    self.end_of_string = saved_end;
                    if (op == POS_BEHIND_OPEN) != found { return false; }
                    next = self.salta_ramas(opnd + LENGTH_SIZE);
                }
                LOOK_AHEAD_CLOSE | LOOK_BEHIND_CLOSE => return true,
                _ if op > OPEN && op < CLOSE => {
                    let no = (op - OPEN) as usize;
                    let save = self.reg_input;
                    if no < 10 {
                        self.back_ref_start[no] = Some(save);
                        self.back_ref_end[no] = None;
                    }
                    let ok = self.matches(next.unwrap(), None);
                    if ok && self.startp[no].is_none() { self.startp[no] = Some(save); }
                    return ok;
                }
                _ => {
                    let no = (op - CLOSE) as usize;
                    let save = self.reg_input;
                    if no < 10 { self.back_ref_end[no] = Some(save); }
                    let ok = self.matches(next.unwrap(), None);
                    if ok && self.endp[no].is_none() { self.endp[no] = Some(save); }
                    return ok;
                }
            }
            match next {
                Some(n) => scan = n,
                None => return false,   // "corrupted pointers, `match'"
            }
        }
    }

    fn salta_ramas(&self, p: usize) -> Option<usize> {
        let mut next = next_ptr(self.prog, p).unwrap();
        while self.prog[next] == BRANCH { next = next_ptr(self.prog, next).unwrap(); }
        next_ptr(self.prog, next)
    }

    fn greedy(&mut self, p: usize, max: i32) -> u32 {
        let operand = p + NODE_SIZE;
        let op = self.prog[p];
        let max_cmp = if max > 0 { max as u32 } else { u32::MAX };
        let mut count = 0;
        let mut i = self.reg_input;
        while count < max_cmp && !self.at_end(i) {
            let k = self.t(i);
            let ok = match op {
                EXACTLY => self.prog[operand] == k,
                SIMILAR => self.prog[operand] == Melder_toLowerCase(k),
                ANY_OF => self.clase(operand, k),
                ANY_BUT => !self.clase(operand, k),
                _ => simple(op, k),
            };
            if !ok { break; }
            count += 1;
            i += 1;
        }
        self.reg_input = i;
        count
    }
}

/// Nodos de un carácter sin operando. El final de texto se comprueba fuera.
fn simple(op: u32, k: u32) -> bool {
    let nl = k == c('\n');
    match op {
        ANY => !nl,
        EVERY => true,
        IS_DELIM => !Melder_isWordCharacter(k),
        NOT_DELIM | WORD_CHAR => Melder_isWordCharacter(k),
        NOT_WORD_CHAR => !Melder_isWordCharacter(k) && !nl,
        DIGIT => Melder_isDecimalNumber(k),
        NOT_DIGIT => !Melder_isDecimalNumber(k) && !nl,
        LETTER => Melder_isLetter(k),
        NOT_LETTER => !Melder_isLetter(k) && !nl,
        SPACE => Melder_isHorizontalSpace(k),
        SPACE_NL => Melder_isHorizontalOrVerticalSpace(k),
        NOT_SPACE => !Melder_isHorizontalOrVerticalSpace(k),
        NOT_SPACE_NL => !Melder_isHorizontalSpace(k),
        _ => false,
    }
}

/// Búsqueda en texto terminado en 0, desde `string`; `end`, `look_behind_to` y `match_to` son índices en `texto`.
#[allow(clippy::too_many_arguments)]
pub fn ExecRE_32(prog: &mut regexp, texto: &[u32], string: usize, end: Option<usize>, reverse: bool,
    prev_char: u32, succ_char: u32, look_behind_to: Option<usize>, match_to: Option<usize>) -> bool
{
    // La recursión profunda necesita una pila mayor que la habitual: se repite en un hilo propio.
    let mut r = exec(prog, texto, string, end, reverse, prev_char, succ_char, look_behind_to, match_to, 300);
    if r.is_none() {
        r = std::thread::scope(|s| std::thread::Builder::new().stack_size(64 << 20)
            .spawn_scoped(s, || exec(prog, texto, string, end, reverse, prev_char, succ_char, look_behind_to, match_to, REGEX_RECURSION_LIMIT))
            .expect("hilo").join().expect("hilo"));
    }
    r.unwrap_or(false)   // "recursion limit exceeded, please respecify expression"
}

#[allow(clippy::too_many_arguments)]
fn exec(prog: &mut regexp, texto: &[u32], string: usize, end: Option<usize>, reverse: bool,
    prev_char: u32, mut succ_char: u32, look_behind_to: Option<usize>, match_to: Option<usize>, limite: i32) -> Option<bool>
{
    let programa = std::mem::take(&mut prog.program);
    let mut m = Busca {
        prog: &programa, texto, reg_input: string, start_of_string: string, end_of_string: match_to,
        look_behind_to: look_behind_to.unwrap_or(string), startp: prog.startp, endp: prog.endp,
        extent_fw: None, extent_bw: None, back_ref_start: [None; 10], back_ref_end: [None; 10],
        recursion_count: 0, recursion_limit: limite, recursion_limit_exceeded: false,
        prev_is_bol: false, succ_is_eol: false, prev_is_delim: false, succ_is_delim: false,
        brace: vec![0; programa[2] as usize], total_paren: programa[1] as usize, top_branch: prog.top_branch,
    };
    let mut end = end;
    if end.is_none() {
        if reverse {
            let mut e = string;
            while !m.at_end(e) { e += 1; }
            end = Some(e);
        }
        succ_char = c('\n');
    }
    m.prev_is_bol = prev_char == c('\n') || prev_char == 0;
    m.succ_is_eol = succ_char == c('\n') || succ_char == 0;
    m.prev_is_delim = !Melder_isWordCharacter(prev_char);
    m.succ_is_delim = !Melder_isWordCharacter(succ_char);
    for i in 0..9 {
        m.startp[i] = Some(string);
        m.endp[i] = Some(string);
    }
    let ret = 'fin: {
        if !reverse {
            if prog.anchor != 0 && m.attempt(string) { break 'fin true; }
            let mut str = string;
            while !m.at_end(str) && Some(str) != end && !m.recursion_limit_exceeded {
                if prog.anchor != 0 {
                    if m.t(str) == c('\n') && m.attempt(str + 1) { break 'fin true; }
                } else if (prog.match_start == 0 || m.t(str) == prog.match_start) && m.attempt(str) {
                    break 'fin true;
                }
                str += 1;
            }
            prog.anchor == 0 && prog.match_start == 0 && !m.recursion_limit_exceeded
                && m.at_end(str) && Some(str) != end && m.attempt(str)
        } else {
            let mut e = end.unwrap();
            if m.end_of_string.is_some_and(|x| e > x) { e = m.end_of_string.unwrap(); }
            if prog.anchor != 0 {
                let mut str = e;
                while str > string && !m.recursion_limit_exceeded {
                    str -= 1;
                    if m.t(str) == c('\n') && m.attempt(str + 1) { break 'fin true; }
                }
                !m.recursion_limit_exceeded && m.attempt(string)
            } else {
                let mut str = e;
                loop {
                    if (prog.match_start == 0 || m.t(str) == prog.match_start) && m.attempt(str) { break 'fin true; }
                    if str == string || m.recursion_limit_exceeded { break; }
                    str -= 1;
                }
                false
            }
        }
    };
    let excedido = m.recursion_limit_exceeded;
    let (s, e, bw, fw, tb) = (m.startp, m.endp, m.extent_bw, m.extent_fw, m.top_branch);
    prog.program = programa;
    if excedido { return None; }
    prog.startp = s;
    prog.endp = e;
    prog.extentpBW = bw;
    prog.extentpFW = fw;
    prog.top_branch = tb;
    Some(ret)
}

/// Como lo llaman las fórmulas: todo el texto. Las posiciones de `startp` cuentan caracteres desde 0.
pub fn ExecRE(prog: &mut regexp, string: &str, reverse: bool) -> bool {
    ExecRE_32(prog, &a32(string), 0, None, reverse, 0, 0, None, None)
}

/// `SubstituteRE`: escribe todo, y devuelve `false` si en el original no habría cabido en `max` caracteres.
/// `texto` es el que se pasó a `ExecRE_32`.
pub fn SubstituteRE_32(prog: &regexp, texto: &[u32], source: &[u32], dest: &mut Vec<u32>, max: usize) -> bool {
    let principio = dest.len();
    let mut cabe = true;
    let s = |i: usize| source.get(i).copied().unwrap_or(0);
    let mut src = 0;
    loop {
        let mut k = s(src);
        if k == 0 { break; }
        src += 1;
        let mut chgcase = 0;
        let mut paren_no: i32 = -1;
        if k == c('\\') && [c('u'), c('U'), c('l'), c('L')].contains(&s(src)) {
            chgcase = s(src);
            src += 1;
            k = s(src);
            src += 1;
            if k == 0 { break; }
        }
        if k == c('&') {
            paren_no = 0;
        } else if k == c('\\') {
            let d = s(src);
            if (c('1')..=c('9')).contains(&d) {
                paren_no = (d - c('0')) as i32;
                src += 1;
            } else if literal_escape(d) != 0 {
                k = literal_escape(d);
                src += 1;
            } else {
                let mut alias = src;
                let test = numeric_escape(d, source, &mut alias, &mut String::new());
                if test != 0 {
                    k = test;
                    src = alias + 1;
                } else if d != 0 {
                    k = d;
                    src += 1;
                }
            }
        }
        if paren_no < 0 {
            cabe &= dest.len() - principio + 1 < max;
            dest.push(k);
        } else if let (Some(a), Some(b)) = (prog.startp[paren_no as usize], prog.endp[paren_no as usize]) {
            let inicio = dest.len();
            dest.extend_from_slice(&texto[a..b.max(a)]);
            cabe &= dest.len() - principio + 1 < max;
            if chgcase != 0 { adjustcase(&mut dest[inicio..], chgcase); }
        }
    }
    cabe
}

fn adjustcase(str: &mut [u32], chgcase: u32) {
    let len = if Melder_isLowerCaseLetter(chgcase) { str.len().min(1) } else { str.len() };
    let f = if chgcase == c('u') || chgcase == c('U') { Melder_toUpperCase } else { Melder_toLowerCase };
    for k in &mut str[..len] { *k = f(*k); }
}

/// `SubstituteRE` tras `ExecRE (prog, string, …)`.
pub fn SubstituteRE(prog: &regexp, string: &str, source: &str) -> String {
    let mut dest = Vec::new();
    SubstituteRE_32(prog, &a32(string), &a32(source), &mut dest, usize::MAX);
    de32(&dest)
}
