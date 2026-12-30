// sys/Graphics_image.cpp (C) 1992-2026 Paul Boersma. GPL-3.0-or-later.
use std::fmt::Write;
use super::{image::Grid, Graphics, Res, throw};
use praat_melder::ftoa::percent_g;

/// Rama de niveles de gris de _GraphicsPostscript_cellArrayOrImage, con los puntos de imprenta.
pub(super) fn paint_grey_eps(ps: &mut String, g: &Graphics, grid: &Grid, [x, u, y, v]: [i64; 4], fotocopia: bool) -> Res {
    if grid.code >= 162 {
        return throw("PostScript colour array has no byte plane");
    }
    if grid.nx == 0 || grid.ny == 0 || grid.min == grid.max {
        return Ok(());
    }
    let [l, b] = g.Graphics_WCtoDC(g.w[0], g.w[2]);
    let [r, t] = g.Graphics_WCtoDC(g.w[1], g.w[3]);
    let (w, h) = (u.saturating_sub(x), v.saturating_sub(y));
    let (nx, ny) = (grid.nx as i64, grid.ny as i64);
    let (fx, fy) = if matches!(grid.code, 133 | 154) {
        let factor = |size: i64, count: i64| (size as f64 / count as f64 / g.dpi * 300.).ceil() as i64;
        (factor(w, nx), factor(h, ny))
    } else {
        (1, 1)
    };
    if nx.checked_mul(fx).is_none() || ny.checked_mul(fy).is_none() {
        return throw("Image too large");
    }
    writeln!(ps, "gsave N {l} {b} M {} 0 L 0 {} L {} 0 L closepath clip",
        r.saturating_sub(l), t.saturating_sub(b), l.saturating_sub(r)).unwrap();
    writeln!(ps, "{x} {y} translate {w} {h} scale").unwrap();
    prolog(ps, nx, ny, fx, fy);

    let white = f64::from(255.1_f32);
    let scale = (if fotocopia { f64::from(200.1_f32) } else { white }) / (grid.max - grid.min);
    let minimo = if fotocopia { 55 } else { 0 };
    let offset = white + grid.min * scale;
    for line in grid.z.chunks(39) {
        for &z in line {
            let grey = ((offset - scale * z) as u8).max(minimo);
            write!(ps, "{grey:02x}").unwrap();
        }
        ps.push('\n');
    }

    let [r, g, b] = g.pen.colour.map(|value| {
        if value.is_finite() { percent_g(value, 6) } else { value.to_string() }
    });
    writeln!(ps, "grestore\n{r} {g} {b} setrgbcolor").unwrap();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imagen_y_celdas_del_eps() {
        let mut g = Graphics::Graphics_create(600).unwrap();
        g.Graphics_startRecording();
        g.Graphics_setViewport(0., 1., 1., 2.);
        g.Graphics_setGrey(0.5);
        let rows: &[&[f64]] = &[&[0., 1., 2.], &[3., 4., 5.], &[6., 7., 8.]];
        g.Graphics_cellArray(rows, 0., 1., 0., 1., 0., 8.).unwrap();
        g.Graphics_image(rows, 0., 1., 0., 1., 0., 8.).unwrap();
        let eps = String::from_utf8(g.Graphics_create_epsfile(600, [0., 1., 1., 2.]).unwrap()).unwrap();
        let eps = eps.replace("\r\n", "\n");
        let copia = g.epsfile_con_ajustes(600, [0., 1., 1., 2.], true, false, 0, true).unwrap();
        assert_eq!(String::from_utf8(copia).unwrap().matches("ffe6cdb49b82695037").count(), 2);
        let (_, image) = eps.split_once("0.12 dup scale\n").unwrap();
        assert!(image.starts_with(concat!(
            "0.5 setgray\n",
            "gsave N 0 0 M 600 0 L 0 600 L -600 0 L closepath clip\n",
            "0 0 translate 600 600 scale\n",
            "/picstr 3 string def 3 3 8 [3 0 0 3 0 0]\n",
            "{ currentfile picstr readhexstring pop } image\n",
            "ffdfbf9f7f5f3f1f00\ngrestore\n0.5 0.5 0.5 setrgbcolor\n",
            "gsave N 0 0 M 600 0 L 0 600 L -600 0 L closepath clip\n",
            "0 0 translate 600 600 scale\n",
            "/lorow 3 string def /hirow 3 string def\n",
            "/scanline 300 string def\n300 300 8 [300 0 0 300 0 0]\n",
        )));
        assert!(image.ends_with(concat!(
            "ffdfbf9f7f5f3f1f00\ngrestore\n0.5 0.5 0.5 setrgbcolor\n",
            "showpage % redefined by encapsulating program\n%%EOF\n",
        )));
    }
}

