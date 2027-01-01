# mycelium-net 🍄

**Computação neuromórfica com redes miceliais — pesquisa Fatec Capão Bonito.**

Pipeline Rust + R para aquisição, processamento e classificação de sinais elétricos
de fungos (micélio), usando Reservoir Computing + CNN como arquitetura de readout.
Aplicação alvo: agricultura de precisão (detecção de estresse hídrico/nutricional via
fungos micorrízicos arbusculares — AMF).

## Rápido

```bash
# Swing Metal, um comando
./run.sh

# Screenshot headless
./run.sh screenshot docs/amostras/swing-metal.png

# CLI, SVM RBF com cost e gamma reais
cargo run --release -- train --csv dados_test/sinais_timecourse.csv --mode svm --cost 10 --gamma 0.05

# Shiitake em laboratorio controlado, demo sintetico rotulado e contrato por colonia
cargo run --release -- shiitake-eval --demo --window-s 3600
cargo run --release -- shiitake-eval --csv contrato.csv --window-s 3600

# Protocolo do monitor: evento lento, propagacao com nulo, fase 0, desenho e proveniencia
cargo run --release -- protocolo-demo
cargo run --release -- eventos-lentos --csv serie.csv --distance-cm 2
cargo run --release -- proveniencia --arquivo bruto.csv

# R, gerar sinais sinteticos e imagens STFT/wavelet
Rscript R/generate_signals.R
```

## Arquitetura

```
Micélio (fungo)
   │ sinais elétricos (μV)
   ▼
Eletrodos IrOx → INA118 (6000×) → ADC 16-bit → USB
   │ série temporal crua
   ▼
┌──────────────────────────────────┐
│  PROCESSAMENTO (Rust + R)        │
│                                  │
│  wavelet_denoise(db4, soft_thr)  │
│  STFT (Hann window + FFT)        │
│  → 8 features espectrais         │
└──────────────┬───────────────────┘
               │ feature vector
               ▼
┌──────────────────────────────────┐
│  CLASSIFICAÇÃO (Rust)            │
│                                  │
│  5 modos (selecionaveis na Swing): │
│  • Clássico: RidgeClassifier     │
│  • Reservoir: ESN + Ridge        │
│  • CNN: ESN states → Conv2d      │
│  • Random Forest                 │
│  → classe + confiança (softmax)  │
└──────────────────────────────────┘
```
## Estrutura

```
mycelium-net/
├── src/
│   ├── main.rs          # CLI train/predict/export/gui/bench/acquire/mqtt
│   ├── signal/mod.rs    # STFT + wavelet denoising (rustfft, db4 hand-rolled)
│   ├── classify.rs      # Feature extraction (8 features) + segmentação CSV + load_csv_from_str
│   ├── learn.rs         # RidgeClassifier + RandomForest (ridge regression + softmax)
│   ├── rc/mod.rs        # Echo State Network (leaky integrator, candle)
│   ├── cnn/mod.rs       # CNN readout forward + train (candle-nn, Dropout opcional)
│   ├── interpret/mod.rs # Report generator (descritivo, sem classes hardcoded)
│   ├── acquisition.rs   # serial opcional e mock deterministico
│   ├── logging.rs       # HDF5 opcional com fallback JSONL declarado
│   ├── mqtt.rs          # MQTT 3.1.1 QoS 0
│   └── bench.rs         # benchmark sintetico rotulado
├── swing/
│   └── MyceliumSwing.java # Swing Metal, visualizacoes cientificas
├── R/
│   ├── generate_signals.R     # Gera 8 classes sintéticas + PNGs STFT/wavelet
│   ├── process_experiment.R   # Processa CSV real → PNGs + clean CSV + relatório
│   ├── signal_analysis.R      # R&D: STFT, wavelet, ensemble averaging, RF, ARIMA
│   └── ml_baselines.R         # SVM + RandomForest (baseline para paper)
├── dados/               # Saidas locais e sinteticas, diretorio versionado com .gitkeep
├── dados_test/          # Cópia de dados/ para testes Swing
├── dados_real/          # Coloque CSVs reais aqui (vazio inicialmente)
└── Cargo.toml           # Dependências: candle-core, rustfft, Swing Metal, ...
```

## Pré-requisitos

### Rust (≥ 1.85)
```bash
cargo build --release
```

Dependencias principais: `candle-core`/`candle-nn` para tensores, Java Swing Metal para GUI,
`rustfft` para STFT, `csv` para parsing, `image` para carregar PNGs.

