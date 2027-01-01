// ─── Interpretação: gerador de relatório descritivo ────
//
// Gera um relatório a partir das features extraídas do sinal
// e da classificação fornecida pelo modelo treinado pelo
// usuário. NENHUMA descrição é hardcoded — o modelo aprende
// o que o usuário ensina.
//
// "O micélio não sabe o que é 'estresse hídrico'. Quem sabe
//  é você, depois de fazer o experimento."
//
// kyun~ (som de feature sendo medida)

#[derive(Clone, Debug)]
pub struct SignalFeatures {
    pub dominant_freq: f64,
    pub mean_amplitude: f64,
    pub peak_amplitude: f64,
    pub spike_rate: f64,
    pub spectral_centroid: f64,
    pub spectral_entropy: f64,
    pub burst_index: f64,
    pub coherence: f64,
}

impl Default for SignalFeatures {
    fn default() -> Self {
        Self {
            dominant_freq: 8.0, mean_amplitude: 15.0, peak_amplitude: 45.0,
            spike_rate: 2.5, spectral_centroid: 12.0, spectral_entropy: 0.4,
            burst_index: 0.15, coherence: 0.78,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ImageFeatures {
    pub mycelium_density: f64,
    pub hyphal_width: f64,
    pub branching_frequency: f64,
    pub color_variance: f64,
}

impl Default for ImageFeatures {
    fn default() -> Self {
        Self {
            mycelium_density: 0.65, hyphal_width: 3.2, branching_frequency: 12.0,
            color_variance: 0.3,
        }
    }
}

// ─── Relatório gerado a partir de features + label ─────

#[derive(Clone, Debug)]
pub struct Report {
    pub class_label: String,
    pub confidence: f64,
    pub observations: Vec<String>,
    pub summary: String,
}

pub fn generate_report(
    signal: &SignalFeatures,
    _image: &ImageFeatures,
    class_label: &str,
    confidence: f64,
) -> Report {
    let mut obs: Vec<String> = Vec::new();

    // Observações puramente descritivas, sem atribuir significado
    obs.push(format!(
        "Frequência dominante: {:.1} Hz | Amplitude média: {:.1} µV (pico {:.1} µV)",
        signal.dominant_freq, signal.mean_amplitude, signal.peak_amplitude,
    ));
    obs.push(format!(
        "Spike rate: {:.1}/s | Entropia espectral: {:.3} | Burst index: {:.2}",
        signal.spike_rate, signal.spectral_entropy, signal.burst_index,
    ));
    obs.push(format!(
        "Coerência: {:.2} | Centroide espectral: {:.1} Hz",
        signal.coherence, signal.spectral_centroid,
    ));

    let summary = format!(
        "Sinal classificado como '{}' (confiança {:.1}%) pelo modelo treinado com dados do usuário. \
         Frequência na faixa de {:.0} Hz com amplitude de {:.0} µV, taxa de disparos de {:.1}/s. \
         {}",
        class_label, confidence * 100.0,
        signal.dominant_freq, signal.mean_amplitude, signal.spike_rate,
        if signal.burst_index > 0.3 { "Bursting presente." } else { "Sem bursting significativo." }
    );

    Report { class_label: class_label.to_string(), confidence, observations: obs, summary }
}

// ─── ImageFeatures a partir de PNG real ──────────────────
// Métricas geométricas simples e auditáveis sobre luminância:
// densidade por limiar de Otsu, largura média de corridas horizontais
// do primeiro plano, ramificação por vizinhos em esqueleto aproximado
// e variância de cor RGB normalizada. Não é segmentação biológica
// validada. Foto microscópica real continua exigindo calibração.
pub fn image_features_from_png(path: &std::path::Path) -> anyhow::Result<ImageFeatures> {
    let img = image::open(path)?;
    Ok(image_features_from_image(&img))
}
#[cfg(test)]
pub fn image_features_from_png_bytes(bytes: &[u8]) -> anyhow::Result<ImageFeatures> {
    let img = image::load_from_memory(bytes)?;
    Ok(image_features_from_image(&img))
}
pub fn image_features_from_image(img: &image::DynamicImage) -> ImageFeatures {
    let rgb = img.to_rgb8();
    let gray = img.to_luma8();
    let (w, h) = (gray.width() as usize, gray.height() as usize);
    if w == 0 || h == 0 { return ImageFeatures { mycelium_density: 0.0, hyphal_width: 0.0, branching_frequency: 0.0, color_variance: 0.0 }; }
    let mut hist = [0usize; 256];
    for p in gray.pixels() { hist[p[0] as usize] += 1; }
    let total = (w*h) as f64;
    let sum: f64 = hist.iter().enumerate().map(|(i,&c)| i as f64*c as f64).sum();
    let (mut sum_bg, mut weight_bg, mut best, mut threshold) = (0.0, 0usize, -1.0, 127u8);
    for (i,&c) in hist.iter().enumerate() {
        weight_bg += c;
        if weight_bg == 0 { continue; }
        let weight_fg = w*h - weight_bg;
        if weight_fg == 0 { break; }
        sum_bg += i as f64*c as f64;
        let mean_bg = sum_bg/weight_bg as f64;
        let mean_fg = (sum-sum_bg)/weight_fg as f64;
        let between = weight_bg as f64*weight_fg as f64*(mean_bg-mean_fg).powi(2);
        if between > best { best = between; threshold = i as u8; }
    }
    // Primeiro plano é o lado minoritário do limiar, para fundo claro ou escuro.
    let dark = hist[..=threshold as usize].iter().sum::<usize>();
    let foreground_is_dark = dark <= w*h/2;
    let is_fg = |x: usize, y: usize| {
        let v = gray.get_pixel(x as u32, y as u32)[0];
        if foreground_is_dark { v <= threshold } else { v > threshold }
    };
    let mut fg = 0usize;
    let mut run_total = 0usize;
    let mut runs = 0usize;
    for y in 0..h {
        let mut run = 0usize;
        for x in 0..w {
            if is_fg(x,y) { fg += 1; run += 1; }
            else if run > 0 { run_total += run; runs += 1; run = 0; }
        }
        if run > 0 { run_total += run; runs += 1; }
    }
    let density = fg as f64/total;
    let hyphal_width = if runs > 0 { run_total as f64/runs as f64 } else { 0.0 };
    // Ramificação aproximada: pixel de primeiro plano com pelo menos
    // três vizinhos de primeiro plano em cruz, por mil pixels de área.
    let mut branch_points = 0usize;
    for y in 1..h.saturating_sub(1) {
        for x in 1..w.saturating_sub(1) {
            if !is_fg(x,y) { continue; }
            let neighbors = [(x-1,y),(x+1,y),(x,y-1),(x,y+1)].iter().filter(|&&(nx,ny)| is_fg(nx,ny)).count();
            if neighbors >= 3 { branch_points += 1; }
        }
    }
    let branching_frequency = branch_points as f64*1000.0/total;
    let mut mean = [0.0;3];
    for p in rgb.pixels() { for c in 0..3 { mean[c] += p[c] as f64; } }
    for m in &mut mean { *m /= total; }
    let mut var = 0.0;
    for p in rgb.pixels() { for c in 0..3 { var += (p[c] as f64-mean[c]).powi(2); } }
    let color_variance = (var/(total*3.0))/(255.0*255.0);
    ImageFeatures { mycelium_density: density, hyphal_width, branching_frequency, color_variance }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn image_features_png_sintetica_declarada() {
        // Fixture sintética: fundo branco, cruz escura de largura 3.
        let mut img = image::RgbImage::from_pixel(64, 64, image::Rgb([255,255,255]));
        for y in 0..64 { for x in 31..34 { img.put_pixel(x,y,image::Rgb([20,60,30])); } }
        for x in 0..64 { for y in 31..34 { img.put_pixel(x,y,image::Rgb([20,60,30])); } }
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(img).write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        let f = image_features_from_png_bytes(bytes.get_ref()).unwrap();
        assert!(f.mycelium_density > 0.05 && f.mycelium_density < 0.15, "{f:?}");
        assert!(f.hyphal_width > 1.0);
        assert!(f.branching_frequency > 0.0);
        assert!(f.color_variance > 0.0);
    }
}
