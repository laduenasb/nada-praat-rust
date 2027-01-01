// sys/Graphics_record.cpp, GraphicsP.h, Picture.cpp. (C) 1992-2026 Paul Boersma,
// 2008 Stefan de Konink, 2010 Franz Brauße. GPL-3.0-or-later.
use super::*;
const INVALID:&str="Error reading graphics recordings.";
pub(super) const SET_STANDARD_COLOUR: i32 = 126;
pub(super) const HIGHLIGHT: i32 = 117;
pub(super) const UNHIGHLIGHT: i32 = 134;
pub(super) const HIGHLIGHT2: i32 = 155;
pub(super) const UNHIGHLIGHT2: i32 = 156;
pub(super) const BUTTON: i32 = 148;

#[test]
fn xor_rejects_wrong_argument_counts() {
    assert!(Op::unpack(XOR_ON, &[1., 0.], 0.).is_err());
    assert!(Op::unpack(XOR_OFF, &[0.], 0.).is_err());
}

#[test]
fn clear_ws_has_opcode_167_and_no_arguments() {
    let mut graphics = Graphics::Graphics_create(100).unwrap();
    graphics.Graphics_clearWs();
    assert!(graphics.recording().is_empty());
    graphics.Graphics_startRecording();
    graphics.Graphics_clearWs();

    let mut bytes = 2i32.to_be_bytes().to_vec();
    bytes.extend(167f32.to_be_bytes());
    bytes.extend(0f32.to_be_bytes());
    assert_eq!(graphics.Graphics_writeRecordings().unwrap(), bytes);
    assert!(Op::unpack(CLEAR_WS, &[1.], 0.).is_err());
}

#[test]
fn standard_colour_round_trips_legacy_bytes_and_replays_as_rgb() {
    use crate::base::{Melder_GREY, Melder_RED, Melder_SILVER};

    for (index, expected) in [(2.75f32, Melder_RED), (15., Melder_SILVER), (-1., Melder_GREY), (16., Melder_GREY)] {
        let mut bytes = 3i32.to_be_bytes().to_vec();
        bytes.extend(126f32.to_be_bytes());
        bytes.extend(1f32.to_be_bytes());
        bytes.extend(index.to_be_bytes());

        let mut source = Graphics::Graphics_create(100).unwrap();
        source.Graphics_readRecordings(&bytes, 0.).unwrap();
        assert_eq!(source.Graphics_writeRecordings().unwrap(), bytes);

        let mut target = Graphics::Graphics_create(100).unwrap();
        target.Graphics_startRecording();
        source.Graphics_play(&mut target).unwrap();
        assert_eq!(target.Graphics_inqColour(), expected);
        let [op] = target.recording() else { panic!("Expected one RGB operation") };
        assert_eq!(op.pack(), (159, expected.to_vec(), ""));
    }
    assert!(Op::unpack(SET_STANDARD_COLOUR, &[], 0.).is_err());
}

#[test]
fn standard_colour_renders_like_rgb_in_png_and_eps() {
    let mut legacy = Graphics::Graphics_create(100).unwrap();
    legacy.Graphics_startRecording();
    legacy.record.push(Op::unpack(126, &[2.], 0.).unwrap());
    legacy.Graphics_fillRectangle(0., 1., 0., 1.);

    let mut modern = Graphics::Graphics_create(100).unwrap();
    modern.Graphics_startRecording();
    modern.Graphics_setColour(crate::base::Melder_RED);
    modern.Graphics_fillRectangle(0., 1., 0., 1.);

    let bounds = [0., 1., 0., 1.];
    assert_eq!(
        legacy.Graphics_create_pngfile(100, bounds).unwrap(),
        modern.Graphics_create_pngfile(100, bounds).unwrap(),
    );
    let eps = String::from_utf8(legacy.Graphics_create_epsfile(100, bounds).unwrap()).unwrap();
    assert!(eps.lines().any(|line| line == "0.865 0.034 0.026 setrgbcolor"));
}

