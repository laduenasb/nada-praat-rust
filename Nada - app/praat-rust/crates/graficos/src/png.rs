// Dispositivo propio para sys/GraphicsScreen.cpp, Graphics_linesAndAreas.cpp
// (C) 1992-2025 Paul Boersma, 2013 Tom Naughton. GPL-3.0-or-later.
use super::*;
#[path = "button.rs"]
mod button;

#[cfg(test)]
#[test]
fn highlight_rect_masks_existing_pixels_without_changing_red() {
    let mut bitmap = Bitmap::new(3, 2).unwrap();
    bitmap.plot(0, 0, [117. / 255., 85. / 255., 172. / 255.], 1.);
    bitmap.plot(1, 0, [0.; 3], 1.);
    bitmap.highlight_rect(-2, -1, 2, 1);
    bitmap.highlight_rect(-2, -1, 2, 1);
    assert_eq!(&bitmap.data[..9], &[117, 85 & 210, 172 & 210, 0, 0, 0, 255, 255, 255]);
    assert_eq!(&bitmap.data[9..], &[255; 9]);
}

pub(super) struct Bitmap{pub(super) w:usize,pub(super) h:usize,data:Vec<u8>,pub(super) xor:bool}
impl Bitmap{
 pub fn new(w:usize,h:usize)->Res<Self>{
 if w==0||h==0||w.saturating_mul(h)>64_000_000{return throw("Invalid bitmap size")}
 Ok(Self{w,h,data:vec![255;w*h*3],xor:false})}
 /// GraphicsScreen.cpp, v_clearWs en Windows. FillRect empieza en el origen.
 pub(super) fn clear_ws(&mut self, width: i64, height: i64) {
    let pixel_width = (width.max(0) as usize).min(self.w);
    let pixel_height = (height.max(0) as usize).min(self.h);
    for row in self.data.chunks_exact_mut(3 * self.w).take(pixel_height) {
        row[..3 * pixel_width].fill(255);
    }
 }
 /// Graphics_colour.cpp en Windows: Rectangle con NULL_PEN y R2_MASKPEN.
 pub(super) fn highlight_rect(&mut self, left: i64, top: i64, right: i64, bottom: i64) {
    // Rectangle ordena los extremos después de que Praat sume uno al segundo.
    // Con el lápiz nulo se excluye el último píxel del intervalo ya ordenado.
    let axis = |a: i64, b: i64| if a <= b { (a, b) }
        else { (b.saturating_add(1), a.saturating_sub(1)) };
    let (left, right) = axis(left, right);
    let (top, bottom) = axis(top, bottom);
    let x1 = left.clamp(0, self.w as i64) as usize;
    let y1 = top.clamp(0, self.h as i64) as usize;
    // Con NULL_PEN el último píxel relleno queda antes del límite derecho
    // e inferior de Praat, comprobado en pruebas/resaltado.py a 300 dpi.
    let x2 = right.clamp(0, self.w as i64) as usize;
    let y2 = bottom.clamp(0, self.h as i64) as usize;
    if x1 >= x2 || y1 >= y2 {
        return;
    }
    for row in self.data.chunks_exact_mut(3 * self.w).take(y2).skip(y1) {
        for pixel in row[3 * x1..3 * x2].chunks_exact_mut(3) {
            pixel[1] &= 210;
            pixel[2] &= 210;
        }
    }
 }
 pub fn plot(&mut self,x:i64,y:i64,c:Colour,alpha:f64){
 if x as usize>=self.w||y as usize>=self.h{return}
 let i=3*(y as usize*self.w+x as usize);
 if self.xor && alpha == 1. {
    for k in 0..3 { self.data[i+k] ^= (c[k].clamp(0.,1.)*255.) as u8; }
    return;
 }
 for k in 0..3{let v=self.data[i+k] as f64;self.data[i+k]=(v+alpha*(c[k].clamp(0.,1.)*255.-v)).round() as u8}}
 fn segment(&mut self,[x,y]:Point,[u,v]:Point,p:Pen,offset:f64){
 let (dx,dy)=(u-x,v-y);let len=dx.hypot(dy);if len==0.||!len.is_finite(){return}
 let width=p.width.max(1.);let r=width/2.+0.5;
 let rows=((y.min(v)-r).floor().max(0.) as usize)..((y.max(v)+r).ceil() as usize).min(self.h);
 for j in rows{
 let t=j as f64+0.5-y;
 let mut left=x.min(u)-r;let mut right=x.max(u)+r;
 if dy!=0.{let a=x+t*dx/dy;let b=r*len/dy.abs();left=left.max(a-b);right=right.min(a+b)}
 for i in (left.floor().max(0.) as usize)..(right.ceil() as usize).min(self.w){
 let s=i as f64+0.5-x;
 let d=((s*dx+t*dy)/len).clamp(0.,len);
 let phase=(d+offset)/width;
 if match p.line_type{1=>phase%4.>=2.,2=>phase%8.>=6.,3=>matches!(phase%12.,6.0..8.0|10.0..12.0),_=>false}{continue}
 let a=r-(s-d*dx/len).hypot(t-d*dy/len);
 if a>0.{self.plot(i as i64,j as i64,p.colour,a.min(1.))}
 }}}
 pub fn path(&mut self,pts:&[Point],close:bool,fill:bool,p:Pen){
 if pts.len()<2{return}
 if !fill{
 let mut d=0.;
 for i in 1..pts.len()+usize::from(close){let a=pts[i-1];let b=pts[i%pts.len()];self.segment(a,b,p,d);d+=(a[0]-b[0]).hypot(a[1]-b[1])}
 return}
 let mut xs=vec![];
 let lo=pts.iter().map(|a|a[1]).fold(f64::INFINITY,f64::min);
 let hi=pts.iter().map(|a|a[1]).fold(f64::NEG_INFINITY,f64::max);
 for j in lo.floor() as usize..(hi.ceil() as usize).min(self.h){
 xs.clear();let yy=j as f64+0.5;
 for i in 0..pts.len(){let [x,y]=pts[i];let [u,v]=pts[(i+1)%pts.len()];
 if (y<=yy)!=(v<=yy){xs.push(x+(yy-y)*(u-x)/(v-y))}}
 xs.sort_by(f64::total_cmp);
 for pair in xs.chunks_exact(2){
 for i in (pair[0]-0.5).ceil() as usize..((pair[1]-0.5).ceil() as usize).min(self.w){self.plot(i as i64,j as i64,p.colour,1.)}
 }}}
 pub fn encode(self,dpi:f64)->Vec<u8>{
 fn chunk(out:&mut Vec<u8>,tag:&[u8;4],data:&[u8]){
 out.extend((data.len() as u32).to_be_bytes());out.extend(tag);out.extend(data);
 let mut crc=!0u32;
 for &b in tag.iter().chain(data){crc^=b as u32;for _ in 0..8{crc=(crc>>1)^((crc&1).wrapping_neg()&0xedb88320)}}
 out.extend((!crc).to_be_bytes())}
 let mut out=b"\x89PNG\r\n\x1a\n".to_vec();
 let mut header=(self.w as u32).to_be_bytes().to_vec();header.extend((self.h as u32).to_be_bytes());header.extend([8,2,0,0,0]);
 chunk(&mut out,b"IHDR",&header);
 let ppm=((dpi/0.0254).round() as u32).to_be_bytes();let mut phys=ppm.repeat(2);phys.push(1);chunk(&mut out,b"pHYs",&phys);
 let mut z=vec![0x78,1];let(mut a,mut b)=(1u32,0u32);
 for (j,row) in self.data.chunks_exact(3*self.w).enumerate(){
 let mut scan=vec![0];scan.extend(row);
 let mut blocks=scan.chunks(65535).peekable();
 while let Some(block)=blocks.next(){
 z.push(u8::from(j+1==self.h&&blocks.peek().is_none()));
 let n=block.len() as u16;z.extend(n.to_le_bytes());z.extend((!n).to_le_bytes());z.extend(block);
 for &v in block{a=(a+v as u32)%65521;b=(b+a)%65521}
 }}
 z.extend(((b<<16)|a).to_be_bytes());chunk(&mut out,b"IDAT",&z);chunk(&mut out,b"IEND",&[]);out}
}
