// Serie longa multicanal para eventos lentos.
// Nao atribui linguagem nem causa. Mede mudanca, evento e atraso.
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ChangePoint { pub index: usize, pub time_s: f64, pub channel: usize, pub before_mean_uv: f64, pub after_mean_uv: f64, pub score: f64 }
#[derive(Debug, Clone, Serialize)]
pub struct Event { pub start_s: f64, pub end_s: f64, pub channel: usize, pub peak_uv: f64, pub area_uv_s: f64 }
#[derive(Debug, Clone, Serialize)]
pub struct LeadLag { pub channel_a: usize, pub channel_b: usize, pub lag_s: f64, pub correlation: f64 }
#[derive(Debug, Clone, Serialize)]
pub struct Metrology { pub adc_bits: u32, pub full_scale_uv: f64, pub gain: f64, pub lsb_input_uv: f64, pub quantization_rms_uv: f64, pub required_gain_for_target_uv: f64 }

pub fn median(mut v: Vec<f64>) -> f64 { if v.is_empty() { return 0.0; } v.sort_by(|a,b| a.partial_cmp(b).unwrap()); let n=v.len(); if n%2==1 { v[n/2] } else { 0.5*(v[n/2-1]+v[n/2]) } }
pub fn mad_sigma(x: &[f64]) -> f64 { let m=median(x.to_vec()); 1.4826*median(x.iter().map(|v| (v-m).abs()).collect()) }
fn mean(x:&[f64])->f64 { if x.is_empty(){0.0}else{x.iter().sum::<f64>()/x.len() as f64} }

/// Segmentacao binaria simples por ganho de verossimilhanca gaussiana.
/// Penalidade BIC aproximada evita fatiar deriva em classes falsas.
pub fn change_points(times:&[f64], channels:&[Vec<f64>], min_segment:usize, max_points:usize)->Vec<ChangePoint>{
    let mut out=Vec::new();
    for (ch,x) in channels.iter().enumerate() {
        let mut stack=vec![(0usize,x.len())]; let mut found=0usize;
        while let Some((a,b))=stack.pop() {
            if found>=max_points || b.saturating_sub(a)<2*min_segment.max(2) { continue; }
            let whole=&x[a..b]; let mu=mean(whole); let sse0: f64=whole.iter().map(|v|(v-mu).powi(2)).sum();
            let mut best=None::<(usize,f64)>;
            for k in a+min_segment..=b-min_segment {
                let l=&x[a..k]; let r=&x[k..b]; let ml=mean(l); let mr=mean(r);
                let sse: f64=l.iter().map(|v|(v-ml).powi(2)).sum::<f64>()+r.iter().map(|v|(v-mr).powi(2)).sum::<f64>();
                let gain=sse0-sse;
                if best.map(|(_,g)|gain>g).unwrap_or(true){best=Some((k,gain));}
            }
            if let Some((k,gain))=best {
                let sigma=mad_sigma(whole).max(0.1);
                let penalty=2.0*sigma*sigma*((b-a) as f64).ln().max(1.0);
                if gain>penalty {
                    out.push(ChangePoint{index:k,time_s:times.get(k).copied().unwrap_or(k as f64),channel:ch,before_mean_uv:mean(&x[a..k]),after_mean_uv:mean(&x[k..b]),score:gain/penalty});
                    found+=1; stack.push((a,k)); stack.push((k,b));
                }
            }
        }
    }
    out.sort_by(|a,b|a.time_s.partial_cmp(&b.time_s).unwrap().then(a.channel.cmp(&b.channel)));
    out
}

/// Eventos por limiar robusto MAD, com duracao e area. Limiar e descritivo.
pub fn events(times:&[f64], channels:&[Vec<f64>], k_sigma:f64, min_duration_s:f64)->Vec<Event>{
    let mut out=Vec::new();
    for (ch,x) in channels.iter().enumerate(){
        // Baseline local por mediana movel: degrau lento nao vira evento inteiro.
        let half=60usize;
        let baseline:Vec<f64>=(0..x.len()).map(|i|median(x[i.saturating_sub(half)..(i+half+1).min(x.len())].to_vec())).collect();
        let resid:Vec<f64>=x.iter().zip(&baseline).map(|(v,b)|v-b).collect();
        let med=0.0; let sigma=mad_sigma(&resid).max(1e-9); let thr=k_sigma.max(1.0)*sigma;
        let x=&resid;
        let mut start:Option<usize>=None;
        for i in 0..=x.len(){
            let active=i<x.len() && (x[i]-med).abs()>thr;
            if active && start.is_none(){start=Some(i);}
            if !active && start.is_some(){
                let a=start.unwrap(); let b=i.saturating_sub(1).max(a);
                let t0=times.get(a).copied().unwrap_or(a as f64); let t1=times.get(b).copied().unwrap_or(b as f64);
                if t1-t0>=min_duration_s {
                    let peak=x[a..=b].iter().map(|v|v-med).fold(0.0f64,|m,v|if v.abs()>m.abs(){v}else{m});
                    let mut area=0.0;
                    for (j, value) in x.iter().enumerate().take(b).skip(a) { let dt=(times.get(j+1).copied().unwrap_or((j+1) as f64)-times.get(j).copied().unwrap_or(j as f64)).max(0.0); area+=(value-med).abs()*dt; }
                    out.push(Event{start_s:t0,end_s:t1,channel:ch,peak_uv:peak,area_uv_s:area});
                }
                start=None;
            }
        }
    }
    out
}

