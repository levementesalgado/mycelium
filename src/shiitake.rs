// Shiitake em laboratorio de ambiente controlado: contrato por colonia,
// features causais em segundos. In vitro aqui e ambiente controlado de
// laboratorio. Fluxo: Petri com fungo puro calibra mecanismo, substrato
// controlado transfere para condicao real de cultivo em laboratorio, in situ
// valida depois no local real. Mesma linhagem, eletrodo, aquisicao e metricas
// ligam as fases. In situ e substrato no local real, campo ou tronco.
// ML leve com validacao agrupada e especificacao honesta de DL.
// Unidade estatistica e colonia independente. Janela nao e replica.
// Nenhum resultado aqui prova comunicacao, linguagem ou assinatura viva
// de Lentinula edodes. Sinal vivo de shiitake e hipotese a medir.
use crate::learn::RidgeClassifier;
use crate::longseries::{balanced_accuracy, mad_sigma, median};
use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct EvalConfig {
    pub window_s: f64,
    pub alpha: f64,
    pub esn_units: usize,
    pub esn_seeds: usize,
}
impl Default for EvalConfig {
    fn default() -> Self { Self { window_s: 3600.0, alpha: 0.10, esn_units: 32, esn_seeds: 4 } }
}

#[derive(Debug, Clone)]
struct Row {
    tempo_s: f64, colonia: String, unidade: String, lote_inoculo: String,
    lote_substrato: String, semana: String, tratamento: String, canal: String,
    regime: String, linhagem: String, sinal_uv: f64, temperatura_c: Option<f64>, umidade: Option<f64>,
    co2_ppm: Option<f64>, luz: Option<f64>, impedancia_ohm: Option<f64>,
    raio_mm: Option<f64>,
}

#[derive(Debug, Clone)]
struct WindowSample {
    colonia: String, unidade: String, lote_inoculo: String, lote_substrato: String,
    semana: String, tratamento: String, regime: String, linhagem: String,
    start_s: f64, features: Vec<f64>,
}

fn feature_layout() -> (Vec<&'static str>, Vec<&'static str>) {
    let slow = ["mediana_uv","mad_uv","media_uv","inclinacao_uv_h","curvatura_uv_h2",
        "q10_uv","q90_uv","iqr_uv","area_media_abs_uv","min_uv","max_uv",
        "eventos_por_h","duracao_evento_s","area_evento_uv_s","dispersao_canais_uv",
        "leadlag_corr_abs","leadlag_atraso_s"];
    let fast = ["diff_rms_uv","diff_max_uv","cruzamentos_zero_hz",
        "banda_0p001_0p3hz_log","banda_0p3_10hz_log","banda_10_100hz_log"];
    let amb = ["temperatura_c","umidade_relativa","co2_ppm","luz_umol_m2_s","ambiente_presente"];
    let imp = ["log10_impedancia_ohm","inclinacao_log_imp_h","impedancia_presente"];
    let img = ["raio_colonia_mm","velocidade_frente_mm_h","imagem_presente"];
    let mut names = Vec::new(); let mut groups = Vec::new();
    for (g, list) in [("eletrico_lento", &slow[..]), ("eletrico_rapido", &fast[..]),
        ("ambiente", &amb[..]), ("impedancia", &imp[..]), ("imagem", &img[..])] {
        for n in list { names.push(*n); groups.push(g); }
    }
    names.push("tempo_inicio_h"); groups.push("tempo");
    (names, groups)
}

fn parse_opt(v: Option<&str>) -> anyhow::Result<Option<f64>> {
    match v {
        None => Ok(None),
        Some(s) if s.trim().is_empty() => Ok(None),
        Some(s) => {
            let x: f64 = s.trim().parse().map_err(|_| anyhow::anyhow!("valor numerico invalido: {s}"))?;
            anyhow::ensure!(x.is_finite(), "valor nao finito: {s}");
            Ok(Some(x))
        }
    }
}

fn load_rows(path: &Path) -> anyhow::Result<Vec<Row>> {
    let mut rdr = csv::ReaderBuilder::new().has_headers(true).flexible(true).from_path(path)?;
    let headers: Vec<String> = rdr.headers()?.iter().map(|h| h.trim().to_string()).collect();
    let idx = |name: &str| headers.iter().position(|h| h == name);
    let required = ["tempo_s","colonia_id","lote_inoculo","lote_substrato",
        "semana","tratamento","canal","sinal_uv"];
    for r in required {
        anyhow::ensure!(idx(r).is_some(), "contrato shiitake: coluna obrigatoria ausente: {r}");
    }
    fn get<'a>(headers: &[String], rec: &'a csv::StringRecord, name: &str) -> Option<&'a str> {
        headers.iter().position(|h| h == name).and_then(|i| rec.get(i))
    }
    let req_text = |rec: &csv::StringRecord, name: &str| -> anyhow::Result<String> {
        let v = get(&headers, rec, name).unwrap_or("").trim().to_string();
        anyhow::ensure!(!v.is_empty(), "contrato shiitake: {name} vazio");
        Ok(v)
    };
    let mut rows = Vec::new();
    let mut last_time: BTreeMap<(String, String), f64> = BTreeMap::new();
    let mut colony_label: BTreeMap<String, String> = BTreeMap::new();
    for rec in rdr.records() {
        let rec = rec?;
        let tempo_s = parse_opt(get(&headers, &rec, "tempo_s"))?
            .ok_or_else(|| anyhow::anyhow!("tempo_s ausente"))?;
        let sinal_uv = parse_opt(get(&headers, &rec, "sinal_uv"))?
            .ok_or_else(|| anyhow::anyhow!("sinal_uv ausente"))?;
        let colonia = req_text(&rec, "colonia_id")?;
        let canal = req_text(&rec, "canal")?;
        let tratamento = req_text(&rec, "tratamento")?;
        if let Some(prev) = last_time.insert((colonia.clone(), canal.clone()), tempo_s) {
            anyhow::ensure!(tempo_s > prev,
                "tempo nao monotonico em colonia {colonia} canal {canal}");
        }
        if let Some(prev) = colony_label.insert(colonia.clone(), tratamento.clone()) {
            anyhow::ensure!(prev == tratamento,
                "tratamento muda dentro da colonia {colonia}: {prev} contra {tratamento}");
        }
        let regime = get(&headers, &rec, "regime").map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty()).unwrap_or_else(|| "substrato_controlado".into());
        anyhow::ensure!(["petri", "substrato_controlado", "in_situ"].contains(&regime.as_str()),
            "regime invalido: {regime}. Use petri, substrato_controlado ou in_situ");
        let linhagem = get(&headers, &rec, "linhagem").map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty()).unwrap_or_else(|| "nao_declarada".into());
        rows.push(Row {
            tempo_s, colonia,
            unidade: match get(&headers, &rec, "unidade_id").filter(|v| !v.trim().is_empty()) {
                Some(v) => v.trim().to_string(),
                None => req_text(&rec, "placa_id")?,
            },
            lote_inoculo: req_text(&rec, "lote_inoculo")?,
            lote_substrato: req_text(&rec, "lote_substrato")?,
            semana: req_text(&rec, "semana")?, tratamento, canal, regime, linhagem, sinal_uv,
            temperatura_c: parse_opt(get(&headers, &rec, "temperatura_c"))?,
            umidade: parse_opt(get(&headers, &rec, "umidade_relativa"))?,
            co2_ppm: parse_opt(get(&headers, &rec, "co2_ppm"))?,
            luz: parse_opt(get(&headers, &rec, "luz_umol_m2_s"))?,
            impedancia_ohm: parse_opt(get(&headers, &rec, "impedancia_ohm"))?,
            raio_mm: parse_opt(get(&headers, &rec, "raio_colonia_mm"))?,
        });
    }
    anyhow::ensure!(!rows.is_empty(), "CSV shiitake vazio");
    Ok(rows)
}

