// sys/GraphicsScreen.cpp, GraphicsPostscript.cpp, Graphics_record.cpp,
// Graphics_text.cpp, Graphics_linesAndAreas.cpp. (C) 1992-2026 Paul Boersma,
// 2013 Tom Naughton, 2017 David Weenink. GPL-3.0-or-later.
use super::*;
use std::fmt::Write;
use png::Bitmap;
use record::{BUTTON, HIGHLIGHT, HIGHLIGHT2, UNHIGHLIGHT, UNHIGHLIGHT2};
use praat_melder::ftoa::percent_g;

#[path = "texto_eps.rs"]
mod texto_eps;
use texto_eps::TextoEps;

// GraphicsPostscript.cpp, downloadPrologAndSetUp (Paul Boersma).
const EPS_PROLOG_AND_SETUP: &str = r#"%%BeginProlog
%%BeginResource: procset (ppgb GraphicsPostscript procs) 1.0 0
/N { newpath } bind def /M { newpath moveto } bind def /L { rlineto } bind def
/F { 10 { 1 exch rlineto } repeat } bind def
/C { 0 360 arc stroke } bind def /FC { 0 360 arc fill } bind def
/PraatEncoding [
	/dotlessi/Aogonek/aogonek/Cacute/cacute/Ccaron/ccaron/Dcaron/dcaron/Dbar
	/dbar/Ecaron/ecaron/Eogonek/eogonek/Gcaron/gcaron/Lslash/lslash/Nacute
	/nacute/Ncaron/ncaron/Ohungarumlaut/ohungarumlaut/Rcaron/rcaron/Sacute/sacute/Scaron
	/scaron/Tcaron/space/exclam/quotedbl/numbersign/dollar/percent/ampersand/quotesinglright
	/parenleft/parenright/asterisk/plus/comma/hyphen/period/slash/zero/one
	/two/three/four/five/six/seven/eight/nine/colon/semicolon
	/less/equal/greater/question/at/A/B/C/D/E/F/G/H/I/J/K/L/M/N/O/P/Q/R/S/T/U/V/W/X/Y/Z
	/bracketleft/backslash/bracketright/asciicircum/underscore/quotesinglleft
	/a/b/c/d/e/f/g/h/i/j/k/l/m/n/o/p/q/r/s/t/u/v/w/x/y/z/braceleft/bar/braceright/asciitilde
	/Zdot/Adieresis/Aring/Ccedilla/Eacute/Ntilde/Odieresis/Udieresis/aacute/agrave/acircumflex
	/adieresis/atilde/aring/ccedilla/eacute/egrave/ecircumflex/edieresis/iacute/igrave/icircumflex
	/idieresis/ntilde/oacute/ograve/ocircumflex/odieresis/otilde/uacute/ugrave/ucircumflex/udieresis
	/dagger/degree/cent/sterling/section/bullet/paragraph/germandbls/registered/copyright/trademark
	/acute/dieresis/notequal/AE/Oslash/infinity/plusminus/lessequal/greaterequal/yen/mu
	/partialdiff/summation/product/pi/integral/ordfeminine/ordmasculine/Omega/ae/oslash
	/questiondown/exclamdown/logicalnot/radical/florin/approxequal/Delta/guillemotleft/guillemotright
	/ellipsis/zdot/Agrave/Atilde/Otilde/OE/oe/endash/emdash/quotedblleft/quotedblright
	/quoteleft/quoteright/divide/lozenge/ydieresis/Ydieresis/fraction/currency
	/guilsinglleft/guilsinglright/fi/fl/daggerdbl/periodcentered/quotesinglbase/quotedblbase
	/perthousand/Acircumflex/Ecircumflex/Aacute/Edieresis/Egrave/Iacute/Icircumflex/Idieresis
	/Igrave/Oacute/Ocircumflex/apple/Ograve/Uacute/Ucircumflex/Ugrave/tcaron
	/Uhungarumlaut/uhungarumlaut/Uring/uring/Yacute/yacute/Zacute/zacute/Zcaron/zcaron ] def
/PraatEncode { /font exch def /base exch def
	/basedict base findfont def /new basedict maxlength dict def
	basedict { exch dup dup /FID ne exch /Encoding ne and
	{ exch new 3 1 roll put } { pop pop } ifelse } forall
	new /FontName font put new /Encoding PraatEncoding put font new definefont pop } def
%%EndResource
%%EndProlog
%%BeginSetup
true setstrokeadjust
%%EndSetup
"#;

pub(super) enum Device{Screen(Bitmap),PostScript(String,TextoEps)}

#[cfg(test)]
mod clear_ws_tests {
    use super::*;

    #[test]
    fn clear_ws_png_erases_previous_pixels_and_preserves_the_pen() {
        let bounds = [0., 1., 0., 1.];
        let mut recording = Graphics::Graphics_create(100).unwrap();
        recording.Graphics_startRecording();
        recording.Graphics_setColour([1., 0., 0.]);
        recording.Graphics_fillRectangle(0., 1., 0., 1.);
        recording.Graphics_clearWs();
        recording.Graphics_fillRectangle(0., 0.5, 0., 0.5);

        let bytes = recording.Graphics_writeRecordings().unwrap();
        let mut restored = Graphics::Graphics_create(100).unwrap();
        restored.Graphics_readRecordings(&bytes, 0.).unwrap();

        let mut expected = Graphics::Graphics_create(100).unwrap();
        expected.Graphics_startRecording();
        expected.Graphics_setColour([1., 0., 0.]);
        expected.Graphics_fillRectangle(0., 0.5, 0., 0.5);
        let expected_png = expected.Graphics_create_pngfile(100, bounds).unwrap();
        assert_eq!(restored.Graphics_create_pngfile(100, bounds).unwrap(), expected_png);
        expected.Graphics_clearRecording();
        assert_ne!(expected.Graphics_create_pngfile(100, bounds).unwrap(), expected_png);
    }

    #[test]
    fn clear_ws_postscript_keeps_previous_drawing() {
        let bounds = [0., 1., 1., 2.];
        let mut recording = Graphics::Graphics_create(100).unwrap();
        recording.Graphics_startRecording();
        recording.Graphics_line(0., 0., 1., 1.);
        let expected = recording.postscript(100, bounds, false).unwrap();
        recording.Graphics_clearWs();
        assert_eq!(recording.postscript(100, bounds, false).unwrap(), expected);
    }
}

#[cfg(test)]
#[test]
fn xor_on_off_record_and_replay() {
    let mut src = Graphics::Graphics_create(100).unwrap();
    src.Graphics_startRecording();
    src.Graphics_xorOn([1., 0., 0.]);
    src.Graphics_fillRectangle(0., 1., 0., 1.);
    src.Graphics_fillRectangle(0., 1., 0., 1.);
    src.Graphics_xorOff();
    src.Graphics_fillRectangle(0., 0.5, 0., 0.5);
    let bytes = src.Graphics_writeRecordings().unwrap();
    let mut restored = Graphics::Graphics_create(100).unwrap();
    restored.Graphics_readRecordings(&bytes, 0.).unwrap();
    assert_eq!(restored.Graphics_writeRecordings().unwrap(), bytes);
    let mut expected = Graphics::Graphics_create(100).unwrap();
    expected.Graphics_startRecording();
    expected.Graphics_setColour([0., 1., 1.]);
    expected.Graphics_fillRectangle(0., 0.5, 0., 0.5);
    let bounds = [0., 1., 0., 1.];
    assert_eq!(restored.Graphics_create_pngfile(100, bounds).unwrap(),
               expected.Graphics_create_pngfile(100, bounds).unwrap());
}

