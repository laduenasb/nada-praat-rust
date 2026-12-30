// sys/Graphics_text.cpp, GraphicsScreen.cpp. (C) 1992-2026 Paul Boersma,
// 2013 Tom Naughton, 2017 David Weenink. GPL-3.0-or-later.
use super::*;
use text::Glyph;
#[cfg(windows)]
mod gdi{
use super::*;
type Handle=isize;
#[link(name="gdi32",kind="raw-dylib")]
extern "system"{


 fn CreateFontW(height:i32,width:i32,esc:i32,orient:i32,weight:i32,italic:u32,under:u32,strike:u32,charset:u32,out:u32,clip:u32,quality:u32,pitch:u32,name:*const u16)->Handle;
 fn SelectObject(h:Handle,o:Handle)->Handle;
 fn DeleteObject(o:Handle)->i32;
 fn GetTextExtentPoint32W(h:Handle,s:*const u16,n:i32,extent:*mut i32)->i32;
 fn GetGlyphOutlineW(h:Handle,c:u32,format:u32,metrics:*mut i32,len:u32,data:*mut u8,matrix:*const i32)->u32;
}
#[link(name="user32",kind="raw-dylib")] extern "system"{fn GetDC(w:Handle)->Handle;fn ReleaseDC(w:Handle,h:Handle)->i32;}
struct Context(Handle,Handle,Handle);
impl Drop for Context{fn drop(&mut self){unsafe{SelectObject(self.0,self.2);DeleteObject(self.1);ReleaseDC(0,self.0);}}}
pub fn measure(a:&Glyph,height:i32,mut pixel:Option<&mut dyn FnMut(i32,i32,u8)>)->Res<f64>{
 let (family,charset,pitch,c)=match (a.c,a.info.alphabet,a.font){
 ('\u{2e80}'..='\u{9fff}',_,_)=>("SimSun",1,2,a.c as u32),
 (_,1,_)=>("Symbol",2,18,a.info.win as u32),
 (_,2,_)=>("Times New Roman",1,0,a.c as u32),
 (_,3,_)=>("Wingdings",1,2,a.info.win as u32),
 (_,_,Font::Times)=>("Times New Roman",0,18,a.c as u32),
 (_,_,Font::Helvetica)=>("Arial",0,34,a.c as u32),
 (_,_,Font::Courier)=>("Courier New",0,49,a.c as u32),
 (_,_,Font::Palatino)=>("Book Antiqua",0,18,a.info.win as u32)};
 let name:Vec<u16>=family.encode_utf16().chain([0]).collect();
 let mut code=[0;2];let u=char::from_u32(c).ok_or_else(||er("Invalid character"))?.encode_utf16(&mut code);
 // El DC se usa únicamente para métricas y contornos, sin dibujar. SIZE tiene dos LONG, GLYPHMETRICS ocupa 20 bytes y MAT2 cuatro FIXED.
 unsafe{
 let h=GetDC(0);if h==0{return throw("GetDC")}
 let f=CreateFontW(-height,0,0,0,if a.style&1!=0{700}else{0},(a.style>>1) as u32,0,0,charset,0,0,0,pitch,name.as_ptr());
 if f==0{ReleaseDC(0,h);return throw("CreateFontW")}
 let _guard=Context(h,f,SelectObject(h,f));
 let mut extent=[0;2];
 if _guard.2==0||GetTextExtentPoint32W(h,u.as_ptr(),u.len() as i32,extent.as_mut_ptr())==0{return throw("GetTextExtentPoint32W")}
 if let Some(plot)=pixel.as_mut(){
 let mut m=[0;5];let mat=[65536,0,0,65536];
 let n=GetGlyphOutlineW(h,c,6,m.as_mut_ptr(),0,std::ptr::null_mut(),mat.as_ptr());
 if n>64*1024*1024{return throw("GetGlyphOutlineW")}
 if n>0{
 let mut data=vec![0;n as usize];
 if GetGlyphOutlineW(h,c,6,m.as_mut_ptr(),n,data.as_mut_ptr(),mat.as_ptr())!=n{return throw("GetGlyphOutlineW")}
 let stride=(m[0]+3)& !3;
 for y in 0..m[1]{for x in 0..m[0]{let a=data[(y*stride+x) as usize];if a>0{plot(x+m[2],y-m[3],a)}}}
 }}
 Ok(extent[0] as f64)
 }
}}
impl Graphics{
 pub(crate) fn charSize(&self,a:&Glyph,plot:Option<&mut dyn FnMut(i32,i32,u8)>)->Res<f64>{
 let n=(self.size as i32).min(500);let size=if a.small{(3*n+2)/4}else{n};
 #[cfg(windows)]{gdi::measure(a,(size as f64*self.dpi/72.) as i32,plot)}
 #[cfg(not(windows))]{let _=(plot,size);throw("Windows GDI required")}
 }
 pub fn Graphics_textWidth(&self,s:&str)->Res<f64>{
 let g=self.parseTextIntoCellsLinesRuns(s);let mut w=0.;
 for (i,a) in g.iter().enumerate(){w+=(a.slant(g.get(i+1))*0.05/72.*self.size).mul_add(self.dpi,self.charSize(a,None)?);}
 Ok(w/self.scale[0])}
}



