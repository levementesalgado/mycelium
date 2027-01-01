# Execucao do TODO, 2027-01-01

## Entregue

- Swing Metal substitui egui. `src/gui` e dependencia `eframe` removidos.
- Um comando: `./run.sh`. Screenshot headless em `docs/amostras/swing-metal.png`, olhada e corrigida.
- Visualizacoes: sinal, espectrograma STFT, features, modos, tabela de resultados, imagem PNG, osciloscopio mock, aquisicao, MQTT e benchmark.
- SVM RBF um contra resto em Rust, dual por SMO deterministico. Sliders Swing de cost e gamma ligados a CLI.
- Serial opcional com crate `serialport`, parser de linha e mock deterministico testados.
- HDF5 opcional com feature `hdf5-log`. Sem biblioteca, fallback JSONL declarado.
- ImageFeatures de PNG real com Otsu, largura, ramificacao aproximada e variancia de cor.
- CLI `train`, `predict`, `export`, `gui`, `bench`, `acquire`, `image-features`, `mqtt-publish`, `mqtt-subscribe`, `serial-list`.
- Osciloscopio mock na Swing e aquisicao mock exportavel.
- MQTT 3.1.1 QoS 0 publish e subscribe, sem TLS e sem QoS 1 ou 2.
- Testes de features, CSV sintetico, espectrograma estatistico, wavelet db4, SVM, Ridge, RF, CNN, Reservoir, imagem sintetica declarada, serial mock, log e MQTT.
- Benchmark sintetico rotulado em `docs/benchmark-sintetico.md`, com tempo, acuracia no treino e RSS.
- R com catalogo canonico das 8 classes sinteticas e tabela SVM, RF e Ridge a partir de CSV de features fornecido.
- CI GitHub Actions com build, test, clippy e screenshot Swing.
- `setup.sh` sem sudo escondido.
- `src/ml/mod.rs` morto removido. Diretorios `dados`, `dados_test` e `dados_real` reconciliados com `.gitkeep`.
- Bug de forma do reservoir corrigido: estado agora e coluna `n x 1`, compativel com pesos de entrada. Antes CNN nao treinava no teste sintetico.
- Bug de tempo de segmento corrigido: deslocamento em milissegundos nao e mais dividido por 1000.

## Provas rodadas nesta VM

- `cargo test`: 12 testes passaram.
- `cargo clippy --all-targets -- -D warnings`: limpo.
- `cargo build --release`: passou.
- `cargo check --features serial`: passou.
- `cargo check --features hdf5-log`: falhou porque `hdf5-sys` nao achou headers nem biblioteca HDF5 nesta VM.
- `cargo audit`: ferramenta ausente nesta VM. CI instala e roda sem bloquear.
- `./run.sh screenshot docs/amostras/swing-metal.png`: passou com JDK local e imagem foi olhada.
- Benchmark sintetico: 32 segmentos, 8 classes. Classico 0,812 no treino, Reservoir 1,000, CNN 0,594, RF 1,000, SVM 0,812. Acuracia no proprio treino nao mede generalizacao.
- Treino SVM sintetico de demonstracao: 15 segmentos, 3 classes, 100 por cento no proprio treino.
- Aquisicao mock: 12000 amostras exportadas e log JSONL fallback declarado.
- ImageFeatures rodou sobre PNG real da screenshot, apenas como prova de leitura de PNG.

## Limites honestos

- ADC serial real nao testado sem hardware.
- HDF5 real nao gravado sem biblioteca do sistema.
- Broker MQTT real nao testado. Pacotes e cliente QoS 0 estao implementados.
- GPU CUDA nao testada sem GPU e toolkit.
- Rscript ausente nesta VM, scripts R nao executados aqui.
- Foto microscopica real e dado experimental real ausentes. Nenhum resultado biologico foi inventado.
- Pesos completos do modelo ainda nao sao serializados. `predict` treina no CSV rotulado e classifica a entrada na mesma execucao.
- Plugin `.so`, app mobile, artigo e experimento 30, 60 e 90 dias seguem dependentes de contrato, decisao, campo e dado real.
- Comentarios anime mantidos. Decisao de estilo e do Mateus.
