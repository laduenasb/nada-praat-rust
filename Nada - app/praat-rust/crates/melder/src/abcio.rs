// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/abcio.cpp: lectura de texto (texget) y lectura y escritura binaria (binget, binput).
use crate::aviso::Melder_warning;
use crate::error::{throw, Context, MelderError, R};
use crate::ftoa::{atof, atoi};
use crate::readtext::{is_space, MelderReadText};

fn integer_start(c: char) -> bool { c == '-' || c.is_ascii_digit() || c == '+' }

impl MelderReadText {
    fn fail<T>(&self, message: &str) -> R<T> { throw(format!("{message} (line {}).", self.line_number())) }
    /// Salta texto libre y comentarios (!) hasta un carácter que cumpla `start`.
    fn seek(&mut self, what: &str, inside: &str, start: fn(char) -> bool, forbidden: &[(fn(char) -> bool, &str)]) -> R<char> {
        let mut c = self.get_char();
        while !start(c) {
            if c == '\0' { return self.fail(&format!("Early end of text detected while looking for {what}")); }
            if c == '!' {
                loop {
                    c = self.get_char();
                    if c == '\n' || c == '\r' { break; }
                    if c == '\0' { return self.fail(&format!("Early end of text detected in comment while looking for {what}")); }
                }
            }
            for (test, found) in forbidden {
                if test(c) { return self.fail(&format!("Found {found} while looking for {what} in text")); }
            }
            while !is_space(c) {
                if c == '\0' { return self.fail(&format!("Early end of text detected{inside}")); }
                c = self.get_char();
            }
            c = self.get_char();
        }
        Ok(c)
    }
    fn token(&mut self, mut c: char, what: &str, long: &str) -> R<String> {
        let mut buffer = String::new();
        loop {
            if buffer.len() >= 40 { return self.fail(&format!("Found long text while {long} for {what} in text")); }
            if c as u32 > 127 { return self.fail(&format!("Found strange text while looking for {what} in text")); }
            buffer.push(c);
            c = self.get_char();
            if c == '\0' || is_space(c) { return Ok(buffer); }
        }
    }
    fn get_integer(&mut self) -> R<i64> {
        let what = "an integer";
        let c = self.seek(what, " in comment", integer_start, &[(|c| c == '"', "a string"), (|c| c == '<', "an enumerated value")])?;
        Ok(atoi(&self.token(c, what, "looking")?))
    }
    fn get_unsigned(&mut self) -> R<u64> {
        let what = "an unsigned integer";
        let c = self.seek(what, " in comment", |c| c.is_ascii_digit() || c == '+',
            &[(|c| c == '"', "a string"), (|c| c == '<', "an enumerated value"), (|c| c == '-', "a negative value")])?;
        let s = self.token(c, what, "searching")?;
        let digits: String = s.trim_start_matches('+').chars().take_while(char::is_ascii_digit).collect();
        Ok(if digits.is_empty() { 0 } else { digits.parse().unwrap_or(u64::MAX) })
    }
    fn get_real(&mut self) -> R<f64> {
        let what = "a real number";
        let s = loop {
            let c = self.seek(what, " in comment while looking for a real number", integer_start, &[(|c| c == '"', "a string"), (|c| c == '<', "an enumerated value")])?;
            let s = self.token(c, what, "searching")?;
            if s != "+" { break s; }   // un «+» suelto aparece en números complejos
        };
        if let Some((n, d)) = s.split_once('/') {
            let (n, d) = (atof(n), atof(d));
            return Ok(if !n.is_finite() || !d.is_finite() || d == 0.0 { f64::NAN } else { n / d });
        }
        Ok(atof(&s))
    }
    fn get_complex(&mut self) -> R<(f64, f64)> {
        let what = "a complex number";
        let mut c = self.seek(what, " in comment while looking for a complex number", integer_start, &[(|c| c == '"', "a string"), (|c| c == '<', "an enumerated value")])?;
        let (mut re, mut im) = (String::new(), String::new());
        let (mut in_exponent, mut in_number) = (false, false);
        let negative = loop {
            if re.len() >= 40 { return self.fail("Found long text while searching for a complex number in text"); }
            if c as u32 > 127 { return self.fail("Found strange text while looking for a complex number in text"); }
            if in_exponent {
                if c == '+' || c == '-' {
                    if in_number { break c == '-'; }
                    in_number = true;
                } else if c.is_ascii_digit() {
                    in_number = true;
                } else if in_number {
                    break false;
                } else {
                    return self.fail("Found unexpected symbol in the exponent of a complex number");
                }
            } else if !re.is_empty() && (c == '+' || c == '-') {
                break c == '-';
            }
            if c == 'e' || c == 'E' { in_exponent = true; }
            re.push(c);
            c = self.get_char();
            if c == '\0' { return self.fail("Missing imaginary part in complex number"); }
            if is_space(c) { return self.fail("Found a space within a complex number"); }
        };
        c = self.get_char();
        if !integer_start(c) { return self.fail("Found strange text while looking for the imaginary part of a complex number in text"); }
        loop {
            if im.len() >= 40 { return self.fail("Found long text while searching for the imaginary part of a complex number in text"); }
            if c as u32 > 127 { return self.fail("Found strange text while looking for the imaginary part of a complex number in text"); }
            im.push(c);
            c = self.get_char();
            if c == '\0' || is_space(c) { return self.fail("Missing i in a complex number in text"); }
            if c == 'i' { break; }
        }
        Ok((atof(&re), atof(&im) * if negative { -1.0 } else { 1.0 }))
    }
    pub fn enumerated(&mut self, get_value: fn(&str) -> i32) -> R<i32> {
        self.seek("an enumerated value", " in comment while looking for an enumerated value", |c| c == '<', &[(integer_start, "a number"), (|c| c == '"', "a string")])?;
        let (mut buffer, mut n) = (String::new(), 0);
        loop {
            if n >= 40 { return self.fail("Found strange text while reading an enumerated value in text"); }
            let c = self.get_char();
            if c == '\0' { return self.fail("Early end of text detected while reading an enumerated value"); }
            if is_space(c) && c != ' ' { return self.fail("No matching '>' while reading an enumerated value"); }
            if c == '>' { break; }
            buffer.push(c);
            n += 1;
        }
        let value = get_value(&buffer);
        if value < 0 { return throw(format!("\"{buffer}\" is not a value of the enumerated type.")); }
        Ok(value)
    }
    pub fn string(&mut self) -> R<Option<String>> {
        self.seek("a string", " while looking for a string", |c| c == '"', &[(integer_start, "a number"), (|c| c == '<', "an enumerated value")])?;
        let mut buffer = String::new();
        loop {
            let c = self.get_char();
            if c == '\0' { return self.fail("Early end of text detected while reading a string"); }
            if c == '"' {
                let next = self.get_char();
                if next == '\0' || is_space(next) { return Ok(Some(buffer)); }
                if next != '"' {
                    return throw(format!("Character {next} following quote (line {}). End of string or undoubled quote?", self.line_number()));
                }
            }
            buffer.push(c);
        }
    }
    fn ranged(&mut self, min: i64, max: i64, shown: &str, kind: &str) -> R<i64> {
        self.get_integer()
            .and_then(|x| if x < min || x > max { throw(format!("Value ({x}) out of range ({shown}).")) } else { Ok(x) })
            .context(|| format!("Signed {kind}integer not read from text file."))
    }
    pub fn i8(&mut self) -> R<i64> { self.ranged(-128, 127, "-128 .. +127", "small ") }
    pub fn i16(&mut self) -> R<i64> { self.ranged(-32768, 32767, "-32768 .. +32767", "short ") }
    pub fn i32(&mut self) -> R<i64> { self.ranged(i32::MIN as i64, i32::MAX as i64, "-2147483648 .. +2147483647", "") }
    pub fn u8(&mut self) -> R<i64> { Ok(self.ranged_unsigned(255, "small ")? as i64) }
    fn ranged_unsigned(&mut self, max: u64, kind: &str) -> R<u64> {
        self.get_unsigned()
            .and_then(|x| if x > max { throw(format!("Value ({x}) out of range (0 .. {max}).")) } else { Ok(x) })
            .context(|| format!("Unsigned {kind}integer not read from text file."))
    }
    /// texgetu16.
    pub fn u16(&mut self) -> R<u16> { Ok(self.ranged_unsigned(u16::MAX as u64, "short ")? as u16) }
    /// texgetu32.
    pub fn u32(&mut self) -> R<u32> { Ok(self.ranged_unsigned(u32::MAX as u64, "")? as u32) }
    pub fn real(&mut self) -> R<f64> { self.get_real() }
    pub fn complex(&mut self) -> R<(f64, f64)> { self.get_complex() }
    pub fn eb(&mut self) -> R<bool> { self.enumerated(|s| two(s, "false", "true")).map(|x| x == 1) }
    pub fn eq(&mut self) -> R<bool> { self.enumerated(|s| two(s, "no", "yes")).map(|x| x == 1) }
    pub fn ex(&mut self) -> R<bool> { self.enumerated(|s| two(s, "absent", "exists")).map(|x| x == 1) }
}
/// `Melder_equ_firstCharacterCaseInsensitive`.
pub fn equal_first_insensitive(a: &str, b: &str) -> bool {
    let (mut a, mut b) = (a.chars(), b.chars());
    match (a.next(), b.next()) {
        (None, None) => true,
        (Some(x), Some(y)) => x.to_lowercase().eq(y.to_lowercase()) && a.as_str() == b.as_str(),
        _ => false,
    }
}
fn two(s: &str, no: &str, yes: &str) -> i32 {
    match s { "\t" => 0, "\n" => 1, _ if equal_first_insensitive(s, no) => 0, _ if equal_first_insensitive(s, yes) => 1, _ => -1 }
}

