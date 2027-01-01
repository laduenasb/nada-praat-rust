// sys/Graphics_text.cpp, Graphics_colour.cpp, Graphics_record.cpp, praat_picture.cpp.
// (C) 1992-2026 Paul Boersma, 2013 Tom Naughton, 2017 David Weenink. GPL-3.0-or-later.
use super::*;
use record::{BUTTON, HIGHLIGHT, HIGHLIGHT2, UNHIGHLIGHT, UNHIGHLIGHT2};
impl Op{
 pub(crate) fn unsupported(&self)->bool{
    match self{
        Op::Pending(record::SET_STANDARD_COLOUR|140..=147|164|168,v)=>v.len()!=1,
        Op::Pending(CLEAR_WS|XOR_OFF,v)=>!v.is_empty(),
        Op::Pending(XOR_ON,v)=>v.len()!=3,
        Op::Pending(BUTTON|HIGHLIGHT|UNHIGHLIGHT,v)=>v.len()!=4,
        Op::Pending(HIGHLIGHT2|UNHIGHLIGHT2,v)=>v.len()!=8,
        Op::Pending(..)=>true,
        _=>false
    }
 }
}
impl Graphics{
 pub fn Graphics_inqTextX(&self)->f64{self.position[0]}
 pub fn Graphics_inqTextY(&self)->f64{self.position[1]}
 pub fn Graphics_inqColourScale(&self)->i32{self.colour_scale}
 pub fn Graphics_rectangleText_wrapAndTruncate(&mut self,a:f64,b:f64,c:f64,d:f64,s:&str){
    self.apply(Op::Draw(Shape::Wrap([a,b,c,d],s.into())))
 }
 pub fn Graphics_rectangleText_maximalFit(&mut self,a:f64,b:f64,h:f64,m:f64,c:f64,d:f64,v:f64,n:f64,s:&str){
    self.apply(Op::Draw(Shape::Fit([a,b,h,m,c,d,v,n],s.into())))
 }
 pub fn Graphics_setWrapWidth(&mut self,x:f64){self.apply(Op::Pending(140,vec![x as f64]))}
 pub fn Graphics_setSecondIndent(&mut self,x:f64){self.apply(Op::Pending(141,vec![x as f64]))}
 pub fn Graphics_setPercentSignIsItalic(&mut self,x:bool){self.apply(Op::Pending(142,vec![x as i32 as f64]))}
 pub fn Graphics_setNumberSignIsBold(&mut self,x:bool){self.apply(Op::Pending(143,vec![x as i32 as f64]))}
 pub fn Graphics_setCircumflexIsSuperscript(&mut self,x:bool){self.apply(Op::Pending(144,vec![x as i32 as f64]))}
 pub fn Graphics_setUnderscoreIsSubscript(&mut self,x:bool){self.apply(Op::Pending(145,vec![x as i32 as f64]))}
 pub fn Graphics_setDollarSignIsCode(&mut self,x:bool){self.apply(Op::Pending(146,vec![x as i32 as f64]))}
 pub fn Graphics_setAtSignIsLink(&mut self,x:bool){self.apply(Op::Pending(147,vec![x as i32 as f64]))}
 pub fn Graphics_setBackquoteIsVerbatim(&mut self,x:bool){self.apply(Op::Pending(168,vec![x as i32 as f64]))}
 pub fn Graphics_setColourScale(&mut self,x:i32){self.apply(Op::Pending(164,vec![x as f64]))}
}
impl Picture{
 pub fn GRAPHICS_TextSpecial(&mut self,x:f64,h:H,y:f64,v:V,font:Font,size:f64,rotation:&str,s:&str){
    use praat_melder::ftoa::atof;
    let old=(self.graphics.font,self.graphics.size);
    let g=self.praat_picture_open();
    g.Graphics_setTextAlignment(h,v);
    g.Graphics_setInner();
    g.Graphics_setFont(font);
    g.Graphics_setFontSize(size);
    if let Some((a,b))=rotation.split_once(';'){g.Graphics_setTextRotation_vector(atof(a),atof(b))}
    else{g.Graphics_setTextRotation(atof(rotation))}
    g.Graphics_text(x,y,s);
    g.Graphics_setFont(old.0);
    g.Graphics_setFontSize(old.1);
    g.Graphics_setTextRotation(0.);
    g.Graphics_unsetInner()
 }
 pub fn GRAPHICS_RectangleText_WrapAndTruncate(&mut self,a:f64,b:f64,h:H,c:f64,d:f64,v:V,s:&str){
    let g=self.praat_picture_open();
    g.Graphics_setTextAlignment(h,v);
    g.Graphics_setInner();
    g.Graphics_rectangleText_wrapAndTruncate(a,b,c,d,s);
    g.Graphics_unsetInner()
 }
 pub fn GRAPHICS_RectangleText_MaximalFit(&mut self,a:f64,b:f64,h:H,hm:f64,mm:f64,c:f64,d:f64,v:V,vm:f64,m:f64,s:&str){
    let g=self.praat_picture_open();
    g.Graphics_setTextAlignment(h,v);
    g.Graphics_setInner();
    g.Graphics_rectangleText_maximalFit(a,b,hm,mm,c,d,vm,m,s);
    g.Graphics_unsetInner()
 }
}

#[test]
fn layout_and_binary_loss(){
    let mut p=Picture::Picture_create();
    p.GRAPHICS_SelectOuterViewport(0.,2.,0.,2.).unwrap();
    p.GRAPHICS_RectangleText_WrapAndTruncate(0.,1.,H::Left,0.,1.,V::Top,"ab");
    p.GRAPHICS_RectangleText_MaximalFit(0.,1.,H::Centre,0.1,0.,0.,1.,V::Half,0.2,0.,"xy");
    let g=&p.graphics;
    assert!(g.Graphics_create_pngfile(120,p.selection).unwrap().len()>100);
    assert!(g.Graphics_create_epsfile(600,p.selection).unwrap().len()>100);
    let data=p.Picture_writeToPraatPictureFile().unwrap();
    let mut q=Picture::Picture_create();
    q.Picture_readFromPraatPictureFile(&data).unwrap();
    assert!(q.graphics.record.iter().any(|op|matches!(op,Op::Draw(Shape::Wrap(_,s)) if s.is_empty())));
}
