use candle_core::{Device, Tensor};
use crate::rc::Reservoir;
use crate::cnn::RcCnnReadout;
use crate::classify::{RawSegment, ClassifiedSegment, features_to_vec, extract_features_opts_fs};
use crate::interpret::generate_report;
use crate::learn::{RidgeClassifier, RandomForest, SvmClassifier};

#[derive(Clone, Copy, PartialEq)]
pub enum PipelineMode {
    Classical,
    Reservoir,
    Cnn,
    RandomForest,
    Svm,
}

pub struct Pipeline {
    pub mode: PipelineMode,
    pub device: Device,
    pub reservoir: Option<Reservoir>,
    pub n_reservoir: usize,
    pub spectral_radius: f64,
    pub leak_rate: f64,
    pub ridge_lambda: f64,
    pub classifier: RidgeClassifier,
    pub rf: RandomForest,
    pub svm: SvmClassifier,
    pub svm_cost: f64,
    pub svm_gamma: f64,
    pub cnn: Option<RcCnnReadout>,
    pub cnn_lr: f64,
    pub cnn_epochs: usize,
    pub conv1_channels: usize,
    pub conv2_channels: usize,
    pub kernel_size: usize,
    pub wavelet_threshold: f64,
    pub sample_rate_hz: f64,
    pub cnn_dropout: f64,
    pub cancelled: bool,
    pub classes: Vec<String>,
    pub trained: bool,
}

fn nearest_square(n: usize) -> usize {
    let s = (n as f64).sqrt().round() as usize;
    if s * s >= n { s * s } else { (s + 1) * (s + 1) }
}

impl Pipeline {
    // Base única: defaults compartilhados, construtores só ajustam o que muda por modo.
    fn base(mode: PipelineMode) -> Self {
        Self {
            mode,
            device: Device::Cpu,
            reservoir: None,
            n_reservoir: 100,
            spectral_radius: 0.9,
            leak_rate: 0.3,
            ridge_lambda: 1e-3,
            classifier: RidgeClassifier::new(1e-3),
            rf: RandomForest::new(50, 6),
            svm: SvmClassifier::new(1.0, 0.1),
            svm_cost: 1.0,
            svm_gamma: 0.1,
            cnn: None,
            cnn_lr: 0.001,
            cnn_epochs: 50,
            conv1_channels: 32,
            conv2_channels: 64,
            kernel_size: 3,
            wavelet_threshold: 0.5,
            sample_rate_hz: 1000.0,
            cnn_dropout: 0.0,
            cancelled: false,
            classes: Vec::new(),
            trained: false,
        }
    }

    pub fn classical(ridge_lambda: f64) -> Self {
        let mut p = Self::base(PipelineMode::Classical);
        p.ridge_lambda = ridge_lambda;
        p.classifier = RidgeClassifier::new(ridge_lambda.max(1e-8));
        p
    }

    pub fn reservoir(n_reservoir: usize, spectral_radius: f64, leak_rate: f64, ridge_lambda: f64) -> Self {
        let device = Device::Cpu;
        let reservoir = Reservoir::new(1, n_reservoir, spectral_radius, leak_rate, &device);
        let reservoir = match reservoir {
            Ok(r) => Some(r),
            Err(e) => {
                eprintln!("Erro ao criar reservoir: {}", e);
                None
            }
        };
        let mut p = Self::base(PipelineMode::Reservoir);
        p.reservoir = reservoir;
        p.n_reservoir = n_reservoir;
        p.spectral_radius = spectral_radius;
        p.leak_rate = leak_rate;
        p.ridge_lambda = ridge_lambda;
        p.classifier = RidgeClassifier::new(ridge_lambda.max(1e-8));
        p
    }