#[cfg(test)]
#[test]
fn legacy_highlights_round_trip_and_render_only_to_png() {
    let outer = [0.25, 0.75, 0.25, 0.75];
    let inner = [0.375, 0.625, 0.375, 0.625];
    let ring_args = [outer, inner].concat();
    let mut source = Graphics::Graphics_create(96).unwrap();
    source.Graphics_startRecording();
    source.Graphics_highlight2(outer, inner);
    source.Graphics_highlight(0., 0.125, 0., 0.125);
    source.record.push(Op::Pending(UNHIGHLIGHT2, ring_args.clone()));
    source.record.push(Op::Pending(UNHIGHLIGHT, outer.to_vec()));

    let mut expected_bytes = 32i32.to_be_bytes().to_vec();
    for (code, args) in [
        (155f32, ring_args.as_slice()),
        (117., &[0., 0.125, 0., 0.125]),
        (156., ring_args.as_slice()),
        (134., outer.as_slice()),
    ] {
        expected_bytes.extend(code.to_be_bytes());
        expected_bytes.extend((args.len() as f32).to_be_bytes());
        for &arg in args {
            expected_bytes.extend((arg as f32).to_be_bytes());
        }
    }
    let bytes = source.Graphics_writeRecordings().unwrap();
    assert_eq!(bytes, expected_bytes);

    let mut restored = Graphics::Graphics_create(96).unwrap();
    restored.Graphics_readRecordings(&bytes, 0.).unwrap();
    assert_eq!(restored.Graphics_writeRecordings().unwrap(), bytes);

    let mut expected = Bitmap::new(96, 96).unwrap();
    for y in 0..96 {
        for x in 0..96 {
            let ring = (24..72).contains(&x) && (24..72).contains(&y)
                && !((36..60).contains(&x) && (36..60).contains(&y));
            if ring || (x < 12 && y >= 84) {
                expected.plot(x, y, [1., 210. / 255., 210. / 255.], 1.);
            }
        }
    }
    let bounds = [0., 1., 0., 1.];
    assert_eq!(restored.Graphics_create_pngfile(96, bounds).unwrap(), expected.encode(96.));

    let mut target = Graphics::Graphics_create(96).unwrap();
    let normalize_eps = |bytes| {
        String::from_utf8(bytes).unwrap().lines()
            .filter(|line| !line.starts_with("%%CreationDate:"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(
        normalize_eps(restored.Graphics_create_epsfile(96, bounds).unwrap()),
        normalize_eps(target.Graphics_create_epsfile(96, bounds).unwrap()),
    );
    target.Graphics_startRecording();
    restored.Graphics_play(&mut target).unwrap();
    let codes: Vec<_> = target.recording().iter().map(|op| op.pack().0).collect();
    assert_eq!(codes, [155, 117]);
}

#[test]
fn button_recording_round_trips_and_eps_draws_a_rectangle() {
    let mut button = Graphics::Graphics_create(96).unwrap();
    button.Graphics_startRecording();
    button.Graphics_setLineWidth(2.);
    button.Graphics_button(0.25, 0.75, 0.25, 0.75);
    let record = button.Graphics_writeRecordings().unwrap();
    let mut expected = 9i32.to_be_bytes().to_vec();
    for number in [125f32, 1., 2., 148., 4., 0.25, 0.75, 0.25, 0.75] {
        expected.extend(number.to_be_bytes());
    }
    assert_eq!(record, expected);

    let mut restored = Graphics::Graphics_create(96).unwrap();
    restored.Graphics_readRecordings(&record, 0.).unwrap();
    assert_eq!(restored.Graphics_writeRecordings().unwrap(), record);

    let mut rectangle = Graphics::Graphics_create(96).unwrap();
    rectangle.Graphics_startRecording();
    rectangle.Graphics_setLineWidth(2.);
    rectangle.Graphics_rectangle(0.25, 0.75, 0.25, 0.75);
    let eps_without_date = |g: &Graphics| {
        String::from_utf8(g.Graphics_create_epsfile(96, [0., 1., 0., 1.]).unwrap()).unwrap()
            .lines()
            .filter(|line| !line.starts_with("%%CreationDate:"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(eps_without_date(&restored), eps_without_date(&rectangle));
}

#[cfg(windows)]
#[test]
fn button_png_replays_the_graphics_coordinates() {
    let mut graphics = Graphics::Graphics_create(96).unwrap();
    graphics.Graphics_startRecording();
    graphics.Graphics_button(0.25, 0.75, 0.25, 0.75);
    let png = graphics.Graphics_create_pngfile(96, [0., 1., 0., 1.]).unwrap();
    let mut expected = Bitmap::new(96, 96).unwrap();
    expected.button([24., 72., 24., 72.]).unwrap();
    assert_eq!(png, expected.encode(96.));
}

impl Graphics{
 fn replay(&self,target:&mut Graphics,device:&mut Device)->Res{
    for op in &self.record {
        if op.unsupported() {
            return throw("Unsupported graphics operation");
        }
        let colour = op.standard_colour().map(Op::Colour);
        let op = colour.as_ref().unwrap_or(op);
        match op {
            Op::Pending(HIGHLIGHT | HIGHLIGHT2, bounds) => {
                if let Device::Screen(bitmap) = device {
                    // El original restablece R2_COPYPEN después del resaltado.
                    bitmap.xor = false;
                    let [left, top] = target.Graphics_WCtoDC(bounds[0], bounds[3]);
                    let [right, bottom] = target.Graphics_WCtoDC(bounds[1], bounds[2]);
                    if let [_, _, _, _, x1, x2, y1, y2] = bounds.as_slice() {
                        let [inner_left, inner_top] = target.Graphics_WCtoDC(*x1, *y2);
                        let [inner_right, inner_bottom] = target.Graphics_WCtoDC(*x2, *y1);
                        bitmap.highlight_rect(left, top, right, inner_top);
                        bitmap.highlight_rect(left, inner_top, inner_left, inner_bottom);
                        bitmap.highlight_rect(inner_right, inner_top, right, inner_bottom);
                        bitmap.highlight_rect(left, inner_bottom, right, bottom);
                    } else {
                        bitmap.highlight_rect(left, top, right, bottom);
                    }
                }
            }
            // Graphics_record.cpp sólo consume las coordenadas de las operaciones obsoletas.
            Op::Pending(UNHIGHLIGHT | UNHIGHLIGHT2, _) => (),
            Op::Pending(BUTTON, bounds) => {
                let &[a, b, c, d] = bounds.as_slice() else { unreachable!() };
                match device {
                    Device::Screen(bitmap) => {
                        let [x, y] = target.device(a, c);
                        let [u, v] = target.device(b, d);
                        bitmap.button([x.min(u), x.max(u), y.min(v), y.max(v)])?;
                    }
                    Device::PostScript(..) => {
                        device.render(target, &Shape::Box([a, b, c, d], false, false))?;
                    }
                }
            }
            // Graphics_colour.cpp. En PostScript estas dos llamadas se omiten.
            Op::Pending(code @ (XOR_ON | XOR_OFF), _) => {
                if let Device::Screen(bitmap) = device {
                    target.apply(op.clone());
                    bitmap.xor = *code == XOR_ON;
                }
            }
            Op::Pending(CLEAR_WS, _) => {
                if let Device::Screen(bitmap) = device {
                    let [left, right, top, bottom] = target.Graphics_inqWsViewport();
                    bitmap.clear_ws(right - left, bottom - top);
                }
            }
            Op::ImageFromFile(r, path) => {
                if target.top {
                    image::load_pixels(path, *r)?.paint(target, device)?;
                }
            }
            Op::Draw(shape) => device.render(target, shape)?,
            _ => {
                target.apply(op.clone());
                if let Device::PostScript(ps, options) = device {
                    if options.eps {
                        match op {
                            Op::Colour(colour) => {
                                let [r, g, b] = colour.map(|v| ps_number(v, 6));
                                writeln!(ps, "{r} {g} {b} setrgbcolor").unwrap();
                            }
                            Op::Grey(grey) => writeln!(ps, "{} setgray", ps_number(grey.clamp(0., 1.), 6)).unwrap(),
                            _ => (),
                        }
                    }
                }
            }
        }
    }
 Ok(())}
 pub fn Graphics_create_pngfile(&self,dpi:i32,[a,b,c,d]:Rect)->Res<Vec<u8>>{
 let mut target=Graphics::Graphics_create(dpi)?;
 target.top=true;
 let w=((b-a)*target.dpi) as usize;let h=((d-c)*target.dpi) as usize;
 let mut dev=Device::Screen(Bitmap::new(w,h)?);
 target.Graphics_resetWsViewport([0,w as i64,0,h as i64]);target.Graphics_setWsWindow(a,b,c,d)?;
 self.replay(&mut target,&mut dev)?;
 let Device::Screen(img)=dev else{unreachable!()};Ok(img.encode(target.dpi))}
 pub fn Graphics_create_epsfile(&self,dpi:i32,bounds:Rect)->Res<Vec<u8>>{self.epsfile(dpi,bounds,true,false)}
 /// Graphics_create_epsfile con sus dos últimos argumentos.
 pub fn epsfile(&self,dpi:i32,bounds:Rect,includeFonts:bool,useSilipaPS:bool)->Res<Vec<u8>>{
    self.epsfile_con_ajustes(dpi,bounds,includeFonts,useSilipaPS,0,false)
 }
 pub fn epsfile_con_ajustes(&self,dpi:i32,bounds:Rect,includeFonts:bool,useSilipaPS:bool,estrategia:i32,fotocopia:bool)->Res<Vec<u8>>{
    self.postscript_con(dpi,bounds,true,includeFonts,useSilipaPS,estrategia,fotocopia)
 }
 pub fn postscript(&self,dpi:i32,bounds:Rect,eps:bool)->Res<Vec<u8>>{self.postscript_con(dpi,bounds,eps,true,false,0,false)}
 /// GraphicsPostscript.cpp, Graphics_create_postscriptprinter e initPage.
 /// Genera una página vertical a escala normal, con el papel medido en puntos del dispositivo.
 /// La apertura y la expulsión de la página corresponden a quien recibe los bytes.
 pub fn Graphics_create_postscriptprinter(
    &self, dpi: i32, width: i32, height: i32, fotocopia: bool, estrategia: i32,
 ) -> Res<Vec<u8>> {
    let mut target = Graphics::Graphics_create(dpi)?;
    if width <= dpi || height <= dpi {
        return throw("Printer paper is too small for the margins");
    }
    let paper_width = f64::from(width) / target.dpi;
    let paper_height = f64::from(height) / target.dpi;
    let margin = i64::from(dpi / 2);
    target.Graphics_resetWsViewport([
        margin, ((paper_width - 0.5) * target.dpi) as i64,
        margin, ((paper_height - 0.5) * target.dpi) as i64,
    ]);
    target.Graphics_setWsWindow(0., paper_width - 1., 13. - paper_height, 12.)?;

    let mut ps = EPS_PROLOG_AND_SETUP.to_owned();
    let line_width = percent_g(target.dpi / 192., 6);
    let scale = percent_g(72. / target.dpi, 6);
    writeln!(ps, "{line_width} setlinewidth 2 setlinejoin\n{scale} dup scale").unwrap();
    let mut options = TextoEps::new(true, false, estrategia, true);
    options.fotocopia = fotocopia;
    let mut device = Device::PostScript(ps, options);
    self.replay(&mut target, &mut device)?;
    let Device::PostScript(ps, _) = device else { unreachable!() };
    Ok(ps.into_bytes())
 }
 fn postscript_con(&self,dpi:i32,[a,b,c,d]:Rect,eps:bool,includeFonts:bool,useSilipaPS:bool,estrategia:i32,fotocopia:bool)->Res<Vec<u8>>{
    let mut target = Graphics::Graphics_create(dpi)?;
    target.Graphics_resetWsViewport([0, (7.5 * target.dpi) as i64, 0, 11 * i64::from(dpi)]);
    target.Graphics_setWsWindow(0., 7.5, 1., 12.)?;
    let scale = 72. / target.dpi;
    let left = (a * 72.).floor();
    let bottom = ((c - 1.) * 72.).floor();
    let right = (b * 72.).ceil();
    let top = ((d - 1.) * 72.).ceil();
    let mut ps = if eps {
        let date = praat_numeros::time::date_STR();
        let [left, bottom, right, top] = [left, bottom, right, top].map(|v| v as i64);
        format!(
            "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: {left} {bottom} {right} {top}\n\
             %%Creator: Praat Shell 5.1\n%%Title: NO SCREEN PREVIEW, BUT WILL PRINT CORRECTLY\n\
             %%CreationDate: {date}\n%%EndComments\n"
        )
    } else {
        format!("%!PS-Adobe-3.0\n%%BoundingBox: {left} {bottom} {right} {top}\n%%EndComments\ngsave\n")
    };
    if eps {
        ps.push_str(EPS_PROLOG_AND_SETUP);
        let width = percent_g(target.dpi / 192., 6);
        let scale = percent_g(scale, 6);
        writeln!(ps, "{width} setlinewidth 2 setlinejoin\n{scale} dup scale").unwrap();
    } else {
        writeln!(ps, "{} {} translate", -a * 72., -(c - 1.) * 72.).unwrap();
        writeln!(ps, "{scale} {scale} scale 1 setlinecap 1 setlinejoin").unwrap();
    }
    let mut opciones = TextoEps::new(includeFonts, useSilipaPS, estrategia, eps);
    opciones.fotocopia = fotocopia;
    let mut dev = Device::PostScript(ps, opciones);
    self.replay(&mut target, &mut dev)?;
    let Device::PostScript(mut ps, _) = dev else { unreachable!() };
    ps.push_str(if eps {
        "showpage % redefined by encapsulating program\n%%EOF\n"
    } else {
        "grestore\nshowpage\n%%EOF\n"
    });
    if eps && cfg!(windows) {
        // Melder_fopen ("w") escribe CRLF en Windows.
        let mut bytes = Vec::with_capacity(ps.len() + ps.bytes().filter(|&b| b == b'\n').count());
        for line in ps.lines() {
            bytes.extend_from_slice(line.as_bytes());
            bytes.extend_from_slice(b"\r\n");
        }
        return Ok(bytes);
    }
    Ok(ps.into_bytes())
 }
}

fn ps_number(value: f64, digits: usize) -> String {
    if value.is_finite() {
        percent_g(value, digits)
    } else {
        value.to_string()
    }
}

// Graphics_linesAndAreas.cpp, psPrepareLine y psRevertLine.
fn eps_stroke(ps: &mut String, g: &Graphics, draw: impl FnOnce(&mut String)) {
    let dpi = g.dpi as i64;
    let default_width = (g.dpi / 192.).max(1.);
    let width = g.pen.width * default_width;
    let space = |divisor| ((dpi / divisor) as f64 + width) as i64;
    match g.pen.line_type {
        1 => writeln!(ps, "[{} {}] 0 setdash", dpi / 100, space(75)).unwrap(),
        2 => writeln!(ps, "[{} {}] 0 setdash", dpi / 25, space(50)).unwrap(),
        3 => writeln!(ps, "[{} {} {} {}] 0 setdash", dpi / 100, space(60), dpi / 25, space(60)).unwrap(),
        _ => (),
    }
    if g.pen.width != 1. {
        writeln!(ps, "{} setlinewidth", ps_number(width, 6)).unwrap();
    }
    draw(ps);
    if g.pen.line_type != 0 {
        ps.push_str("[] 0 setdash\n");
    }
    if g.pen.width != 1. {
        writeln!(ps, "{} setlinewidth", ps_number(default_width, 6)).unwrap();
    }
}

fn eps_path(
    ps: &mut String,
    g: &Graphics,
    points: impl IntoIterator<Item = Point>,
    closed: bool,
    fill: bool,
) {
    let mut points = points.into_iter();
    let Some(mut previous) = points.next() else { return };
    let draw = |ps: &mut String| {
        let [x, y] = previous.map(eps_coordinate);
        let move_to = if fill { "M" } else { "moveto" };
        writeln!(ps, "N {x} {y} {move_to}").unwrap();
        for point in points {
            let dx = eps_coordinate(point[0] - previous[0]);
            let dy = eps_coordinate(point[1] - previous[1]);
            writeln!(ps, "{dx} {dy} L").unwrap();
            previous = point;
        }
        if closed {
            ps.push_str("closepath ");
        }
        ps.push_str(if fill { "fill\n" } else { "stroke\n" });
    };
    if fill {
        draw(ps);
    } else {
        eps_stroke(ps, g, draw);
    }
}

fn eps_coordinate(value: f64) -> String {
    ps_number(value, 7)
}

fn eps_box(ps: &mut String, g: &Graphics, [x, u, y, v]: Rect, fill: bool) {
    let [x, u, y, v] = [x, u, y, v].map(eps_coordinate);
    let paint = if fill { "fill" } else { "stroke" };
    let draw = |ps: &mut String| {
        writeln!(ps, "N {x} {y} M {u} {y} lineto {u} {v} lineto {x} {v} lineto closepath {paint}").unwrap();
    };
    if fill {
        draw(ps);
    } else {
        eps_stroke(ps, g, draw);
    }
}

fn eps_arc(ps: &mut String, g: &Graphics, [x, y]: Point, radius: f64, from: f64, to: f64) {
    let [x, y, r, from, to] = [x, y, radius, from, to].map(eps_coordinate);
    eps_stroke(ps, g, |ps| {
        writeln!(ps, "N {x} {y} {r} {from} {to} arc stroke").unwrap();
    });
}

fn eps_fill_circle(ps: &mut String, [x, y]: Point, radius: f64) {
    let [x, y, r] = [x, y, radius].map(eps_coordinate);
    writeln!(ps, "N {x} {y} {r} FC").unwrap();
}

fn eps_geometry(ps: &mut String, g: &Graphics, shape: &Shape) -> bool {
    let number = eps_coordinate;
    match *shape {
        Shape::Line([x, y, u, v]) => {
            eps_path(ps, g, [g.device(x, y), g.device(u, v)], false, false);
        }
        Shape::Path(ref points, closed, fill) => {
            let minimum = if fill { 3 } else if closed { 1 } else { 2 };
            if points.len() >= minimum {
                eps_path(ps, g, points.iter().map(|&[x, y]| g.device(x, y)), closed, fill);
            }
        }
        Shape::Function(ref values, a, b) => {
            eps_path(ps, g, g.Graphics_function_(values, a, b), false, false);
        }
        Shape::Arc([x, y, r, from, to], _, heads) => {
            // Graphics_fillArc también usa v_arc.
            eps_arc(ps, g, g.device(x, y), g.scale[0] * r, from, to);
            if let Some([start, end]) = heads {
                for (enabled, angle, direction) in [(start, from, from - 90.), (end, to, to + 90.)] {
                    if enabled != 0 {
                        let (sin, cos) = angle.to_radians().sin_cos();
                        eps_arrow_head(ps, g, g.device(x + r * cos, y + r * sin), direction);
                    }
                }
            }
        }
        Shape::Arrow([x, y, u, v], double) => {
            let start = g.device(x, y);
            let end = g.device(u, v);
            let angle = (180. / std::f64::consts::PI) * (end[1] - start[1]).atan2(end[0] - start[0]);
            let size = g.dpi * g.pen.arrow / 10.;
            let shift = |[x, y]: Point, a: f64| {
                let (sin, cos) = (a * std::f64::consts::PI / 180.).sin_cos();
                [x + 0.6 * cos * size, y + 0.6 * sin * size]
            };
            let tail = if double { shift(start, angle) } else { start };
            eps_path(ps, g, [tail, shift(end, angle - 180.)], false, false);
            if double {
                eps_arrow_head(ps, g, start, angle + 180.);
            }
            eps_arrow_head(ps, g, end, angle);
        }
        Shape::Oval([a, b, c, d], fill) => {
            let [x, y] = g.device(a, c);
            let [u, v] = g.device(b, d);
            let [cx, cy, rx, ry] = [0.5 * (u + x), 0.5 * (v + y), 0.5 * (u - x), 0.5 * (v - y)].map(number);
            if fill {
                writeln!(ps, "gsave {cx} {cy} translate {rx} {ry} scale N 0 0 1 FC grestore").unwrap();
            } else if x != u && y != v {
                let sx = number(2. / (u - x));
                let sy = number(2. / (v - y));
                eps_stroke(ps, g, |ps| {
                    writeln!(ps, "gsave {cx} {cy} translate {rx} {ry} scale N 0 0 1 0 360 arc\n {sx} {sy} scale stroke grestore").unwrap();
                });
            }
        }
        Shape::Box([a, b, c, d], fill, inner) => {
            let [x, y] = g.device(a, c);
            let [u, v] = g.device(b, d);
            let inset = f64::from(u8::from(inner));
            eps_box(ps, g, [x + inset, u - inset, y + inset, v - inset], fill);
        }
        Shape::BoxMM([x, y, width, height], fill) => {
            let [x, y] = g.device(x, y);
            let dx = 0.5 * width * g.dpi / 25.4;
            let dy = 0.5 * height * g.dpi / 25.4;
            eps_box(ps, g, [x - dx, x + dx, y - dy, y + dy], fill);
        }
        Shape::Rounded([a, b, c, d], mm, fill) => {
            let [x, y] = g.device(a, c);
            let [u, v] = g.device(b, d);
            let (a, b, c, d) = (x.min(u), x.max(u), y.min(v), y.max(v));
            let r = mm * g.dpi / 25.4;
            let corners = [[b - r, c + r], [b - r, d - r], [a + r, d - r], [a + r, c + r]];
            if fill {
                for center in corners {
                    eps_fill_circle(ps, center, r);
                }
                eps_box(ps, g, [a, b, c + r, d - r], true);
                eps_box(ps, g, [a + r, b - r, c, d], true);
            } else {
                let edges = [
                    [[a + r, c], [b - r, c]],
                    [[b, c + r], [b, d - r]],
                    [[b - r, d], [a + r, d]],
                    [[a, d - r], [a, c + r]],
                ];
                for (i, (edge, center)) in edges.into_iter().zip(corners).enumerate() {
                    eps_path(ps, g, edge, false, false);
                    let to = i as f64 * 90.;
                    eps_arc(ps, g, center, r, to - 90., to);
                }
            }
        }
        Shape::Circle([x, y], size, mm, fill) => {
            let [x, y] = g.device(x, y);
            let r = if mm { 0.5 * size * g.dpi / 25.4 } else { g.scale[0] * size };
            if fill {
                eps_fill_circle(ps, [x, y], r);
            } else {
                eps_stroke(ps, g, |ps| {
                    writeln!(ps, "N {} {} {} C", x as i64, y as i64, r as i64).unwrap();
                });
            }
        }
        Shape::Dot([x, y]) => {
            eps_fill_circle(ps, g.device(x, y), 0.5 * g.pen.speckle * g.dpi / 25.4);
        }
        _ => return false,
    }
    true
}

fn eps_arrow_head(ps: &mut String, g: &Graphics, [x, y]: Point, angle: f64) {
    let size = g.dpi * g.pen.arrow;
    let [x, y, angle, length, radius] = [x, y, angle, -size / 10., size / 30.].map(eps_coordinate);
    writeln!(ps, "gsave {x} {y} translate {angle} rotate\nN 0 0 M {length} 0 {radius} -60 60 arc closepath fill grestore").unwrap();
}

impl Device{
 fn draw(&mut self,g:&Graphics,s:&Shape)->Res{
 let mut pen=g.pen;pen.width*=if g.dpi>192.{g.dpi/192.}else{1.};
 let at=|[x,y]:Point|g.device(x,y);
 if let Self::PostScript(ps,options)=self{
 if options.eps{
    if let Shape::Grid(grid) = s {
        return grid.paint_eps(g, ps, options.fotocopia);
    }
    if eps_geometry(ps,g,s){return Ok(())}
    // Los trazos que aún usan el emisor anterior no deben alterar el estado EPS.
    ps.push_str("gsave\n");
 }
 let [r,b,c]=pen.colour;let w=pen.width;let d=g.dpi as i32;
 let dash=match pen.line_type{1=>format!("{} {}",d/100,d/75+w as i32),2=>format!("{} {}",d/25,d/50+w as i32),3=>format!("{} {} {} {}",d/100,d/60+w as i32,d/25,d/60+w as i32),_=>String::new()};
 writeln!(ps,"{r} {b} {c} setrgbcolor {w} setlinewidth [{dash}] 0 setdash").unwrap()}
 match s{
 Shape::Arc([x,y,r,a,b],_,heads)=>{
    // Graphics_fillArc llama a v_arc igual que Graphics_arc.
    self.v_arc(at([*x,*y]),g.scale[0]*r,*a,*b,pen);
    if let Some([start,end])=heads{
        let size=if g.top{10.*g.dpi*pen.arrow/72.}else{g.dpi*pen.arrow/10.};
        for (on,t,angle) in [(*start,*a,a-90.),(*end,*b,b+90.)]{
            if on!=0{
                let (s,c)=t.to_radians().sin_cos();
                self.v_arrowHead(at([r.mul_add(c,*x),r.mul_add(s,*y)]),angle,size,g.dpi,pen)
            }
        }
    }
 }
 Shape::Rounded([x,u,y,v],mm,fill)=>{
    let [x,y]=at([*x,*y]);let [u,v]=at([*u,*v]);
    let (a,b)=(x.min(u),x.max(u));
    let (c,d)=if g.top{(y.max(v),y.min(v))}else{(y.min(v),y.max(v))};
    let r=mm*g.dpi/25.4;
    let dy=if g.top{-r}else{r};
    let corners=[[b-r,c+dy],[b-r,d-dy],[a+r,d-dy],[a+r,c+dy]];
    if *fill{
        for p in corners{self.oval(p,r,r,true,pen)}
        for [l,h,s,t] in [[a,b,c+dy,d-dy],[a+r,b-r,c,d]]{
            self.path(&[[l,s],[h,s],[h,t],[l,t]],true,true,pen)
        }
    }else{
        let lines=[[[a+r,c],[b-r,c]],[[b,c+dy],[b,d-dy]],[[b-r,d],[a+r,d]],[[a,d-dy],[a,c+dy]]];
        for i in 0..4{
            self.path(&lines[i],false,false,pen);
            self.v_arc(corners[i],r,90.*i as f64-90.,90.*i as f64,pen)
        }
    }
 }
 Shape::BoxMM([x,y,h,v],fill)=>{
    let [x,y]=at([*x,*y]);
    let dx=0.5*h*g.dpi/25.4;
    let dy=0.5*v*g.dpi/if g.top{-25.4}else{25.4};
    self.path(&[[x-dx,y-dy],[x+dx,y-dy],[x+dx,y+dy],[x-dx,y+dy]],true,*fill,pen)
 }
 Shape::Arrow([x,y,u,v],double)=>{
    let start=at([*x,*y]);let end=at([*u,*v]);
    let sign=if g.top{-1.}else{1.};
    let angle=(180./std::f64::consts::PI)*((end[1]-start[1])*sign).atan2(end[0]-start[0]);
    let size=if g.top{10.*g.dpi*pen.arrow/72.}else{g.dpi*pen.arrow/10.};
    let factor=if g.top{0.7}else{0.6};
    let shift=|p:Point,a:f64|{
        let (s,c)=(a*std::f64::consts::PI/180.).sin_cos();
        [(factor*c).mul_add(size,p[0]),(sign*factor*s).mul_add(size,p[1])]
    };
    self.path(&[if *double{shift(start,angle)}else{start},shift(end,angle-180.)],false,false,pen);
    if *double{self.v_arrowHead(start,angle+180.,size,g.dpi,pen)}
    self.v_arrowHead(end,angle,size,g.dpi,pen)
 }
 Shape::Grid(grid)=>grid.paint(g,self)?,
 Shape::Line([x,y,u,v])=>self.path(&[at([*x,*y]),at([*u,*v])],false,false,pen),
 Shape::Function(values,a,b)=>self.path(&g.Graphics_function_(values,*a,*b),false,false,pen),
 Shape::Path(p,closed,fill)=>self.path(&p.iter().copied().map(at).collect::<Vec<_>>(),*closed,*fill,pen),
 Shape::Box([a,b,c,d],fill,inner)=>{
 let [x,y]=at([*a,*c]);let [u,v]=at([*b,*d]);let i=if *inner{1.}else{0.};let j=if g.top{-i}else{i};
 self.path(&[[x+i,y+j],[u-i,y+j],[u-i,v-j],[x+i,v-j]],true,*fill,pen)}
 Shape::Oval([a,b,c,d],fill)=>{let [x,y]=at([*a,*c]);let [u,v]=at([*b,*d]);self.oval([(x+u)/2.,(y+v)/2.],(u-x)/2.,(v-y)/2.,*fill,pen)}
 Shape::Circle(p,d,mm,fill)=>{let r=if *mm{0.5*d*g.dpi/25.4}else{d*g.scale[0]};self.oval(at(*p),r,r,*fill,pen)}
 Shape::Dot(p)=>{let r=0.5*pen.speckle*g.dpi/25.4;self.oval(at(*p),r,r,true,pen)}
 Shape::Text(..)|Shape::Fit(..)|Shape::Wrap(..)=>unreachable!(),
 }
 if let Self::PostScript(ps,options)=self{
    if options.eps{ps.push_str("grestore\n")}
 }
 Ok(())}
 fn v_arc(&mut self,[x,y]:Point,r:f64,from:f64,to:f64,pen:Pen){
    if let Self::PostScript(ps,_)=self{
        writeln!(ps,"newpath {x} {y} {r} {from} {to} arc stroke").unwrap();
        return
    }
    let mut sweep=to.trunc()-from.trunc();
    if sweep<0.{sweep+=360.}
    let n=(sweep.to_radians().abs()*r.abs().sqrt()*2.).ceil().clamp(1.,16384.) as usize;
    let points:Vec<_>=(0..=n).map(|i|{
        let (s,c)=(from+sweep*i as f64/n as f64).to_radians().sin_cos();
        [r.mul_add(c,x),(-r).mul_add(s,y)]
    }).collect();
    self.path(&points,false,false,pen)
 }
 fn v_arrowHead(&mut self,[x,y]:Point,angle:f64,size:f64,dpi:f64,pen:Pen){
    match self{
        Self::Screen(_)=>{
            let vertex=|a:f64|{
                let (s,c)=(a*std::f64::consts::PI/180.).sin_cos();
                [c.mul_add(size,x).trunc(),(-s).mul_add(size,y).trunc()]
            };
            self.path(&[vertex(angle+160.),[x.trunc(),y.trunc()],vertex(angle-160.)],true,true,pen)
        }
        Self::PostScript(ps,_)=>writeln!(ps,"gsave {x} {y} translate {angle} rotate newpath 0 0 moveto {} 0 {} -60 60 arc closepath fill grestore",-size,dpi*pen.arrow/30.).unwrap()
    }
 }
 fn path(&mut self,p:&[Point],closed:bool,fill:bool,pen:Pen){
 if p.is_empty(){return}
 match self{
 Self::Screen(b)=>b.path(p,closed,fill,pen),
 Self::PostScript(ps,_)=>{ps.push_str("newpath\n");for(i,[x,y])in p.iter().enumerate(){writeln!(ps,"{x} {y} {}",if i==0{"moveto"}else{"lineto"}).unwrap()}
 if closed{ps.push_str("closepath ")}ps.push_str(if fill{"fill\n"}else{"stroke\n"})}
 }}
 fn oval(&mut self,[x,y]:Point,rx:f64,ry:f64,fill:bool,pen:Pen){
 let (a,b)=(rx.abs(),ry.abs());if a==0.||b==0.{return}
 if let Self::PostScript(ps,_)=self{writeln!(ps,"newpath matrix currentmatrix {x} {y} translate {a} {b} scale 0 0 1 0 360 arc setmatrix closepath {}",if fill{"fill"}else{"stroke"}).unwrap();return}
 let n=(8.*a.max(b).sqrt()).clamp(16.,4096.) as usize;
 let pts:Vec<_>=(0..n).map(|i|{let (s,c)=(std::f64::consts::TAU*i as f64/n as f64).sin_cos();[x+c*a,y+s*b]}).collect();self.path(&pts,true,fill,pen)}
 fn render(&mut self,g:&mut Graphics,shape:&Shape)->Res{
 match shape{
    Shape::Text([x,y],s)=>self.nonrecorded_Graphics_text(g,*x,*y,s),
    Shape::Wrap(r,s)=>self.wrap_rectangle(g,*r,s),
    Shape::Fit(r,s)=>{
        let saved=g.size;
        let result=self.fit_rectangle(g,*r,s);
        g.size=saved;
        result
    }
    _=>self.draw(g,shape)
 }}
 fn fit_rectangle(&mut self,g:&mut Graphics,[a,b,h,m,c,d,v,n]:[f64;8],s:&str)->Res{
    g.size=100.;
    let mut width=if g.top{g.Graphics_textWidth(s)?}else{g.Graphics_textWidth_ps(s,false)};
    let mut mm=g.size*(25.4/72.);
    let mut height=g.Graphics_dyMMtoWC(mm);
    let (mut dx,mut dy)=(0.,0.);
    for i in 0..=10{
        dx=g.Graphics_dxMMtoWC((h*mm).max(m));
        dy=g.Graphics_dyMMtoWC((v*mm).max(n));
        let sx=(0.95*(b-a-2.*dx)/width).max(0.001);
        let sy=((d-c-2.*dy)/height).max(0.001);
        let scale=sx.min(sy);
        if i>0&&scale==1.{break}
        g.size*=scale;
        width*=scale;mm*=scale;height*=scale;
    }
    let x=match g.pen.align.0{H::Left=>a+dx,H::Right=>b-dx,_=>0.5*(a+b)};
    let y=match g.pen.align.1{V::Bottom=>c+dy,V::Top=>d-dy,_=>0.5*(c+d)};
    self.nonrecorded_Graphics_text(g,x,y,s)
 }
 fn wrap_rectangle(&mut self,g:&mut Graphics,[a,b,c,d]:Rect,s:&str)->Res{
    if let Self::PostScript(ps, texto) = self {
        if texto.eps {
            texto.wrap_rectangle(ps, g, [a, b, c, d], s);
            return Ok(());
        }
    }
    let step=1.1/72.*g.size*g.dpi;
    let [l,y1]=g.device(a,c);let [r,y2]=g.device(b,d);
    let(l,r,y1,y2)=((l+2.).trunc(),(r-2.).trunc(),y1.trunc(),y2.trunc());
    let dir=if g.top{-1.}else{1.};
    let available=(((y2-y1)*dir/step)as usize).max(1);
    if r<=l{return Ok(())}
    let sil=matches!(self,Self::PostScript(_,l) if l.sil);
    let mut chars=g.parseTextIntoCellsLinesRuns(s);if sil{chars=text::separa_sil(&chars)}
    let widths=Self::charSizes(g,&chars,sil)?;
    let(mut width,mut needed)=(0.,1);
    for w in &widths{
        width+=w;
        if width>r-l{needed+=1;if needed>available{break}width=0.}
    }
    let lines=needed.min(available);
    let centre=g.device(0.5*(a+b),0.5*(c+d));
    let x=match g.pen.align.0{H::Left=>l,H::Right=>r,_=>centre[0]}.trunc();
    let mut start=0;
    for i in 1..=lines{
        width=0.;
        let mut end=start;
        while end<chars.len(){
            width+=widths[end];
            if width>r-l{break}
            end+=1;
        }
        let y=match g.pen.align.1{
            V::Bottom=>(dir*(lines-i)as f64).mul_add(step,y1),
            V::Top=>(-dir*(i-1)as f64).mul_add(step,y2),
            _=>(0.5*dir*(lines as f64-2.*i as f64+1.)).mul_add(step,centre[1]),
        }.trunc();
        self.drawOneCell(g,[x,y],&chars[start..end])?;
        start=end;
    }
    Ok(())
 }
 fn nonrecorded_Graphics_text(&mut self,g:&mut Graphics,x:f64,mut y:f64,s:&str)->Res{
    if g.wrap==0.&&s.contains('\n')&&g.pen.angle==0.{
        let step=1.2/72.*g.size*g.dpi/g.scale[1].abs();
        let n=s.matches('\n').count()as f64;
        y+=match g.pen.align.1{V::Top=>0.,V::Half=>0.5*n*step,_=>n*step};
        for line in s.split('\n'){self.nonrecorded_Graphics_text(g,x,y,line)?;y-=step}
        return Ok(())
    }
    let chars=g.parseTextIntoCellsLinesRuns(s);
    self.drawOneCell(g,g.device(x,y),&chars)
 }
 fn charSizes(g:&Graphics,chars:&[text::Glyph],sil:bool)->Res<Vec<f64>>{
    let em=g.size*g.dpi/72.;
    chars.iter().enumerate().map(|(i,a)|{
        let k=a.slant(chars.get(i+1));
        if g.top{Ok((k*0.05/72.*g.size).mul_add(g.dpi,g.charSize(a,None)?))}
        else{Ok(a.width(sil)*(if a.small{0.8}else{1.})*em/1000.+k*0.1*em)}
    }).collect()
 }
 fn drawOneCell(&mut self,g:&mut Graphics,[x,y]:Point,glyphs:&[text::Glyph])->Res{
 if let Self::PostScript(ps, texto) = self {
    if texto.eps {
        texto.draw_cell(ps, g, [x, y], glyphs);
        return Ok(());
    }
 }
 let em=g.size*g.dpi/72.;
 let sil=matches!(self,Self::PostScript(_,l) if l.sil);
 let partidas;let glyphs=if sil{partidas=text::separa_sil(glyphs);&partidas[..]}else{glyphs};
 let w=Self::charSizes(g,glyphs,sil)?.iter().sum::<f64>();
 let angle=g.pen.angle;
 let (sin,cos)=angle.to_radians().sin_cos();
 if let Self::PostScript(ps,_)=self{if angle!=0.{writeln!(ps,"gsave {x} {y} translate {angle} rotate {} {} translate",-x,-y).unwrap()}}
 let mut left=x.trunc()+match g.pen.align.0{H::Left=>1.+0.1*em,H::Centre=>-w/2.,H::Right if w!=0.=>-w-0.1*em,_=>0.};
 let dy=em*match g.pen.align.1{V::Bottom=>0.4,V::Half=>-0.3,V::Top=>-1.,V::Baseline=>0.};
 for(i,a)in glyphs.iter().enumerate(){
 let base=dy+a.base as f64*0.01*em;
 let slant=a.slant(glyphs.get(i+1));
 match self{
 Self::Screen(b)=>{
 let (l,t)=(left.round() as i64,(y.trunc()-base).round() as i64);
 left+=g.charSize(a,Some(&mut |u,v,k|{
 let dx=l as f64+u as f64-x;let dy=t as f64+v as f64-y;
 b.plot((x+cos*dx+sin*dy).round() as i64,(y-sin*dx+cos*dy).round() as i64,g.pen.colour,k as f64/64.)
 }))?+slant*0.05*em;}
 Self::PostScript(ps,loaded)=>{
 let font=match a.info.alphabet{1=>"Symbol",2=>{if loaded.falta_xipa{ps.push_str(include_str!("ipa.ps"));loaded.falta_xipa=false}if !sil{"TeX-xipa10-Praat-Regular"}else if a.style&1!=0{"SILDoulosIPA93Bold"}else{"SILDoulosIPA93Regular"}},3=>"ZapfDingbats",_=>match a.font{
 Font::Times=>["Times-Roman","Times-Bold","Times-Italic","Times-BoldItalic"],
 Font::Helvetica=>["Helvetica","Helvetica-Bold","Helvetica-Oblique","Helvetica-BoldOblique"],
 Font::Courier=>["Courier","Courier-Bold","Courier-Oblique","Courier-BoldOblique"],
 Font::Palatino=>["Palatino-Roman","Palatino-Bold","Palatino-Italic","Palatino-BoldItalic"]
 }.get(a.style).unwrap()};
 let size=if a.small{em*0.8}else{em};
 let show=if a.info.alphabet==0&&!a.info.ps.is_empty(){format!("{} glyphshow",a.info.ps)}else{format!("<{:02X}> show",if sil&&a.info.alphabet==2{a.info.win}else{a.info.code})};
 writeln!(ps,"/{font} findfont {size} scalefont setfont {left} {} moveto {show}",y.trunc()+base).unwrap();
 left+=a.width(sil)*size/1000.+slant*0.1*em;
 }}}
 if angle==0.{g.position=[(left-g.delta[0])/g.scale[0],(y.trunc()-g.delta[1])/g.scale[1]]}
 if let Self::PostScript(ps,_)=self{if angle!=0.{ps.push_str("grestore\n")}}
 Ok(())}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cabecera_y_pagina_del_eps() {
        let g = Graphics::Graphics_create(600).unwrap();
        for (dpi, settings) in [
            (600, "3.125 setlinewidth 2 setlinejoin\n0.12 dup scale\n"),
            (119, "0.619792 setlinewidth 2 setlinejoin\n0.605042 dup scale\n"),
        ] {
            let ps = String::from_utf8(g.Graphics_create_epsfile(dpi, [-0.01, 1.01, 0.99, 2.01]).unwrap()).unwrap();
            assert_eq!(ps.matches("\r\n").count(), if cfg!(windows) { ps.matches('\n').count() } else { 0 });
            let ps = ps.replace("\r\n", "\n");
            let prefix = "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: -1 -1 73 73\n\
                          %%Creator: Praat Shell 5.1\n%%Title: NO SCREEN PREVIEW, BUT WILL PRINT CORRECTLY\n";
            let (date, body) = ps.strip_prefix(prefix).unwrap().split_once('\n').unwrap();
            assert_eq!(date.strip_prefix("%%CreationDate: ").unwrap().len(), 24);
            assert!(body.starts_with("%%EndComments\n%%BeginProlog\n%%BeginResource: procset (ppgb GraphicsPostscript procs) 1.0 0\n"));
            let encoding = body.split_once("/PraatEncoding [").unwrap().1.split_once(']').unwrap().0;
            assert_eq!(encoding.matches('/').count(), 256);
            let (_, page) = body.split_once("%%EndResource\n%%EndProlog\n%%BeginSetup\ntrue setstrokeadjust\n%%EndSetup\n").unwrap();
            assert_eq!(page.strip_prefix(settings).unwrap(), "showpage % redefined by encapsulating program\n%%EOF\n");
        }
    }

    #[test]
    fn trazos_del_eps() {
        let mut g = Graphics::Graphics_create(600).unwrap();
        g.Graphics_startRecording();
        g.Graphics_setViewport(0., 1., 1., 2.);
        g.Graphics_setColour([0.125, 0.25, 0.5]);
        g.Graphics_setLineType(1);
        g.Graphics_setLineWidth(2.);
        g.Graphics_line(0.125, 0.25, 0.5, 0.75);
        g.Graphics_setGrey(0.3);
        g.Graphics_fillRectangle(0.125, 0.5, 0.25, 0.75);
        g.Graphics_setLineType(0);
        g.Graphics_setLineWidth(1.);
        g.Graphics_innerRectangle(0.125, 0.5, 0.25, 0.75);
        g.Graphics_circle(0.501, 0.25, 0.126);
        let ps = String::from_utf8(g.Graphics_create_epsfile(600, [0., 1., 1., 2.]).unwrap()).unwrap();
        let ps = ps.replace("\r\n", "\n");
        let (_, body) = ps.split_once("0.12 dup scale\n").unwrap();
        assert_eq!(body, concat!(
            "0.125 0.25 0.5 setrgbcolor\n",
            "[6 14] 0 setdash\n6.25 setlinewidth\n",
            "N 75 150 moveto\n225 300 L\nstroke\n",
            "[] 0 setdash\n3.125 setlinewidth\n",
            "0.3 setgray\n",
            "N 75 150 M 300 150 lineto 300 450 lineto 75 450 lineto closepath fill\n",
            "N 76 151 M 299 151 lineto 299 449 lineto 76 449 lineto closepath stroke\n",
            "N 300 150 75 C\n",
            "showpage % redefined by encapsulating program\n%%EOF\n",
        ));
    }

    #[test]
    fn elipses_arcos_y_polilineas_del_eps() {
        let mut g = Graphics::Graphics_create(600).unwrap();
        g.Graphics_startRecording();
        g.Graphics_setViewport(0., 1., 1., 2.);
        g.Graphics_ellipse(0.125, 0.5, 0.25, 0.75);
        g.Graphics_ellipse(0.5, 0.5, 0.25, 0.75);
        g.Graphics_fillEllipse(0.5, 0.125, 0.25, 0.75);
        g.Graphics_fillArc(0.5, 0.5, 0.125, -45., 90.);
        g.Graphics_arcArrow(0.5, 0.5, 0.125, 0., 90., 1, 1);
        g.Graphics_arrow(0.125, 0.25, 0.5, 0.25);
        let (x, y) = ([0.125, 0.5, 0.25], [0.25, 0.75, 0.5]);
        g.Graphics_polyline(1, &x, &y).unwrap();
        g.Graphics_polyline(3, &x, &y).unwrap();
        g.Graphics_polyline_closed(3, &x, &y).unwrap();
        g.Graphics_fillArea(3, &x, &y).unwrap();
        g.Graphics_function(&y, 1, 3, 0.125, 0.625).unwrap();
        let ps = String::from_utf8(g.Graphics_create_epsfile(600, [0., 1., 1., 2.]).unwrap()).unwrap();
        let ps = ps.replace("\r\n", "\n");
        let (_, body) = ps.split_once("0.12 dup scale\n").unwrap();
        assert_eq!(body, concat!(
            "gsave 187.5 300 translate 112.5 150 scale N 0 0 1 0 360 arc\n 0.008888889 0.006666667 scale stroke grestore\n",
            "gsave 187.5 300 translate -112.5 150 scale N 0 0 1 FC grestore\n",
            "N 300 300 75 -45 90 arc stroke\n",
            "N 300 300 75 0 90 arc stroke\n",
            "gsave 375 300 translate -90 rotate\nN 0 0 M -60 0 20 -60 60 arc closepath fill grestore\n",
            "gsave 300 375 translate 180 rotate\nN 0 0 M -60 0 20 -60 60 arc closepath fill grestore\n",
            "N 75 150 moveto\n189 0 L\nstroke\n",
            "gsave 300 150 translate 0 rotate\nN 0 0 M -60 0 20 -60 60 arc closepath fill grestore\n",
            "N 75 150 moveto\n225 300 L\n-150 -150 L\nstroke\n",
            "N 75 150 moveto\n225 300 L\n-150 -150 L\nclosepath stroke\n",
            "N 75 150 M\n225 300 L\n-150 -150 L\nclosepath fill\n",
            "N 75 150 moveto\n150 300 L\n150 -150 L\nstroke\n",
            "showpage % redefined by encapsulating program\n%%EOF\n",
        ));
    }

    #[test]
    fn rectangulos_especiales_del_eps() {
        let mut g = Graphics::Graphics_create(600).unwrap();
        g.Graphics_startRecording();
        g.Graphics_setViewport(0., 1., 1., 2.);
        g.Graphics_roundedRectangle(0.125, 0.5, 0.25, 0.75, 2.54);
        g.Graphics_fillRoundedRectangle(0.125, 0.5, 0.25, 0.75, 2.54);
        g.Graphics_fillRectangle_mm(0.5, 0.5, 2.54, 5.08);
        let ps = String::from_utf8(g.Graphics_create_epsfile(600, [0., 1., 1., 2.]).unwrap()).unwrap();
        let ps = ps.replace("\r\n", "\n");
        assert!(ps.contains("N 135 150 moveto\n105 0 L\nstroke\nN 240 210 60 -90 0 arc stroke\n"));
        assert!(ps.contains(concat!(
            "N 240 210 60 FC\nN 240 390 60 FC\nN 135 390 60 FC\nN 135 210 60 FC\n",
            "N 75 210 M 300 210 lineto 300 390 lineto 75 390 lineto closepath fill\n",
            "N 135 150 M 240 150 lineto 240 450 lineto 135 450 lineto closepath fill\n",
            "N 270 240 M 330 240 lineto 330 360 lineto 270 360 lineto closepath fill\n",
        )));
    }

    #[test]
    fn letras_del_eps() {
        let mut p=Picture::Picture_create();
        p.graphics.Graphics_text(0.5,0.5,"a\\sr\\l~\\sw");
        let f=|r:Res<Vec<u8>>|String::from_utf8_lossy(&r.unwrap()).into_owned();
        let (con,sin,sil)=(f(p.GRAPHICS_Picture_writeToEpsFile()),f(p.GRAPHICS_Picture_writeToFontlessEpsFile_xipa()),f(p.GRAPHICS_Picture_writeToFontlessEpsFile_silipa()));
        // El aviso de licencia pertenece al fuente ipa.ps. El EPS de Praat empieza por la definición.
        let marca = "%!PS-AdobeFont-1.0: TeX-xipa10";
        assert!(con.contains(marca) && !sin.contains(marca) && !sil.contains(marca));
        for archivo in [&con, &sin] {
            assert!(archivo.contains("/TeX-xipa10-Praat-Regular 83 selectfont"));
            assert!(archivo.contains(r"(\324\311\253) show"));
        }
        assert_eq!(sil.matches("/SILDoulosIPA93Regular 68 selectfont").count(), 2);
        assert_eq!(sil.matches(r"(\253) show").count(), 2);
        assert_eq!(sil.matches(" M () show").count(), 2);
        assert!(sil.contains(" M (l) show"));
    }
    #[test]
    fn electroglotograma() {
        let mut p=Picture::Picture_create();
        crate::Electroglottogram_drawStylized(&mut p.graphics,true,true).unwrap();
        assert!(p.graphics.record.len()>20);
    }
}
