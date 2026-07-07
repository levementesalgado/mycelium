# mycelium-net 🍄

**Computação neuromórfica com redes miceliais — pesquisa Fatec Capão Bonito.**

Pipeline Rust + R para aquisição, processamento e classificação de sinais elétricos
de fungos (micélio), usando Reservoir Computing + CNN como arquitetura de readout.
Aplicação alvo: agricultura de precisão (detecção de estresse hídrico/nutricional via
fungos micorrízicos arbusculares — AMF).

## Rápido

```bash
# CLI — classificar sinais sintéticos
cargo run --release -- --csv dados_test/sinais_timecourse.csv

# GUI — interface interativa
cargo run --release

# R — gerar sinais sintéticos + imagens STFT/wavelet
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
│  4 modos (selecionáveis na GUI): │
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
│   ├── main.rs          # CLI (--csv) + GUI (eframe)
│   ├── signal/mod.rs    # STFT + wavelet denoising (rustfft, db4 hand-rolled)
│   ├── classify.rs      # Feature extraction (8 features) + segmentação CSV + load_csv_from_str
│   ├── learn.rs         # RidgeClassifier + RandomForest (ridge regression + softmax)
│   ├── rc/mod.rs        # Echo State Network (leaky integrator, candle)
│   ├── cnn/mod.rs       # CNN readout forward + train (candle-nn, Dropout opcional)
│   ├── interpret/mod.rs # Report generator (descritivo, sem classes hardcoded)
│   └── gui/
│       ├── mod.rs       # GUI principal (egui 0.34, drag-drop, shortcuts, URL, CV)
│       ├── params.rs    # AllParams + Config (tema persistido)
│       └── pipeline.rs  # Diagrama visual clicável (4 estágios)
├── R/
│   ├── generate_signals.R     # Gera 8 classes sintéticas + PNGs STFT/wavelet
│   ├── process_experiment.R   # Processa CSV real → PNGs + clean CSV + relatório
│   ├── signal_analysis.R      # R&D: STFT, wavelet, ensemble averaging, RF, ARIMA
│   └── ml_baselines.R         # SVM + RandomForest (baseline para paper)
├── dados/               # Sinais sintéticos (gerados por generate_signals.R)
├── dados_test/          # Cópia de dados/ para testes na GUI
├── dados_real/          # Coloque CSVs reais aqui (vazio inicialmente)
└── Cargo.toml           # Dependências: candle-core, eframe, rustfft, ...
```

## Pré-requisitos

### Rust (≥ 1.85)
```bash
cargo build --release
```

Dependências principais: `candle-core`/`candle-nn` para tensores, `eframe`/`egui` para GUI,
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

### GUI — exploração interativa
```bash
cargo run --release
```