fn quantile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() { return 0.0; }
    let pos = q.clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
    let lo = pos.floor() as usize; let hi = pos.ceil() as usize;
    sorted[lo] + (sorted[hi] - sorted[lo]) * (pos - lo as f64)
}
fn mean(x: &[f64]) -> f64 { if x.is_empty() { 0.0 } else { x.iter().sum::<f64>() / x.len() as f64 } }
fn slope_per_hour(times: &[f64], values: &[f64]) -> f64 {
    if times.len() < 2 { return 0.0; }
    let th: Vec<f64> = times.iter().map(|t| t / 3600.0).collect();
    let mt = mean(&th); let mv = mean(values);
    let den: f64 = th.iter().map(|t| (t - mt) * (t - mt)).sum();
    if den <= 1e-18 { 0.0 } else {
        th.iter().zip(values).map(|(t, v)| (t - mt) * (v - mv)).sum::<f64>() / den
    }
}
fn band_log_power(times: &[f64], values: &[f64], lo: f64, hi: f64) -> f64 {
    // DFT direta com decimacao declarada. Ramo rapido e de artefato,
    // nao relogio biologico principal.
    if values.len() < 8 { return -12.0; }
    let dt = median(times.windows(2).map(|w| w[1] - w[0]).filter(|v| *v > 0.0).collect());
    if dt <= 0.0 { return -12.0; }
    let fs = 1.0 / dt;
    if lo >= fs / 2.0 { return -12.0; }
    let step = (values.len() / 256).max(1);
    let x: Vec<f64> = values.iter().step_by(step).copied().collect();
    let fs_eff = fs / step as f64;
    let med = median(x.clone());
    let n = x.len();
    let mut power = 0.0; let mut bins = 0usize;
    for k in 1..n / 2 {
        let f = k as f64 * fs_eff / n as f64;
        if f < lo || f > hi.min(fs_eff / 2.0) { continue; }
        let (mut re, mut im) = (0.0, 0.0);
        for (i, v) in x.iter().enumerate() {
            let hann = 0.5 * (1.0 - (2.0 * std::f64::consts::PI * i as f64 / (n - 1) as f64).cos());
            let a = -2.0 * std::f64::consts::PI * k as f64 * i as f64 / n as f64;
            re += (v - med) * hann * a.cos(); im += (v - med) * hann * a.sin();
        }
        power += (re * re + im * im) / (n as f64 * n as f64); bins += 1;
    }
    if bins == 0 { -12.0 } else { (power / bins as f64).max(1e-12).log10() }
}

fn channel_features(rows: &[&Row], window_s: f64) -> (Vec<f64>, Vec<f64>) {
    let times: Vec<f64> = rows.iter().map(|r| r.tempo_s).collect();
    let vals: Vec<f64> = rows.iter().map(|r| r.sinal_uv).collect();
    let mut sorted = vals.clone(); sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let med = median(vals.clone()); let sigma = mad_sigma(&vals).max(1e-9);
    let half = vals.len() / 2;
    let curv = if half >= 2 {
        slope_per_hour(&times[half..], &vals[half..]) - slope_per_hour(&times[..half], &vals[..half])
    } else { 0.0 };
    let ev = crate::longseries::events(&times, std::slice::from_ref(&vals), 5.0, 0.0);
    let hours = (window_s / 3600.0).max(1e-9);
    let slow = vec![
        med, sigma, mean(&vals), slope_per_hour(&times, &vals), curv,
        quantile(&sorted, 0.10), quantile(&sorted, 0.90),
        quantile(&sorted, 0.90) - quantile(&sorted, 0.10),
        mean(&vals.iter().map(|v| v.abs()).collect::<Vec<_>>()),
        sorted.first().copied().unwrap_or(0.0), sorted.last().copied().unwrap_or(0.0),
        ev.len() as f64 / hours,
        if ev.is_empty() { 0.0 } else { mean(&ev.iter().map(|e| e.end_s - e.start_s).collect::<Vec<_>>()) },
        if ev.is_empty() { 0.0 } else { mean(&ev.iter().map(|e| e.area_uv_s).collect::<Vec<_>>()) },
    ];
    let diffs: Vec<f64> = vals.windows(2).map(|w| w[1] - w[0]).collect();
    let duration = (times.last().copied().unwrap_or(0.0) - times.first().copied().unwrap_or(0.0)).max(1e-9);
    let crossings = vals.windows(2).filter(|w| (w[0] - med) * (w[1] - med) < 0.0).count() as f64;
    let fast = vec![
        mean(&diffs.iter().map(|d| d * d).collect::<Vec<_>>()).sqrt(),
        diffs.iter().map(|d| d.abs()).fold(0.0, f64::max),
        crossings / duration,
        band_log_power(&times, &vals, 0.001, 0.3),
        band_log_power(&times, &vals, 0.3, 10.0),
        band_log_power(&times, &vals, 10.0, 100.0),
    ];
    (slow, fast)
}