    #[allow(clippy::too_many_arguments)]
    pub fn cnn(n_reservoir: usize, spectral_radius: f64, leak_rate: f64, lr: f64, epochs: usize,
               conv1_ch: usize, conv2_ch: usize, kernel: usize) -> Self {
        let device = Device::Cpu;
        let n_sq = nearest_square(n_reservoir);
        if n_sq != n_reservoir {
            eprintln!("Ajustando n_reservoir de {} para {} (quadrado perfeito)", n_reservoir, n_sq);
        }
        let reservoir = Reservoir::new(1, n_sq, spectral_radius, leak_rate, &device);
        let reservoir = match reservoir {
            Ok(r) => Some(r),
            Err(e) => {
                eprintln!("Erro ao criar reservoir: {}", e);
                None
            }
        };
        let mut p = Self::base(PipelineMode::Cnn);
        p.reservoir = reservoir;
        p.n_reservoir = n_sq;
        p.spectral_radius = spectral_radius;
        p.leak_rate = leak_rate;
        p.ridge_lambda = 1e-3;
        p.classifier = RidgeClassifier::new(1.0);
        p.cnn_lr = lr;
        p.cnn_epochs = epochs;
        p.conv1_channels = conv1_ch;
        p.conv2_channels = conv2_ch;
        p.kernel_size = kernel;
        p
    }

    pub fn random_forest(n_estimators: usize, max_depth: usize) -> Self {
        let mut p = Self::base(PipelineMode::RandomForest);
        p.ridge_lambda = 0.0;
        p.classifier = RidgeClassifier::new(1.0);
        p.rf = RandomForest::new(n_estimators, max_depth);
        p
    }

    pub fn svm(cost: f64, gamma: f64) -> Self {
        let mut p = Self::base(PipelineMode::Svm);
        p.svm_cost = cost.max(1e-6);
        p.svm_gamma = gamma.max(1e-9);
        p.svm = SvmClassifier::new(p.svm_cost, p.svm_gamma);
        p
    }

    pub fn extract_features(&self, signal: &[f64]) -> Vec<f64> {
        let thr = if self.wavelet_threshold > 0.01 { Some(self.wavelet_threshold) } else { None };
        match self.mode {
            PipelineMode::Classical | PipelineMode::RandomForest | PipelineMode::Svm => {
                let sf = extract_features_opts_fs(signal, thr, self.sample_rate_hz);
                features_to_vec(&sf)
            }
            PipelineMode::Reservoir | PipelineMode::Cnn => {
                let sf = extract_features_opts_fs(signal, thr, self.sample_rate_hz);
                let mut feat = features_to_vec(&sf);
                if let Some(ref res) = self.reservoir {
                    if let Ok(state) = self.run_reservoir_pooled(signal, res) { feat.extend(state); }
                    else { feat.extend(vec![0.0; self.n_reservoir * 2]); }
                }
                feat
            }
        }
    }

    fn run_reservoir(&self, signal: &[f64], reservoir: &Reservoir) -> anyhow::Result<Vec<f64>> {
        let n = signal.len();
        if n < 2 { return Ok(vec![0.0; self.n_reservoir]); }

        let mut sorted = signal.to_vec(); sorted.sort_by(|a,b| a.partial_cmp(b).unwrap());
        let med = sorted[n/2];
        let mut dev: Vec<f64> = signal.iter().map(|v| (v-med).abs()).collect(); dev.sort_by(|a,b| a.partial_cmp(b).unwrap());
        let scale = (1.4826 * dev[n/2]).max(1.0);
        let mut inputs = Vec::with_capacity(n);
        for &s in signal {
            let v = ((s - med) / scale).clamp(-5.0, 5.0) * 0.2;
            let t = Tensor::new(&[v as f32], &self.device)?.reshape(&[1, 1])?;
            inputs.push(t);
        }

        let states = reservoir.run(&inputs)?;
        if states.is_empty() { return Ok(vec![0.0; self.n_reservoir]); }

        let final_state = states.last().unwrap();
        let data: Vec<f32> = final_state.flatten_all()?.to_vec1()?;
        Ok(data.iter().map(|&x| x as f64).collect())
    }

