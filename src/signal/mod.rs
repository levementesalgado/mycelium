// ─── Processamento de Sinais: STFT + Wavelet Denoising ──
//
// STFT: janela de Hann + FFT em cada segmento → espectrograma
// Wavelet: DWT (Daubechies 4) + soft threshold + IDWT
//
// "O micélio fala em frequências. A gente só precisa escutar."
//              — alguém que passou tempo demais com osciloscópio
//
// pitch~ kyun~ (som de FFT sendo computada)

use rustfft::{FftPlanner, num_complex::Complex};

// ─── Coeficientes Daubechies 4 ──────────────────────────
// Filtros de decomposição e reconstrução db4
const DB4_LO_D: [f64; 8] = [
    -0.010597401784997278, 0.032883011666982945, 0.030841381835986965,
    -0.18703481171888114, -0.02798376941698385, 0.6308807679295904,
    0.7148465705525415, 0.23037781330885523,
];
const DB4_HI_D: [f64; 8] = [
    -0.23037781330885523, 0.7148465705525415, -0.6308807679295904,
    -0.02798376941698385, 0.18703481171888114, 0.030841381835986965,
    -0.032883011666982945, -0.010597401784997278,
];

// ─── STFT ───────────────────────────────────────────────

pub struct StftConfig {
    pub window_size: usize,
    pub hop_length: usize,
    pub n_fft: usize,
    pub sample_rate_hz: f64,
}

impl Default for StftConfig {
    fn default() -> Self {
        Self { window_size: 256, hop_length: 128, n_fft: 256, sample_rate_hz: 1000.0 }
    }
}

/// Retorna: (frequencias, tempos, espectrograma) onde espectrograma[f][t] = magnitude
pub fn stft(signal: &[f32], config: &StftConfig) -> (Vec<f64>, Vec<f64>, Vec<Vec<f64>>) {
    let n = signal.len();
    if n < config.window_size {
        return (Vec::new(), Vec::new(), Vec::new());
    }

    // Pré-calcula janela de Hann
    let window: Vec<f64> = (0..config.window_size)
        .map(|i| 0.5 * (1.0 - (2.0 * std::f64::consts::PI * i as f64 / (config.window_size as f64 - 1.0)).cos()))
        .collect();

    // Planeja FFT
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(config.n_fft);

    let n_freqs = config.n_fft / 2 + 1;
    let n_frames = 1 + (n - config.window_size) / config.hop_length;

    let mut spectrogram: Vec<Vec<f64>> = vec![vec![0.0; n_frames]; n_freqs];
    let mut times = vec![0.0; n_frames];
    let fs = if config.sample_rate_hz.is_finite() && config.sample_rate_hz > 0.0 { config.sample_rate_hz } else { 1000.0 };
    let freqs: Vec<f64> = (0..n_freqs).map(|i| i as f64 * fs / config.n_fft as f64).collect();

    for frame in 0..n_frames {
        let start = frame * config.hop_length;
        let mut fft_input: Vec<Complex<f64>> = (0..config.n_fft)
            .map(|i| {
                if i < config.window_size {
                    let idx = start + i;
                    if idx < n {
                        Complex::new(signal[idx] as f64 * window[i], 0.0)
                    } else {
                        Complex::new(0.0, 0.0)
                    }
                } else {
                    Complex::new(0.0, 0.0)
                }
            })
            .collect();

        fft.process(&mut fft_input);

        // Magnitude
        for f in 0..n_freqs {
            spectrogram[f][frame] = fft_input[f].norm() / config.n_fft as f64;
        }

        times[frame] = start as f64 / fs;
    }

    (freqs, times, spectrogram)
}

// ─── Wavelet Denoising ─────────────────────────────────

/// DWT de um nível, periodizada. Comprimento ímpar ganha um zero
/// no fim e a reconstrução é truncada pelo chamador.
/// Filtros db4 ortonormais: inversa é a transposta da análise.
pub fn dwt_one_level(signal: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let n = if signal.len().is_multiple_of(2) { signal.len() } else { signal.len() + 1 };
    if n == 0 { return (Vec::new(), Vec::new()); }
    let x = |i: usize| if i < signal.len() { signal[i] } else { 0.0 };
    let half = n / 2;
    let mut approx = vec![0.0; half];
    let mut detail = vec![0.0; half];
    for k in 0..half {
        for j in 0..8 {
            let v = x((2*k + j) % n);
            approx[k] += DB4_LO_D[j] * v;
            detail[k] += DB4_HI_D[j] * v;
        }
    }
    (approx, detail)
}

