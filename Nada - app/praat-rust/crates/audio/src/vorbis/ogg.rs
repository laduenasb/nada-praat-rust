/********************************************************************
 *                                                                  *
 * THIS FILE IS PART OF THE Ogg CONTAINER SOURCE CODE.              *
 * USE, DISTRIBUTION AND REPRODUCTION OF THIS LIBRARY SOURCE IS     *
 * GOVERNED BY A BSD-STYLE SOURCE LICENSE INCLUDED WITH THIS SOURCE *
 * IN 'COPYING'. PLEASE READ THESE TERMS BEFORE DISTRIBUTING.       *
 *                                                                  *
 * THE OggVorbis SOURCE CODE IS (C) COPYRIGHT 1994-2018             *
 * by the Xiph.Org Foundation http://www.xiph.org/                  *
 *                                                                  *
 ********************************************************************

 function: code raw packets into framed OggSquish stream and
           decode Ogg streams back into raw packets

 note: The CRC code is directly derived from public domain code by
 Ross Williams (ross@guest.adelaide.edu.au).  See docs/framing.html
 for details.

 ********************************************************************/
// external/vorbis/ogg_framing.cpp

pub struct Page<'a> {
    pub version:u8,
    pub flags: u8,
    pub granule: i64,
    pub serial: u32,
    pub number: u32,
    lace: &'a [u8],
    body: &'a [u8],
}

const fn crc_table() -> [u32;256] {
    let mut t = [0;256];
    let mut i = 0;
    while i < 256 {
        let mut v = (i as u32)<<24;
        let mut j = 0;
        while j < 8 {
            v = (v<<1) ^ if v>>31 != 0 {0x04c11db7} else {0};
            j += 1;
        }
        t[i] = v;
        i += 1;
    }
    t
}
const CRC: [u32;256] = crc_table();

pub struct Sync<'a> {
    pub data: &'a [u8],
    pub unsynced: bool,
}

impl<'a> Sync<'a> {
    pub fn new(data: &'a [u8]) -> Self { Self { data, unsynced:false } }

    fn pageseek(&mut self) -> Option<Result<Page<'a>,()>> {
        let d = self.data;
        let h = d.get(..27)?;
        if h.starts_with(b"OggS") {
            let n = 27+h[26] as usize;
            let lace = d.get(27..n)?;
            let len = n+lace.iter().map(|&x|x as usize).sum::<usize>();
            let page = d.get(..len)?;
            let mut crc = 0u32;
            for (i,&x) in page.iter().enumerate() {
                let x = if (22..26).contains(&i) {0} else {x};
                crc = (crc<<8) ^ CRC[((crc>>24) as u8 ^ x) as usize];
            }
            if crc.to_le_bytes() == h[22..26] {
                self.data = &d[len..];
                return Some(Ok(Page {
                    version:h[4],flags:h[5], granule:i64::from_le_bytes(h[6..14].try_into().ok()?),
                    serial:u32::from_le_bytes(h[14..18].try_into().ok()?),
                    number:u32::from_le_bytes(h[18..22].try_into().ok()?),
                    lace, body:&page[n..],
                }));
            }
        }
        self.data = d[1..].iter().position(|&x|x==b'O').map_or(&[],|i|&d[i+1..]);
        Some(Err(()))
    }

    pub fn pageout(&mut self) -> Option<Result<Page<'a>,()>> {
        loop {
            match self.pageseek()? {
                Ok(p) => { self.unsynced=false; return Some(Ok(p)); }
                Err(()) if !self.unsynced => { self.unsynced=true; return Some(Err(())); }
                _ => (),
            }
        }
    }
}

pub struct Packet {
    pub data: Vec<u8>,
    pub bos: bool,
    pub eos: bool,
    pub granule: i64,
    pub number: usize,
}

pub struct Stream {
    serial:u32,
    next:Option<u32>,
    partial:Vec<u8>,
    bos:bool,
    number:usize,
    queue:std::collections::VecDeque<Result<Packet,()>>,
}

impl Stream {
    pub fn new(serial:u32) -> Self {
        Self { serial,next:None,partial:Vec::new(),bos:false,number:0,queue:Default::default() }
    }

    pub fn pagein(&mut self, p:Page) -> Option<()> {
        if p.serial != self.serial || p.version!=0 { return None; }
        if self.next.is_some_and(|n|n!=p.number) {
            self.partial.clear();
            self.queue.push_back(Err(()));
            self.number+=1;
        }
        self.next = Some(p.number.wrapping_add(1));
        let mut skip = p.flags&1 != 0 && self.partial.is_empty();
        if p.flags&2 != 0 { self.bos=true; }
        let last = p.lace.iter().rposition(|&n|n<255);
        let mut cursor=0;
        for (i,&n) in p.lace.iter().enumerate() {
            let start=cursor;
            cursor+=n as usize;
            if skip { skip=n==255; self.bos=false; continue; }
            self.partial.extend_from_slice(&p.body[start..cursor]);
            if n<255 {
                self.queue.push_back(Ok(Packet {
                    data:std::mem::take(&mut self.partial),
                    bos:std::mem::take(&mut self.bos),
                    eos:p.flags&4!=0 && i+1==p.lace.len(),
                    granule:if Some(i)==last {p.granule} else {-1},
                    number:self.number,
                }));
                self.number+=1;
            }
        }
        Some(())
    }

    pub fn has_partial(&self)->bool { !self.partial.is_empty() }
    pub fn packetout(&mut self) -> Option<Result<Packet,()>> { self.queue.pop_front() }
}