fn build_windows(rows: &[Row], window_s: f64) -> Vec<WindowSample> {
    let (names, _groups) = feature_layout();
    let mut by_colony: BTreeMap<String, Vec<&Row>> = BTreeMap::new();
    for r in rows { by_colony.entry(r.colonia.clone()).or_default().push(r); }
    let mut out = Vec::new();
    for (colonia, crows) in by_colony {
        let t0 = crows.iter().map(|r| r.tempo_s).fold(f64::INFINITY, f64::min);
        let mut by_window: BTreeMap<i64, Vec<&Row>> = BTreeMap::new();
        for r in &crows {
            let w = ((r.tempo_s - t0) / window_s).floor() as i64;
            by_window.entry(w).or_default().push(r);
        }
        for (w, wrows) in by_window {
            let mut by_channel: BTreeMap<String, Vec<&Row>> = BTreeMap::new();
            for r in &wrows { by_channel.entry(r.canal.clone()).or_default().push(r); }
            let mut slow_acc: Vec<Vec<f64>> = Vec::new();
            let mut fast_acc: Vec<Vec<f64>> = Vec::new();
            let mut channel_medians = Vec::new();
            let mut chan_series: Vec<Vec<f64>> = Vec::new();
            let mut chan_times: Vec<f64> = Vec::new();
            for chrows in by_channel.values() {
                let (slow, fast) = channel_features(chrows, window_s);
                channel_medians.push(slow[0]);
                slow_acc.push(slow); fast_acc.push(fast);
                if chan_times.is_empty() { chan_times = chrows.iter().map(|r| r.tempo_s).collect(); }
                chan_series.push(chrows.iter().map(|r| r.sinal_uv).collect());
            }
            let avg_cols = |acc: &[Vec<f64>]| -> Vec<f64> {
                if acc.is_empty() { return Vec::new(); }
                (0..acc[0].len()).map(|j| mean(&acc.iter().map(|r| r[j]).collect::<Vec<_>>())).collect()
            };
            let mut feats = avg_cols(&slow_acc);
            let disp = mad_sigma(&channel_medians);
            let (mut ll_corr, mut ll_lag) = (0.0, 0.0);
            if chan_series.len() >= 2 && chan_series.iter().all(|s| s.len() == chan_times.len()) {
                let lls = crate::longseries::lead_lag(&chan_times, &chan_series, window_s / 2.0);
                if let Some(best) = lls.iter().max_by(|a, b| a.correlation.abs().partial_cmp(&b.correlation.abs()).unwrap()) {
                    ll_corr = best.correlation.abs(); ll_lag = best.lag_s;
                }
            }
            feats.extend([disp, ll_corr, ll_lag]);
            feats.extend(avg_cols(&fast_acc));
            let opt_mean = |f: &dyn Fn(&Row) -> Option<f64>| -> (f64, f64) {
                let vals: Vec<f64> = wrows.iter().filter_map(|r| f(r)).collect();
                if vals.is_empty() { (0.0, 0.0) } else { (mean(&vals), 1.0) }
            };
            let (temp, p1) = opt_mean(&|r| r.temperatura_c);
            let (umid, p2) = opt_mean(&|r| r.umidade);
            let (co2, p3) = opt_mean(&|r| r.co2_ppm);
            let (luz, p4) = opt_mean(&|r| r.luz);
            let amb_present = if p1 + p2 + p3 + p4 > 0.0 { 1.0 } else { 0.0 };
            feats.extend([temp, umid, co2, luz, amb_present]);
            let imp_rows: Vec<&Row> = wrows.iter().filter(|r| r.impedancia_ohm.map(|v| v > 0.0).unwrap_or(false)).copied().collect();
            if imp_rows.is_empty() {
                feats.extend([0.0, 0.0, 0.0]);
            } else {
                let t: Vec<f64> = imp_rows.iter().map(|r| r.tempo_s).collect();
                let v: Vec<f64> = imp_rows.iter().map(|r| r.impedancia_ohm.unwrap().log10()).collect();
                feats.extend([mean(&v), slope_per_hour(&t, &v), 1.0]);
            }
            let img_rows: Vec<&Row> = wrows.iter().filter(|r| r.raio_mm.is_some()).copied().collect();
            if img_rows.is_empty() {
                feats.extend([0.0, 0.0, 0.0]);
            } else {
                let t: Vec<f64> = img_rows.iter().map(|r| r.tempo_s).collect();
                let v: Vec<f64> = img_rows.iter().map(|r| r.raio_mm.unwrap()).collect();
                feats.extend([mean(&v), slope_per_hour(&t, &v), 1.0]);
            }
            feats.push((t0 + w as f64 * window_s) / 3600.0);
            debug_assert_eq!(feats.len(), names.len());
            let first = wrows[0];
            out.push(WindowSample {
                colonia: colonia.clone(), unidade: first.unidade.clone(),
                lote_inoculo: first.lote_inoculo.clone(),
                lote_substrato: first.lote_substrato.clone(),
                semana: first.semana.clone(), tratamento: first.tratamento.clone(),
                regime: first.regime.clone(), linhagem: first.linhagem.clone(),
                start_s: t0 + w as f64 * window_s, features: feats,
            });
        }
    }
    out.sort_by(|a, b| a.colonia.cmp(&b.colonia).then(a.start_s.partial_cmp(&b.start_s).unwrap()));
    out
}

// ---------- validacao agrupada e metricas ----------
fn classes_of(samples: &[WindowSample]) -> Vec<String> {
    let mut c: Vec<String> = Vec::new();
    for s in samples { if !c.contains(&s.tratamento) { c.push(s.tratamento.clone()); } }
    c.sort(); c
}
fn colony_label(samples: &[WindowSample]) -> BTreeMap<String, String> {
    samples.iter().map(|s| (s.colonia.clone(), s.tratamento.clone())).collect()
}
/// Folds estratificados por colonia. Nenhuma colonia aparece dos dois lados.
fn grouped_folds(samples: &[WindowSample], max_folds: usize) -> Vec<Vec<String>> {
    let labels = colony_label(samples);
    let mut by_class: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (col, lab) in &labels { by_class.entry(lab.clone()).or_default().push(col.clone()); }
    let min_class = by_class.values().map(|v| v.len()).min().unwrap_or(0);
    let k = max_folds.min(min_class);
    if k < 2 { return Vec::new(); }
    let mut folds = vec![Vec::new(); k];
    for (_lab, cols) in by_class {
        for (i, col) in cols.into_iter().enumerate() { folds[i % k].push(col); }
    }
    folds
}
fn softmax(scores: &[f64]) -> Vec<f64> {
    if scores.is_empty() { return Vec::new(); }
    let m = scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let e: Vec<f64> = scores.iter().map(|s| (s - m).exp()).collect();
    let t: f64 = e.iter().sum();
    e.iter().map(|v| v / t).collect()
}
#[derive(Debug, Clone, Serialize)]
pub struct Metrics { pub balanced_accuracy: f64, pub brier: f64, pub logloss: f64, pub n_janelas: usize }
fn metrics_from_scores(samples: &[WindowSample], classes: &[String], scores: &[Vec<f64>]) -> Metrics {
    let actual: Vec<String> = samples.iter().map(|s| s.tratamento.clone()).collect();
    let predicted: Vec<String> = scores.iter().map(|sc| {
        let best = sc.iter().enumerate().max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).map(|(i, _)| i).unwrap_or(0);
        classes.get(best).cloned().unwrap_or_default()
    }).collect();
    let mut brier = 0.0; let mut ll = 0.0;
    for (s, sc) in samples.iter().zip(scores) {
        let p = softmax(sc);
        for (j, c) in classes.iter().enumerate() {
            let y = if &s.tratamento == c { 1.0 } else { 0.0 };
            brier += (p[j] - y) * (p[j] - y);
            if y > 0.0 { ll -= p[j].max(1e-15).ln(); }
        }
    }
    let n = samples.len().max(1) as f64;
    Metrics { balanced_accuracy: balanced_accuracy(&actual, &predicted),
        brier: brier / n, logloss: ll / n, n_janelas: samples.len() }
}

/// Scores fora da dobra por colonia para um extrator de features.
fn oof_ridge(samples: &[WindowSample], idx: &[usize], folds: &[Vec<String>],
             classes: &[String]) -> Vec<Vec<f64>> {
    let mut scores = vec![vec![0.0; classes.len()]; samples.len()];
    for fold in folds {
        let train: Vec<&WindowSample> = samples.iter().filter(|s| !fold.contains(&s.colonia)).collect();
        let train_x: Vec<Vec<f64>> = train.iter().map(|s| idx.iter().map(|&j| s.features[j]).collect()).collect();
        let train_y: Vec<String> = train.iter().map(|s| s.tratamento.clone()).collect();
        let mut model = RidgeClassifier::new(0.01);
        model.fit(&train_x, &train_y);
        for (i, s) in samples.iter().enumerate() {
            if fold.contains(&s.colonia) {
                let x: Vec<f64> = idx.iter().map(|&j| s.features[j]).collect();
                let raw = model.predict_scores(&x);
                // Reordena para a ordem global de classes.
                for (j, c) in classes.iter().enumerate() {
                    scores[i][j] = model.classes.iter().position(|mc| mc == c)
                        .and_then(|p| raw.get(p).copied()).unwrap_or(-10.0);
                }
            }
        }
    }
    scores
}

