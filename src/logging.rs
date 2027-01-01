// Logging de experimento longo.
// Com feature hdf5-log grava HDF5 de verdade. Sem feature grava JSONL
// com o mesmo conteúdo e avisa no retorno, sem fingir HDF5.
use crate::acquisition::Sample;
use std::io::Write;
use std::path::{Path, PathBuf};

pub struct LogResult { pub path: PathBuf, pub format: &'static str, pub samples: usize }

pub fn write_experiment_log(path: &Path, samples: &[Sample], label: &str) -> anyhow::Result<LogResult> {
    #[cfg(feature = "hdf5-log")]
    {
        let file = hdf5::File::create(path)?;
        let times: Vec<f64> = samples.iter().map(|s| s.time_ms).collect();
        let signals: Vec<f64> = samples.iter().map(|s| s.signal_uv).collect();
        file.new_dataset::<f64>().shape(times.len()).create("time_ms")?.write_raw(&times)?;
        file.new_dataset::<f64>().shape(signals.len()).create("signal_uV")?.write_raw(&signals)?;
        let label_ds = file.new_dataset::<hdf5::types::VarLenUnicode>().shape(1).create("label")?;
        label_ds.write_raw(&[hdf5::types::VarLenUnicode::from_ascii(label)?])?;
        return Ok(LogResult { path: path.to_path_buf(), format: "hdf5", samples: samples.len() });
    }
    #[cfg(not(feature = "hdf5-log"))]
    {
        let fallback = if path.extension().is_some_and(|e| e == "h5" || e == "hdf5") {
            path.with_extension("jsonl")
        } else { path.to_path_buf() };
        let mut file = std::fs::File::create(&fallback)?;
        writeln!(file, "{}", serde_json::json!({"format":"mycelium-jsonl-fallback","label":label,"samples":samples.len(),"note":"compile com --features hdf5-log para HDF5"}))?;
        for s in samples {
            writeln!(file, "{}", serde_json::json!({"time_ms":s.time_ms,"signal_uV":s.signal_uv,"label":label}))?;
        }
        Ok(LogResult { path: fallback, format: "jsonl-fallback", samples: samples.len() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn log_fallback_ou_hdf5() {
        let dir = std::env::temp_dir().join(format!("mycelium-log-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let samples = vec![Sample { time_ms: 0.0, signal_uv: 1.0 }, Sample { time_ms: 1.0, signal_uv: 2.0 }];
        let r = write_experiment_log(&dir.join("exp.h5"), &samples, "sintetico").unwrap();
        assert_eq!(r.samples, 2);
        assert!(r.path.exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}
