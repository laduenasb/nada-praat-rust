// sys/Graphics_linesAndAreas.cpp, Graphics_colour.cpp, Graphics_utils.cpp,
// Graphics_text.cpp (C) 1992-2026 Paul Boersma, 2013 Tom Naughton,
// 2017 David Weenink. GPL-3.0-or-later.
use super::*;
pub type Colour=[f64;3];
pub type Point=[f64;2];
#[derive(Debug,Clone,Copy)]pub enum H{Left,Centre,Right}
#[derive(Debug,Clone,Copy)]pub enum V{Bottom,Half,Top,Baseline}
#[derive(Debug,Clone)]
pub enum Shape{Wrap(Rect,String),Fit([f64;8],String),Arc([f64;5],bool,Option<[i32;2]>),Rounded(Rect,f64,bool),BoxMM(Rect,bool),Arrow(Rect,bool),Grid(image::Grid),Line(Rect),Function(Vec<f64>,f64,f64),Path(Vec<Point>,bool,bool),Box(Rect,bool,bool),Oval(Rect,bool),Circle(Point,f64,bool,bool),Dot(Point),Text(Point,String)}
#[derive(Clone,Copy)]
pub(crate) struct Pen{pub style:i32,pub arrow:f64,pub angle:f64,pub colour:Colour,pub width:f64,pub line_type:i32,pub speckle:f64,pub align:(H,V)}
impl Default for Pen{fn default()->Self{Self{style:0,arrow:1.,angle:0.,colour:[0.;3],width:1.,line_type:0,speckle:1.,align:(H::Left,V::Bottom)}}}
impl Graphics{
 pub fn Graphics_setColour(&mut self,c:Colour){self.apply(Op::Colour(c))}
 pub fn Graphics_setGrey(&mut self,c:f64){self.apply(Op::Grey(c))}
 pub fn Graphics_highlight(&mut self, left: f64, right: f64, bottom: f64, top: f64) {
    self.apply(Op::Pending(record::HIGHLIGHT, vec![left, right, bottom, top]));
 }
 pub fn Graphics_highlight2(&mut self, outer: Rect, inner: Rect) {
    self.apply(Op::Pending(record::HIGHLIGHT2, [outer, inner].concat()));
 }
 pub fn Graphics_button(&mut self, left: f64, right: f64, bottom: f64, top: f64) {
    self.apply(Op::Pending(record::BUTTON, vec![left, right, bottom, top]));
 }
 pub fn Graphics_inqColour(&self)->Colour{self.pen.colour}
 pub fn Graphics_setLineWidth(&mut self,x:f64){self.apply(Op::Width(x))}
 pub fn Graphics_inqLineWidth(&self)->f64{self.pen.width}
 pub fn Graphics_setLineType(&mut self,x:i32){self.apply(Op::LineType(x))}
 pub fn Graphics_inqLineType(&self)->i32{self.pen.line_type}
 pub fn Graphics_setSpeckleSize(&mut self,x:f64){self.apply(Op::Speckle(x))}
 pub fn Graphics_inqSpeckleSize(&self)->f64{self.pen.speckle}
 pub fn Graphics_setTextAlignment(&mut self,h:H,v:V){self.apply(Op::Align(h,v))}
 pub fn Graphics_text(&mut self,x:f64,y:f64,s:&str){self.apply(Op::Draw(Shape::Text([x,y],s.into())))}
 pub fn Graphics_setArrowSize(&mut self,s:f64){self.apply(Op::ArrowSize(s))}
 pub fn Graphics_inqArrowSize(&self)->f64{self.pen.arrow}
 pub fn Graphics_arc(&mut self,x:f64,y:f64,r:f64,a:f64,b:f64){self.apply(Op::Draw(Shape::Arc([x,y,r,a,b],false,None)))}
 pub fn Graphics_fillArc(&mut self,x:f64,y:f64,r:f64,a:f64,b:f64){self.apply(Op::Draw(Shape::Arc([x,y,r,a,b],true,None)))}
 pub fn Graphics_arcArrow(&mut self,x:f64,y:f64,r:f64,a:f64,b:f64,start:i32,end:i32){self.apply(Op::Draw(Shape::Arc([x,y,r,a,b],false,Some([start,end]))))}
 pub fn Graphics_roundedRectangle(&mut self,x:f64,X:f64,y:f64,Y:f64,r:f64){self.apply(Op::Draw(Shape::Rounded([x,X,y,Y],r,false)))}
 pub fn Graphics_fillRoundedRectangle(&mut self,x:f64,X:f64,y:f64,Y:f64,r:f64){self.apply(Op::Draw(Shape::Rounded([x,X,y,Y],r,true)))}
 pub fn Graphics_arrow(&mut self,x:f64,y:f64,X:f64,Y:f64){self.apply(Op::Draw(Shape::Arrow([x,y,X,Y],false)))}
 pub fn Graphics_doubleArrow(&mut self,x:f64,y:f64,X:f64,Y:f64){self.apply(Op::Draw(Shape::Arrow([x,y,X,Y],true)))}
 pub fn Graphics_rectangle_mm(&mut self,x:f64,y:f64,h:f64,v:f64){self.apply(Op::Draw(Shape::BoxMM([x,y,h,v],false)))}
 pub fn Graphics_fillRectangle_mm(&mut self,x:f64,y:f64,h:f64,v:f64){self.apply(Op::Draw(Shape::BoxMM([x,y,h,v],true)))}
 pub fn Graphics_line(&mut self,x:f64,y:f64,X:f64,Y:f64){self.apply(Op::Draw(Shape::Line([x,y,X,Y])))}
 fn path(&mut self,n:usize,x:&[f64],y:&[f64],close:bool,fill:bool)->Res{
 if n>x.len()||n>y.len(){return throw("Invalid point count")}
 self.apply(Op::Draw(Shape::Path((0..n).map(|i|[x[i],y[i]]).collect(),close,fill)));Ok(())}
 pub fn Graphics_polyline(&mut self,n:usize,x:&[f64],y:&[f64])->Res{self.path(n,x,y,false,false)}
 pub fn Graphics_polyline_closed(&mut self,n:usize,x:&[f64],y:&[f64])->Res{self.path(n,x,y,true,false)}
 pub fn Graphics_fillArea(&mut self,n:usize,x:&[f64],y:&[f64])->Res{self.path(n,x,y,true,true)}
 pub fn Graphics_rectangle(&mut self,a:f64,b:f64,c:f64,d:f64){self.apply(Op::Draw(Shape::Box([a,b,c,d],false,false)))}
 pub fn Graphics_innerRectangle(&mut self,a:f64,b:f64,c:f64,d:f64){self.apply(Op::Draw(Shape::Box([a,b,c,d],false,true)))}
 pub fn Graphics_fillRectangle(&mut self,a:f64,b:f64,c:f64,d:f64){self.apply(Op::Draw(Shape::Box([a,b,c,d],true,false)))}
 pub fn Graphics_ellipse(&mut self,a:f64,b:f64,c:f64,d:f64){self.apply(Op::Draw(Shape::Oval([a,b,c,d],false)))}
 pub fn Graphics_fillEllipse(&mut self,a:f64,b:f64,c:f64,d:f64){self.apply(Op::Draw(Shape::Oval([a,b,c,d],true)))}
 pub fn Graphics_circle(&mut self,x:f64,y:f64,r:f64){self.apply(Op::Draw(Shape::Circle([x,y],r,false,false)))}
 pub fn Graphics_fillCircle(&mut self,x:f64,y:f64,r:f64){self.apply(Op::Draw(Shape::Circle([x,y],r,false,true)))}
 pub fn Graphics_circle_mm(&mut self,x:f64,y:f64,d:f64){self.apply(Op::Draw(Shape::Circle([x,y],d,true,false)))}
 pub fn Graphics_fillCircle_mm(&mut self,x:f64,y:f64,d:f64){self.apply(Op::Draw(Shape::Circle([x,y],d,true,true)))}
 pub fn Graphics_speckle(&mut self,x:f64,y:f64){self.apply(Op::Draw(Shape::Dot([x,y])))}
 pub fn Graphics_drawInnerBox(&mut self){
 let (w,p)=(self.w,self.pen);
 self.Graphics_setInner();self.apply(Op::Window(UNIT));self.Graphics_setLineType(0);self.Graphics_setLineWidth(2.*p.width);self.Graphics_setColour([0.;3]);
 self.Graphics_rectangle(0.,1.,0.,1.);self.Graphics_unsetInner();self.apply(Op::Window(w));self.Graphics_setLineType(p.line_type);self.Graphics_setLineWidth(p.width);self.Graphics_setColour(p.colour)}
}

