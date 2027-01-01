# Modos, Swing Metal e fluxo

## Um comando

```bash
./run.sh
```

O script compila o nucleo Rust em release se necessario e abre
`swing/MyceliumSwing.java` com Metal Look and Feel. Java 17 ou maior.
Screenshot headless conferida:

```bash
./run.sh screenshot docs/amostras/swing-metal.png
```

A interface egui foi removida. O binario Rust nao depende mais de eframe.
A Swing chama o binario Rust por subprocesso e mostra log, status e tabela.

## Fluxo, sessoes, edicoes e rolagem

O painel esquerdo e dividido em seis secoes recolhiveis: sessoes de
trabalho, fluxo da interface, dados e modo, parametros editaveis,
execucao, notas e edicoes. O painel inteiro tem rolagem vertical e
horizontal quando a janela fica estreita ou baixa.

Varias sessoes podem ficar abertas na mesma janela. Nova cria uma
sessao com dado sintetico rotulado, Duplicar copia a sessao ativa e
Fechar remove a ativa sem fechar a ultima. Trocar de sessao preserva
CSV, imagem, modo, parametros, sinal, rotulos, resultados, log,
status, aba selecionada e notas. O nome da sessao e editavel.

O fluxo mostra a etapa atual entre as oito abas e tem botoes Anterior
e Proxima etapa. A faixa de abas usa rolagem propria quando nao cabe.
Barras longas de KPIs, botoes, cartoes de modo, aquisicao, imagem,
shiitake e protocolo rolam na horizontal em vez de espremer os
controles. Tabelas de features e resultados rolam nos dois eixos,
textos longos e log tambem.

Edicoes diretas: caminho do CSV e do PNG, nome da sessao, notas,
cost, gamma, leak e wavelet em campo numerico sincronizado com o
slider, neuronios, arvores e epocas em spinner, e anotacao editavel
na ultima coluna da tabela de resultados. Valor numerico invalido
mantem o anterior e avisa no status.

Screenshot de prova com segunda sessao:

```bash
./run.sh screenshot /tmp/swing-sessoes.png sessao
```

## Visualizacoes

- Sinal eletrico com grade, pico e contagem de amostras.
- Espectrograma STFT com janela Hann, magnitude log e eixos rotulados.
- Tabela de features do trecho carregado.
- Cartões dos cinco modos e tabela ordenavel de segmentos.
- Imagem PNG com calculo de ImageFeatures pelo nucleo Rust.
- Osciloscopio mock deterministico, rotulado como simulacao.
- Aquisicao mock, serial opcional, MQTT e benchmark sintetico.

## Modos

| Modo | Entrada | Quando usar | Custo e limite |
|---|---|---|---|
| Classico | 8 features STFT e wavelet | Baseline rapido e auditavel | Linear, perde padrao temporal fino |
| Reservoir | 8 features mais estado ESN | Memoria temporal sem treinar rede recorrente | Estado depende de N, leak e raio espectral |
| CNN | Estado ESN em grade | Padrao espacial no estado do reservoir | Mais lento, precisa de segmentos suficientes |
| Random Forest | 8 features | Relacao nao linear tabular | Arvores e profundidade controlam custo |
| SVM RBF | 8 features padronizadas | Margem maxima com kernel radial | Cost limita alfa, gamma controla largura do kernel |

SVM e um contra resto, dual resolvido por SMO deterministico em Rust.
Os sliders Swing de cost e gamma sao logaritmicos e vao para a CLI
como `--cost` e `--gamma`. Teste unitario prova separacao e que mudar
cost e gamma muda a funcao de decisao.

## CLI

```bash
cargo run --release -- train --csv dados_test/sinais_timecourse.csv --mode svm --cost 10 --gamma 0.05
cargo run --release -- predict --csv treino.csv --input novo.csv --mode rf
cargo run --release -- export --csv dados.csv --export dados/predicoes.csv
cargo run --release -- bench --reps 4 --export docs/benchmark-sintetico.md
cargo run --release -- acquire --mock --samples 12000 --export dados/sintetico_mock.csv --log dados/experimento_mock.h5
cargo run --release -- image-features --png imagem.png
cargo run --release -- mqtt-publish --host localhost --topic micelio/sinal --payload 42
```

`train --model-out modelo.json` grava resumo auditavel. Pesos completos
ainda nao sao serializados, entao `predict` treina no CSV rotulado e
classifica `--input` na mesma execucao. Isso esta declarado para nao
fingir persistencia de modelo.

## Serial, HDF5, MQTT e GPU

Serial real:

```bash
cargo build --release --features serial
./target/release/mycelium-net serial-list
./target/release/mycelium-net acquire --port /dev/ttyUSB0 --baud 115200 --samples 4000 --export dados/serial.csv
```

Formato aceito por linha: valor isolado, `time_ms,signal_uV` ou
`time_ms;signal_uV`. Mock e parser tem teste. ADC real depende de hardware.

HDF5 real exige biblioteca do sistema:

```bash
cargo build --release --features hdf5-log
```

Sem a feature, `--log experimento.h5` grava `experimento.jsonl` e avisa
`jsonl-fallback`. Na VM de desenvolvimento a feature falhou porque
`hdf5-sys` nao achou headers nem biblioteca HDF5. Nao foi declarado
HDF5 gravado sem prova.

MQTT implementa MQTT 3.1.1 QoS 0, publish e subscribe de uma mensagem,
sem TLS, sem autenticacao e sem QoS 1 ou 2. Broker real nao foi testado
nesta VM. Pacotes tem teste unitario.

GPU CNN tem feature opcional:

```bash
cargo build --release --features cuda
```

Sem GPU e toolkit CUDA na VM, desempenho e correcao em GPU seguem sem prova.

## ImageFeatures

PNG real entra por `image_features_from_png`. Metricas:

- densidade do primeiro plano por limiar de Otsu;
- largura media de corridas horizontais, em pixels;
- ramificacao aproximada por vizinhos em cruz, por mil pixels;
- variancia de cor RGB normalizada.

Fixture de teste e PNG sintetico declarado, cruz escura em fundo branco.
Foto microscopica real exige calibracao de escala, iluminacao e segmentacao
antes de virar medida biologica.