/// sys/Graphics_record.cpp convierte a int antes de buscar el color.
pub fn standard_colour_rgb(index: f64) -> Colour {
    use crate::base::*;
    const PALETTE: [Colour; 16] = [
        Melder_BLACK, Melder_WHITE, Melder_RED, Melder_GREEN, Melder_BLUE, Melder_CYAN,
        Melder_MAGENTA, Melder_YELLOW, Melder_MAROON, Melder_LIME, Melder_NAVY, Melder_TEAL,
        Melder_PURPLE, Melder_OLIVE, Melder_PINK, Melder_SILVER,
    ];
    PALETTE.get(index as i32 as usize).copied().unwrap_or(Melder_GREY)
}

impl Op{
 pub(super) fn standard_colour(&self) -> Option<Colour> {
    if let Op::Pending(SET_STANDARD_COLOUR, args) = self {
        if let [index] = args.as_slice() {
            return Some(standard_colour_rgb(*index));
        }
    }
    None
 }
 /// El código y los números de la grabación de Praat, y el texto si lo lleva.
 pub fn pack(&self)->(i32,Vec<f64>,&str){
 use Shape::*;
 let(code,values)=match self{
 Op::Pending(code,args)=>(*code,args.clone()),
 Op::ImageFromFile([a,b,c,d],s)=>return(160,vec![*a,*b,*c,*d,(s.len()/8+1)as f64],s),
 Op::Viewport(v)=>(101,v.to_vec()),Op::Inner=>(102,vec![]),Op::Outer=>(103,vec![]),Op::Window(w)=>(104,w.to_vec()),
 Op::Font(f)=>(119,vec![*f as i32 as f64]),Op::Size(x)=>(120,vec![*x]),
 Op::Style(s)=>(121,vec![*s as f64]),Op::ArrowSize(s)=>(157,vec![*s]),
 Op::Rotation(a)=>(123,vec![*a]),
 Op::Align(h,v)=>(122,vec![*h as i32 as f64,*v as i32 as f64]),
 Op::LineType(t)=>(124,vec![*t as f64]),Op::Width(w)=>(125,vec![*w]),Op::Grey(x)=>(127,vec![*x]),
 Op::Mark=>(128,vec![]),Op::Ws(w)=>(139,w.to_vec()),Op::Colour(c)=>(159,c.to_vec()),Op::Speckle(s)=>(165,vec![*s]),
 Op::Draw(shape)=>match shape{
 Wrap(r,s)=>return(169,[r.as_slice(),&[(s.len()/8+1)as f64]].concat(),s),
 Fit(r,s)=>return(170,[r.as_slice(),&[(s.len()/8+1)as f64]].concat(),s),
 Text([x,y],s)=>return(105,vec![*x,*y,(s.len()/8+1)as f64],s),
 Grid(grid)=>{let mut a=grid.r.to_vec();a.extend([grid.min,grid.max,grid.ny as f64,grid.nx as f64]);a.extend(&grid.z);(grid.code,a)}
 Arc(args,fill,None)=>(if *fill{151}else{115},args.to_vec()),
 Arc(args,_,Some([a,b]))=>{let mut v=args.to_vec();v.extend([*a as f64,*b as f64]);(116,v)}
 Rounded(r,d,fill)=>{let mut v=r.to_vec();v.push(*d);(149+*fill as i32,v)}
 BoxMM(r,f)=>(137+*f as i32,r.to_vec()),Arrow(r,d)=>(if *d{158}else{108},r.to_vec()),
 Line(v)=>(107,v.to_vec()),
 Path(p,closed,fill)=>{let mut a=vec![p.len()as f64];for i in 0..2{a.extend(p.iter().map(|v|v[i]))}
 (if *fill{109}else if *closed{161}else{106},a)}
 Function(y,x,u)=>{let mut a=vec![y.len()as f64,*x,*u];a.extend(y);(110,a)}
 Box(r,f,i)=>(if *i{152}else{111+*f as i32},r.to_vec()),
 Oval(r,f)=>(129+*f as i32,r.to_vec()),
 Circle([x,y],r,m,f)=>((if *m{131}else{113})+*f as i32,vec![*x,*y,*r]),
 Dot(p)=>(166,p.to_vec())}};
 (code,values,"")}
 fn unpack(code:i32,v:&[f64],correction:f64)->Res<Self>{
 use Shape::*;
 Ok(match (code,v){
 (101,&[a,b,c,d])=>Op::Viewport([a,b,c+correction,d+correction]),
 (102,[])=>Op::Inner,(103,[])=>Op::Outer,
 (104|139,&[a,b,c,d])if a!=b&&c!=d=>if code==104{Op::Window([a,b,c,d])}else{Op::Ws([a,b,c,d])},
 (106|109|161,[n,xy @ ..])if xy.len()%2==0&&*n==(xy.len()/2)as f64=>{
 let(x,y)=xy.split_at(xy.len()/2);Op::Draw(Path(x.iter().zip(y).map(|(&a,&b)|[a,b]).collect(),code!=106,code==109))}
 (108|158,&[x,y,u,w])=>Op::Draw(Arrow([x,y,u,w],code==158)),
 (137|138,&[x,y,u,w])=>Op::Draw(BoxMM([x,y,u,w],code==138)),
 (121,&[s])=>Op::Style(s as i32),(157,&[s])=>Op::ArrowSize(s),
 (107,&[x,y,u,w])=>Op::Draw(Line([x,y,u,w])),
 (110,[n,x,u,y @ ..])if *n==y.len()as f64=>Op::Draw(Function(y.to_vec(),*x,*u)),
 (111|112|152,&[a,b,c,d])=>Op::Draw(Box([a,b,c,d],code==112,code==152)),
 (113|114|131|132,&[x,y,r])=>Op::Draw(Circle([x,y],r,code>=131,code%2==0)),
 (118|133|153|154|162|163,[a,b,c,d,min,max,rows,cols,z @ ..])=>{
 let (nx,ny)=(*cols as usize,*rows as usize);
 if nx==0||ny==0||nx.checked_mul(ny).and_then(|n|n.checked_mul(if code>=162{4}else{1}))!=Some(z.len())||nx as f64!=*cols||ny as f64!=*rows{return throw(INVALID)}
 Op::Draw(Grid(image::Grid{code,r:[*a,*b,*c,*d],min:*min,max:*max,nx,ny,z:z.to_vec()}))}
 (119,&[f])=>Op::Font(*[Font::Helvetica,Font::Times,Font::Courier,Font::Palatino].get(f as usize).ok_or_else(||er(INVALID))?),
 (120,&[s])=>Op::Size(s),
 (122,&[h,v])=>Op::Align(*[H::Left,H::Centre,H::Right].get(h as usize).ok_or_else(||er(INVALID))?,*[V::Bottom,V::Half,V::Top,V::Baseline].get(v as usize).ok_or_else(||er(INVALID))?),
 (123,&[a])=>Op::Rotation(a),
 (124,&[t])=>Op::LineType(t as i32),(125,&[w])=>Op::Width(w),(127,&[x])=>Op::Grey(x),(128,[])=>Op::Mark,
 (129|130,&[a,b,c,d])=>Op::Draw(Oval([a,b,c,d],code==130)),
 (159,&[r,g,b])=>Op::Colour([r,g,b]),(165,&[s])=>Op::Speckle(s),(166,&[x,y])=>Op::Draw(Dot([x,y])),
 (115|151,&[x,y,r,a,b])=>Op::Draw(Arc([x,y,r,a,b],code==151,None)),
 (116,&[x,y,r,a,b,s,t])=>Op::Draw(Arc([x,y,r,a,b],false,Some([s as i32,t as i32]))),
 (149|150,&[x,u,y,v,r])=>Op::Draw(Rounded([x,u,y,v],r,code==150)),
 (CLEAR_WS,[])=>Op::Pending(code,Vec::new()),
 (SET_STANDARD_COLOUR,[_])=>Op::Pending(code,v.to_vec()),
 (HIGHLIGHT|UNHIGHLIGHT,[_,_,_,_])=>Op::Pending(code,v.to_vec()),
 (HIGHLIGHT2|UNHIGHLIGHT2,[_,_,_,_,_,_,_,_])=>Op::Pending(code,v.to_vec()),
 (BUTTON,[_,_,_,_])=>Op::Pending(code,v.to_vec()),
 (XOR_ON,[_,_,_])|(XOR_OFF,[])|(140..=147|164|168,_)=>Op::Pending(code,v.to_vec()),
 _=>return throw("Unknown or malformed graphics operation")
 })}
}
fn read32(input:&mut &[u8])->Res<i32>{let bytes=input.get(..4).ok_or_else(||er(INVALID))?;*input=&input[4..];Ok(i32::from_be_bytes(bytes.try_into().unwrap()))}
fn real(input:&mut &[u8])->Res<f64>{Ok(f32::from_bits(read32(input)? as u32) as f64)}
/// binputr32 (melder/abcio.cpp): en Windows Praat recorta la mantisa, no la redondea.
pub(crate) fn binputr32(mut x:f64)->[u8;4]{
 let sign=if x<0.{x=-x;0x100u32}else{0};
 let(exponent,mantissa)=if x==0.{(0,0)}else if !x.is_finite(){(sign|0xff,0)}else{
 let(mut m,mut e)=(x,0i32);
 if m<f64::MIN_POSITIVE{m*=2f64.powi(64);e=-64}
 let bits=m.to_bits();e+=((bits>>52)&0x7ff)as i32-1022;m=f64::from_bits(bits&!(0x7ff<<52)|1022<<52);   // frexp
 if e>128{(sign|0xff,0)}else{
 e+=126;
 if e<=0{m=m*2f64.powi((e-1).max(-1000));e=0}
 (e as u32|sign,(m*16777216.).floor()as u32&0x7fffff)}
 };
 [(exponent>>1)as u8,((exponent<<7)|(mantissa>>16))as u8,(mantissa>>8)as u8,mantissa as u8]
}
impl Graphics{
 pub fn Graphics_writeRecordings(&self)->Res<Vec<u8>>{
 if self.record.is_empty(){return Ok(vec![])}
 let mut data=vec![0;4];let mut count=0i32;
 for op in &self.record{
 let(code,mut v,s)=op.pack();
 // Melder_32to8_inplace (melder_textencoding.cpp) escribe en Windows cada «\n» como «\r\n», y el largo grabado lo cuenta.
 let s=if matches!(code,105|160|169|170)&&s.contains('\n'){std::borrow::Cow::Owned(s.replace('\n',"\r\n"))}else{std::borrow::Cow::Borrowed(s)};
 let blocks=if matches!(code,105|160|169|170){s.len()/8+1}else{0};
 if blocks>0{*v.last_mut().unwrap()=blocks as f64}
 let n=i32::try_from(v.len()+blocks).map_err(|_|er("Graphics element too large to save"))?;
 count=count.checked_add(2).and_then(|x|x.checked_add(n)).ok_or_else(||er("Graphics recordings too large to save"))?;
 data.extend((code as f32).to_be_bytes());
 if n>0xffffff{data.extend((-1f32).to_be_bytes());data.extend(n.to_be_bytes())}else{data.extend((n as f32).to_be_bytes())}
 for x in v{data.extend(binputr32(x))}
 // El original trata los bloques UTF-8 de 169 y 170 como doubles al guardar.
 if matches!(code,169|170){
    let mut raw=s.as_bytes().to_vec();raw.resize(8*blocks,0);
    for chunk in raw.chunks_exact(8){data.extend(binputr32(f64::from_le_bytes(chunk.try_into().unwrap())))}
 }else if blocks>0{data.extend(s.as_bytes());data.resize(data.len()+8*blocks-s.len(),0)}
 }
 data[..4].copy_from_slice(&count.to_be_bytes());Ok(data)}
 pub fn Graphics_readRecordings(&mut self,mut input:&[u8],correction:f64)->Res{
 let mut count=read32(&mut input)?;if count<0||count as usize>input.len()/4{return throw(INVALID)}
 let mut added=vec![];
 while count>0{
 let code=real(&mut input)? as i32;let mut n=real(&mut input)? as i32;if n== -1{n=read32(&mut input)?}
 if n<0||n>count-2||n as usize>input.len()/4{return throw(INVALID)}count-=n+2;
 if matches!(code,105|160|169|170){
 let prefix=match code{105=>3,170=>9,_=>5};
 if n<=prefix{return throw(INVALID)}
 let x=real(&mut input)?;let y=real(&mut input)?;
 let bounds=if code!=105{Some([x,y,real(&mut input)?,real(&mut input)?])}else{None};
 let fit=if code==170{Some([real(&mut input)?,real(&mut input)?,real(&mut input)?,real(&mut input)?])}else{None};
 let len=real(&mut input)?;
 if len!=(n-prefix)as f64{return throw(INVALID)}
 let bytes=(n-prefix)as usize*8;
 let mut decoded=Vec::new();
 let raw=if matches!(code,169|170){
    for _ in 0..n-prefix{decoded.extend(real(&mut input)?.to_le_bytes())}
    decoded.as_slice()
 }else{let raw=input.get(..bytes).ok_or_else(||er(INVALID))?;input=&input[bytes..];raw};let end=raw.iter().position(|&b|b==0).ok_or_else(||er(INVALID))?;
 let s=std::str::from_utf8(&raw[..end]).map_err(|_|er(INVALID))?;
 added.push(if let Some([a,b,c,d])=fit{
 let [_,_,h,m]=bounds.ok_or_else(||er(INVALID))?;
 Op::Draw(Shape::Fit([x,y,h,m,a,b,c,d],s.into()))
 }else if let Some(r)=bounds{if code==169{Op::Draw(Shape::Wrap(r,s.into()))}else{Op::ImageFromFile(r,s.into())}}else{Op::Draw(Shape::Text([x,y],s.into()))});
 }else{
 let args=(0..n).map(|_|real(&mut input)).collect::<Res<Vec<_>>>()?;
 added.push(Op::unpack(code,&args,correction)?)}
 }
 self.record.extend(added);Ok(())}
}
impl Picture{
 pub fn Picture_writeToPraatPictureFile(&self)->Res<Vec<u8>>{let mut out=b"PraatPicture0060".to_vec();out.extend(self.graphics.Graphics_writeRecordings()?);Ok(out)}
 pub fn Picture_readFromPraatPictureFile(&mut self,data:&[u8])->Res{
 let header=data.get(..16).ok_or_else(||er("File too short."))?;
 if !header.starts_with(b"PraatPicture"){return throw("This is not a Praat picture file.")}
 let h=&header[12..];
 let height=if h==b"File"{12}else if h[..3].iter().all(u8::is_ascii_digit)&&h[3]>=b'0'{h.iter().fold(0,|a,x|a*10+(x-b'0')as i32)}else{return throw("Incorrect header in Praat picture file.")};
 self.graphics.Graphics_readRecordings(&data[16..],60.-height as f64)}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn binary_roundtrip() {
        let mut p=Picture::Picture_create();
        let g=&mut p.graphics;
        g.Graphics_setBold(true);
        g.Graphics_setItalic(true);
        g.Graphics_setTextRotation(90.);
        g.Graphics_text(0.,1.,"ɐəʃ αβ");
        g.Graphics_text(1.,2.,"12345678");
        g.Graphics_cellArray8(&[&[0,1],&[2,3]],0.,1.,0.,1.,0,3).unwrap();
        g.Graphics_doubleArrow(1.,2.,3.,4.);
        g.Graphics_rectangle_mm(1.,2.,3.,4.);
        g.apply(Op::ImageFromFile([1.,2.,3.,4.],"prueba.png".into()));
        g.Graphics_arc(1.,2.,3.,4.,5.);
        let data=p.Picture_writeToPraatPictureFile().unwrap();
        p.Picture_erase();
        p.Picture_readFromPraatPictureFile(&data).unwrap();
        assert_eq!(p.Picture_writeToPraatPictureFile().unwrap(),data);
        assert!(p.graphics.Graphics_create_pngfile(120,UNIT).is_err());
        for i in 0..data.len(){
            assert!(p.Picture_readFromPraatPictureFile(&data[..i]).is_err());
        }
        assert_eq!(p.Picture_writeToPraatPictureFile().unwrap(),data);
    }
    #[test]
    fn legacy_height() {
        let mut p=Picture::Picture_create();
        p.Picture_erase();
        p.graphics.Graphics_setViewport(0.,6.,8.,12.);
        let mut data=p.Picture_writeToPraatPictureFile().unwrap();
        data[12..16].copy_from_slice(b"File");
        p.Picture_erase();
        p.Picture_readFromPraatPictureFile(&data).unwrap();
        let mut g=Graphics::Graphics_create(600).unwrap();
        p.graphics.Graphics_play(&mut g).unwrap();
        assert_eq!(g.Graphics_inqViewport(),[0.,6.,56.,60.]);
        data[12..16].copy_from_slice(b"000:");
        p.Picture_erase();
        p.Picture_readFromPraatPictureFile(&data).unwrap();
        p.graphics.Graphics_play(&mut g).unwrap();
        assert_eq!(g.Graphics_inqViewport(),[0.,6.,58.,62.]);
    }
}
