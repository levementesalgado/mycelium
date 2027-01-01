// Protocolo do monitor de estudo, rodadas de 2027-01-01 das 03:16 as 11:16.
// Transforma estudo em sistema: evento lento, propagacao com nulo, fase 0 de
// eletrodo, desenho das 12 placas, estimulo com sham, analise cega e
// proveniencia auditavel. Nada aqui prova comunicacao, linguagem ou causa.
// Amplitude sozinha e geometria mais acoplamento, nao fisiologia.
use serde::Serialize;

use crate::longseries::{mad_sigma, median};

// ---------------------------------------------------------------- detector

#[derive(Debug, Clone, Serialize)]
pub struct DetectorConfig {
    /// Janela passada da baseline causal, em segundos. Maior que o evento.
    pub baseline_window_s: f64,
    /// Limiar alto em multiplos de MAD sigma, abre evento.
    pub k_high: f64,
    /// Limiar baixo em multiplos de MAD sigma, fecha evento. Histerese.
    pub k_low: f64,
    pub min_duration_s: f64,
    pub max_duration_s: f64,
    /// Eventos separados por menos que isso fundem num episodio so.
    pub refractory_s: f64,
    /// Piso de sigma em microvolts. Serie limpa demais nao vira limiar zero.
    pub min_sigma_uv: f64,
    /// Saturacao do estagio em microvolts. Zero desliga a checagem.
    pub saturation_uv: f64,
}

