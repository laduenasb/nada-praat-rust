// Praat 7.0.04 fon/Vector.cpp, Ltas.cpp, Excitation.cpp.
// Copyright (C) 1992-2026 Paul Boersma. GPL-3.0-or-later.
use super::*;
use praat_objetos::clases::{Vector, Ltas, Excitation};

fn samples(m:&Vector,a:f64,b:f64)->Res<(&[f64],usize,usize)> {
    let l=((a-m.x1)/m.dx).ceil().max(0.) as usize;
    let r=(((b-m.x1)/m.dx).floor()+1.).min(m.nx as f64) as usize;
    if m.z.nrow==0 || m.z.ncol<r || m.z.ncol>m.z.cells.len(){return throw("Invalid Vector")}
    Ok((m.z.row(1),l,r))
}
fn extrema(row:&[f64],l:usize,r:usize,min:&mut f64,max:&mut f64){
    if l>=r{return}
    *min=row[l];*max=row[l];
    for &y in &row[l..r]{
        if y<*min{*min=y}
        if y>*max{*max=y}
    }
}
pub fn Vector_draw(m:&Vector,g:&mut Graphics,a:&mut f64,b:&mut f64,min:&mut f64,max:&mut f64,defaultDy:f64,method:&str)->Res{
    let xr=*a>*b;
    let yr=*min>*max;
    if xr{std::mem::swap(a,b)}
    if yr{std::mem::swap(min,max)}
    if *a==*b{*a=m.xmin;*b=m.xmax}
    let (row,l,r)=samples(m,*a,*b)?;
    if l>=r{return Ok(())}
    if *min==*max{
        extrema(row,l,r,min,max);
        if *min==*max{*min-=defaultDy;*max+=defaultDy}
    }
    let x=|i:usize|(i as f64).mul_add(m.dx,m.x1);
    g.Graphics_setInner();
    let result=(||{
        g.Graphics_setWindow(if xr{*b}else{*a},if xr{*a}else{*b},if yr{*max}else{*min},if yr{*min}else{*max})?;
        if method.contains("bars")||method.contains("Bars"){
            for i in l..r{
                let t=x(i);
                let y=row[i].min(*max);
                let left=(-0.5f64).mul_add(m.dx,t).max(*a);
                let right=0.5f64.mul_add(m.dx,t).min(*b);
                if y>*min{
                    g.Graphics_line(left,y,right,y);
                    g.Graphics_line(left,y,left,*min);
                    g.Graphics_line(right,y,right,*min);
                }
            }
        }else if method.contains("poles")||method.contains("Poles"){
            for i in l..r{g.Graphics_line(x(i),0.,x(i),row[i])}
        }else if method.contains("speckles")||method.contains("Speckles"){
            for i in l..r{g.Graphics_speckle(x(i),row[i])}
        }else{g.Graphics_function(row,l+1,r,x(l),x(r-1))?}
        Ok(())
    })();
    g.Graphics_unsetInner();
    result
}
pub fn Ltas_draw(m:&Ltas,g:&mut Graphics,mut a:f64,mut b:f64,mut min:f64,mut max:f64,garnish:bool,method:&str)->Res{
    Vector_draw(m,g,&mut a,&mut b,&mut min,&mut max,1.,method)?;
    if garnish{
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true,"Frequency (Hz)");
        g.Graphics_marksBottom(2,true,true,false);
        g.Graphics_textLeft(true,"Sound pressure level (dB/Hz)");
        g.Graphics_marksLeft(2,true,true,false);
    }
    Ok(())
}
pub fn Excitation_draw(m:&Excitation,g:&mut Graphics,mut a:f64,mut b:f64,mut min:f64,mut max:f64,garnish:bool)->Res{
    if b<=a{a=m.xmin;b=m.xmax}
    let (row,l,r)=samples(m,a,b)?;
    if max<=min{extrema(row,l,r,&mut min,&mut max)}
    if max<=min{min-=20.;max+=20.}
    let x=|i:f64|i.mul_add(m.dx,m.x1);
    g.Graphics_setInner();
    let result=g.Graphics_setWindow(a,b,min,max).and_then(|_|g.Graphics_function(row,l.saturating_add(1),r,x(l as f64),x(r as f64-1.)));
    g.Graphics_unsetInner();
    result?;
    if garnish{
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true,"Frequency (Bark)");
        g.Graphics_textLeft(true,"Excitation (phon)");
        g.Graphics_marksBottomEvery(1.,5.,true,true,false)?;
        g.Graphics_marksLeftEvery(1.,20.,true,true,false)?;
    }
    Ok(())
}
