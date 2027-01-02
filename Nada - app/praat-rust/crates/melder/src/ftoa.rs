// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/melder_ftoa.cpp y melder/melder_atof.cpp: números a texto y texto a números, como los escribe Praat.
pub const UNDEFINED: &str = "--undefined--";
const NUM_LOG10E: f64 = 0.4342944819032518276511289189166050823;

/// `%.{precision}g` de C.
pub fn percent_g(value: f64, precision: usize) -> String {
    let p = precision.max(1);
    if value == 0.0 { return if value.is_sign_negative() { "-0" } else { "0" }.into(); }
    let scientific = format!("{:.*e}", p - 1, value);
    let (mantissa, exponent) = scientific.split_once('e').unwrap();
    let exponent: i32 = exponent.parse().unwrap();
    let trim = |s: &str| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s.to_string() };
    if exponent < -4 || exponent >= p as i32 {
        format!("{}e{}{:02}", trim(mantissa), if exponent < 0 { '-' } else { '+' }, exponent.abs())
    } else {
        trim(&format!("{:.*}", (p as i32 - 1 - exponent) as usize, value))
    }
}
fn is_undefined(x: f64) -> bool { !x.is_finite() }
fn shortest(value: f64) -> String {
    for p in [15, 16] {
        let s = percent_g(value, p);
        if s.parse::<f64>().unwrap() == value { return s; }
    }
    percent_g(value, 17)
}
pub fn integer(value: i64) -> String { value.to_string() }
pub fn big_integer(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    if value < 0 { out.push('-'); }
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 { out.push(','); }
        out.push(c);
    }
    out
}
/// Melder_pointer y Melder8_pointer: el `%p` de la biblioteca de C de Windows (UCRT), 16 cifras.
pub fn pointer<T>(p: *const T) -> String { format!("{:016X}", p as usize) }
pub fn boolean(value: bool) -> &'static str { if value { "yes" } else { "no" } }
pub fn onoff(value: bool) -> &'static str { if value { "on" } else { "off" } }
/// Melder_kleenean: `None` es «no se sabe».
pub fn kleenean(value: Option<bool>) -> &'static str { match value { Some(true) => "yes", Some(false) => "no", None => "unknown" } }
/// Melder_colour: `{rojo,verde,azul}`.
pub fn colour(red: f64, green: f64, blue: f64) -> String {
    if is_undefined(red) || is_undefined(green) || is_undefined(blue) { return "{--undefined--,--undefined--,--undefined--}".into(); }
    format!("{{{},{},{}}}", shortest(red), shortest(green), shortest(blue))
}
pub fn double(value: f64) -> String { if is_undefined(value) { UNDEFINED.into() } else { shortest(value) } }
pub fn double_overtly_real(value: f64) -> String {
    let mut s = double(value);
    if !is_undefined(value) && !s.contains(['.', 'e', 'E']) { s.push_str(".0"); }
    s
}
pub fn single(value: f64) -> String { if is_undefined(value) { UNDEFINED.into() } else { percent_g(value, 9) } }
pub fn half(value: f64) -> String { if is_undefined(value) { UNDEFINED.into() } else { percent_g(value, 4) } }
fn minimum_precision(value: f64) -> i64 { -(value.abs().log10().floor() as i64) }
/// `%.*f` de C; una precisión negativa equivale a la de por defecto, 6.
fn percent_f(value: f64, precision: i64) -> String {
    format!("{:.*}", if precision < 0 { 6 } else { precision as usize }, value)
}
pub fn fixed(value: f64, precision: i64) -> String {
    if value == 0.0 { return "0".into(); }
    if is_undefined(value) { return UNDEFINED.into(); }
    percent_f(value, minimum_precision(value).max(precision.min(60)))
}
pub fn fixed_exponent(value: f64, exponent: i64, precision: i64) -> String {
    if value == 0.0 { return "0".into(); }
    let factor = 10f64.powf(exponent as f64);
    if is_undefined(value) || factor == 0.0 || is_undefined(factor) { return UNDEFINED.into(); }
    let value = value / factor;
    format!("{}E{exponent}", percent_f(value, minimum_precision(value).max(precision.min(60))))
}
fn common_percent(value: f64, precision: i64, sign: &str) -> String {
    if value == 0.0 { return "0".into(); }
    let value = value * 100.0;
    if is_undefined(value) { return UNDEFINED.into(); }
    percent_f(value, minimum_precision(value).max(precision.min(60))) + sign
}
pub fn percent(value: f64, precision: i64) -> String { common_percent(value, precision, "%") }
pub fn graphical_percent(value: f64, precision: i64) -> String { common_percent(value, precision, "\\% ") }
pub fn hexadecimal(value: i64, precision: i64) -> String {
    if value < 0 { return UNDEFINED.into(); }
    let p = precision.min(60);
    if p == 0 && value == 0 { return String::new(); }
    format!("{:0w$X}", value, w = if p < 0 { 1 } else { p as usize })
}
fn complex(re: f64, im: f64, f: fn(f64) -> String) -> String {
    if is_undefined(re) || is_undefined(im) { return UNDEFINED.into(); }
    format!("{}{}{}i", f(re), if im < 0.0 { '-' } else { '+' }, f(im.abs()))
}
pub fn dcomplex(z: (f64, f64)) -> String { complex(z.0, z.1, shortest) }
pub fn scomplex(z: (f64, f64)) -> String { complex(z.0, z.1, |x| percent_g(x, 9)) }
pub fn natural_logarithm(ln_number: f64) -> String {
    if is_undefined(ln_number) { return UNDEFINED.into(); }
    let log10 = ln_number * NUM_LOG10E;
    if log10 < -1e15 { return "0".into(); }
    if log10 < -41.0 {
        let mut ceiling = log10.ceil();
        let mut remainder10 = 10f64.powf(log10 - ceiling);
        if remainder10 == 0.0 { return "0".into(); }
        while remainder10 < 1.0 { remainder10 *= 10.0; ceiling -= 1.0; }
        return format!("{}e{}", shortest(remainder10), ceiling as i64);
    }
    double(ln_number.exp())
}
fn graphical_float(number: &str) -> String {
    let Some((mantissa, exponent)) = number.split_once('e') else { return number.into() };
    let mut out = if mantissa == "1" { "10^^".to_string() } else { format!("{mantissa}·10^^") };
    let mut e = exponent.strip_prefix('+').unwrap_or(exponent);
    if let Some(rest) = e.strip_prefix('-') { out.push('-'); e = rest; }
    let e = e.trim_start_matches('0');
    let digits = e.len() - e.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    out + &e[..digits] + "^" + &e[digits..]
}
pub fn graphical_half(x: f64) -> String { graphical_float(&half(x)) }
pub fn graphical_single(x: f64) -> String { graphical_float(&single(x)) }
pub fn graphical_double(x: f64) -> String { graphical_float(&double(x)) }
pub fn graphical_natural_logarithm(x: f64) -> String { graphical_float(&natural_logarithm(x)) }