impl Default for DetectorConfig {
    fn default() -> Self {
        // Escala da literatura de Pleurotus: largura mediana perto de 420 s,
        // trem mediano perto de 84 min, spike mediano perto de 0,5 mV.
        Self {
            baseline_window_s: 3600.0,
            k_high: 5.0,
            k_low: 2.0,
            min_duration_s: 30.0,
            max_duration_s: 3600.0,
            refractory_s: 300.0,
            min_sigma_uv: 1.0,
            saturation_uv: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SlowEvent {
    pub channel: usize,
    pub start_s: f64,
    pub peak_s: f64,
    pub end_s: f64,
    /// Amplitude sobre a baseline causal, com sinal. Polaridade declarada.
    pub amplitude_uv: f64,
    pub width_s: f64,
    pub area_uv_s: f64,
    /// ok, saturacao, lacuna ou longo_demais. Artefato e classe, nao silencio.
    pub quality: String,
}

fn median_dt(times: &[f64]) -> f64 {
    let dts: Vec<f64> = times
        .windows(2)
        .map(|w| w[1] - w[0])
        .filter(|v| *v > 0.0)
        .collect();
    if dts.is_empty() {
        1.0
    } else {
        median(dts).max(1e-9)
    }
}

/// Tempo valido sem lacuna. Denominador honesto da taxa de eventos.
pub fn valid_time_s(times: &[f64], max_gap_factor: f64) -> f64 {
    if times.len() < 2 {
        return 0.0;
    }
    let dt = median_dt(times);
    times
        .windows(2)
        .map(|w| w[1] - w[0])
        .filter(|d| *d > 0.0 && *d <= max_gap_factor.max(1.0) * dt)
        .sum()
}

/// Detector de evento lento por canal sobre o bruto, sem filtro destrutivo.
/// Baseline por mediana causal em blocos, escala robusta por MAD do passado,
/// histerese entre limiar alto e baixo, duracao minima e maxima declaradas.
/// Limiar nunca em microvolts absolutos: amplitude depende da geometria.
pub fn detect_slow_events(
    times: &[f64],
    channels: &[Vec<f64>],
    cfg: &DetectorConfig,
) -> Vec<SlowEvent> {
    let mut out = Vec::new();
    if times.len() < 20 {
        return out;
    }
    let dt = median_dt(times);
    let window = ((cfg.baseline_window_s / dt).round() as usize).clamp(20, times.len());
    let block = (window / 10).max(1);
    for (ch, x) in channels.iter().enumerate() {
        let n = x.len().min(times.len());
        // Baseline e sigma causais, recalculados por bloco a partir do passado.
        let mut baseline = vec![0.0; n];
        let mut sigma = vec![cfg.min_sigma_uv; n];
        let mut i = 0;
        while i < n {
            let past_start = i.saturating_sub(window);
            let past = if i >= 20 {
                &x[past_start..i]
            } else {
                // Aquecimento declarado: usa o primeiro bloco inteiro.
                &x[..window.min(n)]
            };
            let base = median(past.to_vec());
            let sig = mad_sigma(past).max(cfg.min_sigma_uv);
            let end = (i + block).min(n);
            for j in i..end {
                baseline[j] = base;
                sigma[j] = sig;
            }
            i = end;
        }
        let resid: Vec<f64> = (0..n).map(|j| x[j] - baseline[j]).collect();
        let mut start: Option<usize> = None;
        let mut sign = 1.0f64;
        let mut quality = "ok".to_string();
        let close = |out: &mut Vec<SlowEvent>,
                     a: usize,
                     b: usize,
                     sign: f64,
                     quality: &str,
                     resid: &[f64]| {
            let width = times[b] - times[a];
            if width < cfg.min_duration_s {
                return;
            }
            let mut peak_idx = a;
            for j in a..=b {
                if resid[j] * sign > resid[peak_idx] * sign {
                    peak_idx = j;
                }
            }
            let mut area = 0.0;
            for j in a..b {
                area += resid[j] * sign * (times[j + 1] - times[j]).max(0.0);
            }
            let q = if width > cfg.max_duration_s && quality == "ok" {
                "longo_demais".to_string()
            } else {
                quality.to_string()
            };
            out.push(SlowEvent {
                channel: ch,
                start_s: times[a],
                peak_s: times[peak_idx],
                end_s: times[b],
                amplitude_uv: resid[peak_idx],
                width_s: width,
                area_uv_s: area,
                quality: q,
            });
        };
        for j in 0..n {
            let gap = j > 0 && times[j] - times[j - 1] > 5.0 * dt;
            let saturated =
                cfg.saturation_uv > 0.0 && x[j].abs() >= cfg.saturation_uv;
            match start {
                None => {
                    if resid[j].abs() > cfg.k_high.max(1.0) * sigma[j] && !gap {
                        start = Some(j);
                        sign = resid[j].signum();
                        quality = if saturated {
                            "saturacao".into()
                        } else {
                            "ok".into()
                        };
                    }
                }
                Some(a) => {
                    if saturated {
                        quality = "saturacao".into();
                    }
                    if gap {
                        close(&mut out, a, j - 1, sign, "lacuna", &resid);
                        start = None;
                    } else if resid[j] * sign < cfg.k_low.max(0.5) * sigma[j] {
                        close(&mut out, a, j - 1, sign, &quality.clone(), &resid);
                        start = None;
                    }
                }
            }
        }
        if let Some(a) = start {
            close(&mut out, a, n - 1, sign, &quality.clone(), &resid);
        }
    }
    // Fusao por periodo refratario, mesmo canal e mesma qualidade ok.
    out.sort_by(|a, b| {
        a.channel
            .cmp(&b.channel)
            .then(a.start_s.partial_cmp(&b.start_s).unwrap())
    });
    let mut merged: Vec<SlowEvent> = Vec::new();
    for ev in out {
        if let Some(last) = merged.last_mut() {
            let last: &mut SlowEvent = last;
            if last.channel == ev.channel
                && last.quality == "ok"
                && ev.quality == "ok"
                && ev.start_s - last.end_s <= cfg.refractory_s
                && ev.amplitude_uv.signum() == last.amplitude_uv.signum()
            {
                if ev.amplitude_uv.abs() > last.amplitude_uv.abs() {
                    last.amplitude_uv = ev.amplitude_uv;
                    last.peak_s = ev.peak_s;
                }
                last.end_s = ev.end_s;
                last.width_s = last.end_s - last.start_s;
                last.area_uv_s += ev.area_uv_s;
                continue;
            }
        }
        merged.push(ev);
    }
    merged
}

/// Taxa de eventos por hora valida. Segmento nao multiplica placa.
pub fn event_rate_per_hour(events: &[SlowEvent], channel: usize, valid_s: f64) -> f64 {
    if valid_s <= 0.0 {
        return 0.0;
    }
    let count = events
        .iter()
        .filter(|e| e.channel == channel && e.quality == "ok")
        .count();
    count as f64 / (valid_s / 3600.0)
}

// ------------------------------------------------------------- propagacao

#[derive(Debug, Clone, Serialize)]
pub struct PropagationReport {
    pub channel_a: usize,
    pub channel_b: usize,
    pub events_a: usize,
    pub events_b: usize,
    pub paired: usize,
    pub paired_fraction: f64,
    pub median_lag_s: Option<f64>,
    pub velocity_cm_min: Option<f64>,
    /// Nulo por deslocamento circular dos tempos do canal b.
    pub null_paired_fraction_mean: f64,
    pub null_p: f64,
    pub verdict: String,
}

fn pair_lags(a: &[f64], b: &[f64], max_lag_s: f64) -> Vec<f64> {
    let mut used = vec![false; b.len()];
    let mut lags = Vec::new();
    for ta in a {
        let mut best: Option<(usize, f64)> = None;
        for (j, tb) in b.iter().enumerate() {
            if used[j] {
                continue;
            }
            let lag = tb - ta;
            if (0.0..=max_lag_s).contains(&lag)
                && best.map(|(_, l)| lag < l).unwrap_or(true)
            {
                best = Some((j, lag));
            }
        }
        if let Some((j, lag)) = best {
            used[j] = true;
            lags.push(lag);
        }
    }
    lags
}

/// Atraso entre canais com nulo obrigatorio. Atraso sozinho nao prova sinal
/// viajando: frente de colonizacao e umidade comum tambem atrasam em ordem.
/// Se o nulo mantem o pareamento, e artefato comum, nao propagacao.
#[allow(clippy::too_many_arguments)]
pub fn propagation(
    events: &[SlowEvent],
    channel_a: usize,
    channel_b: usize,
    max_lag_s: f64,
    distance_cm: f64,
    duration_s: f64,
    null_rounds: usize,
    seed: u64,
) -> PropagationReport {
    let peaks = |ch: usize| -> Vec<f64> {
        events
            .iter()
            .filter(|e| e.channel == ch && e.quality == "ok")
            .map(|e| e.peak_s)
            .collect()
    };
    let a = peaks(channel_a);
    let b = peaks(channel_b);
    let lags = pair_lags(&a, &b, max_lag_s);
    let paired_fraction = if a.is_empty() {
        0.0
    } else {
        lags.len() as f64 / a.len() as f64
    };
    let median_lag = if lags.is_empty() {
        None
    } else {
        Some(median(lags.clone()))
    };
    let velocity = match median_lag {
        Some(l) if l > 0.0 && distance_cm > 0.0 => Some(distance_cm / (l / 60.0)),
        _ => None,
    };
    // Nulo: deslocamento circular preserva intervalos entre eventos.
    let rounds = null_rounds.clamp(19, 999);
    let mut state = seed.max(1);
    let mut next = move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 33) as f64 / (1u64 << 31) as f64
    };
    let mut null_fracs = Vec::new();
    if duration_s > 0.0 && !a.is_empty() {
        for _ in 0..rounds {
            let shift = duration_s * (0.1 + 0.8 * next());
            let shifted: Vec<f64> = b
                .iter()
                .map(|t| (t + shift) % duration_s)
                .collect();
            let null_lags = pair_lags(&a, &shifted, max_lag_s);
            null_fracs.push(null_lags.len() as f64 / a.len() as f64);
        }
    }
    let null_mean = if null_fracs.is_empty() {
        0.0
    } else {
        null_fracs.iter().sum::<f64>() / null_fracs.len() as f64
    };
    let null_p = if null_fracs.is_empty() {
        1.0
    } else {
        let ge = null_fracs
            .iter()
            .filter(|f| **f >= paired_fraction)
            .count();
        (1.0 + ge as f64) / (1.0 + null_fracs.len() as f64)
    };
    let verdict = if a.len() < 5 || b.len() < 5 {
        "eventos insuficientes para propagacao, descritivo apenas".to_string()
    } else if null_p < 0.05 && paired_fraction > null_mean {
        "pareamento acima do nulo circular, compativel com atraso ordenado".to_string()
    } else {
        "nulo circular mantem o pareamento, nao afirmar propagacao".to_string()
    };
    PropagationReport {
        channel_a,
        channel_b,
        events_a: a.len(),
        events_b: b.len(),
        paired: lags.len(),
        paired_fraction,
        median_lag_s: median_lag,
        velocity_cm_min: velocity,
        null_paired_fraction_mean: null_mean,
        null_p,
        verdict,
    }
}

// ----------------------------------------------------------------- fase 0

#[derive(Debug, Clone, Serialize)]
pub struct ElectrodePair {
    pub material: String,
    pub pair_distance_cm: f64,
    pub depth_mm: f64,
    pub impedance_a_ohm: f64,
    pub impedance_b_ohm: f64,
    pub offset_uv: f64,
    pub drift_uv_per_day: f64,
    pub hours_observed: f64,
}

/// Fase 0 reprova ou aprova cada par antes de qualquer fungo, por tres
/// numeros: offset diferencial, impedancia de cada eletrodo e deriva em
/// meio esteril. Sem isso, ganho, bits e ML decoram artefato eletroquimico.
pub fn fase0_problems(pair: &ElectrodePair) -> Vec<String> {
    let mut problems = Vec::new();
    if pair.material.trim().is_empty() {
        problems.push("material nao declarado".into());
    }
    if pair.pair_distance_cm <= 0.0 {
        problems.push("distancia do par nao declarada, amplitude incomparavel".into());
    }
    if pair.depth_mm <= 0.0 {
        problems.push("profundidade nao declarada".into());
    }
    for (nome, z) in [
        ("a", pair.impedance_a_ohm),
        ("b", pair.impedance_b_ohm),
    ] {
        if z <= 0.0 {
            problems.push(format!("impedancia do eletrodo {nome} nao medida"));
        } else if z > 1_000_000.0 {
            problems.push(format!(
                "impedancia do eletrodo {nome} acima de 1 Mohm, bias vira sinal"
            ));
        } else if z > 100_000.0 {
            problems.push(format!(
                "impedancia do eletrodo {nome} acima de 100 kohm, registrar e casar o par"
            ));
        }
    }
    if pair.offset_uv.abs() > 100_000.0 {
        problems.push("offset diferencial acima de 100 mV, ganho alto satura".into());
    }
    if pair.drift_uv_per_day.abs() > 500.0 {
        problems.push("deriva acima de 500 uV por dia em esteril, tamanho do spike".into());
    }
    if pair.hours_observed < 72.0 {
        problems.push("fase 0 menor que 72 h, deriva de semana nao medida".into());
    }
    problems
}

#[derive(Debug, Clone, Serialize)]
pub struct FrontEnd {
    pub ads1115_lsb_uv_pga16: f64,
    pub divider_error_percent: f64,
    pub bias_artifact_uv: f64,
    pub max_offset_mv_before_clip: f64,
}

/// Orcamento de frente analogica. Eletronica nao e o gargalo, acoplamento e.
/// ADS1115 em PGA 16 resolve spike de 0,5 mV, mas impedancia de entrada perto
/// de 710 kohm divide com fonte alta. AD620 vale como buffer, nao como ganho.
pub fn front_end(source_ohm: f64, bias_na: f64, gain: f64, full_scale_mv: f64) -> FrontEnd {
    let input_ohm = 710_000.0;
    FrontEnd {
        ads1115_lsb_uv_pga16: 7.8125,
        divider_error_percent: 100.0 * source_ohm.max(0.0) / (input_ohm + source_ohm.max(0.0)),
        bias_artifact_uv: bias_na.abs() * (source_ohm.max(0.0) / 1000.0),
        max_offset_mv_before_clip: full_scale_mv.abs() / gain.abs().max(1.0),
    }
}

// ------------------------------------------------------------ desenho 12

fn combination(n: usize, k: usize) -> f64 {
    if k > n {
        return 0.0;
    }
    let k = k.min(n - k);
    let mut result = 1.0;
    for i in 0..k {
        result = result * (n - i) as f64 / (i + 1) as f64;
    }
    result
}

/// Menor p bilateral possivel por permutacao exata entre dois grupos.
pub fn permutation_min_p(n1: usize, n2: usize) -> f64 {
    let total = combination(n1 + n2, n1);
    if total <= 0.0 {
        1.0
    } else {
        (2.0 / total).min(1.0)
    }
}

fn normal_cdf(z: f64) -> f64 {
    // Aproximacao de Abramowitz e Stegun, erro abaixo de 1e-4.
    let t = 1.0 / (1.0 + 0.2316419 * z.abs());
    let poly = t
        * (0.319381530
            + t * (-0.356563782
                + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429))));
    let upper = (-z * z / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt() * poly;
    if z >= 0.0 {
        1.0 - upper
    } else {
        upper
    }
}

