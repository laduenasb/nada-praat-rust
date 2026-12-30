// sys/Graphics_utils.cpp (C) 1992-2026 Paul Boersma. GPL-3.0-or-later.
use super::*;
use praat_melder::ftoa::{graphical_half,graphical_single};
impl Graphics{
 pub fn Graphics_textBottom(&mut self,far:bool,s:&str){self.label(false,far,s)}
 pub fn Graphics_textTop(&mut self,far:bool,s:&str){self.label(true,far,s)}
 fn label(&mut self,top:bool,far:bool,s:&str){
 let(w,c)=(self.w,self.pen.colour);
 self.apply(Op::Window(UNIT));self.Graphics_setColour([0.;3]);
 self.Graphics_setTextAlignment(H::Centre,if top==far{V::Top}else{V::Bottom});
 if !far{self.Graphics_setInner()}
 let d=if far{0.}else{self.tick[1]};
 self.Graphics_text(0.5,if top{1.+d}else{-d},s);
 if !far{self.Graphics_unsetInner()}
 self.apply(Op::Window(w));self.Graphics_setColour(c)}
pub fn Graphics_marksLeft(&mut self,n:i64,numbers:bool,ticks:bool,dotted:bool){if n>=2{self.marks(0,n,0.,numbers,ticks,dotted,None)}}
pub fn Graphics_markLeft(&mut self,t:f64,number:bool,tick:bool,dotted:bool,text:Option<&str>){self.marks(0,1,t,number,tick,dotted,text)}
pub fn Graphics_marksRight(&mut self,n:i64,numbers:bool,ticks:bool,dotted:bool){if n>=2{self.marks(1,n,0.,numbers,ticks,dotted,None)}}
pub fn Graphics_markRight(&mut self,t:f64,number:bool,tick:bool,dotted:bool,text:Option<&str>){self.marks(1,1,t,number,tick,dotted,text)}
pub fn Graphics_marksBottom(&mut self,n:i64,numbers:bool,ticks:bool,dotted:bool){if n>=2{self.marks(2,n,0.,numbers,ticks,dotted,None)}}
pub fn Graphics_markBottom(&mut self,t:f64,number:bool,tick:bool,dotted:bool,text:Option<&str>){self.marks(2,1,t,number,tick,dotted,text)}
pub fn Graphics_marksTop(&mut self,n:i64,numbers:bool,ticks:bool,dotted:bool){if n>=2{self.marks(3,n,0.,numbers,ticks,dotted,None)}}
pub fn Graphics_markTop(&mut self,t:f64,number:bool,tick:bool,dotted:bool,text:Option<&str>){self.marks(3,1,t,number,tick,dotted,text)}
 fn marks(&mut self,side:usize,n:i64,t:f64,numbers:bool,ticks:bool,dotted:bool,text:Option<&str>){
 let(w,p)=(self.w,self.pen);let vertical=side<2;let end=side%2==1;
 self.apply(Op::Window(if vertical{[0.,1.,w[2],w[3]]}else{[w[0],w[1],0.,1.]}));
 self.Graphics_setColour([0.;3]);
 let(h,v)=[(H::Right,V::Half),(H::Left,V::Half),(H::Centre,V::Top),(H::Centre,V::Bottom)][side];
 self.Graphics_setTextAlignment(h,v);self.Graphics_setInner();
 let tick=self.tick[usize::from(!vertical)];let ext=if end{1.+tick}else{-tick};
 let pos=|i:i64|{if n==1{return t}let k=if vertical{2}else{0};(w[k+1]-w[k]).mul_add(i as f64/(n-1)as f64,w[k])};
 let label=|g:&mut Self,t,s:&str|if vertical{g.Graphics_text(ext,t,s)}else{g.Graphics_text(t,ext,s)};
 let line=|g:&mut Self,t,a,b|if vertical{g.Graphics_line(a,t,b,t)}else{g.Graphics_line(t,a,t,b)};
 let stroke=|g:&mut Self|{g.Graphics_setLineType(0);g.Graphics_setLineWidth(2.*p.width)};
 if ticks&&n>1{stroke(self)}
 for i in 0..n{
 let q=pos(i);
 if numbers{let s=if n==1&&!vertical{graphical_single(q)}else{graphical_half(q)};label(self,q,&s)}
 if ticks{if n==1{stroke(self)}if end{line(self,q,1.,ext)}else{line(self,q,ext,0.)}}}
 if ticks{self.Graphics_setLineWidth(p.width)}
 if dotted&&n!=2{self.Graphics_setLineType(1);self.Graphics_setLineWidth(0.67*p.width);
 if n==1{line(self,t,0.,1.)}else{for i in 1..n-1{line(self,pos(i),0.,1.)}}
 self.Graphics_setLineWidth(p.width)}
 if let Some(s)=text.filter(|s|!s.is_empty()){label(self,t,s)}
 self.Graphics_unsetInner();self.apply(Op::Window(w));self.Graphics_setLineType(p.line_type);self.Graphics_setColour(p.colour)}
}