/// Platt um contra resto sobre scores. Retorna probabilidades calibradas.
/// Ajuste sobre o mesmo OOF e otimista: calibracao honesta pede colonias
/// de calibracao separadas do teste final.
fn platt_probs(samples: &[WindowSample], classes: &[String], scores: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let mut params = Vec::new();
    for (j, c) in classes.iter().enumerate() {
        let (mut a, mut b) = (1.0f64, 0.0f64);
        for _ in 0..300 {
            let (mut ga, mut gb) = (0.0, 0.0);
            for (s, sc) in samples.iter().zip(scores) {
                let y = if &s.tratamento == c { 1.0 } else { 0.0 };
                let p = 1.0 / (1.0 + (-(a * sc[j] + b)).exp());
                ga += (p - y) * sc[j] + 0.001 * a;
                gb += p - y;
            }
            let n = samples.len().max(1) as f64;
            a -= 0.5 * ga / n; b -= 0.5 * gb / n;
        }
        params.push((a, b));
    }
    samples.iter().zip(scores).map(|(_s, sc)| {
        let raw: Vec<f64> = params.iter().enumerate()
            .map(|(j, (a, b))| 1.0 / (1.0 + (-(a * sc[j] + b)).exp())).collect();
        let t: f64 = raw.iter().sum();
        if t > 0.0 { raw.iter().map(|v| v / t).collect() } else { vec![1.0 / classes.len() as f64; classes.len()] }
    }).collect()
}
fn brier_from_probs(samples: &[WindowSample], classes: &[String], probs: &[Vec<f64>]) -> f64 {
    let mut total = 0.0;
    for (s, p) in samples.iter().zip(probs) {
        for (j, c) in classes.iter().enumerate() {
            let y = if &s.tratamento == c { 1.0 } else { 0.0 };
            total += (p[j] - y) * (p[j] - y);
        }
    }
    total / samples.len().max(1) as f64
}

#[derive(Debug, Clone, Serialize)]
pub struct ConformalReport {
    pub alpha: f64, pub limiar_nao_conformidade: f64, pub cobertura: f64,
    pub taxa_abstencao: f64, pub tamanho_medio_conjunto: f64,
}
/// Conformal dividido por colonia sobre probabilidades OOF.
/// Abstencao quando o conjunto nao tem exatamente uma classe.
fn conformal(samples: &[WindowSample], classes: &[String], probs: &[Vec<f64>], alpha: f64) -> ConformalReport {
    // Unidade conformal e colonia: probabilidade media das janelas da colonia.
    let mut per_colony: BTreeMap<String, (String, Vec<f64>, usize)> = BTreeMap::new();
    for (s, p) in samples.iter().zip(probs) {
        let e = per_colony.entry(s.colonia.clone())
            .or_insert_with(|| (s.tratamento.clone(), vec![0.0; classes.len()], 0));
        for j in 0..classes.len() { e.1[j] += p[j]; }
        e.2 += 1;
    }
    let colonies: Vec<(String, Vec<f64>)> = per_colony.into_values().map(|(lab, sum, n)| {
        (lab, sum.iter().map(|v| v / n as f64).collect())
    }).collect();
    let mut scores: Vec<f64> = colonies.iter().map(|(lab, p)| {
        let j = classes.iter().position(|c| c == lab).unwrap_or(0);
        1.0 - p[j]
    }).collect();
    scores.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = scores.len();
    let rank = (((n + 1) as f64) * (1.0 - alpha)).ceil() as usize;
    let q = if rank == 0 || n == 0 { 1.0 } else { scores[(rank - 1).min(n - 1)] };
    let (mut covered, mut abstain, mut size_sum) = (0usize, 0usize, 0usize);
    for (lab, p) in &colonies {
        let set: Vec<usize> = (0..classes.len()).filter(|&j| 1.0 - p[j] <= q).collect();
        size_sum += set.len();
        let truth = classes.iter().position(|c| c == lab).unwrap_or(0);
        if set.contains(&truth) { covered += 1; }
        if set.len() != 1 { abstain += 1; }
    }
    let total = colonies.len().max(1) as f64;
    ConformalReport { alpha, limiar_nao_conformidade: q,
        cobertura: covered as f64 / total, taxa_abstencao: abstain as f64 / total,
        tamanho_medio_conjunto: size_sum as f64 / total }
}

// ---------- GP pequeno com incerteza ----------
fn cholesky_solve(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = a.len(); let m = if n > 0 { b[0].len() } else { 0 };
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let mut s = a[i][j];
            for k in 0..j { s -= l[i][k] * l[j][k]; }
            if i == j { l[i][j] = s.max(1e-12).sqrt(); }
            else { l[i][j] = s / l[j][j].max(1e-12); }
        }
    }
    let mut y = vec![vec![0.0; m]; n];
    for i in 0..n {
        for c in 0..m {
            let mut s = b[i][c];
            for k in 0..i { s -= l[i][k] * y[k][c]; }
            y[i][c] = s / l[i][i].max(1e-12);
        }
    }
    let mut x = vec![vec![0.0; m]; n];
    for i in (0..n).rev() {
        for c in 0..m {
            let mut s = y[i][c];
            for k in i + 1..n { s -= l[k][i] * x[k][c]; }
            x[i][c] = s / l[i][i].max(1e-12);
        }
    }
    x
}
struct GpClassifier {
    train_x: Vec<Vec<f64>>, alpha: Vec<Vec<f64>>, mean: Vec<f64>, std: Vec<f64>,
    length_scale: f64, classes: Vec<String>,
}
impl GpClassifier {
    fn fit(x: &[Vec<f64>], labels: &[String], classes: &[String]) -> Self {
        // Teto de treino por subamostragem deterministica: custo cubico controlado.
        let cap = 300usize;
        let stride = (x.len() / cap).max(1);
        let idx: Vec<usize> = (0..x.len()).step_by(stride).take(cap).collect();
        let p = x.first().map(|r| r.len()).unwrap_or(0);
        let mut mean = vec![0.0; p]; let mut std = vec![0.0; p];
        for &i in &idx { for j in 0..p { mean[j] += x[i][j]; } }
        for v in &mut mean { *v /= idx.len().max(1) as f64; }
        for &i in &idx { for j in 0..p { std[j] += (x[i][j] - mean[j]).powi(2); } }
        for v in &mut std { *v = (*v / idx.len().max(1) as f64).max(1e-12).sqrt(); }
        let scaled: Vec<Vec<f64>> = idx.iter().map(|&i|
            (0..p).map(|j| (x[i][j] - mean[j]) / std[j]).collect()).collect();
        let ls = (p as f64).sqrt().max(1.0);
        let kern = |a: &[f64], b: &[f64]| -> f64 {
            let d: f64 = a.iter().zip(b).map(|(u, v)| (u - v) * (u - v)).sum();
            (-d / (2.0 * ls * ls)).exp()
        };
        let n = scaled.len();
        let mut k = vec![vec![0.0; n]; n];
        for i in 0..n { for j in 0..n { k[i][j] = kern(&scaled[i], &scaled[j]); } k[i][i] += 0.10; }
        let y: Vec<Vec<f64>> = idx.iter().map(|&i|
            classes.iter().map(|c| if &labels[i] == c { 1.0 } else { -1.0 }).collect()).collect();
        let alpha = cholesky_solve(&k, &y);
        Self { train_x: scaled, alpha, mean, std, length_scale: ls, classes: classes.to_vec() }
    }
    fn predict(&self, x: &[f64]) -> (Vec<f64>, f64) {
        let scaled: Vec<f64> = x.iter().enumerate().map(|(j, v)| (v - self.mean[j]) / self.std[j]).collect();
        let ks: Vec<f64> = self.train_x.iter().map(|t| {
            let d: f64 = t.iter().zip(&scaled).map(|(u, v)| (u - v) * (u - v)).sum();
            (-d / (2.0 * self.length_scale * self.length_scale)).exp()
        }).collect();
        let scores: Vec<f64> = (0..self.classes.len()).map(|c|
            ks.iter().zip(&self.alpha).map(|(kv, a)| kv * a[c]).sum()).collect();
        // Variancia preditiva aproximada: 1 menos energia do kernel normalizada.
        let energy: f64 = ks.iter().map(|v| v * v).sum();
        let uncertainty = (1.0 - energy / (energy + 0.10)).clamp(0.0, 1.0);
        (scores, uncertainty)
    }
}

