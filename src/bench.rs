// Benchmark sintético rotulado. Não é resultado biológico.
use crate::classify::RawSegment;
use crate::interpret::SignalFeatures;
use crate::pipeline::Pipeline;
use std::time::Instant;

pub const SYNTHETIC_CLASSES: [(&str, f64, f64); 8] = [
    ("Vegetativo", 8.0, 20.0),
    ("EstresseHidrico", 30.0, 9.0),
    ("EstresseNutricional", 3.0, 6.0),
    ("RespostaLesao", 18.0, 35.0),
    ("ComunicacaoMicelial", 12.0, 14.0),
    ("Esporulacao", 22.0, 11.0),
    ("Senescencia", 2.0, 4.0),
    ("RuidoInespecifico", 45.0, 5.0),
];

pub fn synthetic_segments(reps: usize, samples: usize) -> Vec<RawSegment> {
    let mut out = Vec::new();
    for rep in 0..reps {
        for (label, freq, amp) in SYNTHETIC_CLASSES {
            let signal: Vec<f64> = (0..samples).map(|i| {
                let t = i as f64 / 1000.0;
                let mut x = (rep as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15) ^ i as u64;
                x ^= x << 13; x ^= x >> 7; x ^= x << 17;
                let noise = ((x % 2000) as f64 / 1000.0 - 1.0) * amp * 0.08;
                amp * (2.0 * std::f64::consts::PI * freq * t + rep as f64 * 0.37).sin()
                    + amp * 0.25 * (2.0 * std::f64::consts::PI * freq * 2.7 * t).sin() + noise
            }).collect();
            out.push(RawSegment {
                start_idx: 0, end_idx: samples, time_start: 0.0, time_end: samples as f64,
                features: SignalFeatures::default(), signal,
                ground_truth: label.into(), image_path: None,
            });
        }
    }
    out
}

pub fn rss_kib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    status.lines().find(|l| l.starts_with("VmRSS:"))
        .and_then(|l| l.split_whitespace().nth(1)).and_then(|v| v.parse().ok())
}

pub fn run_benchmark(reps: usize) -> String {
    let segs = synthetic_segments(reps.max(2), 4000);
    let bytes: usize = segs.iter().map(|s| s.signal.len() * 8).sum();
    let mut out = String::new();
    out.push_str("# Benchmark sintético mycelium\n\n");
    out.push_str("Dado sintético determinístico, 8 classes, sem validade biológica.\n\n");
    out.push_str(&format!("Segmentos: {}. Amostras por segmento: 4000. Sinal em memória: {} bytes. RSS inicial KiB: {:?}.\n\n", segs.len(), bytes, rss_kib()));
    out.push_str("| Modo | Treino ms | Classificação ms | Acurácia no treino | RSS KiB |\n|---|---:|---:|---:|---:|\n");
    let mut pipes = vec![
        Pipeline::classical(1e-3),
        Pipeline::reservoir(100, 0.9, 0.3, 1e-3),
        Pipeline::cnn(100, 0.9, 0.3, 0.005, 5, 8, 16, 3),
        Pipeline::random_forest(50, 6),
        Pipeline::svm(10.0, 0.05),
    ];
    for pipe in &mut pipes {
        let t = Instant::now(); pipe.train(&segs); let train_ms = t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now(); let classified = pipe.classify(&segs); let class_ms = t.elapsed().as_secs_f64() * 1000.0;
        out.push_str(&format!("| {} | {:.2} | {:.2} | {:.3} | {:?} |\n", pipe.summary(), train_ms, class_ms, pipe.accuracy(&classified), rss_kib()));
    }
    out.push_str("\nAcurácia no próprio treino mede encaixe e custo, não generalização.\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sintetico_oito_classes() {
        let segs = synthetic_segments(2, 128);
        assert_eq!(segs.len(), 16);
        let mut labels: Vec<&str> = segs.iter().map(|s| s.ground_truth.as_str()).collect();
        labels.sort(); labels.dedup();
        assert_eq!(labels.len(), 8);
    }
}
