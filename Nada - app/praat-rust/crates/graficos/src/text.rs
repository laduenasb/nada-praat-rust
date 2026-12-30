// sys/Graphics_text.cpp (C) 1992-2026 Paul Boersma, 2013 Tom Naughton,
// 2017 David Weenink. kar/longchar.cpp Paul Boersma. GPL-3.0-or-later.
use super::*;
pub(crate) struct Info{pair:[u32;2],u:u32,pub alphabet:u8,w:[u16;10],pub win:u16,pub code:u16,pub ps:&'static str}
include!("tabla.rs");
pub(crate) struct Glyph{pub c:char,pub info:&'static Info,pub style:usize,pub base:i32,pub small:bool,pub font:Font}
impl Glyph{
 pub fn width(&self,sil:bool)->f64{
 let bold=self.style&1;
 let i=match self.info.alphabet{
 1|3=>0,2=>if sil{2+bold}else{0},
 _=>match self.font{Font::Times=>self.style,Font::Helvetica=>4+bold,Font::Palatino=>6+self.style,Font::Courier=>return 600.}};
 self.info.w[i] as f64
 }
 pub fn slant(&self,next:Option<&Self>)->f64{
 if self.style&2==0{return 0.}
 let Some(n)=next else{return 1.};
 if (n.style&2==0&&n.base>=self.base)||(self.base==0&&n.base>0){if matches!(n.c,'.'|','){0.5}else{1.}}else{0.}
 }}
/// charSize con useSilipaPS: SILDoulosIPA93 no tiene schwa con gancho ni l con tilde, y van en dos letras.
pub(crate) fn separa_sil(glyphs:&[Glyph])->Vec<Glyph>{
    let de=|u:u32|DATA.iter().rev().find(|v|v.u==u).unwrap_or(&DATA[0]);
    glyphs.iter().flat_map(|a|{
        let partes=match a.c{'\u{25A}'=>vec![('ə',0x259),('\u{2DE}',0x2DE)],'\u{26B}'=>vec![('l',0x6C),('\u{334}',0x334)],_=>vec![(a.c,a.info.u)]};
        partes.into_iter().map(|(c,u)|Glyph{c,info:if c==a.c{a.info}else{de(u)},style:a.style,base:a.base,small:a.small,font:a.font}).collect::<Vec<_>>()
    }).collect()
}
impl Graphics {
 pub fn Graphics_setFontStyle(&mut self,s:i32){self.apply(Op::Style(s))}
 pub fn Graphics_inqFontStyle(&self)->i32{self.pen.style}
 pub fn Graphics_setBold(&mut self,on:bool){self.Graphics_setFontStyle(if on{self.pen.style|1}else{self.pen.style&!1})}
 pub fn Graphics_setItalic(&mut self,on:bool){self.Graphics_setFontStyle(if on{self.pen.style|2}else{self.pen.style&!2})}
 pub fn Graphics_setCode(&mut self,on:bool){self.Graphics_setFontStyle(if on{self.pen.style|4}else{self.pen.style&!4})}
 pub(crate) fn parseTextIntoCellsLinesRuns(&self,s:&str)->Vec<Glyph>{
 let mut out=vec![];let mut iter=s.chars().peekable();
 let (mut once,mut global,mut small,mut quote)=(0,0,false,false);
 while let Some(mut c)=iter.next(){
 let f=self.text_flags;
 let bit=match c{'#' if f[1]=>1,'%' if f[0]=>2,'^' if f[2]=>4,'_' if f[3]=>8,'$' if f[4]=>16,_=>0};
 if bit!=0{
 if global&bit!=0{global^=bit}else if iter.peek()==Some(&c){iter.next();global|=bit}else{once|=bit}
 continue}
 match c{
 '\\'=>{let mut look=iter.clone();if let (Some(a),Some(b))=(look.next(),look.next()){
 iter=look;
 if (a,b)==('s','{'){small=true;continue}
 c=DATA.iter().rev().find(|v|v.pair==[a as u32,b as u32]).and_then(|v|char::from_u32(v.u)).unwrap_or(' ');
 }}
 '}' if small=>{small=false;continue},
 '"' if self.font!=Font::Courier&&self.pen.style!=4=>{quote=!quote;c=if quote{'“'}else{'”'}},
 '\''=>c='’','\x60'=>c='‘','\n'=>c=' ',_=>()}
 if c<='\t'{break}
 let flags=once|global;once=0;
 let base=if flags&4!=0{34}else if flags&8!=0{-25}else{0};
 let font=if flags&16!=0||self.pen.style==4||c=='/'&&self.font!=Font::Palatino{Font::Courier}else{self.font};
 let info=DATA.iter().rev().find(|v|v.u==c as u32).unwrap_or(&DATA[0]);
 out.push(Glyph{c,info,font,style:(flags|self.pen.style as usize)&3,base,small:small||base!=0});
 }out
 }
 fn psTextWidth(&self,g:&[Glyph],sil:bool)->f64{
 let mut width=0.;
 for a in g{let size=(if a.small{80.}else{100.})*0.01;width+=a.width(sil)*(size/1000.)}
 for (i,a) in g.iter().enumerate(){width+=0.1*a.slant(g.get(i+1))}
 width}
 pub fn Graphics_textWidth_ps_mm(&self,s:&str,sil:bool)->f64{self.psTextWidth(&self.parseTextIntoCellsLinesRuns(s),sil)*self.size*(25.4/72.)}
 pub fn Graphics_textWidth_ps(&self,s:&str,sil:bool)->f64{self.Graphics_dxMMtoWC(self.Graphics_textWidth_ps_mm(s,sil))}
}


