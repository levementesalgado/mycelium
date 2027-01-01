use candle_core::{Device, Tensor, DType};
use candle_nn::*;

pub struct RcCnnReadout {
    conv1: Conv2d,
    conv2: Conv2d,
    dropout: Option<Dropout>,
    fc: Linear,
    varmap: VarMap,
    n_classes: usize,
    grid: usize,
    conv2_ch: usize,
    after: usize,
}

impl RcCnnReadout {
    pub fn new(n_classes: usize, grid: usize, conv1_ch: usize, conv2_ch: usize, kernel: usize, dropout_rate: f64, device: &Device) -> anyhow::Result<Self> {
        let varmap = VarMap::new();
        let vs = VarBuilder::from_varmap(&varmap, DType::F32, device);

        let conv1 = conv2d(1, conv1_ch, kernel, Conv2dConfig::default(), vs.pp("conv1"))?;
        let conv2 = conv2d(conv1_ch, conv2_ch, kernel, Conv2dConfig::default(), vs.pp("conv2"))?;
        let after = (grid + 2).saturating_sub(2 * kernel);
        let flat = conv2_ch * after * after;
        let fc = linear(flat, n_classes, vs.pp("fc"))?;
        let dropout = if dropout_rate > 0.0 { Some(Dropout::new(dropout_rate as f32)) } else { None };

        Ok(Self { conv1, conv2, dropout, fc, varmap, n_classes, grid, conv2_ch, after })
    }

    pub fn forward(&self, input: &Tensor) -> anyhow::Result<Tensor> { self.forward_mode(input,false) }
    pub fn forward_mode(&self, input: &Tensor, training: bool) -> anyhow::Result<Tensor> {
        let x = self.conv1.forward(input)?;
        let x = x.relu()?;
        let x = self.conv2.forward(&x)?;
        let x = x.relu()?;
        let x = if let Some(ref d) = self.dropout { d.forward(&x, training)? } else { x };
        let x = x.reshape(&[1, self.conv2_ch * self.after * self.after])?;
        let x = self.fc.forward(&x)?;
        Ok(x)
    }

    pub fn train(&mut self, states: &[Tensor], targets: &[u32], n_epochs: usize, lr: f64) -> anyhow::Result<()> {
        if states.is_empty() || targets.is_empty() { return Ok(()); }

        let mut opt = AdamW::new_lr(self.varmap.all_vars(), lr)?;
        let n = states.len();

        for _epoch in 0..n_epochs {
            let mut total_loss = 0.0f32;

            for i in 0..n {
                let logits = self.forward_mode(&states[i], true)?;
                let target = Tensor::new(&[targets[i]], states[i].device())?;
                let loss_val = loss::cross_entropy(&logits, &target)?;

                let grads = loss_val.backward()?;
                opt.step(&grads)?;

                total_loss += loss_val.to_vec0::<f32>()?;
            }

            let avg = total_loss / n as f32;
            if avg < 0.01 { break; }
        }

        Ok(())
    }

    pub fn predict(&self, logits: Tensor) -> anyhow::Result<usize> {
        debug_assert!(self.grid > 0 && self.n_classes > 0);
        let data: Vec<f32> = logits.squeeze(0)?.to_vec1()?;
        let best = data.iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
            .map(|(i, _)| i)
            .unwrap_or(0);
        Ok(best)
    }
}
