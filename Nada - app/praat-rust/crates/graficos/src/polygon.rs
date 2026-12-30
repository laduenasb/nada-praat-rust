// fon/Polygon.cpp (C) 1992-2012,2014-2022 Paul Boersma. GPL-3.0-or-later.
use super::*;
use praat_objetos::clases::Polygon;
fn setWindow(me:&Polygon,g:&mut Graphics,x:f64,X:f64,y:f64,Y:f64)->Res<usize>{
 let n=me.numberOfPoints as usize;
 if n==0||n>me.x.len()||n>me.y.len(){return throw("Invalid Polygon")}
 let axis=|v:&[f64],mut a:f64,mut b:f64|{
 if a==b{a=v[0];b=a;for &t in &v[1..n]{if t<a{a=t}if t>b{b=t}}
 if a==b{a-=1.;b+=1.}}
 (a,b)};
 let (a,b)=axis(&me.x,x,X);let(c,d)=axis(&me.y,y,Y);
 g.Graphics_setWindow(a,b,c,d)?;Ok(n)}
fn inner(g:&mut Graphics,f:impl FnOnce(&mut Graphics)->Res)->Res{g.Graphics_setInner();let r=f(g);g.Graphics_unsetInner();r}
pub fn Polygon_draw(me:&Polygon,g:&mut Graphics,x:f64,X:f64,y:f64,Y:f64)->Res{inner(g,|g|Polygon_draw_inside(me,g,x,X,y,Y))}
pub fn Polygon_draw_inside(me:&Polygon,g:&mut Graphics,x:f64,X:f64,y:f64,Y:f64)->Res{let n=setWindow(me,g,x,X,y,Y)?;g.Graphics_polyline(n,&me.x,&me.y)}
pub fn Polygon_drawClosed(me:&Polygon,g:&mut Graphics,x:f64,X:f64,y:f64,Y:f64)->Res{inner(g,|g|{let n=setWindow(me,g,x,X,y,Y)?;g.Graphics_polyline_closed(n,&me.x,&me.y)})}
pub fn Polygon_paint(me:&Polygon,g:&mut Graphics,c:Colour,x:f64,X:f64,y:f64,Y:f64)->Res{inner(g,|g|Polygon_paint_inside(me,g,c,x,X,y,Y))}
pub fn Polygon_paint_inside(me:&Polygon,g:&mut Graphics,c:Colour,x:f64,X:f64,y:f64,Y:f64)->Res{let n=setWindow(me,g,x,X,y,Y)?;g.Graphics_setColour(c);g.Graphics_fillArea(n,&me.x,&me.y)}
pub fn Polygon_drawCircles(me:&Polygon,g:&mut Graphics,x:f64,X:f64,y:f64,Y:f64,d:f64)->Res{inner(g,|g|{let n=setWindow(me,g,x,X,y,Y)?;for i in 0..n{g.Graphics_circle_mm(me.x[i],me.y[i],d)}Ok(())})}
pub fn Polygon_paintCircles(me:&Polygon,g:&mut Graphics,x:f64,X:f64,y:f64,Y:f64,d:f64)->Res{inner(g,|g|{let n=setWindow(me,g,x,X,y,Y)?;for i in 0..n{g.Graphics_fillCircle_mm(me.x[i],me.y[i],d)}Ok(())})}


pub fn Polygons_drawConnection(me:&Polygon,you:&Polygon,g:&mut Graphics,x:f64,X:f64,y:f64,Y:f64,hasArrow:bool,relativeLength:f64)->Res{
    let w2=0.5*(1.-relativeLength);
    let w1=1.-w2;
    inner(g,|g|{
        let n=setWindow(me,g,x,X,y,Y)?.min(you.numberOfPoints as usize);
        if n>you.x.len()||n>you.y.len(){return throw("Invalid Polygon")}
        let draw=if hasArrow{Graphics::Graphics_arrow}else{Graphics::Graphics_line};
        for i in 0..n{
            let (a,b,c,d)=(me.x[i],me.y[i],you.x[i],you.y[i]);
            draw(g,w1.mul_add(a,w2*c),w1.mul_add(b,w2*d),w1.mul_add(c,w2*a),w1.mul_add(d,w2*b));
        }
        Ok(())
    })
}
