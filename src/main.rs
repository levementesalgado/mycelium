// mycelium-net: núcleo Rust científico e CLI.
// Interface gráfica: Java Swing Metal em swing/MyceliumSwing.java.
// Sem egui. Um comando: ./run.sh
mod acquisition;
mod bench;
mod classify;
mod cnn;
mod interpret;
mod learn;
mod logging;
mod longseries;
mod mqtt;
mod pipeline;
mod protocolo;
mod rag;
mod rc;
mod shiitake;
mod signal;

use acquisition::{MockSource, SampleSource};
use pipeline::{Pipeline, PipelineMode};
use std::path::{Path, PathBuf};

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}
fn arg_f64(args: &[String], name: &str, default: f64) -> f64 {
    arg_value(args, name).and_then(|v| v.parse().ok()).unwrap_or(default)
}
fn arg_usize(args: &[String], name: &str, default: usize) -> usize {
    arg_value(args, name).and_then(|v| v.parse().ok()).unwrap_or(default)
}
fn mode_from(args: &[String]) -> PipelineMode {
    match arg_value(args, "--mode").as_deref() {
        Some("reservoir") => PipelineMode::Reservoir,
        Some("cnn") => PipelineMode::Cnn,
        Some("rf" | "random_forest" | "randomforest") => PipelineMode::RandomForest,
        Some("svm") => PipelineMode::Svm,
        _ => PipelineMode::Classical,
    }
}
fn make_pipeline(args: &[String]) -> Pipeline {
    let mut pipe = match mode_from(args) {
        PipelineMode::Classical => Pipeline::classical(arg_f64(args, "--lambda", 0.001)),
        PipelineMode::Reservoir => Pipeline::reservoir(
            arg_usize(args, "--n", 100), arg_f64(args, "--sr", 0.9),
            arg_f64(args, "--leak", 0.3), arg_f64(args, "--lambda", 0.001)),
        PipelineMode::Cnn => Pipeline::cnn(
            arg_usize(args, "--n", 100), arg_f64(args, "--sr", 0.9), arg_f64(args, "--leak", 0.3),
            arg_f64(args, "--lr", 0.001), arg_usize(args, "--epochs", 50),
            arg_usize(args, "--conv1", 32), arg_usize(args, "--conv2", 64), arg_usize(args, "--kernel", 3)),
        PipelineMode::RandomForest => Pipeline::random_forest(
            arg_usize(args, "--trees", 50), arg_usize(args, "--depth", 6)),
        PipelineMode::Svm => Pipeline::svm(arg_f64(args, "--cost", 1.0), arg_f64(args, "--gamma", 0.1)),
    };
    pipe.wavelet_threshold = arg_f64(args, "--wthresh", 0.5);
    pipe.sample_rate_hz = arg_f64(args, "--sample-rate", 1000.0).max(0.001);
    pipe.cnn_dropout = arg_f64(args, "--dropout", 0.0);
    pipe
}
fn load(path: &Path) -> anyhow::Result<Vec<classify::RawSegment>> {
    if path.as_os_str() == "-" {
        use std::io::Read;
        let mut data = String::new();
        std::io::stdin().read_to_string(&mut data)?;
        classify::load_csv_from_str(&data)
    } else if path.is_dir() { classify::load_experiment(path) } else { classify::load_csv(path) }
}
fn export_csv(path: &Path, segments: &[classify::ClassifiedSegment]) -> anyhow::Result<()> {
    let mut w = csv::Writer::from_path(path)?;
    w.write_record(["time_start_ms", "time_end_ms", "predicted_class", "ground_truth", "confidence", "correct"])?;
    for s in segments {
        w.write_record([s.time_start.to_string(), s.time_end.to_string(), s.predicted_class.clone(),
            s.ground_truth.clone(), s.confidence.to_string(), s.correct.to_string()])?;
    }
    w.flush()?; Ok(())
}
fn print_results(path: &Path, pipe: &Pipeline, segments: &[classify::ClassifiedSegment]) {
    println!("Mycelium-Net classificacao");
    println!("Arquivo: {}", path.display());
    println!("Modo: {}", pipe.summary());
    println!("Segmentos: {} ({} classes)", segments.len(), pipe.classes.len());
    println!("Acuracia: {:.1}%", pipe.accuracy(segments) * 100.0);
    for seg in segments {
        println!("  [{:.1}s-{:.1}s] pred: {:<24} gt: {:<24} conf: {:.1}%  {}",
            seg.time_start / 1000.0, seg.time_end / 1000.0,
            seg.predicted_class, seg.ground_truth, seg.confidence * 100.0,
            seg.report.observations.first().cloned().unwrap_or_default());
    }
    if let Some(first) = segments.first() {
        println!("Relatorio: {} ({:.1}%) {}", first.report.class_label,
            first.report.confidence * 100.0, first.report.summary);
    }
}
fn run_classify(args: &[String], csv_path: &Path) -> anyhow::Result<()> {
    let raw = load(csv_path)?;
    anyhow::ensure!(!raw.is_empty(), "nenhum segmento carregado de {}", csv_path.display());
    let mut pipe = make_pipeline(args);
    if args.iter().any(|a| a == "--cv") {
        let accs = pipe.temporal_cv(&raw, arg_usize(args, "--folds", 5));
        println!("CV temporal: {:?}", accs);
        pipe = make_pipeline(args);
    }
    pipe.train(&raw);
    anyhow::ensure!(pipe.trained, "treino falhou, confira rotulos e quantidade de segmentos");
    let input_path = arg_value(args, "--input").map(PathBuf::from);
    let (shown_path, classified) = if let Some(input) = input_path {
        let input_raw = load(&input)?;
        let classified = pipe.classify(&input_raw);
        (input, classified)
    } else {
        (csv_path.to_path_buf(), pipe.classify(&raw))
    };
    print_results(&shown_path, &pipe, &classified);
    if let Some(out) = arg_value(args, "--export") {
        export_csv(Path::new(&out), &classified)?;
        println!("Exportado: {out}");
    }
    if let Some(out) = arg_value(args, "--model-out") {
        let summary = serde_json::json!({
            "mode": pipe.summary(), "classes": pipe.classes, "trained": pipe.trained,
            "accuracy_train_or_input": pipe.accuracy(&classified),
            "svm_cost": pipe.svm_cost, "svm_gamma": pipe.svm_gamma,
            "note": "resumo auditavel, pesos completos ainda nao serializados"
        });
        std::fs::write(&out, serde_json::to_string_pretty(&summary)?)?;
        println!("Resumo do modelo: {out}");
    }
    if args.iter().any(|a| a == "--rag") || arg_value(args, "--rag-model").is_some() {
        let client = match arg_value(args, "--rag-model").as_deref() {
            Some("agnes" | "agnes-2.0-flash") => rag::new_agnes(),
            Some(model) => rag::LlmClient::new_ollama(Some(model)),
            None => rag::LlmClient::default(),
        };
        match client.summarize(&classified, 0) {
            Some(text) => println!("LLM: {text}"),
            None => println!("LLM indisponivel"),
        }
    }
    Ok(())
}
fn launch_swing(args: &[String]) -> anyhow::Result<()> {
    let root = std::env::current_dir()?;
    let java = std::env::var("JAVA").unwrap_or_else(|_| "java".into());
    let source = root.join("swing/MyceliumSwing.java");
    anyhow::ensure!(source.exists(), "Swing nao encontrado em {}", source.display());
    let mut cmd = std::process::Command::new(java);
    cmd.arg(&source).args(&args[1..]);
    let status = cmd.status()?;
    anyhow::ensure!(status.success(), "Swing terminou com {status}");
    Ok(())
}
fn help() {
    println!("Mycelium-Net");
    println!("  ./run.sh                         Swing Metal, um comando");
    println!("  mycelium-net gui                 Swing Metal");
    println!("  mycelium-net train --csv X [--mode classical|reservoir|cnn|rf|svm] [--export out.csv] [--model-out modelo.json]");
    println!("  mycelium-net predict --csv treino.csv --input novo.csv [--mode svm --cost 10 --gamma 0.05]");
    println!("  mycelium-net export --csv X --export out.csv");
    println!("  mycelium-net --csv X             compatibilidade antiga");
    println!("  mycelium-net bench [--reps 4] [--export docs/benchmark-sintetico.md]");
    println!("  mycelium-net acquire --mock --samples 4000 --export dados/sintetico.csv [--label Vegetativo] [--log experimento.h5]");
    println!("  mycelium-net acquire --port /dev/ttyUSB0 --baud 115200 --samples 4000 --export dados/serial.csv  (feature serial)");
    println!("  mycelium-net image-features --png imagem.png");
    println!("  mycelium-net mqtt-publish --host localhost --port 1883 --topic micelio/sinal --payload 42");
    println!("  mycelium-net mqtt-subscribe --host localhost --port 1883 --topic micelio/sinal");
    println!("  mycelium-net analyze-long --csv serie.csv [--max-lag-s 3600] [--adc-bits 16 --full-scale-uv 3300000 --gain 1000]");
    println!("  mycelium-net shiitake-eval --csv contrato.csv [--window-s 3600] [--alpha 0.10]");
    println!("  mycelium-net shiitake-eval --demo [--window-s 3600]  (sintetico rotulado)");
    println!("  mycelium-net protocolo-demo  (evento lento, propagacao com nulo, fase 0, desenho, sintetico)");
    println!("  mycelium-net eventos-lentos --csv serie.csv [--distance-cm 2 --max-lag-s 900]");
    println!("  mycelium-net proveniencia --arquivo bruto.csv  (SHA-256 para manifesto)");
}
fn main() {
    if let Err(e) = run() {
        eprintln!("Erro: {e:#}");
        std::process::exit(1);
    }
}
fn run() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("gui");
    match cmd {
        "-h" | "--help" | "help" => { help(); Ok(()) }
        "gui" | "swing" => launch_swing(&args),
        "--csv" => {
            let path = args.get(2).ok_or_else(|| anyhow::anyhow!("uso: --csv caminho"))?;
            run_classify(&args, Path::new(path))
        }
        "train" | "predict" | "export" => {
            let path = arg_value(&args, "--csv").ok_or_else(|| anyhow::anyhow!("uso: {cmd} --csv caminho"))?;
            if cmd == "export" && arg_value(&args, "--export").is_none() {
                anyhow::bail!("export exige --export arquivo.csv");
            }
            run_classify(&args, Path::new(&path))
        }
        "serial-list" => {
            #[cfg(feature = "serial")]
            {
                for port in acquisition::SerialSource::available_ports()? { println!("{port}"); }
                Ok(())
            }
            #[cfg(not(feature = "serial"))]
            { anyhow::bail!("compile com --features serial") }
        }
        "bench" => {
            let report = bench::run_benchmark(arg_usize(&args, "--reps", 4));
            println!("{report}");
            if let Some(out) = arg_value(&args, "--export") { std::fs::write(out, report)?; }
            Ok(())
        }
        "acquire" => {
            let samples_n = arg_usize(&args, "--samples", 4000);
            let rate = arg_f64(&args, "--sample-rate", 1000.0);
            let samples = if let Some(port) = arg_value(&args, "--port") {
                #[cfg(feature = "serial")]
                {
                    let mut source = acquisition::SerialSource::open(&port, arg_usize(&args, "--baud", 115200) as u32, rate)?;
                    source.read_n(samples_n)?
                }
                #[cfg(not(feature = "serial"))]
                {
                    anyhow::bail!("porta {port} pede compilacao com --features serial");
                }
            } else {
                MockSource::new(rate).read_n(samples_n)?
            };
            let label = arg_value(&args, "--label").unwrap_or_else(|| "Sintetico".into());
            if let Some(out) = arg_value(&args, "--export") {
                acquisition::write_samples_csv(Path::new(&out), &samples, &label)?;
                println!("Exportado: {out} ({} amostras)", samples.len());
            }
            if let Some(log) = arg_value(&args, "--log") {
                let result = logging::write_experiment_log(Path::new(&log), &samples, &label)?;
                println!("Log {}: {} ({} amostras)", result.format, result.path.display(), result.samples);
            }
            if arg_value(&args, "--export").is_none() && arg_value(&args, "--log").is_none() {
                for s in &samples { println!("{},{}", s.time_ms, s.signal_uv); }
            }
            Ok(())
        }
        "image-features" => {
            let path = arg_value(&args, "--png").ok_or_else(|| anyhow::anyhow!("uso: image-features --png imagem.png"))?;
            let f = interpret::image_features_from_png(Path::new(&path))?;
            println!("{}", serde_json::to_string_pretty(&serde_json::json!({
                "mycelium_density": f.mycelium_density,
                "hyphal_width_px": f.hyphal_width,
                "branching_frequency_per_1000px": f.branching_frequency,
                "color_variance": f.color_variance
            }))?);
            Ok(())
        }
        "mqtt-publish" => {
            let host = arg_value(&args, "--host").unwrap_or_else(|| "localhost".into());
            let port = arg_usize(&args, "--port", 1883) as u16;
            let topic = arg_value(&args, "--topic").unwrap_or_else(|| "micelio/sinal".into());
            let payload = arg_value(&args, "--payload").unwrap_or_default();
            let mut client = mqtt::MqttClient::connect(&host, port, "mycelium-net")?;
            client.publish(&topic, payload.as_bytes())?;
            client.disconnect();
            println!("MQTT publicado em {topic}");
            Ok(())
        }
        "mqtt-subscribe" => {
            let host = arg_value(&args, "--host").unwrap_or_else(|| "localhost".into());
            let port = arg_usize(&args, "--port", 1883) as u16;
            let topic = arg_value(&args, "--topic").unwrap_or_else(|| "micelio/sinal".into());
            let mut client = mqtt::MqttClient::connect(&host, port, "mycelium-net-sub")?;
            let (topic, payload) = client.subscribe_one(&topic)?;
            println!("{topic}: {}", String::from_utf8_lossy(&payload));
            client.disconnect();
            Ok(())
        }
        "analyze-long" => {
            let path = arg_value(&args, "--csv").ok_or_else(|| anyhow::anyhow!("uso: analyze-long --csv serie.csv"))?;
            let mut rdr = csv::ReaderBuilder::new().has_headers(true).from_path(&path)?;
            let headers: Vec<String> = rdr.headers()?.iter().map(|h| h.to_string()).collect();
            anyhow::ensure!(headers.len() >= 2, "CSV precisa tempo e ao menos um canal");
            let mut times = Vec::new();
            let mut channels = vec![Vec::new(); headers.len() - 1];
            for rec in rdr.records() {
                let rec = rec?;
                let vals: Vec<f64> = rec.iter().map(|v| v.trim().parse::<f64>()).collect::<Result<_,_>>()?;
                anyhow::ensure!(vals.len() == headers.len() && vals.iter().all(|v| v.is_finite()), "CSV numerico finito esperado");
                if let Some(last) = times.last() { anyhow::ensure!(vals[0] > *last, "tempo nao monotonico"); }
                times.push(vals[0]);
                for (i, v) in vals[1..].iter().enumerate() { channels[i].push(*v); }
            }
            let report = serde_json::json!({
                "arquivo": path, "amostras": times.len(), "canais": channels.len(),
                "duracao_s": times.last().copied().unwrap_or(0.0) - times.first().copied().unwrap_or(0.0),
                "change_points": longseries::change_points(&times, &channels, arg_usize(&args, "--min-segment", 30), arg_usize(&args, "--max-points", 20)),
                "eventos": longseries::events(&times, &channels, arg_f64(&args, "--k-sigma", 5.0), arg_f64(&args, "--min-duration-s", 0.0)),
                "lead_lag": longseries::lead_lag(&times, &channels, arg_f64(&args, "--max-lag-s", 3600.0)),
                "crescimento": {"distancia_um": arg_f64(&args, "--distance-um", 250.0), "velocidade_um_h": arg_f64(&args, "--speed-um-h", 180.0), "tempo_s": longseries::growth_time_s(arg_f64(&args, "--distance-um", 250.0), arg_f64(&args, "--speed-um-h", 180.0))},
                "balanced_accuracy_exemplo": longseries::balanced_accuracy(&[], &[]),
                "metrologia": longseries::metrology(arg_usize(&args, "--adc-bits", 16) as u32, arg_f64(&args, "--full-scale-uv", 3300000.0), arg_f64(&args, "--gain", 1000.0), arg_f64(&args, "--target-uv", 1.0)),
                "aviso": "mudanca, evento e atraso sao descritivos. Nao provam comunicacao, linguagem ou causa."
            });
            println!("{}", serde_json::to_string_pretty(&report)?);
            Ok(())
        }
        "shiitake-eval" => {
            let cfg = shiitake::EvalConfig {
                window_s: arg_f64(&args, "--window-s", 3600.0).max(1.0),
                alpha: arg_f64(&args, "--alpha", 0.10).clamp(0.01, 0.5),
                esn_units: arg_usize(&args, "--esn-units", 32).clamp(8, 512),
                esn_seeds: arg_usize(&args, "--esn-seeds", 4).clamp(1, 16),
            };
            let report = if args.iter().any(|a| a == "--demo") {
                shiitake::evaluate_demo(&cfg)?
            } else {
                let path = arg_value(&args, "--csv")
                    .ok_or_else(|| anyhow::anyhow!("uso: shiitake-eval --csv contrato.csv ou --demo"))?;
                shiitake::evaluate_csv(Path::new(&path), &cfg)?
            };
            println!("{}", serde_json::to_string_pretty(&report)?);
            Ok(())
        }
        "protocolo-demo" => {
            println!("{}", serde_json::to_string_pretty(&protocolo::demo_report())?);
            Ok(())
        }
        "eventos-lentos" => {
            let path = arg_value(&args, "--csv").ok_or_else(|| anyhow::anyhow!("uso: eventos-lentos --csv serie.csv"))?;
            let bytes = std::fs::read(&path)?;
            let mut rdr = csv::ReaderBuilder::new().has_headers(true).from_path(&path)?;
            let headers: Vec<String> = rdr.headers()?.iter().map(|h| h.to_string()).collect();
            anyhow::ensure!(headers.len() >= 2, "CSV precisa tempo_s e ao menos um canal em microvolts");
            let mut times = Vec::new();
            let mut channels = vec![Vec::new(); headers.len() - 1];
            for rec in rdr.records() {
                let rec = rec?;
                let vals: Vec<f64> = rec.iter().map(|v| v.trim().parse::<f64>()).collect::<Result<_,_>>()?;
                anyhow::ensure!(vals.len() == headers.len() && vals.iter().all(|v| v.is_finite()), "CSV numerico finito esperado");
                if let Some(last) = times.last() { anyhow::ensure!(vals[0] > *last, "tempo nao monotonico"); }
                times.push(vals[0]);
                for (i, v) in vals[1..].iter().enumerate() { channels[i].push(*v); }
            }
            let cfg = protocolo::DetectorConfig {
                baseline_window_s: arg_f64(&args, "--baseline-window-s", 3600.0).max(60.0),
                k_high: arg_f64(&args, "--k-high", 5.0).max(1.0),
                k_low: arg_f64(&args, "--k-low", 2.0).max(0.5),
                min_duration_s: arg_f64(&args, "--min-duration-s", 30.0).max(0.0),
                max_duration_s: arg_f64(&args, "--max-duration-s", 3600.0).max(60.0),
                refractory_s: arg_f64(&args, "--refractory-s", 300.0).max(0.0),
                min_sigma_uv: arg_f64(&args, "--min-sigma-uv", 1.0).max(0.001),
                saturation_uv: arg_f64(&args, "--saturation-uv", 0.0).max(0.0),
            };
            let events = protocolo::detect_slow_events(&times, &channels, &cfg);
            let valid = protocolo::valid_time_s(&times, 5.0);
            let duration = times.last().copied().unwrap_or(0.0) - times.first().copied().unwrap_or(0.0);
            let propagations: Vec<_> = (0..channels.len().saturating_sub(1)).map(|ch| {
                protocolo::propagation(&events, ch, ch + 1,
                    arg_f64(&args, "--max-lag-s", 900.0).max(1.0),
                    arg_f64(&args, "--distance-cm", 2.0).max(0.0),
                    duration, 199, 7)
            }).collect();
            let report = serde_json::json!({
                "arquivo": path, "sha256_bruto": protocolo::sha256_hex(&bytes),
                "amostras": times.len(), "canais": channels.len(),
                "duracao_s": duration, "tempo_valido_s": valid,
                "detector": cfg, "eventos": events,
                "taxa_eventos_hora": (0..channels.len()).map(|ch| protocolo::event_rate_per_hour(&events, ch, valid)).collect::<Vec<_>>(),
                "propagacao_pares_adjacentes": propagations,
                "aviso": "evento e atraso sao descritivos com nulo circular. Nao provam comunicacao, linguagem ou causa. Geometria e eletrodo precisam viajar com o CSV."
            });
            println!("{}", serde_json::to_string_pretty(&report)?);
            Ok(())
        }
        "proveniencia" => {
            let path = arg_value(&args, "--arquivo").ok_or_else(|| anyhow::anyhow!("uso: proveniencia --arquivo bruto.csv"))?;
            let bytes = std::fs::read(&path)?;
            let rows = bytes.iter().filter(|b| **b == b'\n').count();
            let name = Path::new(&path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.clone());
            println!("{}", protocolo::manifest_line(&name, &bytes, rows));
            Ok(())
        }
        other => anyhow::bail!("comando desconhecido: {other}. Use --help"),
    }
}