/// Poder aproximado de dois grupos, alfa bilateral de 5 por cento.
/// Com n igual a 4, so efeito perto de d igual a 2 chega perto de 80 por cento.
pub fn power_two_sample(d: f64, n_per_group: usize) -> f64 {
    if n_per_group == 0 {
        return 0.0;
    }
    normal_cdf(d.abs() * ((n_per_group as f64) / 2.0).sqrt() - 1.959964)
}

/// Eventos esperados por placa, condicional a taxa declarada. Taxa de
/// Pleurotus nao e taxa de shiitake, a conta dimensiona, nao promete.
pub fn expected_events(rate_per_min: f64, days: f64, transient_hours: f64) -> f64 {
    let useful_min = (days * 24.0 - transient_hours).max(0.0) * 60.0;
    rate_per_min.max(0.0) * useful_min
}

/// Chance de perder pelo menos uma placa do grupo por contaminacao.
pub fn contamination_loss_prob(n: usize, p_per_plate: f64) -> f64 {
    1.0 - (1.0 - p_per_plate.clamp(0.0, 1.0)).powi(n as i32)
}

#[derive(Debug, Clone, Serialize)]
pub struct AllocationOption {
    pub name: String,
    pub viva: usize,
    pub esteril: usize,
    pub morta: usize,
    pub min_p_viva_esteril: f64,
    pub min_p_viva_morta: f64,
    pub purpose: String,
}

