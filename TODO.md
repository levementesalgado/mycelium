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

## Interface

- [x] Substituir egui por Java Swing Metal, visualizacoes cientificas, screenshot headless e `./run.sh`
- [x] Remover `src/ml/mod.rs` morto e reconciliar diretorios `dados`, `dados_test`, `dados_real` com `.gitkeep`

## 🔴 Alta prioridade

### Pipeline & Integração
- [x] SVM RBF em Rust com SMO, sliders Swing Metal de cost e gamma ligados a CLI

## 🟡 Média prioridade

### Aquisição & Dados
- [x] Aquisicao serial com feature `serial`, parser e mock testados. ADC real depende de hardware
- [x] Logging HDF5 com feature `hdf5-log` e fallback JSONL declarado. Biblioteca HDF5 ausente nesta VM

### Classificação
- [x] Testar Classico, Reservoir, CNN, RF e SVM com dado sintetico rotulado
- [x] ImageFeatures a partir de PNG real, fixture sintetica declarada. Calibracao biologica pendente de foto real

### Documentação
- [x] Documentar modos no README e em `docs/modos-e-swing.md`
- [ ] Decisao de estilo: manter ou remover comentarios anime. Decisao do Mateus, nao tomada pela Lynnq

## 🟢 Baixa prioridade

### Testes
- [x] Unit tests para `extract_features`
- [x] Teste de integracao CSV sintetico, pipeline, classificacao e saida
- [x] Snapshot estatistico de espectrograma, sem fragilidade de pixel
- [x] Wavelet db4 periodizada com reconstrucao testada abaixo de 1e-9

### Performance
- [x] Benchmark sintetico rotulado dos modos, com tempo e RSS
- [x] Perfil basico de memoria no benchmark, RSS e bytes do sinal
- [x] Feature `cuda` declarada. Prova em GPU impossivel nesta VM sem GPU e toolkit

### R & Python
- [x] Catalogo canonico das 8 classes sinteticas no R, com validacao
- [x] `ml_baselines.R` gera tabela SVM, RF e Ridge de CSV de features fornecido
- [x] Decisao registrada: sem `images/` no repo, nenhum `.pt` integrado sem arquivo e decisao nova

### Infraestrutura
- [x] CI GitHub Actions com build, test, clippy e screenshot Swing
- [x] `cargo clippy --all-targets -- -D warnings` limpo nesta rodada
- [x] `cargo audit` tentado. Ferramenta ausente nesta VM, CI instala e roda sem bloquear
- [x] `setup.sh` sem sudo escondido, lista dependencias e comandos sugeridos

## 📦 Futuro (pós-MVP)

- [x] CLI `train`, `predict`, `export`, `gui`, `bench`, `acquire`, `image-features`, MQTT
- [ ] Plugin system para classificadores (carregar `.so` dinamicamente)
- [x] Osciloscopio mock na Swing. Coleta real depende de ADC serial
- [ ] App mobile (Flutter?) para monitoramento remoto
- [x] MQTT 3.1.1 QoS 0 publish e subscribe. Broker real nao testado nesta VM
- [ ] Papel científico: submeter artigo com resultados da pipeline + experimento 30/60/90 dias