    fn run_reservoir_pooled(&self, signal: &[f64], reservoir: &Reservoir) -> anyhow::Result<Vec<f64>> {
        let n = signal.len();
        if n < 2 { return Ok(vec![0.0; self.n_reservoir * 2]); }
        let mut sorted = signal.to_vec(); sorted.sort_by(|a,b| a.partial_cmp(b).unwrap());
        let med = sorted[n/2];
        let mut dev: Vec<f64> = signal.iter().map(|v| (v-med).abs()).collect(); dev.sort_by(|a,b| a.partial_cmp(b).unwrap());
        let scale = (1.4826 * dev[n/2]).max(1.0);
        let mut inputs = Vec::with_capacity(n);
        for &v in signal {
            let x = ((v - med) / scale).clamp(-5.0, 5.0) * 0.2;
            inputs.push(Tensor::new(&[x as f32], &self.device)?.reshape(&[1, 1])?);
        }
        let states = reservoir.run(&inputs)?;
        let mut mean = vec![0.0; self.n_reservoir];
        for st in &states {
            let data: Vec<f32> = st.flatten_all()?.to_vec1()?;
            for (m, v) in mean.iter_mut().zip(&data) { *m += *v as f64; }
        }
        if !states.is_empty() { for m in &mut mean { *m /= states.len() as f64; } }
        let final_state: Vec<f32> = states.last().unwrap().flatten_all()?.to_vec1()?;
        let mut out: Vec<f64> = final_state.iter().map(|v| *v as f64).collect();
        out.extend(mean);
        Ok(out)
    }

    pub fn train(&mut self, segments: &[RawSegment]) {
        self.cancelled = false;
        self.trained = false;
        self.classes.clear();
        self.cnn = None;
        let labeled: Vec<_> = segments.iter()
            .filter(|s| !s.ground_truth.is_empty()).collect();

        if labeled.is_empty() { return; }

        match self.mode {
            PipelineMode::Classical | PipelineMode::Reservoir => {
                let feats: Vec<Vec<f64>> = labeled.iter()
                    .map(|s| self.extract_features(&s.signal)).collect();
                let labels: Vec<String> = labeled.iter()
                    .map(|s| s.ground_truth.clone()).collect();
                self.classifier.fit(&feats, &labels);
                self.classes = self.classifier.classes.clone();
                self.trained = true;
            }
            PipelineMode::RandomForest => {
                let feats: Vec<Vec<f64>> = labeled.iter()
                    .map(|s| self.extract_features(&s.signal)).collect();
                let labels: Vec<String> = labeled.iter()
                    .map(|s| s.ground_truth.clone()).collect();
                self.rf.fit(&feats, &labels);
                self.classes = self.rf.classes.clone();
                self.trained = true;
            }
            PipelineMode::Svm => {
                let feats: Vec<Vec<f64>> = labeled.iter()
                    .map(|s| self.extract_features(&s.signal)).collect();
                let labels: Vec<String> = labeled.iter()
                    .map(|s| s.ground_truth.clone()).collect();
                self.svm = SvmClassifier::new(self.svm_cost, self.svm_gamma);
                self.svm.fit(&feats, &labels);
                self.classes = self.svm.classes.clone();
                self.trained = self.svm.trained;
            }
            PipelineMode::Cnn => {
                // classifier do fallback e CNN usam o mesmo vetor (features + reservoir),
                // igual ao predict().
                let feats: Vec<Vec<f64>> = labeled.iter()
                    .map(|s| self.extract_features(&s.signal)).collect();
                let labels: Vec<String> = labeled.iter()
                    .map(|s| s.ground_truth.clone()).collect();

                self.classifier.fit(&feats, &labels);
                self.classes = self.classifier.classes.clone();

                if let Some(ref res) = self.reservoir {
                    let grid = (self.n_reservoir as f64).sqrt().ceil() as usize;
                    let n_classes = self.classes.len();
                    if n_classes < 2 { return; }

                    match RcCnnReadout::new(n_classes, grid, self.conv1_channels, self.conv2_channels, self.kernel_size, self.cnn_dropout, &self.device) {
                        Ok(cnn) => {
                            let mut cnn = cnn;
                            let mut states = Vec::new();
                            let mut targets = Vec::new();
                            for seg in labeled.iter() {
                                if self.cancelled { return; }
                                if let Ok(state) = self.run_reservoir(&seg.signal, res)
                                    && let Ok(t) = Self::state_to_cnn_input(&state, grid, &self.device) {
                                        states.push(t);
                                        let label_idx = self.classes.iter()
                                            .position(|c| c == &seg.ground_truth).unwrap_or(0);
                                        targets.push(label_idx as u32);
                                    }
                            }
                            if !states.is_empty() {
                                match cnn.train(&states, &targets, self.cnn_epochs, self.cnn_lr) {
                                    Ok(_) => {
                                        self.cnn = Some(cnn);
                                        self.trained = true;
                                    }
                                    Err(e) => eprintln!("CNN train error: {}", e),
                                }
                            }
                        }
                        Err(e) => eprintln!("CNN create error: {}", e),
                    }
                }
            }
        }
    }

