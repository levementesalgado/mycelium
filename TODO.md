# TODO — mycelium-net

## ✅ Concluídos (19/jun)

### Pipeline & Integração
- [x] Conectar `RcParams` da GUI ao pipeline Reservoir (ESN) — `leak_rate` vinculado ao slider
- [x] Conectar `CnnParams` da GUI ao pipeline CNN — `conv1_channels`, `conv2_channels`, `kernel_size` vinculados
- [x] Conectar `MlParams` / `TrainingParams` da GUI — `n_estimators`, `max_depth`, `epochs`, `learning_rate` agora afetam o pipeline
- [x] Conectar `RandomForest::new()` com `n_estimators`, `max_depth` da GUI
- [x] **Bug**: `n_reservoir` — `nearest_square()` ajusta automaticamente para quadrado perfeito no modo CNN
- [x] **Bug**: pipeline CNN ignora `learning_rate` — agora armazena `cnn_lr` e passa pro otimizador
- [x] **Bug**: pipeline CNN ignora `epochs` — `cnn_epochs` lido dos parâmetros da UI
- [x] Eliminação Gaussiana com epsilon (`1e-12`) contra pivô zero
- [x] GUI `train_from_labels()` agora chama `Pipeline::train()` em vez de chamar `classifier.fit()` / `rf.fit()` manualmente

### CNN Dropout
- [x] `RcCnnReadout` agora armazena `Dropout` layer opcional (passado por parâmetro `dropout_rate`)
- [x] `Pipeline.cnn_dropout` lido do slider da GUI e passado ao construtor do CNN

### Wavelet Threshold
- [x] `extract_features_opts(signal, Option<f64>)` criado — aplica wavelet_denoise com threshold configurável
- [x] `Pipeline.wavelet_threshold` lido do slider e usado em `extract_features()`

### Pipeline Diagram Clicável
- [x] `gui/pipeline.rs` — estágios agora são clicáveis (muda `mode` e `active_stage`)
- [x] Diagrama expandido para 4 estágios (Clássico, Reservoir, CNN, RF) com descrições por estágio

### Remoção de código morto
- [x] `ml/mod.rs` removido (254 linhas: `RcReadoutRidge` + `GradientBoosting` — tudo duplicado em `learn.rs`)
- [x] `classify_segments` removido (duplicado por `Pipeline::classify()`)
- [x] `ReportHistory` + `ReportEntry` removidos (nunca usados)
- [x] `ensemble_average` removido (nunca chamado)

### GUI — Novas Features
- [x] Suporte a arrastar/soltar arquivos (drag & drop de CSV/PNG)
- [x] Atalhos de teclado: Ctrl+O (abrir CSV), Ctrl+S (exportar), Ctrl+L (focar label input)
- [x] Botão "Parar" (🛑 Stop) que seta `Pipeline.cancelled = true` — loop de treino verifica o flag
- [x] Tema escuro persistido em `config.json` — botão ☀/🌙 alterna, salva automaticamente
- [x] Exportar CSV com time_start, time_end, classe, confiança
- [x] Carregar CSV remoto via URL (campo URL com botão ⬇)
- [x] Validação cruzada temporal (botão ⏱ CV — time-series leave-last-fold-out)
- [x] Pipeline construído com novos parâmetros (wavelet_threshold, dropout) da GUI
- [x] Removido `global_theme_preference_buttons` (substituído por botão custom)

### CLI
- [x] Novos argumentos: `--leak`, `--lr`, `--epochs`, `--conv1`, `--conv2`, `--kernel`, `--wthresh`, `--dropout`
- [x] Pipeline CNN usa argumentos corretos (antes passava `ridge_lambda` como `lr`)

### Documentação
- [x] `AGNES_KEY_FILE` documentado no README.md (formato, cloud Agnes AI, Ollama local)
- [x] `Pipeline::summary()` agora mostra parâmetros reais (n_reservoir, lambda, canais CNN, trees RF)
- [x] `TODO.md` atualizado

### Pipeline unificado (arquitetura)
- [x] `Pipeline::base()` centraliza defaults dos 4 construtores (sem duplicação)
- [x] CNN `train()` usa `extract_features()` do modo (8 features + reservoir), igual ao `predict()` — corrige dimensão do fallback
- [x] `docs/pipeline-unificado.md` criado (o que foi juntado e o que NÃO foi: SVM Rust, ImageFeatures, RC→CNN end-to-end)

### Infra
- [x] `serde` com feature `derive` adicionado ao Cargo.toml (para serializar Config)

## 🔴 Alta prioridade

### Pipeline & Integração
- [ ] GUI `params_panel`: SVM cost/gamma nos sliders não afetam nada (SVM não implementado)

## 🟡 Média prioridade

### Aquisição & Dados
- [ ] Aquisição serial — porta serial real (crate `serialport`) para conectar ADC via USB
- [ ] Logging HDF5 (crate `hdf5`) para dados de experimentos longos

### Classificação
- [ ] Testar todos os 4 modos na GUI (Classical, Reservoir, CNN, RF)
- [ ] Feature extraction a partir de imagens reais de fungo — `ImageFeatures` em `interpret/mod.rs` existe mas nunca é populado com dados reais

### Documentação
- [ ] Documentar os 4 modos de pipeline no README (quando usar cada um)
- [ ] Decisão de estilo: manter ou remover comentários anime (Code Geass, Frieren, etc.)

## 🟢 Baixa prioridade

### Testes
- [ ] Unit tests para `extract_features` (8 features com valores conhecidos)
- [ ] Testes de integração: CSV exemplo → pipeline → classificação → saída
- [ ] Testes de snapshot para spectrograms (comparar PNG gerado com referência)
- [ ] Testes para o wavelet db4 hand-rolled (DWT + IDWT reconstrução exata?)

### Performance
- [ ] Benchmark comparativo entre os 4 modos de pipeline
- [ ] Perfil de memória: detectar vazamentos / uso excessivo
- [ ] Pipeline CNN em GPU via candle (feature `cuda`)

### R & Python
- [ ] Sincronizar gerador de sinais R (`generate_signals.R`) com as 8 classes reais do experimento
- [ ] `ml_baselines.R`: gerar tabela comparativa SVM × RF × Ridge pro paper
- [ ] Sub-projetos Python em `images/`: decidir se integra modelo `.pt` na pipeline Rust ou mantém separado

### Infraestrutura
- [ ] CI/CD (GitHub Actions): build + test + lint
- [ ] `cargo clippy` — muitas warnings (variáveis não usadas, `#[allow]` demais)
- [ ] `cargo audit` para dependências
- [ ] Script `setup.sh` que instala dependências do sistema

## 📦 Futuro (pós-MVP)

- [ ] CLI completa (subcomandos: `train`, `predict`, `export`, `gui`)
- [ ] Plugin system para classificadores (carregar `.so` dinamicamente)
- [ ] Coleta em tempo real com visualização ao vivo (oscilloscope-style)
- [ ] App mobile (Flutter?) para monitoramento remoto
- [ ] Integração com MQTT/IOT para sensores no campo
- [ ] Papel científico: submeter artigo com resultados da pipeline + experimento 30/60/90 dias