// ---------- HMM gaussiano diagonal ----------
#[derive(Debug, Clone, Serialize)]
pub struct HmmReport {
    pub estados: usize, pub medias: Vec<f64>, pub desvios: Vec<f64>,
    pub loglik_por_amostra_oof: f64, pub ocupacao_viterbi: Vec<f64>,
}
struct Hmm { pi: Vec<f64>, trans: Vec<Vec<f64>>, means: Vec<f64>, vars: Vec<f64> }
impl Hmm {
    fn emit(&self, state: usize, x: f64) -> f64 {
        let v = self.vars[state].max(1e-6);
        (-0.5 * ((x - self.means[state]).powi(2) / v + (2.0 * std::f64::consts::PI * v).ln())).exp().max(1e-300)
    }
    fn forward_loglik(&self, seq: &[f64]) -> f64 {
        if seq.is_empty() { return 0.0; }
        let k = self.means.len();
        let mut alpha: Vec<f64> = (0..k).map(|s| self.pi[s] * self.emit(s, seq[0])).collect();
        let mut ll = 0.0;
        for &x in &seq[1..] {
            let scale: f64 = alpha.iter().sum();
            if scale <= 0.0 { return f64::NEG_INFINITY; }
            ll += scale.ln();
            for v in &mut alpha { *v /= scale; }
            alpha = (0..k).map(|j| self.emit(j, x) *
                (0..k).map(|i| alpha[i] * self.trans[i][j]).sum::<f64>()).collect();
        }
        ll + alpha.iter().sum::<f64>().max(1e-300).ln()
    }
    fn viterbi(&self, seq: &[f64]) -> Vec<usize> {
        let k = self.means.len();
        if seq.is_empty() { return Vec::new(); }
        let mut delta: Vec<f64> = (0..k).map(|s| self.pi[s].max(1e-12).ln() + self.emit(s, seq[0]).ln()).collect();
        let mut back: Vec<Vec<usize>> = Vec::new();
        for &x in &seq[1..] {
            let mut next = vec![f64::NEG_INFINITY; k];
            let mut bp = vec![0usize; k];
            for j in 0..k {
                for i in 0..k {
                    let v = delta[i] + self.trans[i][j].max(1e-12).ln();
                    if v > next[j] { next[j] = v; bp[j] = i; }
                }
                next[j] += self.emit(j, x).ln();
            }
            back.push(bp); delta = next;
        }
        let mut state = delta.iter().enumerate().max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).map(|(i, _)| i).unwrap_or(0);
        let mut path = vec![state];
        for bp in back.iter().rev() { state = bp[state]; path.push(state); }
        path.reverse(); path
    }
    fn fit(seqs: &[Vec<f64>], states: usize, iters: usize) -> Self {
        let all: Vec<f64> = seqs.iter().flatten().copied().collect();
        let mut sorted = all.clone(); sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let means: Vec<f64> = (0..states).map(|s| quantile(&sorted, (s as f64 + 0.5) / states as f64)).collect();
        let var = mad_sigma(&all).powi(2).max(0.05);
        let mut hmm = Hmm { pi: vec![1.0 / states as f64; states],
            trans: vec![vec![0.10 / (states - 1).max(1) as f64; states]; states],
            means, vars: vec![var; states] };
        for (i, row) in hmm.trans.iter_mut().enumerate() { row[i] = 0.90; }
        for _ in 0..iters {
            // EM com forward-backward escalado, sequencias curtas de janela.
            let mut pi_acc = vec![0.0; states];
            let mut trans_acc = vec![vec![0.0; states]; states];
            let mut mean_acc = vec![0.0; states];
            let mut var_acc = vec![0.0; states];
            let mut weight = vec![0.0; states];
            for seq in seqs {
                if seq.len() < 2 { continue; }
                let t_len = seq.len();
                let mut alpha = vec![vec![0.0; states]; t_len];
                let mut scale = vec![1.0; t_len];
                for s in 0..states { alpha[0][s] = hmm.pi[s] * hmm.emit(s, seq[0]); }
                scale[0] = alpha[0].iter().sum::<f64>().max(1e-300);
                for v in &mut alpha[0] { *v /= scale[0]; }
                for t in 1..t_len {
                    for j in 0..states {
                        alpha[t][j] = hmm.emit(j, seq[t]) *
                            (0..states).map(|i| alpha[t - 1][i] * hmm.trans[i][j]).sum::<f64>();
                    }
                    scale[t] = alpha[t].iter().sum::<f64>().max(1e-300);
                    for v in &mut alpha[t] { *v /= scale[t]; }
                }
                let mut beta = vec![vec![1.0; states]; t_len];
                for t in (0..t_len - 1).rev() {
                    for i in 0..states {
                        beta[t][i] = (0..states).map(|j|
                            hmm.trans[i][j] * hmm.emit(j, seq[t + 1]) * beta[t + 1][j]).sum::<f64>()
                            / scale[t + 1];
                    }
                }
                for t in 0..t_len {
                    let gamma: Vec<f64> = (0..states).map(|s| alpha[t][s] * beta[t][s]).collect();
                    let gt: f64 = gamma.iter().sum::<f64>().max(1e-300);
                    for s in 0..states {
                        let g = gamma[s] / gt;
                        if t == 0 { pi_acc[s] += g; }
                        weight[s] += g; mean_acc[s] += g * seq[t];
                        var_acc[s] += g * (seq[t] - hmm.means[s]).powi(2);
                    }
                    if t + 1 < t_len {
                        for i in 0..states { for j in 0..states {
                            trans_acc[i][j] += alpha[t][i] * hmm.trans[i][j]
                                * hmm.emit(j, seq[t + 1]) * beta[t + 1][j] / scale[t + 1];
                        } }
                    }
                }
            }
            let pi_total: f64 = pi_acc.iter().sum::<f64>().max(1e-12);
            for s in 0..states {
                hmm.pi[s] = pi_acc[s] / pi_total;
                if weight[s] > 1e-9 {
                    hmm.means[s] = mean_acc[s] / weight[s];
                    hmm.vars[s] = (var_acc[s] / weight[s]).max(0.01);
                }
                let row: f64 = trans_acc[s].iter().sum::<f64>().max(1e-12);
                for j in 0..states { hmm.trans[s][j] = (trans_acc[s][j] + 0.01) / (row + 0.01 * states as f64); }
            }
        }
        hmm
    }
}

// ---------- CUSUM ----------
#[derive(Debug, Clone, Serialize)]
pub struct CusumReport {
    pub colonias: usize, pub colonias_com_alarme: usize,
    pub alarmes_total: usize, pub estatistica_maxima: f64,
}
fn cusum_report(samples: &[WindowSample], feature_idx: usize) -> CusumReport {
    let mut by_colony: BTreeMap<String, Vec<&WindowSample>> = BTreeMap::new();
    for s in samples { by_colony.entry(s.colonia.clone()).or_default().push(s); }
    let (mut with_alarm, mut alarms, mut max_stat) = (0usize, 0usize, 0.0f64);
    for (_col, mut seq) in by_colony {
        seq.sort_by(|a, b| a.start_s.partial_cmp(&b.start_s).unwrap());
        let vals: Vec<f64> = seq.iter().map(|s| s.features[feature_idx]).collect();
        let base_n = (vals.len() / 5).max(3).min(vals.len());
        let base = &vals[..base_n];
        let mu = median(base.to_vec()); let sigma = mad_sigma(base).max(1e-6);
        let (mut up, mut down, mut col_alarms) = (0.0f64, 0.0f64, 0usize);
        for &v in &vals[base_n..] {
            let z = (v - mu) / sigma;
            up = (up + z - 0.5).max(0.0);
            down = (down - z - 0.5).max(0.0);
            max_stat = max_stat.max(up).max(down);
            if (up > 5.0 || down > 5.0) && col_alarms == 0 { col_alarms = 1; }
        }
        if col_alarms > 0 { with_alarm += 1; }
        alarms += col_alarms;
    }
    CusumReport { colonias: colony_label(samples).len(), colonias_com_alarme: with_alarm,
        alarmes_total: alarms, estatistica_maxima: max_stat }
}

