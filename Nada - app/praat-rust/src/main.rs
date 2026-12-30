#![windows_subsystem="windows"]
use std::collections::HashMap;
use tao::{dpi::LogicalSize,event::{Event,WindowEvent},event_loop::{ControlFlow,EventLoop},window::WindowBuilder};
use wry::{WebViewBuilder,http::Response,WebContext,NewWindowResponse};

fn analyze(spec:bool,query:&str,pcm:&[u8])->Result<Vec<u8>,String>{
    let params:HashMap<_,_>=query.split('&').filter_map(|pair|pair.split_once('=')).collect();
    let num=|key:&str|params.get(key).and_then(|n|n.parse::<f64>().ok()).filter(|n|n.is_finite()).ok_or("Parámetro inválido");
    let fs=num("fs")?;
    let channels=num("channels")?;
    let floor=if spec{100.}else{num("floor")?};
    let step=if spec{0.}else{num("step")?};
    if !(1.0..=32.0).contains(&channels)||channels.fract()!=0.0||!(3000.0..=384000.0).contains(&fs)
        ||!(10.0..=5000.0).contains(&floor)||step<0.0||step>60.0||pcm.is_empty()
        ||pcm.len()>96*1024*1024||pcm.len()%(4*channels as usize)!=0{
        return Err("Comprueba formato, duración y parámetros.".into())
    }
    let n=pcm.len()/(4*channels as usize);
    let dt=if step==0.0 {0.8/floor} else {step};
    if n as f64/fs/dt>500000.0 || n as f64*channels*6.4/floor/dt>1.0e9 {
        return Err("Aumenta el paso temporal o selecciona un archivo más corto.".into())
    }
    let samples:Vec<f64>=pcm.chunks_exact(4).map(|s| f32::from_le_bytes(s.try_into().unwrap()) as f64).collect();
    let z:Vec<_>=samples.chunks_exact(n).collect();
    let sound=nada_praat::Sound::new(&z,fs)?;
    if spec {
        if n as f64/fs>10.001{return Err("Máximo 10 s".into())}
        let kind=*params.get("window").ok_or("Falta la ventana")?;
        let s=nada_praat::spectrogram::sound_to_spectrogram_e(&sound,0.005,5000.,0.002,20.,kind,8.,8.)?;
        return Ok(serde_json::to_vec(&serde_json::json!({"x1":s.x1,"dx":s.dx,"y1":s.y1,"dy":s.dy,"nf":s.nf,"nt":s.nt,"power":s.power})).unwrap());
    }
    let v=nada_praat::sound_to_intensity(&sound,floor,step,num("mean")?!=0.0)?;
    let times:Vec<_>=(0..v.values.len()).map(|k|(k as f64).mul_add(v.dx,v.x1)).collect();
    Ok(serde_json::to_vec(&serde_json::json!({"times":times,"x1":v.x1,"dx":v.dx,"values":v.values,"duration":sound.xmax})).unwrap())
}
fn jitter(query:&str,body:&[u8])->Result<Vec<u8>,String>{
    use nada_praat::point_process::{PointProcess,Query};
    if body.len()>8*1024*1024{return Err("La lista de pulsos supera 8 MiB.".into())}
    let text=std::str::from_utf8(body).map_err(|_|"El texto debe estar en UTF-8.")?;
    let params:HashMap<_,_>=query.split('&').filter_map(|pair|pair.split_once('=')).collect();
    let num=|key:&str,label:&str|params.get(key).and_then(|n|n.parse::<f64>().ok()).filter(|n|n.is_finite())
        .ok_or_else(||format!("Revisa el campo «{label}»."));
    let q=Query{tmin:num("tmin","Ventana: desde")?,tmax:num("tmax","Ventana: hasta")?,
        pmin:num("pmin","Periodo mínimo")?,pmax:num("pmax","Periodo máximo")?,maximum_period_factor:num("factor","Factor máximo")?};
    if q.maximum_period_factor<=0.0{return Err("El factor máximo debe ser positivo.".into())}
    let praat_file=PointProcess::is_praat_text(text);
    let p=if praat_file{PointProcess::from_praat_text(text)?}else{
        let xmax=if params.get("xmax").map_or(true,|v|v.is_empty()){None}else{Some(num("xmax","Dominio: final")?)};
        PointProcess::from_list(text,num("xmin","Dominio: inicio")?,xmax)?
    };
    Ok(serde_json::to_vec(&serde_json::json!({
        "praat_file":praat_file,"xmin":p.xmin,"xmax":p.xmax,"points":p.times().len(),
        "window_points":p.points_in_window(&q),"periods":p.number_of_periods(&q),
        "mean":p.mean_period(&q),"stdev":p.stdev_period(&q),
        "local":p.jitter_local(&q),"local_absolute":p.jitter_local_absolute(&q),
        "rap":p.jitter_rap(&q),"ppq5":p.jitter_ppq5(&q),"ddp":p.jitter_ddp(&q)
    })).unwrap())
}
fn main(){
    let ev=EventLoop::new();
    let window=WindowBuilder::new().with_title("Nāda · Praat en Rust").with_inner_size(LogicalSize::new(1180.,810.)).build(&ev).unwrap();
    let dir=std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Nada-Praat");
    let mut context=WebContext::new(Some(dir));
    let _webview=WebViewBuilder::new_with_web_context(&mut context)
        .with_asynchronous_custom_protocol("analisis".into(),|_,request,sender|{
            std::thread::spawn(move||{
                let (code,mime,data)=match request.uri().path(){
                    "/"=>(200,"text/html; charset=utf-8",include_bytes!("../ui/index.html").to_vec()),
                    "/spectrogram.js"=>(200,"text/javascript; charset=utf-8",include_bytes!("../ui/spectrogram.js").to_vec()),
                    "/jitter.js"=>(200,"text/javascript; charset=utf-8",include_bytes!("../ui/jitter.js").to_vec()),
                    "/pitchtier.js"=>(200,"text/javascript; charset=utf-8",include_bytes!("../ui/pitchtier.js").to_vec()),
                    "/pulsos.js"=>(200,"text/javascript; charset=utf-8",include_bytes!("../ui/pulsos.js").to_vec()),
                    "/shimmer.js"=>(200,"text/javascript; charset=utf-8",include_bytes!("../ui/shimmer.js").to_vec()),
                    "/voz.js"=>(200,"text/javascript; charset=utf-8",include_bytes!("../ui/voz.js").to_vec()),
                    path@("/pitchtier"|"/pulsos"|"/shimmer"|"/voz") if request.method()=="POST"=>{
                        let query=request.uri().query().unwrap_or_default();
                        let body:&[u8]=request.body();
                        let result=match path{
                            "/pitchtier"=>nada_praat::pitchtier::handle(query,body),
                            "/pulsos"=>nada_praat::pulsos::handle(query,body),
                            "/voz"=>nada_praat::voz::handle(query,body),
                            _=>nada_praat::shimmer::handle(query,body)
                        };
                        match result{
                            Ok(data)=>(200,"application/json",data),
                            Err(msg)=>(400,"text/plain; charset=utf-8",msg.into_bytes())
                        }
                    },
                    "/jitter" if request.method()=="POST"=>match jitter(request.uri().query().unwrap_or_default(),request.body()){
                        Ok(data)=>(200,"application/json",data),
                        Err(msg)=>(400,"text/plain; charset=utf-8",msg.into_bytes())
                    },
                    "/intensity"|"/spectrogram" if request.method()=="POST"=> match analyze(request.uri().path()=="/spectrogram",request.uri().query().unwrap_or_default(),request.body()){
                        Ok(data)=>(200,"application/json",data),
                        Err(msg)=>(400,"text/plain; charset=utf-8",msg.into_bytes())
                    },
                    _=>(404,"text/plain",vec![])
                };
                sender.respond(Response::builder().status(code).header("Content-Type",mime).header("Cache-Control","no-store").body(data).unwrap());
            });
        })
        .with_navigation_handler(|url|url.starts_with("http://analisis.localhost/")||url.starts_with("analisis://localhost/")||url.starts_with("blob:"))
        .with_new_window_req_handler(|_,_|NewWindowResponse::Deny)
        .with_url("analisis://localhost/").build(&window).unwrap();
    ev.run(move|e,_,cf|{*cf=ControlFlow::Wait;if let Event::WindowEvent{event:WindowEvent::CloseRequested,..}=e{*cf=ControlFlow::Exit}});
}
