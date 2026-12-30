/*
 * This code implements the MD5 message-digest algorithm.
 * The algorithm is due to Ron Rivest.  This code was
 * written by Colin Plumb in 1993, no copyright is claimed.
 * This code is in the public domain; do with it what you wish.
 *
 * Equivalent code is available from RSA Data Security, Inc.
 * This code has been tested against that, and is equivalent,
 * except that you don't need to include two pages of legalese
 * with every copy.
 *
 * To compute the message digest of a chunk of bytes, declare an
 * MD5Context structure, pass it to MD5Init, call MD5Update as
 * needed on buffers full of bytes, and then call MD5Final, which
 * will fill a supplied 16-byte array with the digest.
 *
 * Changed so as no longer to depend on Colin Plumb's `usual.h' header
 * definitions; now uses stuff from dpkg's config.h.
 *  - Ian Jackson <ijackson@nyx.cs.du.edu>.
 * Still in the public domain.
 *
 * Josh Coalson: made some changes to integrate with libFLAC.
 * Still in the public domain.
 */
//! external/flac/flac_md5.c, MD5Transform.
const STEPS: [(usize, u32, u32); 64] = [
    (0, 0xd76aa478, 7),
    (1, 0xe8c7b756, 12),
    (2, 0x242070db, 17),
    (3, 0xc1bdceee, 22),
    (4, 0xf57c0faf, 7),
    (5, 0x4787c62a, 12),
    (6, 0xa8304613, 17),
    (7, 0xfd469501, 22),
    (8, 0x698098d8, 7),
    (9, 0x8b44f7af, 12),
    (10, 0xffff5bb1, 17),
    (11, 0x895cd7be, 22),
    (12, 0x6b901122, 7),
    (13, 0xfd987193, 12),
    (14, 0xa679438e, 17),
    (15, 0x49b40821, 22),
    (1, 0xf61e2562, 5),
    (6, 0xc040b340, 9),
    (11, 0x265e5a51, 14),
    (0, 0xe9b6c7aa, 20),
    (5, 0xd62f105d, 5),
    (10, 0x02441453, 9),
    (15, 0xd8a1e681, 14),
    (4, 0xe7d3fbc8, 20),
    (9, 0x21e1cde6, 5),
    (14, 0xc33707d6, 9),
    (3, 0xf4d50d87, 14),
    (8, 0x455a14ed, 20),
    (13, 0xa9e3e905, 5),
    (2, 0xfcefa3f8, 9),
    (7, 0x676f02d9, 14),
    (12, 0x8d2a4c8a, 20),
    (5, 0xfffa3942, 4),
    (8, 0x8771f681, 11),
    (11, 0x6d9d6122, 16),
    (14, 0xfde5380c, 23),
    (1, 0xa4beea44, 4),
    (4, 0x4bdecfa9, 11),
    (7, 0xf6bb4b60, 16),
    (10, 0xbebfbc70, 23),
    (13, 0x289b7ec6, 4),
    (0, 0xeaa127fa, 11),
    (3, 0xd4ef3085, 16),
    (6, 0x04881d05, 23),
    (9, 0xd9d4d039, 4),
    (12, 0xe6db99e5, 11),
    (15, 0x1fa27cf8, 16),
    (2, 0xc4ac5665, 23),
    (0, 0xf4292244, 6),
    (7, 0x432aff97, 10),
    (14, 0xab9423a7, 15),
    (5, 0xfc93a039, 21),
    (12, 0x655b59c3, 6),
    (3, 0x8f0ccc92, 10),
    (10, 0xffeff47d, 15),
    (1, 0x85845dd1, 21),
    (8, 0x6fa87e4f, 6),
    (15, 0xfe2ce6e0, 10),
    (6, 0xa3014314, 15),
    (13, 0x4e0811a1, 21),
    (4, 0xf7537e82, 6),
    (11, 0xbd3af235, 10),
    (2, 0x2ad7d2bb, 15),
    (9, 0xeb86d391, 21),
];

pub(super) struct Md5 {
    state: [u32; 4],
    bytes: u64,
    tail: Vec<u8>,
}

impl Md5 {
    pub fn new() -> Self {
        Self { state: [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476], bytes: 0, tail: Vec::with_capacity(64) }
    }

    fn transform(&mut self) {
        let mut input = [0u32; 16];
        for (x, bytes) in input.iter_mut().zip(self.tail.chunks_exact(4)) {
            *x = u32::from_le_bytes(bytes.try_into().unwrap());
        }
        let [mut a, mut b, mut c, mut d] = self.state;
        for (step, &(i, k, r)) in STEPS.iter().enumerate() {
            let f = match step / 16 {
                0 => d ^ (b & (c ^ d)),
                1 => c ^ (d & (b ^ c)),
                2 => b ^ c ^ d,
                _ => c ^ (b | !d),
            };
            let t = a.wrapping_add(f).wrapping_add(input[i]).wrapping_add(k);
            (a, b, c, d) = (d, b.wrapping_add(t.rotate_left(r)), b, c);
        }
        for (s, x) in self.state.iter_mut().zip([a,b,c,d]) {
            *s = s.wrapping_add(x);
        }
        self.tail.clear();
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.bytes += data.len() as u64;
        while !data.is_empty() {
            let n = data.len().min(64 - self.tail.len());
            self.tail.extend_from_slice(&data[..n]);
            data = &data[n..];
            if self.tail.len() == 64 {
                self.transform();
            }
        }
    }

    pub fn finish(mut self) -> [u8; 16] {
        let bits = self.bytes * 8;
        self.update(&[128]);
        self.update(&[0; 64][..(120 - self.tail.len()) % 64]);
        self.update(&bits.to_le_bytes());
        let mut result = [0; 16];
        for (dst, x) in result.chunks_exact_mut(4).zip(self.state) {
            dst.copy_from_slice(&x.to_le_bytes());
        }
        result
    }
}
