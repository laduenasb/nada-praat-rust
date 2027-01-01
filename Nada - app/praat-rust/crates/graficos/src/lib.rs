// Praat 7.0.04 sys/Graphics.cpp, Graphics_record.cpp, Picture.cpp, praat_picture.cpp
// Copyright (C) 1992-2026 Paul Boersma, 2008 Stefan de Konink, 2010 Franz Brauße. GPL-3.0-or-later.
#![allow(non_snake_case)]
pub type Rect=[f64;4];
pub type Res<T=()> = Result<T,MelderError>;
pub use praat_melder::{throw,MelderError,R};
pub(crate) fn er(s:&str)->MelderError{MelderError(s.into())}
const UNIT:Rect=[0.,1.,0.,1.];
const CLEAR_WS: i32 = 167;
const XOR_ON: i32 = 135;
const XOR_OFF: i32 = 136;
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Font {Helvetica, Times, Courier, Palatino}
#[derive(Clone,Debug)]
pub enum Op {Pending(i32,Vec<f64>),ImageFromFile(Rect,String),Style(i32),ArrowSize(f64),Rotation(f64),Ws(Rect),Viewport(Rect),Window(Rect),Inner,Outer,Mark,Size(f64),Font(Font),Grey(f64),Colour(Colour),Width(f64),LineType(i32),Speckle(f64),Align(H,V),Draw(Shape)}
pub struct Graphics {
 text_flags:[bool;7],wrap:f64,indent:f64,position:Point,colour_scale:i32,
 pen:Pen,
 dpi:f64,top:bool,dc:Rect,ws:Rect,v:Rect,outer:Rect,w:Rect,
 scale:[f64;2],delta:[f64;2],pub tick:[f64;2],
 recording:bool,record:Vec<Op>,size:f64,font:Font,
}
impl Graphics {
 pub fn Graphics_create(resolution:i32)->Res<Self>{
 if !matches!(resolution,90|96|100|119|120|150|180|200|204|300|360|600|690|720|900|1200){return throw("Unsupported resolution")}
 Ok(Self{text_flags:[true,true,true,true,false,false,false],wrap:0.,indent:0.,position:[0.;2],colour_scale:0,pen:Pen::default(),dpi:resolution as f64,top:false,dc:[0.,324000.,0.,324000.],ws:UNIT,v:UNIT,outer:[0.;4],w:UNIT,scale:[324000.;2],delta:[0.;2],tick:[0.;2],recording:false,record:vec![],size:10.,font:Font::Helvetica})
 }
 fn computeTrafo(&mut self){
 for i in 0..2{
 let j=i*2;
 let world=(self.v[j+1]-self.v[j])/(self.w[j+1]-self.w[j]);
 let offset=(-self.w[j]).mul_add(world,self.v[j]);
 let k=j+usize::from(i==1&&self.top);
 let work=(self.dc[j+j+1-k]-self.dc[k])/(self.ws[j+1]-self.ws[j]);
 self.delta[i]=(offset-self.ws[j]).mul_add(work,self.dc[k]);
 self.scale[i]=world*work;
 }}
 pub fn Graphics_getResolution(&self)->i32{self.dpi as i32}
 pub fn Graphics_resetWsViewport(&mut self,r:[i64;4]){self.dc=r.map(|v|v as f64);self.computeTrafo()}
 pub fn Graphics_setWsViewport(&mut self,[a,b,c,d]:[i64;4]){
 self.Graphics_resetWsViewport(if a<0||b>324000||c<0||d>324000{[0,324000,0,324000]}else{[a,b,c,d]})}
 pub fn Graphics_inqWsViewport(&self)->[i64;4]{self.dc.map(|v|v as i64)}
 pub fn Graphics_inqWsWindow(&self)->Rect{self.ws}
 pub fn Graphics_inqViewport(&self)->Rect{self.v}
 pub fn Graphics_inqWindow(&self)->Rect{self.w}
 pub fn Graphics_inqFontSize(&self)->f64{self.size}
 pub fn Graphics_inqFont(&self)->Font{self.font}
 pub fn Graphics_setFontSize(&mut self,s:f64){self.apply(Op::Size(s))}
 pub fn Graphics_setFont(&mut self,f:Font){self.apply(Op::Font(f))}
 pub fn Graphics_setWindow(&mut self,a:f64,b:f64,c:f64,d:f64)->Res{
 if a==b||c==d{return throw("Degenerate window")}
 self.apply(Op::Window([a,b,c,d]));Ok(())}
 pub fn Graphics_setWsWindow(&mut self,a:f64,b:f64,c:f64,d:f64)->Res{
 if a==b||c==d{return throw("Degenerate workstation window")}
 self.apply(Op::Ws([a,b,c,d]));Ok(())}
 pub fn Graphics_setViewport(&mut self,a:f64,b:f64,c:f64,d:f64){self.apply(Op::Viewport([a,b,c,d]))}
 pub fn Graphics_resetViewport(&mut self,v:Rect){self.apply(Op::Viewport(v))}
 pub fn Graphics_insetViewport(&mut self,x:f64,X:f64,y:f64,Y:f64)->Rect{
 let old=self.v;let [a,b,c,d]=old;
 self.Graphics_setViewport((1.-x).mul_add(a,x*b),X.mul_add(b,(1.-X)*a),(1.-y).mul_add(c,y*d),Y.mul_add(d,(1.-Y)*c));old}
 pub fn Graphics_setInner(&mut self){self.apply(Op::Inner)}
 pub fn Graphics_unsetInner(&mut self){self.apply(Op::Outer)}
 fn inner(&mut self){
 let m=2.8*self.size*self.dpi/72.;
 self.outer=self.v;
 for i in 0..2{
 let j=i*2;let a=self.v[j];let b=self.v[j+1];
 let span=self.dc[j+1]-self.dc[j];
 let length=(if i==0{span}else{span.abs()})/(self.ws[j+1]-self.ws[j])*(b-a);
 let mut t=if i==0{1.5*m}else{m}/length;
 self.tick[i]=if i==0{0.06}else{0.09}*t;
 if t>0.4{t=0.4}
 self.tick[i]/=1.-2.*t;
 self.v[j]=(1.-t).mul_add(a,t*b);
 self.v[j+1]=(1.-t).mul_add(b,t*a);
 }}
 pub fn Graphics_startRecording(&mut self)->bool{std::mem::replace(&mut self.recording,true)}
 pub fn Graphics_stopRecording(&mut self)->bool{std::mem::replace(&mut self.recording,false)}
 pub fn Graphics_clearRecording(&mut self){self.record=vec![]}
 pub fn Graphics_xorOn(&mut self, colour: Colour) {
    self.apply(Op::Pending(XOR_ON, colour.to_vec()));
 }
 pub fn Graphics_xorOff(&mut self) {
    self.apply(Op::Pending(XOR_OFF, Vec::new()));
 }
 pub fn Graphics_clearWs(&mut self) {
    self.apply(Op::Pending(CLEAR_WS, Vec::new()));
 }
 pub fn Graphics_markGroup(&mut self){self.apply(Op::Mark)}
 pub fn Graphics_undoGroup(&mut self){if let Some(i)=self.record.iter().rposition(|o|matches!(o,Op::Mark)){self.record.truncate(i)}}
 pub fn Graphics_play(&self,target:&mut Self)->Res{
 for op in &self.record{
 if !target.recording && op.unsupported(){return throw("Unsupported graphics operation")}
 if matches!(op, Op::Pending(record::UNHIGHLIGHT | record::UNHIGHLIGHT2, _)) {
    continue;
 }
 if let Some(colour) = op.standard_colour() {
    target.Graphics_setColour(colour);
 } else {
    target.apply(op.clone());
 }
 }
 Ok(())}
 pub fn recording(&self)->&[Op]{&self.record}
 fn apply(&mut self,op:Op){
 match op{
 Op::Pending(XOR_ON,ref rgb) if !self.recording && rgb.len()==3=>{
    self.pen.colour=[1.-rgb[0],1.-rgb[1],1.-rgb[2]];
 },
 Op::Pending(140,ref v) if v.len()==1=>self.wrap=v[0],
 Op::Pending(141,ref v) if v.len()==1=>self.indent=v[0],
 Op::Pending(k @ (142..=147|168),ref v) if v.len()==1=>self.text_flags[if k==168{6}else{k as usize-142}]=v[0]!=0.,
 Op::Pending(164,ref v) if v.len()==1=>self.colour_scale=v[0] as i32,
 Op::Pending(..)|Op::ImageFromFile(..)=>(),
 Op::Style(s)=>self.pen.style=s,Op::ArrowSize(s)=>self.pen.arrow=s,
 Op::Rotation(a)=>self.pen.angle=a,
 Op::Grey(c)=>self.pen.colour=[c;3],
 Op::Ws(r)=>self.ws=r, Op::Window(r)=>self.w=r,Op::Viewport(r)=>self.v=r,Op::Inner=>self.inner(),Op::Outer=>self.v=self.outer,
 Op::Size(s)=>self.size=s,Op::Font(f)=>self.font=f,Op::Mark|Op::Draw(_)=>(),
 Op::Colour(c)=>self.pen.colour=c,Op::Width(x)=>self.pen.width=x,Op::LineType(t)=>self.pen.line_type=t,Op::Speckle(x)=>self.pen.speckle=x,Op::Align(h,v)=>self.pen.align=(h,v)
 }
 self.computeTrafo();
 if self.recording{self.record.push(op)}
 }
 fn device(&self,x:f64,y:f64)->[f64;2]{[x.mul_add(self.scale[0],self.delta[0]),y.mul_add(self.scale[1],self.delta[1])]}
 pub fn Graphics_WCtoDC(&self,x:f64,y:f64)->[i64;2]{self.device(x,y).map(|a|a as i64)}
 pub fn Graphics_DCtoWC(&self,x:i64,y:i64)->[f64;2]{[(x as f64+0.5-self.delta[0])/self.scale[0],(y as f64+if self.top{-0.5}else{0.5}-self.delta[1])/self.scale[1]]}
 pub fn Graphics_dxMMtoWC(&self,x:f64)->f64{x*self.dpi/(25.4*self.scale[0])}
 pub fn Graphics_dyMMtoWC(&self,x:f64)->f64{x*self.dpi/((if self.top{-25.4}else{25.4})*self.scale[1])}
 pub fn Graphics_dxWCtoMM(&self,x:f64)->f64{x*self.scale[0]*25.4/self.dpi}
 pub fn Graphics_dyWCtoMM(&self,x:f64)->f64{x*self.scale[1]*(if self.top{-25.4}else{25.4})/self.dpi}
 pub fn Graphics_distanceWCtoMM(&self,x:f64,y:f64,X:f64,Y:f64)->f64{((x-X)*self.scale[0]).hypot((y-Y)*self.scale[1])*25.4/self.dpi}
}
mod picture;
/// Los ajustes de la ventana de dibujo (praat_picture.cpp), para sus menús y formularios.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Ajustes{pub font:Font,pub fontSize:f64,pub lineType:i32,pub colour:Colour,pub lineWidth:f64,pub arrowSize:f64,pub speckleSize:f64,
 /// x1NDC, x2NDC, y1NDC, y2NDC, con y hacia arriba.
 pub selection:Rect,
 /// Graphics_inqWindow: izquierda, derecha, abajo, arriba.
 pub ejes:Rect}