/// IDWT de um nível, transposta exata da DWT periodizada.
pub fn idwt_one_level(approx: &[f64], detail: &[f64]) -> Vec<f64> {
    let half = approx.len().max(detail.len());
    let n = half * 2;
    let mut result = vec![0.0; n];
    for k in 0..half {
        let a = approx.get(k).copied().unwrap_or(0.0);
        let d = detail.get(k).copied().unwrap_or(0.0);
        for j in 0..8 {
            result[(2*k + j) % n] += DB4_LO_D[j] * a + DB4_HI_D[j] * d;
        }
    }
    result
}

/// Wavelet denoising completo: DWT multinível → soft threshold → IDWT
///
/// - signal: sinal de entrada
/// - threshold: limiar de soft thresholding (None = universal Donoho-Johnstone)
/// - level: número de níveis de decomposição
pub fn wavelet_denoise(signal: &[f32], threshold: Option<f64>, level: usize) -> Vec<f32> {
    let n = signal.len();
    if n < 4 { return signal.to_vec(); }

    let sig: Vec<f64> = signal.iter().map(|&x| x as f64).collect();

    // Decomposição: armazena coeficientes de detalhe por nível
    let mut details: Vec<Vec<f64>> = Vec::with_capacity(level);
    let mut current = sig;

    for _ in 0..level {
        if current.len() < 4 { break; }
        let (approx, detail) = dwt_one_level(&current);
        details.push(detail);
        current = approx;
    }

    // Threshold universal (Donoho-Johnstone)
    let thr = threshold.unwrap_or_else(|| {
        if let Some(finest) = details.first() {
            let n_s = signal.len() as f64;
            let median = {
                let mut sorted: Vec<f64> = finest.iter().map(|v| v.abs()).collect();
                sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
                sorted[sorted.len() / 2]
            };
            let sigma = median / 0.6745; // MAD absoluto do nivel fino
            sigma * (2.0 * n_s.ln()).sqrt()
        } else {
            0.1
        }
    });

    // Soft threshold em todos os coeficientes de detalhe
    for d in &mut details {
        for v in d.iter_mut() {
            if v.abs() <= thr {
                *v = 0.0;
            } else {
                *v = v.signum() * (v.abs() - thr);
            }
        }
    }

    // Reconstrução
    let mut result = current;
    for d in details.into_iter().rev() {
        // Ajusta tamanhos para IDWT (precisa ser par)
        let max_len = result.len().max(d.len());
        let mut a = result;
        let mut det = d;
        if a.len() < max_len { a.push(0.0); }
        if det.len() < max_len { det.push(0.0); }
        if a.len() > max_len { a.truncate(max_len); }
        if det.len() > max_len { det.truncate(max_len); }

        result = idwt_one_level(&a, &det);
    }

    // Trunca ao tamanho original
    result.truncate(n);
    result.iter().map(|&x| x as f32).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn wavelet_db4_reconstroi() {
        let x: Vec<f64> = (0..256).map(|i| (i as f64*0.11).sin()*10.0 + (i%17) as f64*0.1).collect();
        let (a,d) = dwt_one_level(&x);
        let y = idwt_one_level(&a,&d);
        let err = x.iter().zip(&y).map(|(a,b)| (a-b).abs()).fold(0.0,f64::max);
        assert!(err < 1e-9, "erro reconstrucao db4 {err:e}");
        // Multinível sem threshold deve ficar perto do original.
        let xf: Vec<f32> = x.iter().map(|&v| v as f32).collect();
        let den = wavelet_denoise(&xf, Some(0.0), 4);
        let err2 = xf.iter().zip(&den).map(|(a,b)| (a-b).abs()).fold(0.0f32,f32::max);
        assert!(err2 < 1e-3, "erro multinivel {err2:e}");
    }
    #[test] fn spectrogram_snapshot_estatistico() {
        // Snapshot estatístico, não pixel frágil: seno puro concentra
        // energia perto do bin esperado e repete bit a bit.
        let signal: Vec<f32> = (0..1024).map(|i| (2.0*std::f32::consts::PI*16.0*i as f32/256.0).sin()).collect();
        let cfg = StftConfig { window_size: 256, hop_length: 128, n_fft: 256, sample_rate_hz: 256.0 };
        let (freqs, times, spec) = stft(&signal, &cfg);
        assert_eq!(freqs.len(), 129);
        assert_eq!(times.len(), 7);
        let band: Vec<f64> = spec.iter().map(|row| row.iter().map(|v| v*v).sum()).collect();
        let peak = band.iter().enumerate().max_by(|a,b| a.1.partial_cmp(b.1).unwrap()).map(|(i,_)| i).unwrap();
        assert!((14..=18).contains(&peak), "pico bin {peak}");
        let (_,_,spec2) = stft(&signal, &cfg);
        assert_eq!(spec, spec2);
        let total: f64 = band.iter().sum();
        assert!(total > 0.0 && total.is_finite());
    }
}