Janela única com `CentralPanel`:
- Barra superior: título, toggle tema ☀/🌙 (persistido em config.json), CSV carregado
- Barra de ações: 📂 Teste, 📂 Real, 🖼 Imagens, campo URL + ⬇, combo modo (4 modos), 🏋 Treinar, 🛑 Stop, 🔄 Reset, ⏱ CV, 💾 Export CSV
- Navegação horizontal do pipeline (4 estágios clicáveis — alternam modo automaticamente)
- Coluna esquerda: plot do sinal, visualização de imagens, rotulagem de segmentos
- Coluna direita: diagrama do pipeline, resultados da classificação, parâmetros (toggle ⚙)
- Parâmetros organizados em grupos: Reservoir, STFT/Wavelet, CNN, ML, Training
- Atalhos de teclado: Ctrl+O (abrir CSV), Ctrl+S (exportar CSV), Ctrl+L (focar input label)
- Drag & drop: soltar CSV ou PNG na janela carrega automaticamente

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
| ML | trees | 100 | Random Forest (R apenas) |
| | depth | 10 | Max depth |
| | C | 1.0 | SVM cost (R apenas) |
| | γ | 0.1 | SVM gamma (R apenas) |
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
- **GUI**: carregar CSVs (local, URL, drag & drop), visualizar sinais, rotular segmentos, treinar modelo, ver resultados
- **GUI**: 4 modos de pipeline (clássico, reservoir/ESN, CNN, random forest) — todos treináveis via GUI
- **GUI**: visualizar imagens PNG (STFT, wavelet, denoised)
- **GUI**: pipeline diagram clicável — clicar no estágio alterna modo
- **GUI**: tema escuro persistido (config.json), atalhos de teclado, export CSV, CV temporal, botão parar
- **STFT**: magnitude spectrograma com Hann window
- **Wavelet denoising**: DWT db4 multinível + soft threshold configurável + IDWT
- **Ridge Classifier**: treinamento fechado (Gaussian elimination) + softmax
- **ESN (Reservoir)**: leaky integrator conectado ao pipeline, leak rate configurável
- **CNN readout**: Conv2d + Dropout, treinamento via backprop (candle-nn), parâmetros configuráveis
- **Random Forest**: integrado ao pipeline, n_estimators/max_depth configuráveis
- **R**: geração de 8 classes sintéticas com perfil bioelétrico realista
- **R**: processamento de CSV experimental → PNGs + clean CSV + relatório
- **R**: baselines SVM e RandomForest para comparação

### ⚠️ Implementado mas não integrado
- **SVM**: sliders de cost/gamma existem na GUI mas não afetam nada (SVM não implementado em Rust)
- **ImageFeatures**: struct existe em `interpret/mod.rs` mas nunca populado com dados reais
- **Pipeline diagram**: 4 estágios clicáveis (funcional)

### ❌ Não implementado
- Aquisição serial (Rust serialport)
- Integração RC → CNN end-to-end (precisa de dados reais para validação)
- Logging HDF5
- Testes unitários
- CI/CD

## Protocolo experimental (3 fases)

### Fase 1 — Validação da cadeia (30 dias)
Shiitake + eletrodos IrOx + INA118 → detectar atividade elétrica
(LaRocco et al. 2025).

### Fase 2 — Detecção em rizosfera (60 dias)
Vegetação nativa APP Fatec com AMF → mapeamento + medições campo.

### Fase 3 — Hipótese AMF em soja/milho (90 dias)
*Glycine max* + *Rhizophagus irregularis* / *Funneliformis mosseae*
com déficit hídrico como estressor.

## RAG — Explicação via LLM

O pipeline pode gerar sumários em linguagem natural usando LLM:

**Agnes AI (cloud, default):**
```bash
# Crie um arquivo com sua chave da Agnes AI:
echo "key: sk-xxxxxxxxxxxxxxxx" > /root/agnes_ai_free_key.md
# Ou defina o caminho personalizado:
export AGNES_KEY_FILE="/caminho/para/sua_chave.md"
# Execute com RAG:
./mycelium-net --csv dados_test/sinais_timecourse.csv --rag
```

**Ollama (local):**
```bash
# Certifique-se que o Ollama está rodando:
ollama pull tinyllama
./mycelium-net --csv dados_test/sinais_timecourse.csv --rag --rag-model tinyllama
# Ou qualquer modelo compatível:
./mycelium-net --csv dados_test/experimento_001 --rag --rag-model deepseek-r1:7b
```

Formato do arquivo de chave (`AGNES_KEY_FILE`):
```
key: sk-agnes-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
```

## Referências

- LaRocco et al. (2025) — Memristores de shiitake, PLOS One
- Telhan et al. (2025) — Chips micélio + PEDOT:PSS, bioRxiv
- Tompris et al. (2025) — Modelagem crescimento micelial, Nat. Comp.
- Dell'Aversana (2025) — Mycelial_Net classificação mineral, Minerals
- Buffi et al. (2025) — Desafios eletrofisiologia fúngica, FEMS
- Adamatzky (2018) — Spiking behaviour *Pleurotus djamor*, Sci. Rep.