pub struct Picture{pen:Pen,font:Font,size:f64,pub graphics:Graphics,selection:Rect,mouse_inner:bool}
impl Picture {
 pub fn ajustes(&self)->Ajustes{let p=&self.pen;Ajustes{font:self.font,fontSize:self.size,lineType:p.line_type,colour:p.colour,lineWidth:p.width,arrowSize:p.arrow,speckleSize:p.speckle,selection:self.selection,ejes:self.graphics.w}}
 pub fn Picture_create()->Self{
 // Hasta la primera orden de dibujo la letra es la 0 de Praat, Helvetica, aunque la ventana diga Times.
 let mut g=Graphics::Graphics_create(600).unwrap();g.font=Font::Helvetica;g.top=true;g.Graphics_setWsViewport([0,36000,0,36000]);g.Graphics_setWsWindow(0.,60.,0.,60.).unwrap();
 g.Graphics_setViewport(0.,6.,56.,60.);g.Graphics_startRecording();
 Self{pen:g.pen,font:Font::Times,size:g.size,selection:g.v,graphics:g,mouse_inner:false}}
 /// praat_picture_prefsChanged: el tipo de letra se aplica al abrir el siguiente dibujo.
 pub fn restaura_preferencias(&mut self,font:Font,size:f64,mouse_inner:bool){
 self.font=font;
 self.size=size;
 self.graphics.Graphics_setFontSize(size);
 self.Picture_setMouseSelectsInnerViewport(mouse_inner);
 }
 pub fn select(&mut self,l:f64,r:f64,t:f64,b:f64,inner:bool)->Res{
 if l==r{return throw("The left and right edges of the viewport cannot be equal.\nPlease change the horizontal range.")}
 if t==b{return throw("The top and bottom edges of the viewport cannot be equal.\nPlease change the vertical range.")}
 let s=self.size;
 let (x,y)=if inner{((s*4.2/72.).min(2.*(r-l)),(s*2.8/72.).min(2.*(b-t)))}else{(0.,0.)};
 // El dibujo no se entera hasta que se abre para la orden siguiente.
 self.selection=[l.min(r)-x,l.max(r)+x,(60.-b.max(t))-y,(60.-b.min(t))+y];Ok(())}
 pub fn Picture_setSelection(&mut self,x:f64,X:f64,y:f64,Y:f64){self.selection=[x,X,y,Y]}
 pub fn Picture_setMouseSelectsInnerViewport(&mut self,inner:bool){self.mouse_inner=inner}
 pub fn Picture_peekGraphics(&mut self)->&mut Graphics{&mut self.graphics}
 pub fn Picture_erase(&mut self){self.graphics.Graphics_clearRecording()}
 pub fn Picture_writeToPngFile_300(&self)->Res<Vec<u8>>{self.graphics.Graphics_create_pngfile(300,self.selection)}
 pub fn Picture_writeToPngFile_600(&self)->Res<Vec<u8>>{self.graphics.Graphics_create_pngfile(600,self.selection)}
 /// El dibujo de un trozo de guion de una página del manual: ManPage_runAllChunksToCache de sys/ManPage.cpp, con la letra de 12 puntos del HTML.
 pub fn delManual(width:f64,height:f64)->Res<Self>{
 Self::delManualConLetra(width,height,Font::Times,12.)}
 /// sys/ManPage.cpp: el signo negativo indica pulgadas independientes del tamaño de letra.
 pub fn delManualConLetra(width:f64,height:f64,font:Font,fontSize:f64)->Res<Self>{
 let mut g=Graphics::Graphics_create(100)?;g.top=true;
 // Graphics_create_screen (sys/GraphicsScreen.cpp), antes de grabar.
 g.Graphics_setWsViewport([0,100,0,100]);
 g.Graphics_startRecording();
 g.Graphics_setFont(font);g.Graphics_setFontStyle(0);g.Graphics_setFontSize(fontSize);g.Graphics_setWrapWidth(0.);
 let inches=|v:f64|v*if v<0.{-1.}else{fontSize/12.};
 g.Graphics_setViewport(0.,inches(width),0.,inches(height));g.Graphics_setWindow(0.,1.,0.,1.)?;
 let [x1,y2]=g.Graphics_WCtoDC(0.,0.);let [x2,y1]=g.Graphics_WCtoDC(1.,1.);
 g.Graphics_resetWsViewport([x1,x2,y1,y2]);g.Graphics_setWsWindow(0.,width,0.,height)?;
 g.Graphics_setViewport(0.,width,0.,height);
 Ok(Self{pen:g.pen,font:g.font,size:g.size,selection:g.v,graphics:g,mouse_inner:false})}
 /// Una figura (PICTURE) del manual: Graphics_create_pngfile con 300 puntos por pulgada, como en sys/ManPages_toHtml.cpp. Las medidas son ya las del archivo.
 pub fn deFigura(width:f64,height:f64)->Res<Self>{
 let mut g=Graphics::Graphics_create(300)?;g.top=true;g.Graphics_startRecording();
 g.Graphics_resetWsViewport([0,(width*300.) as i64,0,(height*300.) as i64]);g.Graphics_setWsWindow(0.,width,0.,height)?;
 g.Graphics_setFont(Font::Times);g.Graphics_setFontStyle(0);g.Graphics_setFontSize(12.);g.Graphics_setWrapWidth(0.);
 g.Graphics_setViewport(0.,width,0.,height);
 Ok(Self{pen:g.pen,font:g.font,size:g.size,selection:g.v,graphics:g,mouse_inner:false})}
 pub fn delManual_png(&self,dpi:i32,width:f64,height:f64)->Res<Vec<u8>>{self.graphics.Graphics_create_pngfile(dpi,[0.,width,0.,height])}
 pub fn Picture_writeToEpsFile(&self,includeFonts:bool,useSilipaPS:bool)->Res<Vec<u8>>{self.graphics.epsfile(600,self.selection,includeFonts,useSilipaPS)}
 // Las órdenes de guardar devuelven los bytes; escribir el archivo es cosa de quien las llama.
 pub fn GRAPHICS_Picture_writeToEpsFile(&self)->Res<Vec<u8>>{self.Picture_writeToEpsFile(true,false)}
 pub fn GRAPHICS_Picture_writeToFontlessEpsFile_xipa(&self)->Res<Vec<u8>>{self.Picture_writeToEpsFile(false,false)}
 pub fn GRAPHICS_Picture_writeToFontlessEpsFile_silipa(&self)->Res<Vec<u8>>{self.Picture_writeToEpsFile(false,true)}
 pub fn GRAPHICS_Picture_writeToPngFile_300(&self)->Res<Vec<u8>>{self.Picture_writeToPngFile_300()}
 pub fn GRAPHICS_Picture_writeToPngFile_600(&self)->Res<Vec<u8>>{self.Picture_writeToPngFile_600()}
 pub fn GRAPHICS_Picture_writeToPraatPictureFile(&self)->Res<Vec<u8>>{self.Picture_writeToPraatPictureFile()}
 pub fn GRAPHICS_Picture_readFromPraatPictureFile(&mut self,data:&[u8])->Res{self.Picture_readFromPraatPictureFile(data)}
}

mod layout;
mod log;
mod text;
mod screen;
mod draw;
pub use draw::*;
pub mod polygon;
mod image; pub use image::lee_pixeles; mod image_ps; mod png; mod output;
mod surface;
mod altitude; mod grey;
pub mod matrix; pub mod photo;

mod curve;
mod record;
pub use record::standard_colour_rgb;
mod utils; pub mod sound; pub mod tiers; pub mod vector; pub mod datos;
pub mod comun;pub mod alg;pub mod base;
pub mod artsynth;pub use artsynth::*;
pub mod dwsys;pub use dwsys::*;
pub mod dwtools;pub use dwtools::*;
pub mod eeg;pub use eeg::*;
pub mod ffnet;pub use ffnet::*;
pub mod fon;pub use fon::*;
pub mod gram;pub use gram::*;
pub mod lpc;pub use lpc::*;
pub mod sensors;pub use sensors::*;
pub mod stat;pub use stat::*;