/// Longitud del número al principio del texto, o `None` (Praat no acepta ".5", ni espacios raros).
fn end_of_numeric_string(b: &[u8]) -> Option<usize> {
    let at = |i: usize| b.get(i).copied().unwrap_or(0);
    let digit = |i: usize| at(i).is_ascii_digit();
    let mut p = 0;
    while matches!(at(p), b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) { p += 1; }
    if matches!(at(p), b'+' | b'-') { p += 1; }
    if !digit(p) { return None; }
    if at(p) == b'0' && matches!(at(p + 1), b'x' | b'X') {
        p += 2;
        while at(p).is_ascii_hexdigit() { p += 1; }
        if at(p) == b'.' { p += 1; }
        while at(p).is_ascii_hexdigit() { p += 1; }
        if matches!(at(p), b'p' | b'P') { p += 1; }
        if matches!(at(p), b'+' | b'-') { p += 1; }
        while digit(p) { p += 1; }
        return Some(p);
    }
    while digit(p) { p += 1; }
    if at(p) == b'.' { p += 1; while digit(p) { p += 1; } }
    if matches!(at(p), b'e' | b'E') {
        p += 1;
        if matches!(at(p), b'+' | b'-') { p += 1; }
        if !digit(p) { return None; }
        while digit(p) { p += 1; }
    }
    if at(p) == b'%' { p += 1; }
    Some(p)
}
/// `Melder_atof`: devuelve NaN (undefined) si no es un número.
pub fn atof(s: &str) -> f64 {
    let Some(n) = end_of_numeric_string(s.as_bytes()) else { return f64::NAN };
    let text = s[..n].trim_start();
    let (number, factor) = match text.strip_suffix('%') { Some(x) => (x, Some(0.01)), None => (text, None) };
    let x = strtod(number);
    factor.map_or(x, |f| f * x)
}
fn strtod(s: &str) -> f64 {
    let (sign, body) = match s.as_bytes().first() { Some(b'-') => (-1.0, &s[1..]), Some(b'+') => (1.0, &s[1..]), _ => (1.0, s) };
    let Some(hex) = body.strip_prefix("0x").or(body.strip_prefix("0X")) else { return sign * body.parse::<f64>().unwrap_or(f64::NAN) };
    let (digits, exponent) = match hex.find(['p', 'P']) { Some(i) => (&hex[..i], hex[i + 1..].parse::<i32>().unwrap_or(0)), None => (hex, 0) };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    // Exacto hasta 13 cifras hexadecimales; Praat solo lo usa con enteros cortos.
    let mut x = 0.0;
    for c in whole.chars().chain(fraction.chars()) { x = x * 16.0 + c.to_digit(16).unwrap() as f64; }
    sign * x * 2f64.powi(exponent - 4 * fraction.len() as i32)
}
/// `strtoll (…, nullptr, 10)`: prefijo entero, saturado; 0 si no hay cifras.
pub fn atoi(s: &str) -> i64 {
    let s = s.trim_start_matches([' ', '\t', '\n', '\r', '\x0b', '\x0c']);
    let sign = usize::from(s.starts_with(['+', '-']));
    let n = sign + s[sign..].bytes().take_while(u8::is_ascii_digit).count();
    if n == sign { return 0; }
    s[..n].parse().unwrap_or(if s.starts_with('-') { i64::MIN } else { i64::MAX })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn like_praat() {
        assert_eq!(double(1000000000000.0), "1000000000000");
        assert_eq!(double(f64::NAN), UNDEFINED);
        assert_eq!(double(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(double(1e-7), "1e-07");
        assert_eq!(double(1e300), "1e+300");
        assert_eq!(fixed(0.00123, 1), "0.001");
        assert_eq!(fixed(1234.5678, 2), "1234.57");
        assert_eq!(percent(0.0312, 1), "3.1%");
        assert_eq!(big_integer(i64::MIN), "-9,223,372,036,854,775,808");
        assert_eq!(graphical_double(1e-7), "10^^-7^");
        assert_eq!(dcomplex((1.5, -2.0)), "1.5-2i");
        assert_eq!((onoff(true), onoff(false), kleenean(None), kleenean(Some(false))), ("on", "off", "unknown", "no"));
        assert_eq!(colour(0.25, 0.5, 0.875), "{0.25,0.5,0.875}");
        assert_eq!(colour(0.0, f64::NAN, 0.0), "{--undefined--,--undefined--,--undefined--}");
        assert!(atof(".5").is_nan() && atof("12e").is_nan());
        assert_eq!((atof("50%"), atof("0xFF"), atof("-3.e2abc")), (0.5, 255.0, -300.0));
        assert_eq!((atoi(" -12abc"), atoi("x")), (-12, 0));
    }
}

#[cfg(test)]
mod tests_de_punteros {
    #[test]
    fn pointer_de_ucrt() { assert_eq!(super::pointer(0x1a2b as *const u8), "0000000000001A2B"); }
}