// ---------- ESN ensemble causal ----------
fn esn_states(samples: &[WindowSample], idx: &[usize], train_colonies: &[String],
              units: usize, seeds: usize) -> Vec<Vec<f64>> {
    // Padronizacao causal por estatistica do treino da dobra.
    let train: Vec<&WindowSample> = samples.iter().filter(|s| train_colonies.contains(&s.colonia)).collect();
    let p = idx.len();
    let mut mean = vec![0.0; p]; let mut std = vec![0.0; p];
    for s in &train { for (j, &fi) in idx.iter().enumerate() { mean[j] += s.features[fi]; } }
    for v in &mut mean { *v /= train.len().max(1) as f64; }
    for s in &train { for (j, &fi) in idx.iter().enumerate() { std[j] += (s.features[fi] - mean[j]).powi(2); } }
    for v in &mut std { *v = (*v / train.len().max(1) as f64).max(1e-12).sqrt(); }
    let mut by_colony: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, s) in samples.iter().enumerate() { by_colony.entry(s.colonia.clone()).or_default().push(i); }
    let mut out = vec![Vec::new(); samples.len()];
    for (_col, mut order) in by_colony {
        order.sort_by(|&a, &b| samples[a].start_s.partial_cmp(&samples[b].start_s).unwrap());
        let mut seed_states: Vec<Vec<f64>> = vec![vec![0.0; units]; seeds];
        let mut running_mean = vec![0.0; units];
        let mut reservoirs = Vec::new();
        for seed in 0..seeds {
            let mut rng = StdRng::seed_from_u64(1000 + seed as u64 * 7919);
            let win: Vec<Vec<f64>> = (0..units).map(|_|
                (0..p).map(|_| rng.random_range(-1.0..1.0) / (p as f64).sqrt()).collect()).collect();
            let mut w: Vec<Vec<f64>> = (0..units).map(|_|
                (0..units).map(|_| if rng.random::<f64>() < 0.10 { rng.random_range(-1.0..1.0) } else { 0.0 }).collect()).collect();
            // Raio espectral aproximado por norma de Frobenius, alvo 0,9.
            let fro: f64 = w.iter().flatten().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
            for row in &mut w { for v in row { *v *= 0.9 / fro * (units as f64).sqrt() / 3.0; } }
            reservoirs.push((win, w));
        }
        for (step, &i) in order.iter().enumerate() {
            let input: Vec<f64> = idx.iter().enumerate()
                .map(|(j, &fi)| ((samples[i].features[fi] - mean[j]) / std[j]).clamp(-5.0, 5.0)).collect();
            let mut avg_state = vec![0.0; units];
            for (seed, (win, w)) in reservoirs.iter().enumerate() {
                let prev = seed_states[seed].clone();
                for u in 0..units {
                    let drive: f64 = win[u].iter().zip(&input).map(|(a, b)| a * b).sum();
                    let rec: f64 = w[u].iter().zip(&prev).map(|(a, b)| a * b).sum();
                    seed_states[seed][u] = 0.7 * prev[u] + 0.3 * (drive + rec).tanh();
                    avg_state[u] += seed_states[seed][u] / seeds as f64;
                }
            }
            for u in 0..units {
                running_mean[u] += (avg_state[u] - running_mean[u]) / (step + 1) as f64;
            }
            let mut pooled = avg_state.clone();
            pooled.extend(running_mean.iter().copied());
            out[i] = pooled;
        }
    }
    out
}
fn oof_esn(samples: &[WindowSample], idx: &[usize], folds: &[Vec<String>],
           classes: &[String], cfg: &EvalConfig) -> Vec<Vec<f64>> {
    let all_colonies: Vec<String> = colony_label(samples).keys().cloned().collect();
    let mut scores = vec![vec![0.0; classes.len()]; samples.len()];
    for fold in folds {
        let train_colonies: Vec<String> = all_colonies.iter()
            .filter(|c| !fold.contains(c)).cloned().collect();
        let states = esn_states(samples, idx, &train_colonies, cfg.esn_units, cfg.esn_seeds);
        let train_idx: Vec<usize> = samples.iter().enumerate()
            .filter(|(_, s)| !fold.contains(&s.colonia)).map(|(i, _)| i).collect();
        let train_x: Vec<Vec<f64>> = train_idx.iter().map(|&i| states[i].clone()).collect();
        let train_y: Vec<String> = train_idx.iter().map(|&i| samples[i].tratamento.clone()).collect();
        let mut model = RidgeClassifier::new(0.01);
        model.fit(&train_x, &train_y);
        for (i, s) in samples.iter().enumerate() {
            if fold.contains(&s.colonia) {
                let raw = model.predict_scores(&states[i]);
                for (j, c) in classes.iter().enumerate() {
                    scores[i][j] = model.classes.iter().position(|mc| mc == c)
                        .and_then(|p| raw.get(p).copied()).unwrap_or(-10.0);
                }
            }
        }
    }
    scores
}

// ---------- avaliacao completa ----------
#[derive(Debug, Clone, Serialize)]
pub struct DlSpec {
    pub colonias: usize, pub lotes: usize,
    pub tcn_gru_elegivel: bool, pub transformer_elegivel: bool,
    pub tcn_campo_receptivo_janelas: usize, pub tcn_campo_receptivo_horas: f64,
    pub regra: String,
}
fn dl_spec(samples: &[WindowSample], cfg: &EvalConfig) -> DlSpec {
    let colonies = colony_label(samples).len();
    let mut lotes: Vec<String> = samples.iter()
        .map(|s| format!("{}|{}|{}", s.lote_inoculo, s.lote_substrato, s.semana)).collect();
    lotes.sort(); lotes.dedup();
    // TCN causal kernel 3, dilatacoes 1..32: campo 1 + 2 * soma.
    let receptive = 1 + 2 * (1 + 2 + 4 + 8 + 16 + 32);
    DlSpec {
        colonias: colonies, lotes: lotes.len(),
        tcn_gru_elegivel: colonies >= 60 && lotes.len() >= 4,
        transformer_elegivel: colonies >= 500,
        tcn_campo_receptivo_janelas: receptive,
        tcn_campo_receptivo_horas: receptive as f64 * cfg.window_s / 3600.0,
        regra: "TCN causal primeiro DL e GRU segundo, somente com 60 a 150 colonias, 4 a 6 lotes e vitoria fora do lote sobre Ridge e ESN. Transformer perto de 500 colonias sem pretreino. Sem treino DL fingido em amostra pequena.".into(),
    }
}

