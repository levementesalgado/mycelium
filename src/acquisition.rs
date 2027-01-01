// Aquisição serial e fonte simulada determinística.
// Formato de linha aceito: "123.4" ou "time_ms,signal_uV" ou "time_ms;signal_uV".
use std::io::{BufRead, BufReader, Read};

#[derive(Clone, Debug, PartialEq)]
pub struct Sample { pub time_ms: f64, pub signal_uv: f64 }

pub trait SampleSource {
    fn next_sample(&mut self) -> anyhow::Result<Option<Sample>>;
    fn read_n(&mut self, n: usize) -> anyhow::Result<Vec<Sample>> {
        let mut out = Vec::with_capacity(n);
        while out.len() < n {
            match self.next_sample()? { Some(s) => out.push(s), None => break }
        }
        Ok(out)
    }
}

#[cfg_attr(not(feature = "serial"), allow(dead_code))]
pub fn parse_sample_line(line: &str, fallback_time_ms: f64) -> Option<Sample> {
    let clean = line.trim();
    if clean.is_empty() || clean.starts_with('#') { return None; }
    let parts: Vec<&str> = clean.split([',', ';', '\t', ' ']).filter(|p| !p.trim().is_empty()).collect();
    if parts.len() >= 4 {
        // seq,time_ms,signal_uV,checksum_xor_hex dos bytes antes da ultima virgula
        let pos = clean.rfind(',')?;
        let expected = u8::from_str_radix(parts[3].trim(), 16).ok()?;
        let got = clean[..pos].bytes().fold(0u8, |a,b| a^b);
        if got != expected { return None; }
        let t: f64 = parts[1].trim().parse().ok()?; let v: f64 = parts[2].trim().parse().ok()?;
        if !t.is_finite() || !v.is_finite() { return None; }
        Some(Sample { time_ms: t, signal_uv: v })
    } else if parts.len() >= 2 {
        let t: f64 = parts[0].trim().parse().ok()?; let v: f64 = parts[1].trim().parse().ok()?;
        if !t.is_finite() || !v.is_finite() { return None; }
        Some(Sample { time_ms: t, signal_uv: v })
    } else {
        Some(Sample { time_ms: fallback_time_ms, signal_uv: parts.first()?.trim().parse().ok()? })
    }
}

pub struct MockSource { pub index: usize, pub sample_rate_hz: f64, pub seed: u64 }
impl MockSource {
    pub fn new(sample_rate_hz: f64) -> Self { Self { index: 0, sample_rate_hz: sample_rate_hz.max(1.0), seed: 0x6d7963656c69756d } }
}
impl SampleSource for MockSource {
    fn next_sample(&mut self) -> anyhow::Result<Option<Sample>> {
        let i = self.index; self.index += 1;
        let t = i as f64 / self.sample_rate_hz;
        // Ruído pseudoaleatório determinístico, sem fingir dado biológico.
        let mut x = self.seed ^ (i as u64).wrapping_mul(0x9e3779b97f4a7c15);
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        let noise = ((x % 2000) as f64 / 1000.0 - 1.0) * 2.0;
        let burst = if i % 1000 > 920 { 35.0 * (-((i % 1000) as f64 - 950.0).powi(2) / 180.0).exp() } else { 0.0 };
        let signal = 18.0 * (2.0 * std::f64::consts::PI * 8.0 * t).sin()
            + 6.0 * (2.0 * std::f64::consts::PI * 23.0 * t).sin() + burst + noise;
        Ok(Some(Sample { time_ms: t * 1000.0, signal_uv: signal }))
    }
}

#[cfg_attr(not(feature = "serial"), allow(dead_code))]
pub struct LineSource<R: Read> { reader: BufReader<R>, fallback_ms: f64, step_ms: f64 }
#[cfg_attr(not(feature = "serial"), allow(dead_code))]
impl<R: Read> LineSource<R> {
    pub fn new(reader: R, sample_rate_hz: f64) -> Self {
        Self { reader: BufReader::new(reader), fallback_ms: 0.0, step_ms: 1000.0 / sample_rate_hz.max(1.0) }
    }
}
impl<R: Read> SampleSource for LineSource<R> {
    fn next_sample(&mut self) -> anyhow::Result<Option<Sample>> {
        loop {
            let mut line = String::new();
            if self.reader.read_line(&mut line)? == 0 { return Ok(None); }
            let fallback = self.fallback_ms;
            self.fallback_ms += self.step_ms;
            if let Some(s) = parse_sample_line(&line, fallback) { return Ok(Some(s)); }
        }
    }
}

#[cfg(feature = "serial")]
pub struct SerialSource { inner: LineSource<Box<dyn serialport::SerialPort>> }
#[cfg(feature = "serial")]
impl SerialSource {
    pub fn open(path: &str, baud: u32, sample_rate_hz: f64) -> anyhow::Result<Self> {
        let port = serialport::new(path, baud)
            .timeout(std::time::Duration::from_millis(1000))
            .open()?;
        Ok(Self { inner: LineSource::new(port, sample_rate_hz) })
    }
    pub fn available_ports() -> anyhow::Result<Vec<String>> {
        Ok(serialport::available_ports()?.into_iter().map(|p| p.port_name).collect())
    }
}
#[cfg(feature = "serial")]
impl SampleSource for SerialSource {
    fn next_sample(&mut self) -> anyhow::Result<Option<Sample>> { self.inner.next_sample() }
}

pub fn write_samples_csv(path: &std::path::Path, samples: &[Sample], label: &str) -> anyhow::Result<()> {
    let mut w = csv::Writer::from_path(path)?;
    w.write_record(["time_ms", "signal_uV", "label"])?;
    for s in samples { w.write_record([s.time_ms.to_string(), s.signal_uv.to_string(), label.to_string()])?; }
    w.flush()?; Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parse_e_mock_deterministicos() {
        assert_eq!(parse_sample_line("10,2.5", 0.0).unwrap().signal_uv, 2.5);
        assert_eq!(parse_sample_line("-3.5", 7.0).unwrap().time_ms, 7.0);
        assert!(parse_sample_line("# comentario", 0.0).is_none());
        let a = MockSource::new(1000.0).read_n(20).unwrap();
        let b = MockSource::new(1000.0).read_n(20).unwrap();
        assert_eq!(a, b);
        let mut lines = LineSource::new("0,1\n1,2\n".as_bytes(), 1000.0);
        assert_eq!(lines.read_n(4).unwrap().len(), 2);
    }
}
