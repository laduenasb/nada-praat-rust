// Praat 7.0.04 dwtools/PatternList.cpp, LPC/CPP.cpp, LPC/Cepstrum.cpp
// (C) 1993-2026 David Weenink. EEG/ERP.cpp (C) 2011-2022 Paul Boersma.
// GPL-3.0-or-later.
use super::*;
use praat_objetos::clases::{PatternList, CPP, Cepstrum, ERP, Matrix};

pub fn PatternList_draw(m:&PatternList,g:&mut Graphics,pattern:i64,x:f64,X:f64,y:f64,Y:f64,garnish:bool)->Res{
    matrix::Matrix_drawRows(m,g,x,X,pattern as f64-0.5,pattern as f64+0.5,y,Y)?;
    if garnish{
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2,true,true,false);
        g.Graphics_marksLeft(2,true,true,false);
    }
    Ok(())
}

pub fn CPP_draw(m:&CPP,g:&mut Graphics,mut a:f64,mut b:f64,mut min:f64,mut max:f64,garnish:bool)->Res{
    vector::Vector_draw(m,g,&mut a,&mut b,&mut min,&mut max,m.dy,"speckles")?;
    if garnish{
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true,"Time (s)");
        g.Graphics_marksBottom(2,true,true,false);
        g.Graphics_marksLeftEvery(1.,10.,true,true,false)?;
        g.Graphics_textLeft(true,"CPP");
    }
    Ok(())
}

fn window(m:&Matrix,channel:usize,a:f64,b:f64)->Res<(&[f64],usize,usize)>{
    let l=((a-m.x1)/m.dx).ceil().max(0.) as usize;
    let r=(((b-m.x1)/m.dx).floor()+1.).min(m.nx as f64) as usize;
    if channel>m.z.nrow||r>m.z.ncol||m.z.ncol.checked_mul(m.z.nrow)!=Some(m.z.cells.len()){
        return throw("Invalid Matrix")
    }
    Ok((m.z.row(channel),l,r))
}

pub fn Cepstrum_draw(m:&Cepstrum,g:&mut Graphics,a:f64,b:f64,min:f64,max:f64,power:bool,garnish:bool)->Res{
    dibuja_cepstrum(m,g,a,b,min,max,power,garnish,|v|20.*(v.abs()+1e-30).log10())
}
/// `dB`: v_getValueAtSample (…, 1), que PowerCepstrum cambia.
pub(crate) fn dibuja_cepstrum(m:&Cepstrum,g:&mut Graphics,mut a:f64,mut b:f64,mut min:f64,mut max:f64,power:bool,garnish:bool,dB:impl Fn(f64)->f64)->Res{
    g.Graphics_setInner();
    if b<=a{a=m.xmin;b=m.xmax}
    let (row,l,r)=window(m,1,a,b)?;
    // El original sale sin unsetInner en estos dos retornos tempranos.
    if l>=r{return Ok(())}
    let mut y:Vec<_>=row[l..r].iter().map(|&v|if power{dB(v)}else{v}).collect();
    if min>=max{
        min=f64::NAN;max=f64::NAN;
        for &v in &y{min=min.min(v);max=max.max(v)}
    }else if !min.is_nan()&&!max.is_nan(){
        for v in &mut y{*v=v.clamp(min,max)}
    }
    if min.is_nan()||max.is_nan(){return Ok(())}
    if min==max{min-=1.;max+=1.}
    g.Graphics_setWindow(a,b,min,max)?;
    g.Graphics_function(&y,1,y.len(),(l as f64).mul_add(m.dx,m.x1),((r-1)as f64).mul_add(m.dx,m.x1))?;
    g.Graphics_unsetInner();
    if garnish{
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true,"Quefrency (s)");
        g.Graphics_marksBottom(2,true,true,false);
        g.Graphics_textLeft(true,if power{"Amplitude (dB)"}else{"Amplitude"});
        g.Graphics_marksLeft(2,true,true,false);
    }
    Ok(())
}

pub fn Cepstrum_drawLinear(m:&Cepstrum,g:&mut Graphics,a:f64,b:f64,min:f64,max:f64,garnish:bool)->Res{
    Cepstrum_draw(m,g,a,b,min,max,false,garnish)
}

pub fn ERP_drawChannel_name(m:&ERP,g:&mut Graphics,name:&str,a:f64,b:f64,min:f64,max:f64,garnish:bool)->Res{
    let channel=m.channelNames.iter().position(|s|s.as_deref()==Some(name)).map_or(0,|i|i as i64+1);
    ERP_drawChannel_number(m,g,channel,a,b,min,max,garnish)
}

pub fn ERP_drawChannel_number(m:&ERP,g:&mut Graphics,channel:i64,mut a:f64,mut b:f64,mut min:f64,mut max:f64,garnish:bool)->Res{
    if channel<1||channel>m.ny{return Ok(())}
    if a==b{a=m.xmin;b=m.xmax}
    let (row,l,r)=window(m,channel as usize,a,b)?;
    if min==max{
        let end=if r==0{row.len()}else{r};
        if l<end{
            min=row[l];max=min;
            for &v in &row[l..end]{min=min.min(v);max=max.max(v)}
        }
        if min==max{min-=1.;max+=1.}
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(a,b,min,max)?;
    g.Graphics_function(row,l.saturating_add(1),r,(l as f64).mul_add(m.dx,m.x1),(r as f64-1.).mul_add(m.dx,m.x1))?;
    g.Graphics_unsetInner();
    if garnish{
        g.Graphics_drawInnerBox();
        let name=m.channelNames.get(channel as usize-1).ok_or_else(||er("Invalid ERP channel"))?.as_deref().unwrap_or("");
        g.Graphics_textTop(true,&format!("Channel {name}"));
        g.Graphics_textBottom(true,"Time (s)");
        g.Graphics_marksBottom(2,true,true,false);
        if a<0.&&b>0.{g.Graphics_markBottom(0.,true,true,true,None)}
        g.Graphics_markLeft(min,true,true,false,None);
        g.Graphics_markLeft(max,true,true,false,None);
        // Segunda marca incondicional en ERP.cpp.
        g.Graphics_markBottom(0.,true,true,true,None);
        if min!=0.&&max!=0.&&(min>0.)!=(max>0.){g.Graphics_markLeft(0.,true,true,true,None)}
    }
    Ok(())
}
