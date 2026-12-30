// sys/Graphics_utils.cpp (C) 1992-2026 Paul Boersma. GPL-3.0-or-later.
use super::*;
use praat_melder::ftoa::graphical_half;
impl Graphics{
pub fn Graphics_mark(&mut self,x:f64,y:f64,size:f64,s:&str){
 match s {
 ""|"."=>self.Graphics_fillCircle_mm(x,y,size),
 "o"=>self.Graphics_circle_mm(x,y,size),
 "+"|"x"=>{
 let f=if s=="+"{0.5}else{0.4};
 let dx=f*self.Graphics_dxMMtoWC(size);let dy=f*self.Graphics_dyMMtoWC(size);
 if s=="+"{self.Graphics_line(x-dx,y,x+dx,y);self.Graphics_line(x,y-dy,x,y+dy)}
 else{self.Graphics_line(x-dx,y-dy,x+dx,y+dy);self.Graphics_line(x+dx,y-dy,x-dx,y+dy)}
 }
 _=>{let(old,(h,v))=(self.size,self.pen.align);
 self.Graphics_setFontSize(size*72./25.4);self.Graphics_setTextAlignment(H::Centre,V::Half);
 self.Graphics_text(x,y,s);self.Graphics_setFontSize(old);self.Graphics_setTextAlignment(h,v)}
 }
}
fn log_marks(&mut self,side:usize,n:i64,one:Option<f64>,numbers:bool,ticks:bool,dotted:bool,text:Option<&str>)->Res{
 let(w,p)=(self.w,self.pen);
 let vertical=side<2;let k=if vertical{2}else{0};
 let (low,high)=(w[k].min(w[k+1]),w[k].max(w[k+1]));
 let mut values=Vec::new();
 if let Some(t)=one{if t<=0.{return Ok(())} values.push(t)}
 else{
 if high>300.{return Ok(())}
 let a=10f64.powf(low-1e-6);let b=10f64.powf(high+1e-6);
 let decades:[&[f64];7]=[&[10.],&[10.,30.],&[10.,20.,50.],&[10.,20.,30.,50.],&[10.,20.,30.,50.,70.],&[10.,15.,20.,30.,50.,70.],&[10.,15.,20.,30.,40.,50.,70.]];
 for &start in decades[n.clamp(1,7) as usize-1]{
 let mut y=start;
 while y<a{y*=10.}
 while y>=a{y/=10.;if y==0.{return throw("Logarithmic mark underflow")}}
 y*=10.;while y<=b{values.push(y);y*=10.}
 }}
 self.apply(Op::Window(if vertical{[0.,1.,w[2],w[3]]}else{[w[0],w[1],0.,1.]}));
 self.Graphics_setColour([0.;3]);
 let (h,v)=[(H::Right,V::Half),(H::Left,V::Half),(H::Centre,V::Top),(H::Centre,V::Bottom)][side];
 self.Graphics_setTextAlignment(h,v);self.Graphics_setInner();
 let d=self.tick[usize::from(!vertical)];
 let (a,b,e)=if side%2==1{(1.,1.+d,1.+d)}else{(-d,0.,-d)};
 for t in values{
 let q=t.log10();
 let label=|g:&mut Self,s:&str|if vertical{g.Graphics_text(e,q,s)}else{g.Graphics_text(q,e,s)};
 let line=|g:&mut Self,x,y|if vertical{g.Graphics_line(x,q,y,q)}else{g.Graphics_line(q,x,q,y)};
 if numbers{label(self,&graphical_half(t))}
 if ticks{if one.is_some(){self.Graphics_setLineType(0)}
 self.Graphics_setLineWidth(2.*p.width);if one.is_none(){self.Graphics_setLineType(0)}
 line(self,a,b);self.Graphics_setLineWidth(p.width)}
 if dotted{self.Graphics_setLineType(1);self.Graphics_setLineWidth(0.67*p.width);line(self,0.,1.);
 if one.is_none(){self.Graphics_setLineType(p.line_type)}self.Graphics_setLineWidth(p.width)}
 if let Some(s)=text.filter(|s|!s.is_empty()){label(self,s)}
 }
 self.Graphics_unsetInner();self.apply(Op::Window(w));
 if one.is_some(){self.Graphics_setLineType(p.line_type)}
 self.Graphics_setColour(p.colour);Ok(())
}
pub fn Graphics_marksLeftLogarithmic(&mut self,n:i64,a:bool,b:bool,c:bool)->Res{self.log_marks(0,n,None,a,b,c,None)}
 pub fn Graphics_markLeftLogarithmic(&mut self,t:f64,a:bool,b:bool,c:bool,s:Option<&str>)->Res{self.log_marks(0,1,Some(t),a,b,c,s)}
pub fn Graphics_marksRightLogarithmic(&mut self,n:i64,a:bool,b:bool,c:bool)->Res{self.log_marks(1,n,None,a,b,c,None)}
 pub fn Graphics_markRightLogarithmic(&mut self,t:f64,a:bool,b:bool,c:bool,s:Option<&str>)->Res{self.log_marks(1,1,Some(t),a,b,c,s)}
pub fn Graphics_marksBottomLogarithmic(&mut self,n:i64,a:bool,b:bool,c:bool)->Res{self.log_marks(2,n,None,a,b,c,None)}
 pub fn Graphics_markBottomLogarithmic(&mut self,t:f64,a:bool,b:bool,c:bool,s:Option<&str>)->Res{self.log_marks(2,1,Some(t),a,b,c,s)}
pub fn Graphics_marksTopLogarithmic(&mut self,n:i64,a:bool,b:bool,c:bool)->Res{self.log_marks(3,n,None,a,b,c,None)}
 pub fn Graphics_markTopLogarithmic(&mut self,t:f64,a:bool,b:bool,c:bool,s:Option<&str>)->Res{self.log_marks(3,1,Some(t),a,b,c,s)}
}