fn evaluate(samples: &[WindowSample], cfg: &EvalConfig, fonte: &str, sintetico: bool)
    -> anyhow::Result<serde_json::Value> {
    let (names, groups) = feature_layout();
    let classes = classes_of(samples);
    anyhow::ensure!(classes.len() >= 2, "shiitake-eval pede ao menos duas classes de tratamento");
    let folds = grouped_folds(samples, 5);
    anyhow::ensure!(!folds.is_empty(),
        "colonias insuficientes por classe para validacao agrupada: minimo 2 por classe");
    let idx_group = |wanted: &[&str]| -> Vec<usize> {
        groups.iter().enumerate().filter(|(_, g)| wanted.contains(g)).map(|(i, _)| i).collect()
    };
    let idx_all = idx_group(&["eletrico_lento", "eletrico_rapido", "ambiente", "impedancia", "imagem"]);
    let ridge_scores = oof_ridge(samples, &idx_all, &folds, &classes);
    let ridge_metrics = metrics_from_scores(samples, &classes, &ridge_scores);
    let probs = platt_probs(samples, &classes, &ridge_scores);
    let brier_platt = brier_from_probs(samples, &classes, &probs);
    let conformal_report = conformal(samples, &classes, &probs, cfg.alpha);
    let esn_scores = oof_esn(samples, &idx_group(&["eletrico_lento", "eletrico_rapido", "impedancia"]),
        &folds, &classes, cfg);
    let esn_metrics = metrics_from_scores(samples, &classes, &esn_scores);
    // GP fora da dobra, com incerteza media.
    let mut gp_scores = vec![vec![0.0; classes.len()]; samples.len()];
    let mut gp_uncertainty = vec![0.0; samples.len()];
    for fold in &folds {
        let train: Vec<&WindowSample> = samples.iter().filter(|s| !fold.contains(&s.colonia)).collect();
        let train_x: Vec<Vec<f64>> = train.iter()
            .map(|s| idx_all.iter().map(|&j| s.features[j]).collect()).collect();
        let train_y: Vec<String> = train.iter().map(|s| s.tratamento.clone()).collect();
        let gp = GpClassifier::fit(&train_x, &train_y, &classes);
        for (i, s) in samples.iter().enumerate() {
            if fold.contains(&s.colonia) {
                let x: Vec<f64> = idx_all.iter().map(|&j| s.features[j]).collect();
                let (sc, unc) = gp.predict(&x);
                gp_scores[i] = sc; gp_uncertainty[i] = unc;
            }
        }
    }
    let gp_metrics = metrics_from_scores(samples, &classes, &gp_scores);
    // HMM sobre nivel lento padronizado, loglik fora da dobra.
    let slow_idx = 0usize;
    let seq_of = |cols: &[String]| -> Vec<Vec<f64>> {
        let mut by: BTreeMap<String, Vec<&WindowSample>> = BTreeMap::new();
        for s in samples.iter().filter(|s| cols.contains(&s.colonia)) {
            by.entry(s.colonia.clone()).or_default().push(s);
        }
        by.values().map(|seq| {
            let mut seq = seq.clone();
            seq.sort_by(|a, b| a.start_s.partial_cmp(&b.start_s).unwrap());
            seq.iter().map(|s| s.features[slow_idx]).collect()
        }).collect()
    };
    let all_cols: Vec<String> = colony_label(samples).keys().cloned().collect();
    let (mut hmm_ll, mut hmm_n) = (0.0, 0usize);
    for fold in &folds {
        let train_cols: Vec<String> = all_cols.iter().filter(|c| !fold.contains(c)).cloned().collect();
        let train_seqs = seq_of(&train_cols);
        let flat: Vec<f64> = train_seqs.iter().flatten().copied().collect();
        let mu = mean(&flat); let sd = mad_sigma(&flat).max(1e-9);
        let norm = |seqs: &[Vec<f64>]| seqs.iter()
            .map(|s| s.iter().map(|v| (v - mu) / sd).collect::<Vec<_>>()).collect::<Vec<_>>();
        let hmm = Hmm::fit(&norm(&train_seqs), 3, 25);
        for seq in norm(&seq_of(fold)) {
            hmm_ll += hmm.forward_loglik(&seq); hmm_n += seq.len();
        }
    }
    let flat_all: Vec<f64> = samples.iter().map(|s| s.features[slow_idx]).collect();
    let mu = mean(&flat_all); let sd = mad_sigma(&flat_all).max(1e-9);
    let seqs_norm: Vec<Vec<f64>> = seq_of(&all_cols).iter()
        .map(|s| s.iter().map(|v| (v - mu) / sd).collect()).collect();
    let hmm_all = Hmm::fit(&seqs_norm, 3, 25);
    let mut occupancy = vec![0.0; 3]; let mut occ_n = 0usize;
    for seq in &seqs_norm {
        for state in hmm_all.viterbi(seq) { occupancy[state] += 1.0; occ_n += 1; }
    }
    for v in &mut occupancy { *v /= occ_n.max(1) as f64; }
    let hmm_report = HmmReport {
        estados: 3, medias: hmm_all.means.clone(),
        desvios: hmm_all.vars.iter().map(|v| v.sqrt()).collect(),
        loglik_por_amostra_oof: if hmm_n > 0 { hmm_ll / hmm_n as f64 } else { 0.0 },
        ocupacao_viterbi: occupancy,
    };
    // Ablacao por modalidade e controles negativos.
    let mut ablation = serde_json::Map::new();
    for (name, wanted) in [
        ("so_ambiente", vec!["ambiente"]),
        ("so_eletrico", vec!["eletrico_lento", "eletrico_rapido"]),
        ("so_impedancia", vec!["impedancia"]),
        ("so_imagem", vec!["imagem"]),
        ("sem_ambiente", vec!["eletrico_lento", "eletrico_rapido", "impedancia", "imagem"]),
        ("tudo_sem_tempo", vec!["eletrico_lento", "eletrico_rapido", "ambiente", "impedancia", "imagem"]),
    ] {
        let idx = idx_group(&wanted);
        let sc = oof_ridge(samples, &idx, &folds, &classes);
        let m = metrics_from_scores(samples, &classes, &sc);
        ablation.insert(name.into(), serde_json::json!({
            "balanced_accuracy": m.balanced_accuracy, "brier": m.brier }));
    }
    // Ambiente permutado entre colonias no teste, rotacao deterministica.
    {
        let amb_idx = idx_group(&["ambiente"]);
        let mut permuted = samples.to_vec();
        let cols = all_cols.clone();
        for s in &mut permuted {
            let pos = cols.iter().position(|c| c == &s.colonia).unwrap_or(0);
            let donor_col = &cols[(pos + 1) % cols.len()];
            if let Some(donor) = samples.iter().find(|d| &d.colonia == donor_col) {
                for &j in &amb_idx { s.features[j] = donor.features[j]; }
            }
        }
        let sc = oof_ridge(&permuted, &idx_all, &folds, &classes);
        let m = metrics_from_scores(samples, &classes, &sc);
        ablation.insert("ambiente_permutado".into(), serde_json::json!({
            "balanced_accuracy": m.balanced_accuracy, "brier": m.brier }));
    }
    // Rotulo permutado por colonia: sanidade, deve cair perto do acaso.
    {
        let mut shuffled = samples.to_vec();
        let labels = colony_label(samples);
        let cols = all_cols.clone();
        let mut permuted_labels: Vec<String> = cols.iter().map(|c| labels[c].clone()).collect();
        let mut rng = StdRng::seed_from_u64(20270101);
        for i in (1..permuted_labels.len()).rev() {
            let j = rng.random_range(0..=i);
            permuted_labels.swap(i, j);
        }
        for s in &mut shuffled {
            let pos = cols.iter().position(|c| c == &s.colonia).unwrap_or(0);
            s.tratamento = permuted_labels[pos].clone();
        }
        let sc = oof_ridge(&shuffled, &idx_all, &folds, &classes);
        let m = metrics_from_scores(&shuffled, &classes, &sc);
        ablation.insert("rotulo_permutado_por_colonia".into(), serde_json::json!({
            "balanced_accuracy": m.balanced_accuracy, "brier": m.brier }));
    }
    let colonies = colony_label(samples).len();
    let has_control = classes.iter().any(|c| {
        let low = c.to_lowercase();
        low.contains("sem_fungo") || low.contains("controle") || low.contains("morto")
    });
    let mut warnings = Vec::new();
    if sintetico { warnings.push("dado sintetico de demonstracao, nenhum resultado vira biologia".to_string()); }
    if colonies < 24 { warnings.push("menos de 24 colonias: DL supervisionado e exploracao, nao prova".into()); }
    if !has_control { warnings.push("sem classe controle sem fungo ou morto: atribuicao ao vivo fica fraca".into()); }
    warnings.push("Platt ajustado sobre o mesmo OOF e otimista. Calibracao final pede colonias separadas.".into());
    warnings.push("Conformal por colonia nao garante lote novo.".into());
    warnings.push("Shiitake vivo nao tem assinatura eletrica primaria documentada. Medir, nao presumir.".into());
    let unidades = { let mut v: Vec<&String> = samples.iter().map(|s| &s.unidade).collect(); v.sort(); v.dedup(); v.len() };
    let mut regimes: Vec<&String> = samples.iter().map(|s| &s.regime).collect(); regimes.sort(); regimes.dedup();
    let mut linhagens: Vec<&String> = samples.iter().map(|s| &s.linhagem).collect(); linhagens.sort(); linhagens.dedup();
    if regimes.len() > 1 {
        warnings.push("regimes misturados no mesmo treino: validar deixando regime inteiro fora e relacionar por linhagem, eletrodo, aquisicao e metricas".into());
    }
    Ok(serde_json::json!({
        "fonte": fonte, "sintetico": sintetico,
        "janela_s": cfg.window_s,
        "colonias": colonies, "janelas": samples.len(), "classes": classes,
        "unidades": unidades, "regimes": regimes, "linhagens": linhagens,
        "folds_por_colonia": folds,
        "features": names.iter().zip(&groups).map(|(n, g)| serde_json::json!({"nome": n, "grupo": g})).collect::<Vec<_>>(),
        "ridge": ridge_metrics,
        "esn_ensemble": {"unidades": cfg.esn_units, "sementes": cfg.esn_seeds, "metricas": esn_metrics},
        "gp": {"metricas": gp_metrics, "incerteza_media": mean(&gp_uncertainty)},
        "hmm": hmm_report,
        "cusum": cusum_report(samples, slow_idx),
        "calibracao": {"brier_softmax_cru": ridge_metrics.brier, "brier_platt_oof": brier_platt},
        "conformal": conformal_report,
        "ablacao": ablation,
        "dl_especificacao": dl_spec(samples, cfg),
        "avisos": warnings,
    }))
}