impl Graphics{
 pub fn Graphics_setTextRotation(&mut self,angle:f64){self.apply(Op::Rotation(angle))}
 pub fn Graphics_setTextRotation_vector(&mut self,dx:f64,dy:f64){
 let angle=if dy==0.{if dx>=0.{0.}else{180.}}else if dx==0.{if dy>0.{90.}else{270.}}else{
 ((if self.top{-dy}else{dy})*self.scale[1]).atan2(dx*self.scale[0])*(180./std::f64::consts::PI)};
 self.Graphics_setTextRotation(angle)}
 pub fn Graphics_textLeft(&mut self,far:bool,text:&str){self.vertical_label(false,far,text)}
 pub fn Graphics_textRight(&mut self,far:bool,text:&str){self.vertical_label(true,far,text)}
 fn vertical_label(&mut self,right:bool,far:bool,text:&str){
 let(w,c)=(self.w,self.pen.colour);
 let v=if far{V::Top}else{V::Bottom};
 if right{
 self.apply(Op::Window(UNIT));self.Graphics_setColour([0.;3]);
 self.Graphics_setTextAlignment(H::Centre,v);self.Graphics_setTextRotation(270.);
 }else{
 self.Graphics_setColour([0.;3]);self.apply(Op::Window(UNIT));
 self.Graphics_setTextRotation(90.);self.Graphics_setTextAlignment(H::Centre,v);}
 if !far{self.Graphics_setInner()}
 self.Graphics_text(if right{1.}else{0.},0.5,text);
 if !far{self.Graphics_unsetInner()}
 self.Graphics_setTextRotation(0.);self.apply(Op::Window(w));self.Graphics_setColour(c)}
}

impl Graphics {
 pub fn Graphics_marksLeftEvery(&mut self,units:f64,distance:f64,numbers:bool,ticks:bool,dotted:bool)->Res{self.every(0,units,distance,numbers,ticks,dotted)}
 pub fn Graphics_marksRightEvery(&mut self,units:f64,distance:f64,numbers:bool,ticks:bool,dotted:bool)->Res{self.every(1,units,distance,numbers,ticks,dotted)}
 pub fn Graphics_marksBottomEvery(&mut self,units:f64,distance:f64,numbers:bool,ticks:bool,dotted:bool)->Res{self.every(2,units,distance,numbers,ticks,dotted)}
 pub fn Graphics_marksTopEvery(&mut self,units:f64,distance:f64,numbers:bool,ticks:bool,dotted:bool)->Res{self.every(3,units,distance,numbers,ticks,dotted)}

 fn every(&mut self,side:usize,units:f64,distance:f64,numbers:bool,ticks:bool,dotted:bool)->Res{
    let (w,p)=(self.w,self.pen);
    let vertical=side<2;
    let k=if vertical{2}else{0};
    let step=distance*units;
    let first=(w[k].min(w[k+1])/step-1e-5).ceil() as i64;
    let last=(w[k].max(w[k+1])/step+1e-5).floor() as i64;
    if step==0.||last.saturating_sub(first)>10_000_000{return throw("Invalid mark range")}
    self.apply(Op::Window(if vertical{[0.,1.,w[2],w[3]]}else{[w[0],w[1],0.,1.]}));
    self.Graphics_setColour([0.;3]);
    let (h,v)=[(H::Right,V::Half),(H::Left,V::Half),(H::Centre,V::Top),(H::Centre,V::Bottom)][side];
    self.Graphics_setTextAlignment(h,v);
    self.Graphics_setInner();
    let tick=self.tick[usize::from(!vertical)];
    let (a,b,pos)=if side%2==1{(1.,1.+tick,1.+tick)}else{(-tick,0.,-tick)};
    let line=|g:&mut Self,t,a,b|if vertical{g.Graphics_line(a,t,b,t)}else{g.Graphics_line(t,a,t,b)};
    if ticks{self.Graphics_setLineType(0);self.Graphics_setLineWidth(2.*p.width)}
    for i in first..=last{
        let t=i as f64*step;
        if numbers{
            let s=graphical_half(t/units);
            if vertical{self.Graphics_text(pos,t,&s)}else{self.Graphics_text(t,pos,&s)}
        }
        if ticks{line(self,t,a,b)}
    }
    if ticks{self.Graphics_setLineWidth(p.width)}
    if dotted{
        self.Graphics_setLineType(1);
        self.Graphics_setLineWidth(0.67*p.width);
        for i in first..=last{line(self,i as f64*step,0.,1.)}
        self.Graphics_setLineWidth(p.width)
    }
    self.Graphics_unsetInner();
    self.apply(Op::Window(w));
    self.Graphics_setLineType(p.line_type);
    self.Graphics_setColour(p.colour);
    Ok(())
 }
}
