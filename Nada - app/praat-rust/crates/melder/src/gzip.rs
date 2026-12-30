// SPDX-License-Identifier: GPL-3.0-or-later
//! Descompresión gzip (RFC 1951 y 1952). Praat usa external/zlib solo para leer; aquí hay una implementación propia.
use crate::error::{throw, R};

struct Bits<'a> { data: &'a [u8], at: usize, bit: u32 }
impl Bits<'_> {
    fn bits(&mut self, n: u32) -> R<u32> {
        let mut v = 0;
        for i in 0..n {
            let Some(b) = self.data.get(self.at) else { return throw("Incomplete zip file.") };
            v |= ((*b as u32 >> self.bit) & 1) << i;
            self.bit += 1;
            if self.bit == 8 { self.bit = 0; self.at += 1; }
        }
        Ok(v)
    }
    fn symbol(&mut self, h: &Huffman) -> R<usize> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for count in &h.counts[1..] {
            code |= self.bits(1)? as i32;
            if code - count < first { return Ok(h.symbols[(index + code - first) as usize]); }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        throw("Invalid zip code.")
    }
}
struct Huffman { counts: [i32; 16], symbols: Vec<usize> }
fn huffman(lengths: &[u32]) -> Huffman {
    let mut counts = [0; 16];
    for l in lengths { counts[*l as usize] += 1; }
    counts[0] = 0;
    let mut symbols: Vec<usize> = (0..lengths.len()).filter(|i| lengths[*i] > 0).collect();
    symbols.sort_by_key(|i| (lengths[*i], *i));
    Huffman { counts, symbols }
}
const LENGTH: [(usize, u32); 29] = [(3,0),(4,0),(5,0),(6,0),(7,0),(8,0),(9,0),(10,0),(11,1),(13,1),(15,1),(17,1),(19,2),(23,2),(27,2),(31,2),(35,3),(43,3),(51,3),(59,3),(67,4),(83,4),(99,4),(115,4),(131,5),(163,5),(195,5),(227,5),(258,0)];
const DISTANCE: [(usize, u32); 30] = [(1,0),(2,0),(3,0),(4,0),(5,1),(7,1),(9,2),(13,2),(17,3),(25,3),(33,4),(49,4),(65,5),(97,5),(129,6),(193,6),(257,7),(385,7),(513,8),(769,8),(1025,9),(1537,9),(2049,10),(3073,10),(4097,11),(6145,11),(8193,12),(12289,12),(16385,13),(24577,13)];

fn inflate(data: &[u8]) -> R<Vec<u8>> {
    let mut b = Bits { data, at: 0, bit: 0 };
    let mut out = Vec::new();
    loop {
        let last = b.bits(1)?;
        let (literals, distances) = match b.bits(2)? {
            0 => {
                if b.bit > 0 { b.bit = 0; b.at += 1; }
                let n = b.bits(16)? as usize;
                b.bits(16)?;
                let Some(block) = data.get(b.at..b.at + n) else { return throw("Incomplete zip file.") };
                out.extend_from_slice(block);
                b.at += n;
                if last == 1 { return Ok(out); }
                continue;
            }
            1 => {
                let l: Vec<u32> = (0..288).map(|i| if i < 144 { 8 } else if i < 256 { 9 } else if i < 280 { 7 } else { 8 }).collect();
                (huffman(&l), huffman(&[5; 30]))
            }
            2 => {
                let (nl, nd, nc) = (b.bits(5)? as usize + 257, b.bits(5)? as usize + 1, b.bits(4)? as usize + 4);
                let mut l = [0; 19];
                for i in [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15].into_iter().take(nc) { l[i] = b.bits(3)?; }
                let codes = huffman(&l);
                let mut l = Vec::new();
                while l.len() < nl + nd {
                    let (value, n) = match b.symbol(&codes)? {
                        16 => (match l.last() { Some(x) => *x, None => return throw("Invalid zip code.") }, 3 + b.bits(2)?),
                        17 => (0, 3 + b.bits(3)?),
                        18 => (0, 11 + b.bits(7)?),
                        s => (s as u32, 1),
                    };
                    for _ in 0..n { l.push(value); }
                }
                (huffman(&l[..nl]), huffman(&l[nl..nl + nd]))
            }
            _ => return throw("Invalid zip code."),
        };
        loop {
            match b.symbol(&literals)? {
                s @ 0..=255 => out.push(s as u8),
                256 => break,
                s => {
                    let Some((base, extra)) = LENGTH.get(s - 257) else { return throw("Invalid zip code.") };
                    let n = base + b.bits(*extra)? as usize;
                    let Some((base, extra)) = DISTANCE.get(b.symbol(&distances)?) else { return throw("Invalid zip code.") };
                    let d = base + b.bits(*extra)? as usize;
                    if d > out.len() { return throw("Invalid zip code."); }
                    for _ in 0..n { out.push(out[out.len() - d]); }
                }
            }
        }
        if last == 1 { return Ok(out); }
    }
}
/// Primer miembro de un archivo gzip.
pub fn gunzip(data: &[u8]) -> R<Vec<u8>> {
    if data.len() < 18 || data[..3] != [0x1f, 0x8b, 8] { return throw("Could not open GZIP file."); }
    let (flags, mut at) = (data[3], 10);
    if flags & 4 != 0 { at += 2 + data[at] as usize + 256 * data[at + 1] as usize; }
    for f in [8, 16] {
        if flags & f != 0 { while data.get(at).is_some_and(|b| *b != 0) { at += 1; } at += 1; }
    }
    if flags & 2 != 0 { at += 2; }
    match data.get(at..) { Some(d) => inflate(d), None => throw("Incomplete zip file.") }
}