/// Doze placas sao piloto de variancia, nao confirmacao. Quatro condicoes em
/// doze placas nao alcancam significancia por permutacao nem em principio.
pub fn allocation_options() -> Vec<AllocationOption> {
    vec![
        AllocationOption {
            name: "4-4-4".into(),
            viva: 4,
            esteril: 4,
            morta: 4,
            min_p_viva_esteril: permutation_min_p(4, 4),
            min_p_viva_morta: permutation_min_p(4, 4),
            purpose: "primeira afirmacao de existencia contra abiotico".into(),
        },
        AllocationOption {
            name: "6-3-3".into(),
            viva: 6,
            esteril: 3,
            morta: 3,
            min_p_viva_esteril: permutation_min_p(6, 3),
            min_p_viva_morta: permutation_min_p(6, 3),
            purpose: "estimar variancia viva, contraste sem margem de perda".into(),
        },
    ]
}

// ------------------------------------------------------- estimulo e cego

/// Estimando pre registrado do estimulo: interacao, nao resposta solta.
/// Resposta so na viva sem sham e deriva. Igual no esteril e artefato.
pub fn interaction_estimand(
    viva_stim: f64,
    viva_sham: f64,
    controle_stim: f64,
    controle_sham: f64,
) -> f64 {
    (viva_stim - viva_sham) - (controle_stim - controle_sham)
}

