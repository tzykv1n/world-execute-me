use std::time::{Duration,Instant};
#[derive(Default)]
pub struct Profile {
    frames:Vec<(u64,u64)>,
    last:Option<Instant>,
    bytes:usize,
    draw:Duration,
    encode:Duration,
}
impl Profile {
    pub fn record(&mut self,ms:u64,now:Instant,draw:Duration,encode:Duration,bytes:usize,live:bool) {
        self.draw+=draw;
        self.encode+=encode;
        self.bytes+=bytes;
        let previous=self.last.replace(now);
        let elapsed=if live {
            let Some(prev)=previous else {return};
            now-prev
        } else {draw+encode};
        self.frames.push((ms,elapsed.as_micros().max(1) as u64));
    }
    pub fn report(&self,live:bool) {
        let mut us:Vec<_>=self.frames.iter().map(|p|p.1).collect();
        if us.is_empty(){return}
        let total=us.iter().sum::<u64>() as f64/1e6;
        let climax:Vec<_>=self.frames.iter().filter(|p|(147520..176960).contains(&p.0)).collect();
        let burst=climax.len() as f64*1e6/climax.iter().map(|p|p.1).sum::<u64>().max(1) as f64;
        let n=us.len().min(24);
        let slow=us.windows(n).map(|w|w.iter().sum::<u64>()).max().unwrap();
        us.sort_unstable();
        let quantile=|p:usize|us[(us.len()-1)*p/100] as f64;
        eprintln!("{} frames={} mean_fps={:.2} median_fps={:.2} min_24fps_window={:.2} p95_ms={:.3} p99_ms={:.3} execution_fps={:.2} bytes_s={:.0} draw_ms={:.1} encode_ms={:.1}",
            if live {"loop"} else {"headless"},us.len(),us.len() as f64/total,1e6/quantile(50),
            n as f64*1e6/slow as f64,quantile(95)/1000.,quantile(99)/1000.,burst,
            self.bytes as f64/total,self.draw.as_secs_f64()*1000.,self.encode.as_secs_f64()*1000.);
    }
}