### R (≥ 4.0) — para gerar sinais sintéticos e processar experimentos
```bash
install.packages(c("signal", "wavelets", "ggplot2", "forecast", "tseries",
                   "randomForest", "e1071", "imager"))
```

## Uso

### CLI — classificação em lote
```bash
cargo run --release -- --csv dados_test/sinais_timecourse.csv

# Com parâmetros personalizados:
cargo run --release -- --csv dados_test/sinais_timecourse.csv --mode cnn --leak 0.5 --lr 0.001 --epochs 100 --conv1 32 --conv2 64 --kernel 3 --wthresh 0.3 --dropout 0.2
```

Carrega o CSV, extrai features (STFT + wavelet), treina o modelo selecionado nos segmentos
com ground truth, e imprime acurácia + resultados por segmento.

### Swing Metal, exploracao interativa
```bash
./run.sh
```

Abas de sinal e espectrograma, treino e resultados, imagem do fungo,
aquisicao e IoT, benchmark e memoria. Sliders logaritmicos de SVM cost
e gamma chamam o SVM Rust. Detalhe em `docs/modos-e-swing.md` e
screenshot em `docs/amostras/swing-metal.png`.

### R — geração de sinais sintéticos
```bash
Rscript R/generate_signals.R
```

Gera 8 classes: Vegetativo, EstresseHídrico, EstresseNutricional, RespostaLesão,
ComunicaçãoMicelial, Esporulação, Senescência, RuídoInespecífico.
Produz CSVs + PNGs (signal overlay, spectrograma STFT, coeficientes wavelet).

### R — processamento de experimentos reais
```bash
Rscript R/process_experiment.R dados_real/seu_experimento.csv
# ou batch:
Rscript R/process_experiment.R --dir dados_real/
```

## Pipeline de processamento (classify.rs)

1. **Segmentação**: divide o CSV em segmentos (~1s cada ou por transição de label)
2. **Wavelet denoising**: DWT Daubechies 4 (multinível) + soft threshold
   (Donoho–Johnstone universal) + IDWT
3. **STFT**: Hann window + FFT (rustfft) → magnitude spectrograma
4. **Features** (8 dimensões):
   - `dominant_freq` — frequência de pico no espectro
   - `mean_amplitude` — amplitude média do sinal denoised
   - `peak_amplitude` — amplitude máxima
   - `spike_rate` — taxa de spikes (eventos > 3σ)
   - `spectral_centroid` — centro de massa espectral
   - `spectral_entropy` — entropia normalizada do espectro
   - `burst_index` — razão entre amplitude em bursting vs silent
   - `coherence` — coesão espectral (largura do pico dominante)
5. **Classificação**: Ridge regression (one-hot encoding + fechado via eliminação Gaussiana)
   + softmax para confiança

## Parâmetros (gui/params.rs)

| Grupo | Parâmetro | Default | Descrição |
|-------|-----------|---------|-----------|
| Reservoir | N | 256 | Neurônios do ESN |
| | leak | 0.3 | Leak rate (0 = memória infinita) |
| | ρ | 0.9 | Raio espectral (⚠ não aplicado no código atual) |
| | in_scale | 1.0 | Escala dos pesos de entrada |
| | λ | 1e-3 | Ridge regularization |
| STFT | window | 256 | Tamanho da janela (samples) |
| | hop | 128 | Hop size |
| | n_fft | 256 | Pontos FFT (zero-padded) |
| | fs | 1000 | Taxa de aquisição (Hz) |
| CNN | C1 | 32 | Canais primeira convolução |
| | C2 | 64 | Canais segunda convolução |
| | K | 3 | Kernel size |
| | lr | 1e-3 | Learning rate |
| | dropout | 0.2 | Dropout rate |
| ML | trees | 50 | Random Forest Rust |
| | depth | 10 | Max depth |
| | C | 1.0 | SVM cost Rust e R |
| | gamma | 0.1 | SVM gamma Rust e R |
| | w_thresh | 0.5 | Wavelet threshold multiplier |
| Training | epochs | 100 | Épocas |
| | batch | 32 | Batch size |
| | val% | 0.2 | Val split |
| | patience | 10 | Early stopping |
| | L2 | 1e-6 | L2 regularization |

## O que funciona / não funciona