#[derive(Debug, Clone, Serialize)]
pub struct ShamDesign {
    pub same_led_current_driver: bool,
    pub opaque_shutter: bool,
    pub all_vessels_same_schedule: bool,
    pub dose_measured_at_plate: bool,
    pub same_clock_as_acquisition: bool,
    pub detector_frozen_before: bool,
}

pub fn sham_problems(design: &ShamDesign) -> Vec<String> {
    let mut problems = Vec::new();
    if !design.same_led_current_driver {
        problems.push("sham sem mesma corrente e driver nao controla EMI nem calor".into());
    }
    if !design.opaque_shutter {
        problems.push("sham sem obturador opaco e so circuito desligado".into());
    }
    if !design.all_vessels_same_schedule {
        problems.push("esteril e morta precisam da mesma agenda de estimulo".into());
    }
    if !design.dose_measured_at_plate {
        problems.push("dose nao medida na posicao da placa, replicacao impossivel".into());
    }
    if !design.same_clock_as_acquisition {
        problems.push("relogio do estimulo diferente do aquisitor, latencia e ficcao".into());
    }
    if !design.detector_frozen_before {
        problems.push("detector nao congelado antes do estimulo, selecao vazada".into());
    }
    problems
}

// ------------------------------------------------------------ proveniencia