/// Correlacao cruzada de diferencas robustas. Lag positivo: b atrasa em relacao a a.
/// Associacao temporal nao prova comunicacao nem causalidade.
pub fn lead_lag(times:&[f64], channels:&[Vec<f64>], max_lag_s:f64)->Vec<LeadLag>{
    if times.len()<3 || channels.len()<2 {return Vec::new();}
    let dt=median(times.windows(2).map(|w|w[1]-w[0]).filter(|v|*v>0.0).collect()).max(1e-9);
    let max_lag=((max_lag_s.max(0.0)/dt).round() as isize).max(0);
    let diffs:Vec<Vec<f64>>=channels.iter().map(|x|{
        let d:Vec<f64>=x.windows(2).map(|w|w[1]-w[0]).collect(); let s=mad_sigma(&d).max(1e-9); let m=median(d.clone());
        d.iter().map(|v|((v-m)/s).clamp(-8.0,8.0)).collect()
    }).collect();
    let mut out=Vec::new();
    for a in 0..channels.len(){ for b in a+1..channels.len(){
        let mut best=(0isize,0.0f64);
        for lag in -max_lag..=max_lag {
            let mut num=0.0; let mut da=0.0; let mut db=0.0; let mut n=0usize;
            for i in 0..diffs[a].len(){
                let j=i as isize+lag; if j<0 || j as usize>=diffs[b].len(){continue;}
                let va=diffs[a][i]; let vb=diffs[b][j as usize]; num+=va*vb; da+=va*va; db+=vb*vb; n+=1;
            }
            if n>10 && da>0.0 && db>0.0 { let c=num/(da.sqrt()*db.sqrt()); if c.abs()>best.1.abs(){best=(lag,c);} }
        }
        out.push(LeadLag{channel_a:a,channel_b:b,lag_s:best.0 as f64*dt,correlation:best.1});
    }}
    out
}

pub fn metrology(adc_bits:u32, full_scale_uv:f64, gain:f64, target_uv:f64)->Metrology{
    let levels=2f64.powi(adc_bits.min(31) as i32);
    let lsb=full_scale_uv.abs()/(levels*gain.abs().max(1e-9));
    Metrology{adc_bits,full_scale_uv,gain,lsb_input_uv:lsb,quantization_rms_uv:lsb/12f64.sqrt(),required_gain_for_target_uv:if target_uv.abs()>0.0{full_scale_uv.abs()/(levels*target_uv.abs())}else{0.0}}
}

/// Conversao geometrica declarada: deslocamento de ponta nao vira voltagem sem calibracao.
/// Retorna tempo para crescer distancia a velocidade dada.
pub fn growth_time_s(distance_um:f64, speed_um_per_h:f64)->f64{
    if speed_um_per_h<=0.0 {return f64::INFINITY;}
    distance_um.abs()/speed_um_per_h*3600.0
}

pub fn balanced_accuracy(actual:&[String], predicted:&[String])->f64{
    let mut classes:Vec<&String>=Vec::new(); for a in actual{if !classes.contains(&a){classes.push(a);}}
    if classes.is_empty(){return 0.0;}
    classes.iter().map(|c|{
        let total=actual.iter().filter(|a|a==c).count() as f64;
        let ok=actual.iter().zip(predicted).filter(|(a,p)|a==c&&p==c).count() as f64;
        if total>0.0{ok/total}else{0.0}
    }).sum::<f64>()/classes.len() as f64
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn mudanca_evento_e_atraso_sinteticos(){
        let times:Vec<f64>=(0..600).map(|i|i as f64).collect();
        let mut a=vec![0.0;600]; let mut b=vec![0.0;600];
        for v in a.iter_mut().take(600).skip(300){*v=20.0;} for v in b.iter_mut().take(600).skip(330){*v=20.0;}
        for v in a.iter_mut().take(130).skip(100){*v+=30.0;}
        let cps=change_points(&times,&[a.clone(),b.clone()],30,4);
        assert!(cps.iter().any(|c|c.channel==0&&(c.time_s-300.0).abs()<=2.0),"{cps:?}");
        let ev=events(&times,&[a.clone()],3.0,5.0); assert!(!ev.is_empty());
        let ll=lead_lag(&times,&[a,b],120.0); assert_eq!(ll.len(),1); assert!((ll[0].lag_s-30.0).abs()<=2.0,"{ll:?}");
    }
    #[test] fn metrologia_adc_e_crescimento(){
        let m=metrology(16,3_300_000.0,1000.0,1.0);
        assert!(m.lsb_input_uv<0.1); assert!(m.required_gain_for_target_uv>40.0);
        assert!((growth_time_s(10.0,10.0)-3600.0).abs()<1e-9);
        assert!((balanced_accuracy(&["A".into(),"B".into()],&["A".into(),"A".into()])-0.5).abs()<1e-9);
    }
}