pub(crate) fn prolog(ps:&mut String,nx:i64,ny:i64,interpolateX:i64,interpolateY:i64){
if interpolateX <= 1 && interpolateY <= 1 {
		
		write!(ps,"/picstr {} string def {} {} 8 [{} 0 0 {} 0 0]\n{{ currentfile picstr readhexstring pop }} image\n",nx,nx,ny,nx,ny).unwrap();
	} else if interpolateX > 1 && interpolateY > 1 {
		
		let nx_new = nx * interpolateX;
		let ny_new = ny * interpolateY;
		
		write!(ps,"/lorow {} string def /hirow {} string def\n",nx,nx).unwrap();
		
		write!(ps,"/scanline {} string def\n",nx_new).unwrap();
		
		
		write!(ps,"{} {} 8 [{} 0 0 {} 0 0]\n",nx_new,ny_new,nx_new,ny_new).unwrap();
		
		
		ps.push_str("/irow 0 def\n");
		
		
		write!(ps,"{{\nirow 0 eq {{ currentfile lorow readhexstring pop pop lorow hirow copy pop }} if\nirow {} mod {} eq {{ hirow lorow copy pop\nirow {} ne {{ currentfile hirow readhexstring pop pop }} if }} if\n",interpolateY,interpolateY / 2,ny_new - interpolateY + interpolateY / 2).unwrap();
		
		write!(ps,"/rowphase irow {} add {} mod {} div def\n",interpolateY - interpolateY / 2,interpolateY,interpolateY).unwrap();
		
		write!(ps,"0 1 {} {{\n",nx_new - 1).unwrap();
		
		ps.push_str("   /icol exch def\n");
		
		write!(ps,"   /locol icol {} sub {} idiv def\n",interpolateX / 2,interpolateX).unwrap();
		write!(ps,"   /hicol icol {} ge {{ {} }} {{ icol {} add {} idiv }} ifelse def\n",nx_new - interpolateX / 2,nx - 1,interpolateX / 2,interpolateX).unwrap();
		
		write!(ps,"   /colphase icol {} add {} mod {} div def\n",interpolateX - interpolateX / 2,interpolateX,interpolateX).unwrap();
		
		ps.push_str("   /plow lorow locol get def\n   /phigh lorow hicol get def\n   /qlow hirow locol get def\n   /qhigh hirow hicol get def\n   /value\n      plow phigh plow sub colphase mul add 1 rowphase sub mul\n      qlow qhigh qlow sub colphase mul add rowphase mul\n      add def\n   scanline icol value 0 le { 0 } { value 255 ge { 255 } { value } ifelse } ifelse cvi put\n} for\n/irow irow 1 add def scanline } image\n");
	} else if interpolateX > 1 {
		
		let nx_new = nx * interpolateX;
		
		write!(ps,"/row {} string def\n",nx).unwrap();
		
		write!(ps,"/scanline {} string def\n",nx_new).unwrap();
		
		
		write!(ps,"{} {} 8 [{} 0 0 {} 0 0]\n",nx_new,ny,nx_new,ny).unwrap();
		
		ps.push_str("{\ncurrentfile row readhexstring pop pop\n");
		
		write!(ps,"0 1 {} {{\n",nx_new - 1).unwrap();
		
		ps.push_str("   /icol exch def\n");
		
		write!(ps,"   /locol icol {} sub {} idiv def\n",interpolateX / 2,interpolateX).unwrap();
		write!(ps,"   /hicol icol {} ge {{ {} }} {{ icol {} add {} idiv }} ifelse def\n",nx_new - interpolateX / 2,nx - 1,interpolateX / 2,interpolateX).unwrap();
		
		write!(ps,"   /colphase icol {} add {} mod {} div def\n",interpolateX - interpolateX / 2,interpolateX,interpolateX).unwrap();
		
		ps.push_str("   /plow row locol get def\n   /phigh row hicol get def\n   /value plow phigh plow sub colphase mul add def\n   scanline icol value 0 le { 0 } { value 255 ge { 255 } { value } ifelse } ifelse cvi put\n} for\nscanline } image\n");
	} else {
		
		let ny_new = ny * interpolateY;
		
		write!(ps,"/lorow {} string def /hirow {} string def\n",nx,nx).unwrap();
		
		write!(ps,"/scanline {} string def\n",nx).unwrap();
		
		
		write!(ps,"{} {} 8 [{} 0 0 {} 0 0]\n",nx,ny_new,nx,ny_new).unwrap();
		
		
		ps.push_str("/irow 0 def\n");
		
		
		write!(ps,"{{\nirow 0 eq {{ currentfile lorow readhexstring pop pop lorow hirow copy pop }} if\nirow {} mod {} eq {{ hirow lorow copy pop\nirow {} ne {{ currentfile hirow readhexstring pop pop }} if }} if\n",interpolateY,interpolateY / 2,ny_new - interpolateY + interpolateY / 2).unwrap();
		
		write!(ps,"/rowphase irow {} add {} mod {} div def\n",interpolateY - interpolateY / 2,interpolateY,interpolateY).unwrap();
		
		write!(ps,"0 1 {} {{\n",nx - 1).unwrap();
		
		ps.push_str("   /icol exch def\n");
		
		ps.push_str("   /p lorow icol get def\n   /q hirow icol get def\n   /value\n      p 1 rowphase sub mul\n      q rowphase mul\n      add def\n   scanline icol value 0 le { 0 } { value 255 ge { 255 } { value } ifelse } ifelse cvi put\n} for\n/irow irow 1 add def scanline } image\n");
	}
	}