    pub fn predict(&self, signal: &[f64]) -> (String, f64) {
        match self.mode {
            PipelineMode::Cnn => {
                if let Some(ref cnn) = self.cnn
                    && let Some(ref res) = self.reservoir
                        && let Ok(state) = self.run_reservoir(signal, res) {
                            let grid = (self.n_reservoir as f64).sqrt().ceil() as usize;
                            if let Ok(input) = Self::state_to_cnn_input(&state, grid, &self.device)
                                && let Ok(logits) = cnn.forward(&input)
                                    && let Ok(pred) = cnn.predict(logits.clone())
                                        && pred < self.classes.len() {
                                            let vals: Vec<f32> = logits.flatten_all().and_then(|t| t.to_vec1()).unwrap_or_default();
                                            let max = vals.iter().cloned().fold(f32::NEG_INFINITY,f32::max);
                                            let den: f32 = vals.iter().map(|v| (*v-max).exp()).sum();
                                            let conf = if den>0.0 && pred<vals.len() { ((vals[pred]-max).exp()/den) as f64 } else {0.0};
                                            return (self.classes[pred].clone(), conf);
                                        }
                        }
                let feat = self.extract_features(signal);
                self.classifier.predict(&feat)
            }
            PipelineMode::Classical | PipelineMode::Reservoir => {
                let feat = self.extract_features(signal);
                self.classifier.predict(&feat)
            }
            PipelineMode::RandomForest => {
                let feat = self.extract_features(signal);
                self.rf.predict(&feat)
            }
            PipelineMode::Svm => {
                let feat = self.extract_features(signal);
                self.svm.predict(&feat)
            }
        }
    }

    fn state_to_cnn_input(state: &[f64], grid: usize, device: &Device) -> anyhow::Result<Tensor> {
        let side = grid.max(4);
        let needed = side * side;
        let flat: Vec<f32> = if state.len() >= needed {
            state[..needed].iter().map(|&x| x as f32).collect()
        } else {
            let mut v: Vec<f32> = state.iter().map(|&x| x as f32).collect();
            v.resize(needed, 0.0);
            v
        };
        let t = Tensor::from_slice(&flat, (1, 1, side, side), device)?;
        Ok(t)
    }

    pub fn classify(&self, segments: &[RawSegment]) -> Vec<ClassifiedSegment> {
        segments.iter().map(|seg| {
            let (pred, conf) = self.predict(&seg.signal);
            let feat_signal = seg.features.clone(); debug_assert!(seg.end_idx >= seg.start_idx);
            let gt = if seg.ground_truth.is_empty() { &pred } else { &seg.ground_truth };
            ClassifiedSegment {
                time_start: seg.time_start,
                time_end: seg.time_end,
                predicted_class: pred.clone(),
                confidence: conf,
                ground_truth: seg.ground_truth.clone(),
                correct: pred == *gt,
                report: generate_report(&feat_signal, &seg.image_path.as_deref()
                    .and_then(|path| crate::interpret::image_features_from_png(std::path::Path::new(path)).ok())
                    .unwrap_or_default(), &pred, conf),
            }
        }).collect()
    }

    pub fn accuracy(&self, segments: &[ClassifiedSegment]) -> f64 {
        let labeled = segments.iter().filter(|s| !s.ground_truth.is_empty()).count();
        let correct = segments.iter().filter(|s| s.correct && !s.ground_truth.is_empty()).count();
        if labeled > 0 { correct as f64 / labeled as f64 } else { 0.0 }
    }

