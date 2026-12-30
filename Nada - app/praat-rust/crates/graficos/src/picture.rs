// sys/praat_picture.cpp (C) 1992-2025 Paul Boersma.
// melder/melder_colour.cpp, Paul Boersma. GPL-3.0-or-later.
use super::*;
fn sortBoundingBox(mut w:Rect)->Rect{
    if w[0]>w[1]{w.swap(0,1)}
    if w[2]>w[3]{w.swap(2,3)}
    w
}
impl Picture {
 pub fn praat_picture_open(&mut self)->&mut Graphics{
    let g=&mut self.graphics;
    g.Graphics_markGroup();
    g.Graphics_setFont(self.font);
    g.Graphics_setFontSize(self.size);
    g.Graphics_setLineType(self.pen.line_type);
    g.Graphics_setLineWidth(self.pen.width);
    g.Graphics_setArrowSize(self.pen.arrow);
    g.Graphics_setSpeckleSize(self.pen.speckle);
    g.Graphics_setColour(self.pen.colour);
    g.Graphics_resetViewport(self.selection);
    g.apply(Op::Window(g.w));
    g
 }
 // En batch no hay refresco.
 pub fn praat_picture_close(&mut self){}
 pub fn praat_picture_datagui_open(&mut self,erase:bool)->&mut Graphics{
    if erase{self.Picture_erase()}
    self.praat_picture_open()
 }
 pub fn praat_picture_datagui_close(&mut self){self.praat_picture_close()}
 pub fn GRAPHICS_Erase_all(&mut self){self.Picture_erase()}
 pub fn GRAPHICS_Undo(&mut self){self.graphics.Graphics_undoGroup()}
 pub fn GRAPHICS_Axes(&mut self,l:f64,r:f64,b:f64,t:f64)->Res{
    if l==r{return throw("Left and right should not be equal.")}
    if b==t{return throw("Top and bottom should not be equal.")}
    self.praat_picture_open().Graphics_setWindow(l,r,b,t)
 }
 pub fn GRAPHICS_DrawInnerBox(&mut self){self.praat_picture_open().Graphics_drawInnerBox()}
 pub fn GRAPHICS_Text(&mut self,x:f64,h:H,y:f64,v:V,s:&str){
    let g=self.praat_picture_open();
    g.Graphics_setTextAlignment(h,v);
    g.Graphics_setInner();
    g.Graphics_text(x,y,s);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_ViewportText(&mut self,h:H,v:V,angle:f64,s:&str){
    let g=self.praat_picture_open();
    let w=g.w;
    g.apply(Op::Window(UNIT));
    g.Graphics_setTextAlignment(h,v);
    g.Graphics_setTextRotation(angle);
    g.Graphics_text(h as i32 as f64*0.5,(v as i32).min(2) as f64*0.5,s);
    g.Graphics_setTextRotation(0.);
    g.apply(Op::Window(w));
 }
 pub fn GRAPHICS_DrawFunction(&mut self,mut a:f64,mut b:f64,n:usize,formula:impl Fn(usize,f64)->Res<f64>)->Res{
    if n<2{return Ok(())}
    if a==b{a=self.graphics.w[0];b=self.graphics.w[1]}
    let dx=(b-a)/(n-1) as f64;
    let y=(0..n).map(|i|formula(i+1,(i as f64).mul_add(dx,a))).collect::<Res<Vec<_>>>()?;
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    let result=g.Graphics_function(&y,1,n,a,b);
    g.Graphics_unsetInner();
    result
 }
 fn check_position(&mut self,k:usize,t:f64,log:bool)->Res{
    let w=sortBoundingBox(self.praat_picture_open().w);
    let d=0.2*(w[k+1]-w[k]);
    let f=|x|if log{10f64.powf(x)}else{x};
    if t<f(w[k]-d)||t>f(w[k+1]+d){return throw(format!("\"Position\" must be between {} and {}.",crate::comun::d(f(w[k])),crate::comun::d(f(w[k+1]))))}
    Ok(())
 }
 pub fn GRAPHICS_MouseSelectsInnerViewport(&mut self){self.praat_picture_open();self.Picture_setMouseSelectsInnerViewport(true)}
 pub fn GRAPHICS_SelectInnerViewport(&mut self,l:f64,r:f64,t:f64,b:f64)->Res{
    self.select(l,r,t,b,true)
 }
 pub fn GRAPHICS_MouseSelectsOuterViewport(&mut self){self.praat_picture_open();self.Picture_setMouseSelectsInnerViewport(false)}
 pub fn GRAPHICS_SelectOuterViewport(&mut self,l:f64,r:f64,t:f64,b:f64)->Res{
    self.select(l,r,t,b,false)
 }
 pub fn GRAPHICS_Font_size(&mut self,s:f64){self.praat_picture_open(); self.size=s; self.graphics.Graphics_setFontSize(s)}
 pub fn GRAPHICS_Line_width(&mut self,s:f64){self.praat_picture_open(); self.pen.width=s; self.graphics.Graphics_setLineWidth(s)}
 pub fn GRAPHICS_Arrow_size(&mut self,s:f64){self.praat_picture_open(); self.pen.arrow=s; self.graphics.Graphics_setArrowSize(s)}
 pub fn GRAPHICS_Speckle_size(&mut self,s:f64){self.praat_picture_open(); self.pen.speckle=s; self.graphics.Graphics_setSpeckleSize(s)}
 pub fn GRAPHICS_Colour(&mut self,s:Colour){self.praat_picture_open(); self.pen.colour=s; self.graphics.Graphics_setColour(s)}
 pub fn GRAPHICS_10(&mut self){self.GRAPHICS_Font_size(10.)}
 pub fn GRAPHICS_12(&mut self){self.GRAPHICS_Font_size(12.)}
 pub fn GRAPHICS_14(&mut self){self.GRAPHICS_Font_size(14.)}
 pub fn GRAPHICS_18(&mut self){self.GRAPHICS_Font_size(18.)}
 pub fn GRAPHICS_24(&mut self){self.GRAPHICS_Font_size(24.)}
 pub fn GRAPHICS_NONE__Times(&mut self){self.praat_picture_open(); self.font=Font::Times; self.graphics.Graphics_setFont(self.font)}
 pub fn GRAPHICS_NONE__Helvetica(&mut self){self.praat_picture_open(); self.font=Font::Helvetica; self.graphics.Graphics_setFont(self.font)}
 pub fn GRAPHICS_NONE__Palatino(&mut self){self.praat_picture_open(); self.font=Font::Palatino; self.graphics.Graphics_setFont(self.font)}
 pub fn GRAPHICS_NONE__Courier(&mut self){self.praat_picture_open(); self.font=Font::Courier; self.graphics.Graphics_setFont(self.font)}
 pub fn GRAPHICS_Solid_line(&mut self){self.praat_picture_open(); self.pen.line_type=0; self.graphics.Graphics_setLineType(0)}
 pub fn GRAPHICS_Dotted_line(&mut self){self.praat_picture_open(); self.pen.line_type=1; self.graphics.Graphics_setLineType(1)}
 pub fn GRAPHICS_Dashed_line(&mut self){self.praat_picture_open(); self.pen.line_type=2; self.graphics.Graphics_setLineType(2)}
 pub fn GRAPHICS_Dashed_dotted_line(&mut self){self.praat_picture_open(); self.pen.line_type=3; self.graphics.Graphics_setLineType(3)}
 fn setColour(&mut self,c:Colour){self.GRAPHICS_Colour(c)}
 pub fn GRAPHICS_Black(&mut self){self.setColour([0.0;3])}
 pub fn GRAPHICS_White(&mut self){self.setColour([1.0;3])}
 pub fn GRAPHICS_Red(&mut self){self.setColour([0.865, 0.034, 0.026])}
 pub fn GRAPHICS_Green(&mut self){self.setColour([0.000, 0.500, 0.069])}
 pub fn GRAPHICS_Blue(&mut self){self.setColour([0.000, 0.000, 0.828])}
 pub fn GRAPHICS_Cyan(&mut self){self.setColour([0.009, 0.669, 0.918])}
 pub fn GRAPHICS_Magenta(&mut self){self.setColour([0.949, 0.033, 0.519])}
 pub fn GRAPHICS_Yellow(&mut self){self.setColour([0.984, 0.951, 0.020])}
 pub fn GRAPHICS_Maroon(&mut self){self.setColour([0.5, 0.0, 0.0])}
 pub fn GRAPHICS_Lime(&mut self){self.setColour([0.0, 1.0, 0.0])}
 pub fn GRAPHICS_Navy(&mut self){self.setColour([0.0, 0.0, 0.5])}
 pub fn GRAPHICS_Teal(&mut self){self.setColour([0.0, 0.5, 0.5])}
 pub fn GRAPHICS_Purple(&mut self){self.setColour([0.5, 0.0, 0.5])}
 pub fn GRAPHICS_Olive(&mut self){self.setColour([0.5, 0.5, 0.0])}
 pub fn GRAPHICS_Pink(&mut self){self.setColour([1.0, 0.75, 0.75])}
 pub fn GRAPHICS_Silver(&mut self){self.setColour([0.75;3])}
 pub fn GRAPHICS_Grey(&mut self){self.setColour([0.5;3])}
 pub fn GRAPHICS_DrawLine(&mut self,fromX:f64,fromY:f64,toX:f64,toY:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_line(fromX, fromY, toX, toY);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_DrawArrow(&mut self,fromX:f64,fromY:f64,toX:f64,toY:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_arrow(fromX, fromY, toX, toY);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_DrawDoubleArrow(&mut self,fromX:f64,fromY:f64,toX:f64,toY:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_doubleArrow(fromX, fromY, toX, toY);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_DrawRectangle(&mut self,fromX:f64,toX:f64,fromY:f64,toY:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_rectangle(fromX, toX, fromY, toY);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_PaintRectangle(&mut self,colour:Colour,fromX:f64,toX:f64,fromY:f64,toY:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_setColour(colour);
    g.Graphics_fillRectangle(fromX, toX, fromY, toY);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_DrawRoundedRectangle(&mut self,fromX:f64,toX:f64,fromY:f64,toY:f64,radius:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_roundedRectangle(fromX, toX, fromY, toY, radius);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_PaintRoundedRectangle(&mut self,colour:Colour,fromX:f64,toX:f64,fromY:f64,toY:f64,radius:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_setColour(colour);
    g.Graphics_fillRoundedRectangle(fromX, toX, fromY, toY, radius);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_DrawArc(&mut self,centreX:f64,centreY:f64,radius:f64,fromAngle:f64,toAngle:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_arc(centreX, centreY, radius, fromAngle, toAngle);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_DrawEllipse(&mut self,fromX:f64,toX:f64,fromY:f64,toY:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_ellipse(fromX, toX, fromY, toY);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_PaintEllipse(&mut self,colour:Colour,fromX:f64,toX:f64,fromY:f64,toY:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_setColour(colour);
    g.Graphics_fillEllipse(fromX, toX, fromY, toY);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_DrawCircle(&mut self,centreX:f64,centreY:f64,radius:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_circle(centreX, centreY, radius);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_PaintCircle(&mut self,colour:Colour,centreX:f64,centreY:f64,radius:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_setColour(colour);
    g.Graphics_fillCircle(centreX, centreY, radius);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_DrawCircle_mm(&mut self,centreX:f64,centreY:f64,diameter:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_circle_mm(centreX, centreY, diameter);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_PaintCircle_mm(&mut self,colour:Colour,centreX:f64,centreY:f64,diameter:f64){
    let g=self.praat_picture_open();
    g.Graphics_setInner();
    g.Graphics_setColour(colour);
    g.Graphics_fillCircle_mm(centreX, centreY, diameter);
    g.Graphics_unsetInner();
 }
 pub fn GRAPHICS_TextLeft(&mut self,far:bool,s:&str){self.praat_picture_open().Graphics_textLeft(far,s)}
 pub fn GRAPHICS_MarksLeft(&mut self,n:i64,a:bool,b:bool,c:bool)->Res{
    let g=self.praat_picture_open();
    if n<2{return throw("The number of marks should be at least 2.")}
    g.Graphics_marksLeft(n,a,b,c); Ok(())
 }
 pub fn GRAPHICS_MarksLeftEvery(&mut self,u:f64,t:f64,a:bool,b:bool,c:bool)->Res{
    self.praat_picture_open().Graphics_marksLeftEvery(u,t,a,b,c)
 }
 pub fn GRAPHICS_LogarithmicMarksLeft(&mut self,n:i64,a:bool,b:bool,c:bool)->Res{
    self.praat_picture_open().Graphics_marksLeftLogarithmic(n,a,b,c)
 }
 pub fn GRAPHICS_OneMarkLeft(&mut self,t:f64,a:bool,b:bool,c:bool,s:&str)->Res{
    self.check_position(2,t,false)?;
    self.praat_picture_open().Graphics_markLeft(t,a,b,c,Some(s)); Ok(())
 }
 pub fn GRAPHICS_OneLogarithmicMarkLeft(&mut self,t:f64,a:bool,b:bool,c:bool,s:&str)->Res{
    self.check_position(2,t,true)?;
    self.praat_picture_open().Graphics_markLeftLogarithmic(t,a,b,c,Some(s))
 }
 pub fn GRAPHICS_TextRight(&mut self,far:bool,s:&str){self.praat_picture_open().Graphics_textRight(far,s)}
 pub fn GRAPHICS_MarksRight(&mut self,n:i64,a:bool,b:bool,c:bool)->Res{
    let g=self.praat_picture_open();
    if n<2{return throw("The number of marks should be at least 2.")}
    g.Graphics_marksRight(n,a,b,c); Ok(())
 }
 pub fn GRAPHICS_MarksRightEvery(&mut self,u:f64,t:f64,a:bool,b:bool,c:bool)->Res{
    self.praat_picture_open().Graphics_marksRightEvery(u,t,a,b,c)
 }
 pub fn GRAPHICS_LogarithmicMarksRight(&mut self,n:i64,a:bool,b:bool,c:bool)->Res{
    self.praat_picture_open().Graphics_marksRightLogarithmic(n,a,b,c)
 }
 pub fn GRAPHICS_OneMarkRight(&mut self,t:f64,a:bool,b:bool,c:bool,s:&str)->Res{
    self.check_position(2,t,false)?;
    self.praat_picture_open().Graphics_markRight(t,a,b,c,Some(s)); Ok(())
 }
 pub fn GRAPHICS_OneLogarithmicMarkRight(&mut self,t:f64,a:bool,b:bool,c:bool,s:&str)->Res{
    self.check_position(2,t,true)?;
    self.praat_picture_open().Graphics_markRightLogarithmic(t,a,b,c,Some(s))
 }
 pub fn GRAPHICS_TextTop(&mut self,far:bool,s:&str){self.praat_picture_open().Graphics_textTop(far,s)}
 pub fn GRAPHICS_MarksTop(&mut self,n:i64,a:bool,b:bool,c:bool)->Res{
    let g=self.praat_picture_open();
    if n<2{return throw("The number of marks should be at least 2.")}
    g.Graphics_marksTop(n,a,b,c); Ok(())
 }
 pub fn GRAPHICS_MarksTopEvery(&mut self,u:f64,t:f64,a:bool,b:bool,c:bool)->Res{
    self.praat_picture_open().Graphics_marksTopEvery(u,t,a,b,c)
 }
 pub fn GRAPHICS_LogarithmicMarksTop(&mut self,n:i64,a:bool,b:bool,c:bool)->Res{
    self.praat_picture_open().Graphics_marksTopLogarithmic(n,a,b,c)
 }
 pub fn GRAPHICS_OneMarkTop(&mut self,t:f64,a:bool,b:bool,c:bool,s:&str)->Res{
    self.check_position(0,t,false)?;
    self.praat_picture_open().Graphics_markTop(t,a,b,c,Some(s)); Ok(())
 }
 pub fn GRAPHICS_OneLogarithmicMarkTop(&mut self,t:f64,a:bool,b:bool,c:bool,s:&str)->Res{
    self.check_position(0,t,true)?;
    self.praat_picture_open().Graphics_markTopLogarithmic(t,a,b,c,Some(s))
 }
 pub fn GRAPHICS_TextBottom(&mut self,far:bool,s:&str){self.praat_picture_open().Graphics_textBottom(far,s)}
 pub fn GRAPHICS_MarksBottom(&mut self,n:i64,a:bool,b:bool,c:bool)->Res{
    let g=self.praat_picture_open();
    if n<2{return throw("The number of marks should be at least 2.")}
    g.Graphics_marksBottom(n,a,b,c); Ok(())
 }
 pub fn GRAPHICS_MarksBottomEvery(&mut self,u:f64,t:f64,a:bool,b:bool,c:bool)->Res{
    self.praat_picture_open().Graphics_marksBottomEvery(u,t,a,b,c)
 }
 pub fn GRAPHICS_LogarithmicMarksBottom(&mut self,n:i64,a:bool,b:bool,c:bool)->Res{
    self.praat_picture_open().Graphics_marksBottomLogarithmic(n,a,b,c)
 }
 pub fn GRAPHICS_OneMarkBottom(&mut self,t:f64,a:bool,b:bool,c:bool,s:&str)->Res{
    self.check_position(0,t,false)?;
    self.praat_picture_open().Graphics_markBottom(t,a,b,c,Some(s)); Ok(())
 }
 pub fn GRAPHICS_OneLogarithmicMarkBottom(&mut self,t:f64,a:bool,b:bool,c:bool,s:&str)->Res{
    self.check_position(0,t,true)?;
    self.praat_picture_open().Graphics_markBottomLogarithmic(t,a,b,c,Some(s))
 }
 pub fn GRAPHICS_HorizontalMmToWorldCoordinates(&mut self,distance:f64)->Res<f64>{
    let g=&mut self.graphics;
    g.Graphics_setFontSize(self.size);
    g.Graphics_resetViewport(self.selection);
    g.Graphics_setInner();
    let result=(||Ok(g.Graphics_dxMMtoWC(distance)))();
    g.Graphics_unsetInner();
    result
 }
 pub fn GRAPHICS_HorizontalWorldCoordinatesToMm(&mut self,distance:f64)->Res<f64>{
    let g=&mut self.graphics;
    g.Graphics_setFontSize(self.size);
    g.Graphics_resetViewport(self.selection);
    g.Graphics_setInner();
    let result=(||Ok(g.Graphics_dxWCtoMM(distance)))();
    g.Graphics_unsetInner();
    result
 }
 pub fn GRAPHICS_VerticalMmToWorldCoordinates(&mut self,distance:f64)->Res<f64>{
    let g=&mut self.graphics;
    g.Graphics_setFontSize(self.size);
    g.Graphics_resetViewport(self.selection);
    g.Graphics_setInner();
    let result=(||Ok(g.Graphics_dyMMtoWC(distance)))();
    g.Graphics_unsetInner();
    result
 }
 pub fn GRAPHICS_VerticalWorldCoordinatesToMm(&mut self,distance:f64)->Res<f64>{
    let g=&mut self.graphics;
    g.Graphics_setFontSize(self.size);
    g.Graphics_resetViewport(self.selection);
    g.Graphics_setInner();
    let result=(||Ok(g.Graphics_dyWCtoMM(distance)))();
    g.Graphics_unsetInner();
    result
 }
 pub fn GRAPHICS_TextWidth_worldCoordinates(&mut self,text:&str)->Res<f64>{
    let g=&mut self.graphics;
    g.Graphics_setInner();
    let result=(||Ok(g.Graphics_textWidth(text)?))();
    g.Graphics_unsetInner();
    result
 }
 pub fn GRAPHICS_TextWidth_mm(&mut self,text:&str)->Res<f64>{
    let g=&mut self.graphics;
    g.Graphics_setFont(self.font);
    g.Graphics_setFontSize(self.size);
    g.Graphics_resetViewport(self.selection);
    g.Graphics_setInner();
    let result=(||Ok(g.Graphics_dxWCtoMM(g.Graphics_textWidth(text)?)))();
    g.Graphics_unsetInner();
    result
 }
 pub fn GRAPHICS_PostScriptTextWidth_worldCoordinates(&mut self,sil:bool,text:&str)->Res<f64>{
    let g=&mut self.graphics;
    g.Graphics_setFont(self.font);
    g.Graphics_setFontSize(self.size);
    g.Graphics_resetViewport(self.selection);
    g.Graphics_setInner();
    let result=(||Ok(g.Graphics_textWidth_ps(text, sil)))();
    g.Graphics_unsetInner();
    result
 }
 pub fn GRAPHICS_PostScriptTextWidth_mm(&mut self,sil:bool,text:&str)->Res<f64>{
    let g=&mut self.graphics;
    g.Graphics_setFont(self.font);
    g.Graphics_setFontSize(self.size);
    g.Graphics_resetViewport(self.selection);
    g.Graphics_setInner();
    let result=(||Ok(g.Graphics_textWidth_ps_mm(text, sil)))();
    g.Graphics_unsetInner();
    result
 }
}

impl Picture{
 pub fn GRAPHICS_Picture_settings_report(&self)->String{
    use praat_melder::ftoa::{double,fixed};
    let [l,r,b,t]=self.selection;
    let dx=(self.size*4.2/72.).min(0.4*(r-l));
    let dy=(self.size*2.8/72.).min(0.4*(t-b));
    let p=self.pen;
    let mut out=String::new();
    let line=match p.line_type{0=>"Solid",1=>"Dotted",2=>"Dashed",3=>"Dashed-dotted",_=>"(unknown)"};
    let [red,green,blue]=p.colour;
    let colour=match p.colour{
        [0.0,0.0,0.0]=>"black".to_string(),
        [1.0,1.0,1.0]=>"white".to_string(),
        [0.865, 0.034, 0.026]=>"red".to_string(),
        [0.000, 0.500, 0.069]=>"green".to_string(),
        [0.000, 0.000, 0.828]=>"blue".to_string(),
        [0.009, 0.669, 0.918]=>"cyan".to_string(),
        [0.949, 0.033, 0.519]=>"magenta".to_string(),
        [0.984, 0.951, 0.020]=>"yellow".to_string(),
        [0.5, 0.0, 0.0]=>"maroon".to_string(),
        [0.0, 1.0, 0.0]=>"lime".to_string(),
        [0.0, 0.0, 0.5]=>"navy".to_string(),
        [0.0, 0.5, 0.5]=>"teal".to_string(),
        [0.5, 0.0, 0.5]=>"purple".to_string(),
        [0.5, 0.5, 0.0]=>"olive".to_string(),
        [0.75,0.75,0.75]=>"silver".to_string(),
        [0.5,0.5,0.5]=>"grey".to_string(),
        _=>format!("{{{},{},{}}}",fixed(red,6),fixed(green,6),fixed(blue,6)),
    };
    for (name,v) in [("Outer",[l,r,60.-t,60.-b]),("Inner",[l+dx,r-dx,60.-t+dy,60.-b-dy])]{
        for (side,x) in ["left","right","top","bottom"].into_iter().zip(v){
            out.push_str(&format!("{name} viewport {side}: {} inches\n",double(x)));
        }
        if name=="Outer"{out.push_str(&format!("Font size: {} points\n",double(self.size)))}
    }
    out.push_str(&format!("Font: {:?}\nLine type: {line}\nLine width: {}\nArrow size: {}\nSpeckle size: {}\nColour: {colour}\nRed: {}\nGreen: {}\nBlue: {}\n",
        self.font,double(p.width),double(p.arrow),double(p.speckle),double(red),double(green),double(blue)));
    for (side,x) in ["left","right","bottom","top"].into_iter().zip(self.graphics.w){
        out.push_str(&format!("Axis {side}: {}\n",double(x)));
    }
    out
 }
}