pub fn evaluate_csv(path: &Path, cfg: &EvalConfig) -> anyhow::Result<serde_json::Value> {
    let rows = load_rows(path)?;
    let samples = build_windows(&rows, cfg.window_s);
    evaluate(&samples, cfg, &path.display().to_string(), false)
}

/// Demonstracao sintetica deterministica, sempre rotulada.
/// Vivo com rampa, oscilacao lenta, impedancia caindo e raio crescendo.
/// Controle com deriva e ambiente. Nao e dado de shiitake.
fn demo_rows() -> Vec<Row> {
    let mut rows = Vec::new();
    let mut rng = StdRng::seed_from_u64(42);
    for colony in 0..24usize {
        let vivo = colony % 2 == 0;
        let lote = colony / 6;
        for canal in 0..2usize {
            for step in 0..145usize {
                let t = step as f64 * 600.0;
                let h = t / 3600.0;
                let temp = 25.0 + 0.4 * (h / 6.0).sin() + rng.random_range(-0.1..0.1);
                let base = if vivo {
                    30.0 * (1.0 - (-h / 10.0).exp()) + 12.0 * (2.0 * std::f64::consts::PI * h / 7.0 + canal as f64).sin()
                        + if step % 37 == 20 { 60.0 } else { 0.0 }
                } else {
                    4.0 * (h / 12.0).sin() + 0.05 * h
                };
        rows.push(Row {
                    tempo_s: t, colonia: format!("col{colony:02}"),
                    unidade: format!("bloco{colony:02}"),
                    lote_inoculo: format!("inoc{lote}"), lote_substrato: format!("subs{lote}"),
                    semana: format!("sem{lote}"),
                    tratamento: if vivo { "vivo".into() } else { "sem_fungo".into() },
                    canal: format!("ch{canal}"), regime: "substrato_controlado".into(),
                    linhagem: "shiitake_demo".into(),
                    sinal_uv: base + canal as f64 * 3.0 + rng.random_range(-2.0..2.0),
                    temperatura_c: Some(temp), umidade: Some(85.0 + rng.random_range(-2.0..2.0)),
                    co2_ppm: Some(800.0 + rng.random_range(-40.0..40.0)), luz: Some(0.0),
                    impedancia_ohm: Some(if vivo { 200_000.0 * (-h / 18.0).exp() + 40_000.0 } else { 210_000.0 }),
                    raio_mm: Some(if vivo { 5.0 + 0.35 * h } else { 5.0 }),
                });
            }
        }
    }
    rows
}
pub fn evaluate_demo(cfg: &EvalConfig) -> anyhow::Result<serde_json::Value> {
    let rows = demo_rows();
    let samples = build_windows(&rows, cfg.window_s);
    evaluate(&samples, cfg, "demo sintetico deterministico", true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn demo_agrupado_sem_vazamento_e_metricas() {
        let cfg = EvalConfig::default();
        let rows = demo_rows();
        let samples = build_windows(&rows, cfg.window_s);
        assert_eq!(colony_label(&samples).len(), 24);
        let folds = grouped_folds(&samples, 5);
        let mut seen: Vec<String> = folds.iter().flatten().cloned().collect();
        seen.sort(); seen.dedup();
        assert_eq!(seen.len(), 24, "colonia repetida entre folds");
        let report = evaluate(&samples, &cfg, "teste", true).unwrap();
        let ba = report["ridge"]["balanced_accuracy"].as_f64().unwrap();
        assert!(ba > 0.8, "ridge sintetico fraco: {ba}");
        assert!(report["conformal"]["cobertura"].as_f64().unwrap() >= 0.8);
        assert_eq!(report["dl_especificacao"]["tcn_gru_elegivel"].as_bool(), Some(false));
        assert!(report["ablacao"]["rotulo_permutado_por_colonia"]["balanced_accuracy"]
            .as_f64().unwrap() < ba);
    }
    #[test] fn hmm_cusum_gp_e_conformal() {
        let seqs = vec![vec![-2.0, -1.8, -2.2, 2.0, 2.2, 1.8, 2.1],
                        vec![-1.9, -2.1, 1.9, 2.0, 2.3, -2.0, -1.7]];
        let hmm = Hmm::fit(&seqs, 2, 30);
        assert!(hmm.forward_loglik(&seqs[0]).is_finite());
        assert_eq!(hmm.viterbi(&seqs[0]).len(), seqs[0].len());
        let x: Vec<Vec<f64>> = (0..20).map(|i| vec![if i < 10 { -2.0 } else { 2.0 }]).collect();
        let y: Vec<String> = (0..20).map(|i| if i < 10 { "A".into() } else { "B".into() }).collect();
        let gp = GpClassifier::fit(&x, &y, &["A".into(), "B".into()]);
        let (scores, unc) = gp.predict(&[2.0]);
        assert!(scores[1] > scores[0]); assert!((0.0..=1.0).contains(&unc));
    }
    #[test] fn contrato_csv_exige_colunas() {
        let dir = std::env::temp_dir().join("mycelium_shiitake_contrato.csv");
        std::fs::write(&dir, "tempo_s,sinal_uv\n0,1\n").unwrap();
        let err = load_rows(&dir).unwrap_err().to_string();
        assert!(err.contains("coluna obrigatoria"), "{err}");
        let _ = std::fs::remove_file(dir);
    }
}