    pub fn summary(&self) -> String {
        match self.mode {
            PipelineMode::Classical => "Clássico (STFT + Ridge)".into(),
            PipelineMode::Reservoir => format!("Reservoir (ESN {} λ={:.0e})", self.n_reservoir, self.ridge_lambda),
            PipelineMode::Cnn => format!("CNN (ESN {} → {}:{} k{})", self.n_reservoir, self.conv1_channels, self.conv2_channels, self.kernel_size),
            PipelineMode::RandomForest => format!("RF ({} trees)", self.rf.n_estimators),
            PipelineMode::Svm => format!("SVM RBF (C={} gamma={} vetores={})", self.svm_cost, self.svm_gamma, self.svm.support_vector_count()),
        }
    }

    pub fn temporal_cv(&mut self, segments: &[RawSegment], n_folds: usize) -> Vec<f64> {
        let labeled: Vec<_> = segments.iter()
            .filter(|s| !s.ground_truth.is_empty()).collect();
        if labeled.len() < n_folds + 1 { return Vec::new(); }

        // Sort by time
        let mut sorted: Vec<&RawSegment> = labeled.to_vec();
        sorted.sort_by(|a, b| a.time_start.partial_cmp(&b.time_start).unwrap());

        let fold_size = sorted.len() / n_folds;
        let mut accs = Vec::new();

        for fold in 0..n_folds {
            let test_start = fold * fold_size;
            let test_end = (fold + 1) * fold_size;

            // Expanding window: treino so no passado, com purge/embargo de 1 segmento.
            let train_end = test_start.saturating_sub(1);
            let train_segs: Vec<RawSegment> = sorted[..train_end].iter()
                .filter(|s| s.end_idx < sorted[test_start].start_idx || s.time_end < sorted[test_start].time_start)
                .map(|s| (*s).clone())
                .collect();
            let test_segs: Vec<RawSegment> = sorted[test_start..test_end].iter()
                .map(|s| (*s).clone())
                .collect();

            if train_segs.is_empty() || test_segs.is_empty() { continue; }

            self.train(&train_segs);
            if self.trained {
                let classified = self.classify(&test_segs);
                let acc = self.accuracy(&classified);
                accs.push(acc);
            }
        }

        accs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interpret::SignalFeatures;
    fn synthetic_segments() -> Vec<RawSegment> {
        let classes = [("Vegetativo",5.0,18.0),("EstresseHidrico",30.0,8.0),("Senescencia",2.0,4.0)];
        let mut out = Vec::new();
        for rep in 0..4 {
            for (label,freq,amp) in classes {
                let signal: Vec<f64> = (0..4000).map(|i| {
                    amp*(2.0*std::f64::consts::PI*freq*i as f64/1000.0 + rep as f64*0.3).sin()
                }).collect();
                out.push(RawSegment { start_idx:0,end_idx:4000,time_start:0.0,time_end:4000.0,
                    features: SignalFeatures::default(), signal, ground_truth: label.into(), image_path: None });
            }
        }
        out
    }
    #[test] fn todos_os_modos_treinam_sintetico() {
        let segs = synthetic_segments();
        let mut pipes = vec![
            Pipeline::classical(1e-3),
            Pipeline::reservoir(36,0.9,0.3,1e-3),
            Pipeline::random_forest(20,5),
            Pipeline::svm(10.0,0.05),
        ];
        for pipe in &mut pipes {
            pipe.train(&segs);
            assert!(pipe.trained, "{}", pipe.summary());
            let classified = pipe.classify(&segs);
            assert_eq!(classified.len(), segs.len());
            assert!(pipe.accuracy(&classified) >= 0.5, "{} acc {}", pipe.summary(), pipe.accuracy(&classified));
        }
        let mut cnn = Pipeline::cnn(36,0.9,0.3,0.01,2,4,8,3);
        cnn.train(&segs);
        assert!(cnn.trained, "CNN nao treinou");
        assert_eq!(cnn.classify(&segs[..1]).len(), 1);
    }
}