/// Lectura binaria, siempre con el byte más significativo primero.
pub struct BinIn<'a> { pub data: &'a [u8], pub position: usize }
impl<'a> BinIn<'a> {
    pub fn new(data: &'a [u8]) -> Self { Self { data, position: 0 } }
    pub fn bytes<const N: usize>(&mut self, what: &str, error: &str) -> R<[u8; N]> {
        match self.data.get(self.position..self.position + N) {
            Some(b) => { self.position += N; Ok(b.try_into().unwrap()) }
            None => Err(MelderError(format!("Reached end of file while trying to read {what}\n{error}"))),
        }
    }
    pub fn u8(&mut self) -> R<i64> { Ok(self.bytes::<1>("a byte.", "Unsigned integer not read from 1 byte in binary file.")?[0] as i64) }
    pub fn i8(&mut self) -> R<i64> { Ok(self.bytes::<1>("a byte.", "Signed integer not read from 1 byte in binary file.")?[0] as i8 as i64) }
    pub fn bool8(&mut self) -> R<bool> { Ok(self.bytes::<1>("a byte.", "Boolean not read from 1 byte in binary file.")?[0] != 0) }
    pub fn e8(&mut self, min: i32, max: i32, kind: &str) -> R<i32> {
        let x = self.bytes::<1>("a byte.", "Enumerated type not read from 1 byte in binary file.")?[0] as i8 as i32;
        if x < min || x > max { return throw(format!("{x} is not a value of enumerated type <{kind}>.\nEnumerated type not read from 1 byte in binary file.")); }
        Ok(x)
    }
    pub fn i16(&mut self) -> R<i64> { Ok(i16::from_be_bytes(self.bytes("two bytes.", "Signed integer not read from 2 bytes in binary file.")?) as i64) }
    pub fn u16(&mut self) -> R<u16> { Ok(u16::from_be_bytes(self.bytes("two bytes.", "Unsigned integer not read from 2 bytes in binary file.")?)) }
    pub fn i32(&mut self) -> R<i64> { Ok(i32::from_be_bytes(self.bytes("four bytes.", "Signed integer not read from 4 bytes in binary file.")?) as i64) }
    pub fn u32(&mut self) -> R<u32> { Ok(u32::from_be_bytes(self.bytes("four bytes.", "Unsigned integer not read from 4 bytes in binary file.")?)) }
    pub fn r32(&mut self) -> R<f64> {
        let x = f32::from_be_bytes(self.bytes("four bytes.", "Floating-point number not read from 4 bytes in binary file.")?);
        Ok(if x.is_finite() { x as f64 } else { f64::NAN })
    }
    pub fn r64(&mut self) -> R<f64> {
        let x = f64::from_be_bytes(self.bytes("eight bytes.", "Floating-point number not read from 8 bytes in binary file.")?);
        Ok(if x.is_finite() { x } else { f64::NAN })
    }
    /// bingetc128.
    pub fn complex(&mut self) -> R<(f64, f64)> {
        (|| Ok((self.r64()?, self.r64()?)))().context(|| "Complex number not read from 16 bytes in binary file.".into())
    }
    /// bingetc64.
    pub fn c64(&mut self) -> R<(f64, f64)> {
        (|| Ok((self.r32()?, self.r32()?)))().context(|| "Complex number not read from 8 bytes in binary file.".into())
    }
    const S2: &'static str = "Signed integer not read from 2 bytes in binary file.";
    const U2: &'static str = "Unsigned integer not read from 2 bytes in binary file.";
    const S3: &'static str = "Signed integer not read from 3 bytes in binary file.";
    const S4: &'static str = "Signed integer not read from 4 bytes in binary file.";
    const U4: &'static str = "Unsigned integer not read from 4 bytes in binary file.";
    /// bingeti16LE. En Windows el orden bajo-alto es el nativo, y el mensaje de fin de archivo nombra el tipo.
    pub fn i16le(&mut self) -> R<i64> { Ok(i16::from_le_bytes(self.bytes("a signed 16-bit integer.", Self::S2)?) as i64) }
    /// bingetu16LE.
    pub fn u16le(&mut self) -> R<u16> { Ok(u16::from_le_bytes(self.bytes("an unsigned 16-bit integer.", Self::U2)?)) }
    /// bingeti24.
    pub fn i24(&mut self) -> R<i64> {
        let [a, b, c] = self.bytes("three bytes.", Self::S3)?;
        Ok((i32::from_be_bytes([a, b, c, 0]) >> 8) as i64)
    }
    /// bingeti24LE.
    pub fn i24le(&mut self) -> R<i64> {
        let [a, b, c] = self.bytes("three bytes.", Self::S3)?;
        Ok((i32::from_be_bytes([c, b, a, 0]) >> 8) as i64)
    }
    /// bingeti32LE.
    pub fn i32le(&mut self) -> R<i64> { Ok(i32::from_le_bytes(self.bytes("a signed 32-bit integer.", Self::S4)?) as i64) }
    /// bingetu32LE.
    pub fn u32le(&mut self) -> R<u32> { Ok(u32::from_le_bytes(self.bytes("an unsigned 32-bit integer.", Self::U4)?)) }
    /// bingetr32LE. En Windows se lee el `float` tal cual: los infinitos y los NaN se conservan.
    pub fn r32le(&mut self) -> R<f64> {
        Ok(f32::from_le_bytes(self.bytes("a 32-bit floating-point number.", "Floating-point number not read from 4 bytes in binary file.")?) as f64)
    }
    /// bingetr64LE. Como `r32le`, sin convertir los no finitos.
    pub fn r64le(&mut self) -> R<f64> {
        Ok(f64::from_le_bytes(self.bytes("a 64-bit floating-point number.", "Floating-point number not read from 8 bytes in binary file.")?))
    }
    /// bingetr80: coma flotante extendida de 80 bits, byte alto primero.
    pub fn r80(&mut self) -> R<f64> {
        let b: [u8; 10] = self.bytes("ten bytes.", "Floating-point number not read from 10 bytes in binary file.")?;
        let exponent = ((b[0] as i32 & 0x7f) << 8) | b[1] as i32;
        let high = u32::from_be_bytes([b[2], b[3], b[4], b[5]]);
        let low = u32::from_be_bytes([b[6], b[7], b[8], b[9]]);
        let x = if exponent == 0 && high == 0 && low == 0 {
            0.0
        } else if exponent == 0x7fff {
            return Ok(f64::NAN);
        } else {
            ldexp(high as f64, exponent - 16383 - 31) + ldexp(low as f64, exponent - 16383 - 63)
        };
        Ok(if b[0] & 0x80 != 0 { -x } else { x })
    }
    /// bingete16.
    pub fn e16(&mut self, min: i32, max: i32, kind: &str) -> R<i32> {
        let error = "Enumerated value not read from 2 bytes in binary file.";
        let x = i16::from_be_bytes(self.bytes("two bytes.", error)?) as i32;
        if x < min || x > max { return throw(format!("{x} is not a value of enumerated type \"{kind}\".\n{error}")); }
        Ok(x)
    }
    /// bingets8, bingets16 y bingets32: los bytes tal cual, precedidos de su número.
    fn narrow(&mut self, length: R<u32>) -> R<Option<String>> {
        length.and_then(|n| {
            let Some(bytes) = self.data.get(self.position..).and_then(|rest| rest.get(..n as usize)) else {
                return throw(format!("Reached end of file while trying to read {n} one-byte characters."));
            };
            self.position += n as usize;
            Ok(Some(bytes.iter().take_while(|&&b| b != 0).map(|&b| char::from(b)).collect()))
        }).context(|| "Text not read from a binary file.".into())
    }
    pub fn s16(&mut self) -> R<Option<String>> { let n = self.u16().map(u32::from); self.narrow(n) }
    pub fn s32(&mut self) -> R<Option<String>> { let n = self.u32(); self.narrow(n) }
    fn text(&mut self, length: usize, utf16: bool) -> R<Option<String>> {
        let read = |me: &mut Self| -> R<String> {
            let mut out = String::new();
            for _ in 0..length {
                let u = if utf16 { me.u16()? as u32 } else { me.u8()? as u32 };
                out.push(if utf16 && (0xd800..=0xdfff).contains(&u) {
                    if u > 0xdbff { return throw(format!("Incorrect Unicode value (first surrogate member {u}).")); }
                    let v = me.u16()? as u32;
                    if !(0xdc00..=0xdfff).contains(&v) { return throw(format!("Incorrect Unicode value (second surrogate member {v}).")); }
                    char::from_u32(0x10000 + ((u & 0x3ff) << 10) + (v & 0x3ff)).unwrap()
                } else {
                    char::from_u32(u).unwrap()
                });
            }
            if let Some(n) = out.find('\0') { out.truncate(n); }   // en Praat el texto acaba en el primer nulo
            Ok(out)
        };
        read(self).map(Some).context(|| "Text not read from a binary file.".into())
    }
    pub fn s8(&mut self) -> R<Option<String>> { let n = self.u8().map(|n| n as u32); self.narrow(n) }
    // Un fin de archivo en el número de caracteres también lleva «Text not read…».
    pub fn w8(&mut self) -> R<Option<String>> {
        let n = (|| Ok(match self.u8()? { 0xff => (self.u8()? as usize, true), n => (n as usize, false) }))();
        let (n, utf16) = n.context(|| "Text not read from a binary file.".into())?;
        self.text(n, utf16)
    }
    pub fn w16(&mut self) -> R<Option<String>> {
        let n = (|| Ok(match self.u16()? { 0xffff => (self.u16()? as usize, true), n => (n as usize, false) }))();
        let (n, utf16) = n.context(|| "Text not read from a binary file.".into())?;
        self.text(n, utf16)
    }
    pub fn w32(&mut self) -> R<Option<String>> {
        let n = (|| Ok(match self.u32()? { 0xffff_ffff => (self.u32()? as usize, true), n => (n as usize, false) }))();
        let (n, utf16) = n.context(|| "Text not read from a binary file.".into())?;
        self.text(n, utf16)
    }
}

#[derive(Default)]
pub struct BinOut { pub data: Vec<u8> }
impl BinOut {
    pub fn u8(&mut self, x: i64) { self.data.push(x as u8); }
    pub fn bool8(&mut self, x: bool) { self.data.push(x as u8); }
    pub fn i16(&mut self, x: i64) { self.data.extend((x as i16).to_be_bytes()); }
    pub fn integer16(&mut self, x: i64) -> R<()> {
        if i16::try_from(x).is_err() {
            return throw(format!("The number {x} is too big to fit into 16 bits.\nSigned integer not written to 2 bytes in binary file."));
        }
        self.i16(x);
        Ok(())
    }
    pub fn i32(&mut self, x: i64) { self.data.extend((x as i32).to_be_bytes()); }
    pub fn integer32(&mut self, x: i64) -> R<()> {
        if i32::try_from(x).is_err() {
            return throw(format!("The number {x} is too big to fit into 32 bits.\nSigned integer not written to 4 bytes in binary file."));
        }
        self.i32(x);
        Ok(())
    }
    /// En Windows la conversión a 32 bits no es nativa: trunca la mantisa y escribe Infinity si no es finito.
    pub fn r32(&mut self, x: f64) { self.data.extend(r32_bits(x).to_be_bytes()); }
    /// En Windows se escriben los 8 bytes tal cual, invertidos.
    pub fn r64(&mut self, x: f64) { self.data.extend(x.to_be_bytes()); }
    /// binputc128.
    pub fn complex(&mut self, z: (f64, f64)) { self.r64(z.0); self.r64(z.1); }
    /// binputc64.
    pub fn c64(&mut self, z: (f64, f64)) { self.r32(z.0); self.r32(z.1); }
    /// binputu16, binputu32 y binpute16: se trunca a las cifras bajas.
    pub fn u16(&mut self, x: u16) { self.data.extend(x.to_be_bytes()); }
    pub fn u32(&mut self, x: u32) { self.data.extend(x.to_be_bytes()); }
    pub fn i16le(&mut self, x: i64) { self.data.extend((x as i16).to_le_bytes()); }
    pub fn u16le(&mut self, x: u16) { self.data.extend(x.to_le_bytes()); }
    pub fn i24(&mut self, x: i64) { self.data.extend(&(x as i32).to_be_bytes()[1..]); }
    pub fn i24le(&mut self, x: i64) { self.data.extend(&(x as i32).to_le_bytes()[..3]); }
    pub fn i32le(&mut self, x: i64) { self.data.extend((x as i32).to_le_bytes()); }
    pub fn u32le(&mut self, x: u32) { self.data.extend(x.to_le_bytes()); }
    /// binputr32LE: en Windows es la conversión `(float) x`, que redondea (a diferencia de `r32`).
    pub fn r32le(&mut self, x: f64) { self.data.extend((x as f32).to_le_bytes()); }
    pub fn r64le(&mut self, x: f64) { self.data.extend(x.to_le_bytes()); }
    /// binputr80.
    pub fn r80(&mut self, x: f64) {
        let sign = if x < 0.0 { 0x8000 } else { 0 };
        let x = x.abs();
        let (mut exponent, mut high, mut low) = (0i32, 0u32, 0u32);
        if x != 0.0 {
            if !x.is_finite() {
                exponent = sign | 0x7fff;
            } else {
                let (mut mantissa, e) = frexp(x);
                exponent = e + 16382;
                if exponent < 0 { mantissa = ldexp(mantissa, exponent); exponent = 0; }
                exponent |= sign;
                mantissa = ldexp(mantissa, 32);
                high = mantissa.floor() as u32;
                low = ldexp(mantissa - mantissa.floor(), 32).floor() as u32;
            }
        } else {
            // Praat escribe diez ceros: el signo no llega a los bytes.
        }
        self.data.extend([(exponent >> 8) as u8, exponent as u8]);
        self.data.extend(high.to_be_bytes());
        self.data.extend(low.to_be_bytes());
    }
    /// binputs8, binputs16 y binputs32 (texto de un byte por carácter).
    fn narrow(&mut self, s: Option<&[u8]>, limit: usize, width: usize, shown: &str) {
        let s = s.unwrap_or_default();
        let s = &s[..s.iter().position(|&b| b == 0).unwrap_or(s.len())];
        if s.len() > limit { Melder_warning(&format!("Text of {} characters truncated to {shown} characters.", s.len())); }
        let n = s.len().min(limit);
        self.data.extend(&(n as u32).to_be_bytes()[4 - width..]);
        self.data.extend(&s[..n]);
    }
    pub fn s8(&mut self, s: Option<&[u8]>) { self.narrow(s, 0xff, 1, "255"); }
    pub fn s16(&mut self, s: Option<&[u8]>) { self.narrow(s, 0xffff, 2, "65535"); }
    pub fn s32(&mut self, s: Option<&[u8]>) { self.narrow(s, 0xffff_ffff, 4, "4,294,967,295"); }
    fn text(&mut self, s: &Option<String>, limit: usize, width: usize) {
        let s = s.as_deref().unwrap_or("");
        let ascii = s.is_ascii();
        let mut length = s.chars().count();
        if length > limit - 1 {
            let shown = match width { 1 => "254", 2 => "65534", _ => "4,294,967,294" };
            Melder_warning(&format!("Text of {length} characters truncated to {shown} characters."));
            length = limit - 1;
        }
        let mut size = |n: usize| self.data.extend(&(n as u32).to_be_bytes()[4 - width..]);
        if !ascii { size(limit); }
        size(length);
        for c in s.chars().take(length) {
            if ascii { self.data.push(c as u8); } else { self.data.extend(c.encode_utf16(&mut [0; 2]).iter().flat_map(|u| u.to_be_bytes())); }
        }
    }
    pub fn w8(&mut self, s: &Option<String>) { self.text(s, 0xff, 1); }
    pub fn w16(&mut self, s: &Option<String>) { self.text(s, 0xffff, 2); }
    pub fn w32(&mut self, s: &Option<String>) { self.text(s, 0xffff_ffff, 4); }
}
/// `ldexp` de C.
fn ldexp(mut x: f64, mut exponent: i32) -> f64 {
    while exponent > 1000 { x *= 2f64.powi(1000); exponent -= 1000; }
    while exponent < -1000 { x *= 2f64.powi(-1000); exponent += 1000; }
    x * 2f64.powi(exponent)
}
/// `frexp` de C para un positivo finito: mantisa en [0,5, 1) y exponente.
fn frexp(x: f64) -> (f64, i32) {
    let (x, extra) = if x < f64::MIN_POSITIVE { (x * 2f64.powi(64), -64) } else { (x, 0) };
    let bits = x.to_bits();
    (f64::from_bits(bits & 0x000f_ffff_ffff_ffff | 1022 << 52), (bits >> 52) as i32 - 1022 + extra)
}
fn r32_bits(x: f64) -> u32 {
    let sign = if x < 0.0 { 1u32 << 31 } else { 0 };
    let x = x.abs();
    if x == 0.0 { return sign; }
    let bits = x.to_bits();
    let mut exponent = (bits >> 52) as i32 - 1022;   // como frexp, para números normales de 64 bits
    if exponent > 128 || !x.is_finite() { return sign | 0x7f80_0000; }
    if exponent < -200 { return sign; }
    let mut mantissa = f64::from_bits(bits & 0x000f_ffff_ffff_ffff | 1022 << 52);
    exponent += 126;
    if exponent <= 0 { mantissa *= 2f64.powi(exponent - 1); exponent = 0; }
    sign | (exponent as u32) << 23 | (mantissa * 16777216.0).floor() as u32 & 0x007f_ffff
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_and_binary() {
        let mut t = MelderReadText::from_text("xmin = 3 ! comentario \"x\"\n name = \"a\"\"b\" n? <Yes> 1/4 z = 1.5e-3-2i");
        assert_eq!(t.i32().unwrap(), 3);
        assert_eq!(t.string().unwrap().unwrap(), "a\"b");
        assert!(t.eq().unwrap());
        assert_eq!(t.real().unwrap(), 0.25);
        assert_eq!(t.complex().unwrap(), (0.0015, -2.0));
        assert!(t.i32().unwrap_err().0.starts_with("Early end of text detected while looking for an integer (line 2)."));
        let mut b = BinOut::default();
        b.r32(0.1); b.r32(-2.5); b.w16(&Some("añ𝄞".into())); b.w16(&Some("ab".into()));
        assert_eq!(b.data[..4], 0x3dccccccu32.to_be_bytes());   // truncado; redondeado sería …cd
        let mut i = BinIn::new(&b.data);
        i.r32().unwrap();
        assert_eq!(i.r32().unwrap(), -2.5);
        assert_eq!(i.w16().unwrap().unwrap(), "añ𝄞");
        assert_eq!(i.w16().unwrap().unwrap(), "ab");
        assert!(i.u8().is_err());
    }
    #[test]
    fn todos_los_anchos() {
        let mut b = BinOut::default();
        b.i16le(-2); b.u16le(0xabcd); b.i24(-8388608); b.i24le(8388607); b.i32le(i32::MIN as i64); b.u32le(u32::MAX);
        b.u16(0xfffe); b.u32(0x01020304); b.r32le(0.1); b.r64le(f64::INFINITY); b.c64((1.5, -2.0)); b.complex((3.0, -4.0));
        b.s8(Some(b"ab")); b.s16(None); b.s32(Some(b"xyz\0q"));
        assert_eq!(b.data[..4], [0xfe, 0xff, 0xcd, 0xab]);
        assert_eq!(b.data[4..10], [0x80, 0, 0, 0xff, 0xff, 0x7f]);
        let mut i = BinIn::new(&b.data);
        assert_eq!((i.i16le().unwrap(), i.u16le().unwrap(), i.i24().unwrap(), i.i24le().unwrap()), (-2, 0xabcd, -8388608, 8388607));
        assert_eq!((i.i32le().unwrap(), i.u32le().unwrap(), i.u16().unwrap(), i.u32().unwrap()), (i32::MIN as i64, u32::MAX, 0xfffe, 0x01020304));
        assert_eq!(i.r32le().unwrap(), 0.1f32 as f64);   // redondeado, no truncado
        assert_eq!(i.r64le().unwrap(), f64::INFINITY);
        assert_eq!((i.c64().unwrap(), i.complex().unwrap()), ((1.5, -2.0), (3.0, -4.0)));
        assert_eq!((i.s8().unwrap().unwrap(), i.s16().unwrap().unwrap(), i.s32().unwrap().unwrap()), ("ab".into(), String::new(), "xyz".into()));
        assert_eq!(i.e16(0, 1, "k").unwrap_err().0, "Reached end of file while trying to read two bytes.\nEnumerated value not read from 2 bytes in binary file.");
        assert_eq!(BinIn::new(&[0, 5]).e16(0, 1, "k").unwrap_err().0, "5 is not a value of enumerated type \"k\".\nEnumerated value not read from 2 bytes in binary file.");
        assert_eq!(BinIn::new(&[3, b'a']).s8().unwrap_err().0, "Reached end of file while trying to read 3 one-byte characters.\nText not read from a binary file.");
    }
    #[test]
    fn ochenta_bits() {
        let mut b = BinOut::default();
        b.r80(44100.0);
        assert_eq!(b.data, [0x40, 0x0e, 0xac, 0x44, 0, 0, 0, 0, 0, 0]);
        for x in [0.0, 1.0, -0.1, 1e300, -1e-310, f64::MAX, f64::MIN_POSITIVE] {
            let mut b = BinOut::default();
            b.r80(x);
            assert_eq!(BinIn::new(&b.data).r80().unwrap(), x);
        }
        let mut b = BinOut::default();
        b.r80(f64::NEG_INFINITY);
        assert_eq!(b.data[..2], [0xff, 0xff]);
        assert!(BinIn::new(&b.data).r80().unwrap().is_nan());
    }
    #[test]
    fn sin_signo_de_texto() {
        assert_eq!(MelderReadText::from_text("65535").u16().unwrap(), 65535);
        assert_eq!(MelderReadText::from_text("4294967296").u32().unwrap_err().0, "Value (4294967296) out of range (0 .. 4294967295).\nUnsigned integer not read from text file.");
        assert_eq!(MelderReadText::from_text("256").u8().unwrap_err().0, "Value (256) out of range (0 .. 255).\nUnsigned small integer not read from text file.");
    }
}