/// SHA-256 puro, sem dependencia nova. Manifesto externo manda, formato nao
/// dispensa hash do bruto como foi gravado.
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1,
        0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
        0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
        0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147,
        0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
        0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
        0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c,
        0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        for (hi, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *hi = hi.wrapping_add(v);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

/// Linha de manifesto append only: hash, nome opaco, bytes e linhas.
pub fn manifest_line(name: &str, data: &[u8], rows: usize) -> String {
    format!("{}  {}  {}  {}", sha256_hex(data), name, data.len(), rows)
}

/// Compromisso cego: hash da chave de condicao publicado antes da coleta.
/// Quem analisa nao sabe condicao, quem cuida sabe. Chave abre uma vez so.
pub fn blind_commitment(key_text: &str) -> String {
    sha256_hex(key_text.as_bytes())
}

pub fn verify_blind_commitment(key_text: &str, commitment: &str) -> bool {
    blind_commitment(key_text) == commitment
}

/// Deriva de relogio em segundos. Mesmo aquisitor cancela no atraso entre
/// canais, relogios diferentes contaminam latencia estimulo resposta.
pub fn clock_drift_s(ppm: f64, days: f64) -> f64 {
    ppm.abs() * 1e-6 * days.max(0.0) * 86_400.0
}

#[derive(Debug, Clone, Serialize)]
pub struct SessionMeta {
    pub opaque_id: String,
    pub sealing_declared: bool,
    pub mass_start_g: f64,
    pub mass_end_g: f64,
    pub daily_photo: bool,
    pub transient_discard_hours: f64,
    pub sterile_control: bool,
    pub dead_control: bool,
    pub pleurotus_positive_control: bool,
    pub same_clock_stimulus: bool,
    pub calibration_recorded: bool,
}

/// Avisos de sessao das rodadas de vedacao, especie e proveniencia.
/// Nome de arquivo com condicao quebra o cegamento toda vez que lista a pasta.
pub fn session_warnings(meta: &SessionMeta) -> Vec<String> {
    let mut warnings = Vec::new();
    let id = meta.opaque_id.to_lowercase();
    if ["viva", "esteril", "morta", "controle"].iter().any(|w| id.contains(w)) {
        warnings.push("identificador carrega condicao experimental, quebra cegamento".into());
    }
    if !meta.sealing_declared {
        warnings.push("vedacao nao declarada, deriva de evaporacao sem dono".into());
    }
    if meta.mass_start_g <= 0.0 || meta.mass_end_g <= 0.0 {
        warnings.push("massa inicial e final nao registradas, evaporacao invisivel".into());
    } else if meta.mass_start_g > 0.0 {
        let loss = (meta.mass_start_g - meta.mass_end_g) / meta.mass_start_g;
        if loss > 0.10 {
            warnings.push("perda de massa acima de 10 por cento, criterio de exclusao".into());
        }
    }
    if !meta.daily_photo {
        warnings.push("sem foto diaria, contaminacao e frente de crescimento sem registro".into());
    }
    if meta.transient_discard_hours < 12.0 {
        warnings.push("transiente de insercao menor que 12 h descartado, primeira noite e artefato".into());
    }
    if !meta.sterile_control || !meta.dead_control {
        warnings.push("sem controle esteril e morto, existencia nao se afirma".into());
    }
    if !meta.pleurotus_positive_control {
        warnings.push("sem controle positivo Pleurotus, negativo em shiitake e ininterpretavel".into());
    }
    if !meta.same_clock_stimulus {
        warnings.push("estimulo e aquisicao em relogios diferentes, declarar sincronizacao".into());
    }
    if !meta.calibration_recorded {
        warnings.push("calibracao nao registrada, ganho e offset viram memoria".into());
    }
    warnings
}

// ------------------------------------------------------------------- demo

/// Demo sintetico rotulado: dois canais com atraso plantado de 180 s, deriva
/// lenta e canal esteril quieto. Nao e biologia, e teste da cadeia inteira.
pub fn demo_report() -> serde_json::Value {
    let n = 14_400usize;
    let times: Vec<f64> = (0..n).map(|i| i as f64).collect();
    let mut state = 42u64;
    let mut noise = move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 40) as f64 / (1u64 << 24) as f64 - 0.5) * 8.0
    };
    let centers = [2400.0, 4800.0, 7200.0, 9600.0, 12000.0];
    let bump = |t: f64, center: f64| 500.0 * (-((t - center) / 180.0).powi(2)).exp();
    let mut ch_a = Vec::with_capacity(n);
    let mut ch_b = Vec::with_capacity(n);
    let mut ch_sterile = Vec::with_capacity(n);
    for t in &times {
        let drift = 30.0 * (t / 3600.0).sin();
        ch_a.push(drift + centers.iter().map(|c| bump(*t, *c)).sum::<f64>() + noise());
        ch_b.push(
            drift + centers.iter().map(|c| bump(*t, c + 180.0)).sum::<f64>() + noise(),
        );
        ch_sterile.push(drift * 0.5 + noise());
    }
    let cfg = DetectorConfig::default();
    let events = detect_slow_events(&times, &[ch_a, ch_b, ch_sterile], &cfg);
    let valid = valid_time_s(&times, 5.0);
    let prop = propagation(&events, 0, 1, 900.0, 2.0, n as f64, 199, 7);
    let pair = ElectrodePair {
        material: "inox revestido".into(),
        pair_distance_cm: 1.0,
        depth_mm: 5.0,
        impedance_a_ohm: 50_000.0,
        impedance_b_ohm: 60_000.0,
        offset_uv: 5_000.0,
        drift_uv_per_day: 100.0,
        hours_observed: 96.0,
    };
    serde_json::json!({
        "rotulo": "sintetico, nao e biologia",
        "detector": cfg,
        "tempo_valido_s": valid,
        "eventos": events,
        "taxa_eventos_hora_canal0": event_rate_per_hour(&events, 0, valid),
        "taxa_eventos_hora_esteril": event_rate_per_hour(&events, 2, valid),
        "propagacao": prop,
        "fase0_problemas_exemplo": fase0_problems(&pair),
        "frente_analogica_100kohm": front_end(100_000.0, 0.5, 10.0, 1024.0),
        "alocacoes_12_placas": allocation_options(),
        "poder_n4_d1": power_two_sample(1.0, 4),
        "poder_n4_d2": power_two_sample(2.0, 4),
        "eventos_esperados_pleurotus_14d": expected_events(1.0 / 70.0, 14.0, 24.0),
        "perda_contaminacao_grupo4_p10": contamination_loss_prob(4, 0.10),
        "interacao_exemplo": interaction_estimand(10.0, 2.0, 3.0, 2.0),
        "sham_problemas_exemplo_incompleto": sham_problems(&ShamDesign {
            same_led_current_driver: true, opaque_shutter: false,
            all_vessels_same_schedule: true, dose_measured_at_plate: false,
            same_clock_as_acquisition: true, detector_frozen_before: true,
        }),
        "sessao_avisos_exemplo": session_warnings(&SessionMeta {
            opaque_id: "sessao_01_vaso_07".into(), sealing_declared: true,
            mass_start_g: 120.0, mass_end_g: 118.0, daily_photo: true,
            transient_discard_hours: 24.0, sterile_control: true,
            dead_control: true, pleurotus_positive_control: false,
            same_clock_stimulus: true, calibration_recorded: true,
        }),
        "deriva_relogio_20ppm_15d_s": clock_drift_s(20.0, 15.0),
        "manifesto_demo": manifest_line("sessao_opaca_bloco01.csv", b"tempo_s,canal0\n0,1\n", 1),
        "compromisso_cego_demo": blind_commitment("chave_de_condicao_guardada_fora_do_csv"),
        "compromisso_cego_confere": verify_blind_commitment(
            "chave_de_condicao_guardada_fora_do_csv",
            &blind_commitment("chave_de_condicao_guardada_fora_do_csv")),
        "aviso": "atraso ordenado compativel nao prova comunicacao, linguagem ou causa"
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_vetor_conhecido_e_cego() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let commitment = blind_commitment("placa_07=viva");
        assert!(verify_blind_commitment("placa_07=viva", &commitment));
        assert!(!verify_blind_commitment("placa_07=morta", &commitment));
    }

    #[test]
    fn detector_e_propagacao_recuperam_atraso_plantado() {
        let report = demo_report();
        let prop = &report["propagacao"];
        assert_eq!(prop["paired"], 5, "{report}");
        let lag = prop["median_lag_s"].as_f64().unwrap();
        assert!((lag - 180.0).abs() < 30.0, "lag {lag}");
        assert!(prop["null_p"].as_f64().unwrap() < 0.05, "{prop}");
        assert_eq!(report["taxa_eventos_hora_esteril"], 0.0);
    }

    #[test]
    fn desenho_12_placas_numeros_do_estudo() {
        assert!((permutation_min_p(3, 3) - 0.10).abs() < 1e-9);
        assert!((permutation_min_p(4, 4) - 0.0286).abs() < 1e-3);
        assert!((power_two_sample(1.0, 4) - 0.29).abs() < 0.02);
        assert!((power_two_sample(2.0, 4) - 0.81).abs() < 0.02);
        assert!((expected_events(1.0 / 70.0, 14.0, 24.0) - 267.4).abs() < 1.0);
        assert!((contamination_loss_prob(4, 0.10) - 0.3439).abs() < 1e-3);
    }

    #[test]
    fn fase0_frente_e_sessao_reprovam_artefato() {
        let bad = ElectrodePair {
            material: String::new(),
            pair_distance_cm: 0.0,
            depth_mm: 0.0,
            impedance_a_ohm: 2_000_000.0,
            impedance_b_ohm: 0.0,
            offset_uv: 200_000.0,
            drift_uv_per_day: 900.0,
            hours_observed: 10.0,
        };
        assert!(fase0_problems(&bad).len() >= 7);
        let front = front_end(100_000.0, 0.5, 100.0, 1024.0);
        assert!((front.bias_artifact_uv - 50.0).abs() < 1e-9);
        assert!((front.divider_error_percent - 12.3).abs() < 0.2);
        assert!((front.max_offset_mv_before_clip - 10.24).abs() < 1e-9);
        let meta = SessionMeta {
            opaque_id: "placa_viva_01".into(),
            sealing_declared: false,
            mass_start_g: 0.0,
            mass_end_g: 0.0,
            daily_photo: false,
            transient_discard_hours: 0.0,
            sterile_control: false,
            dead_control: false,
            pleurotus_positive_control: false,
            same_clock_stimulus: false,
            calibration_recorded: false,
        };
        assert!(session_warnings(&meta).len() >= 8);
        assert!((interaction_estimand(10.0, 2.0, 3.0, 2.0) - 7.0).abs() < 1e-9);
        assert!((clock_drift_s(2.0, 15.0) - 2.592).abs() < 1e-9);
    }
}