### ✅ Funciona
- **CLI**: `--csv` carrega CSV, extrai features, treina qualquer modo (Classical/Reservoir/CNN/RF)
- **CLI**: argumentos `--leak`, `--lr`, `--epochs`, `--conv1`, `--conv2`, `--kernel`, `--wthresh`, `--dropout`
- **Swing Metal**: sinal, espectrograma, features, resultados, imagem, osciloscopio mock, aquisicao, MQTT e benchmark
- **Swing Metal**: 5 modos treinaveis pelo nucleo Rust, com sliders SVM cost e gamma
- **STFT**: magnitude spectrograma com Hann window
- **Wavelet denoising**: DWT db4 multinível + soft threshold configurável + IDWT
- **Ridge Classifier**: treinamento fechado (Gaussian elimination) + softmax
- **ESN (Reservoir)**: leaky integrator conectado ao pipeline, leak rate configurável
- **CNN readout**: Conv2d + Dropout, treinamento via backprop (candle-nn), parâmetros configuráveis
- **Random Forest**: integrado ao pipeline, n_estimators/max_depth configuráveis
- **R**: geração de 8 classes sintéticas com perfil bioelétrico realista
- **R**: processamento de CSV experimental → PNGs + clean CSV + relatório
- **R**: baselines SVM e RandomForest para comparação

### Implementado nesta rodada
- **SVM RBF em Rust**: SMO deterministico, cost e gamma da Swing e da CLI
- **ImageFeatures**: PNG real com Otsu, largura, ramificacao aproximada e cor
- **Serial**: feature `serial`, parser e mock testados, ADC real depende de hardware
- **HDF5**: feature `hdf5-log`, fallback JSONL declarado sem biblioteca
- **MQTT**: MQTT 3.1.1 QoS 0, publish e subscribe, sem TLS
- **Testes e CI**: testes Rust e GitHub Actions com build, test, clippy e screenshot
- **Shiitake em laboratorio controlado**: contrato por colonia, features lentas e rapidas, Ridge, ESN ensemble, GP, HMM, CUSUM, Platt, conformal, ablacao e especificacao TCN/GRU sem treino DL fingido. Ver `docs/shiitake-in-vitro-ml-dl.md`

### Nao provado ou impossivel aqui
- ADC serial real, broker MQTT real e GPU CUDA sem hardware nesta VM
- Foto microscopica real e dado experimental real sem arquivos do experimento
- Artigo, experimento 30/60/90 dias e app mobile dependem de decisao e campo
- Plugin `.so` nao implementado por ABI e seguranca sem contrato definido

## Protocolo experimental e sensor barato

Ver `docs/correcoes-revisao.md`: fase 0 metrologia sem biologia, fase 1 fungo cultivavel, fase 2 estimulo cego, fase 3 microcosmo AMF, fase 4 campo piloto. AMF direto segue hipotese de pesquisa, nao sensor validado.

Ver `docs/protocolo-monitor.md`: estudo do monitor de 2027-01-01 virado sistema, detector de evento lento com tabela de eventos, propagacao com nulo circular, fase 0 de eletrodo, vedacao e massa, desenho das 12 placas com poder e permutacao, Pleurotus como controle positivo, estimulo com sham identico, analise cega por hash e proveniencia SHA-256 do bruto. Aba Swing "Protocolo monitor" e comandos `protocolo-demo`, `eventos-lentos` e `proveniencia`.

## RAG opcional, fora do caminho cientifico

LLM apenas resume rotulos e incerteza, sem diagnostico fisiologico. Chave somente por `AGNES_API_KEY` ou `AGNES_KEY_FILE` definido pelo usuario. Sem caminho padrao em `/root`.

## Referencias e papel

- Buffi et al. 2025, FEMS Microbiology Reviews, DOI 10.1093/femsre/fuaf009. Revisao critica central.
- Buffi et al. 2025, iScience, DOI 10.1016/j.isci.2025.113484. Aquisicao diferencial, Faraday e controles.
- Adamatzky 2018, Scientific Reports, DOI 10.1038/s41598-018-26007-1. Spikes em Pleurotus djamor, nao AMF.
- Fukasawa et al. 2024, Scientific Reports, DOI 10.1038/s41598-024-66223-6. Escala lenta e oscilacao semanal.
- LaRocco et al. 2025, PLOS ONE, DOI 10.1371/journal.pone.0328965. Memristor shiitake desidratado, nao sensor vivo.
- Telhan et al., Scientific Reports 2026, DOI 10.1038/s41598-026-55550-5. Micelio nao vivo com PEDOT:PSS.
- Tompris et al. 2025, Natural Computing, DOI 10.1007/s11047-025-10040-x. Computacao inspirada, nao campo.
- Dell'Aversana 2025, Minerals, DOI 10.3390/min15111112. Inspiracao fraca de ML mineral, fora da base biologica.
