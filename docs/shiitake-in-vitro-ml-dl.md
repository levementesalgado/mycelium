# Shiitake em laboratorio controlado, ML e DL

Data: 2027-01-01

## Objetivo

Entender sinais de micelios com bancada limpa de shiitake, Lentinula edodes,
em laboratorio de ambiente controlado.

Correcao de termo, registrada a pedido de Mateus em 2027-01-01: in vitro aqui
significa laboratorio com ambiente controlado, substrato, temperatura,
umidade, luz, CO2 e contaminacao sob controle. Nao significa placa de Petri
especificamente como sinonimo. Placa de Petri e a primeira fase, fungo puro,
para calibrar mecanismo. Depois vem substrato controlado em bloco, saco,
bandeja ou caixa de cultivo, transferencia real ainda em laboratorio.

Fluxo atualizado, registrado a pedido de Mateus em 2027-01-01:

1. Petri, fungo puro: agar limpo, frente visivel, geometria simples. Calibra
   eletrodo, aquisicao, evento, impedancia, optica e metrica. Mecanismo antes
   de complexidade.
2. Substrato em laboratorio controlado: mesma linhagem, mesmo tipo de
   eletrodo, mesma aquisicao e mesmas metricas da fase Petri. Testa
   transferencia para serragem, umidade, compactacao e microbiota de fundo
   controlada. Diferenca entre fases vira medida, nao surpresa.
3. In situ: tronco, solo, estufa ou campo. Validacao de transferencia para
   local real, regime separado, deriva ambiental maior.

Relacionar dados entre fases por linhagem, lote de inoculo, eletrodo, ganho,
fs, geometria, janela, feature e metrica. Sem essa ponte, Petri vira desenho
bonito e substrato vira outro experimento sem parentesco.

In situ e diferente: substrato no local real, campo, tronco, solo ou estufa
sem controle fino de laboratorio. In situ entra depois, como validacao de
transferencia, com deriva ambiental muito maior e controles mais fracos.
Nao misturar dado in situ com dado de laboratorio controlado no mesmo treino
sem campo de regime e validacao deixando regime inteiro fora.

Nao foi encontrado paper primario com spikes espontaneos de micelio vivo de
shiitake com amplitude, duracao, frequencia e propagacao proprias.
Sinal vivo e hipotese a medir, nao assinatura para copiar.

LaRocco et al. 2025, DOI 10.1371/journal.pone.0328965, estudou memristor de
shiitake cultivado, desidratado e reidratado. Isso nao prova spike vivo,
comunicacao, estresse ou propagacao. Frequencia de chaveamento de dispositivo
seco nao vira banda biologica.

## Congruencia entre especies

- Ganoderma lucidum em MEA: atividade perto da frente, impedancia caindo,
  optica simultanea e Faraday. DOI 10.1557/s43579-026-01041-7.
- Fusarium oxysporum em PCB diferencial: conteudo acima de 1,5 Hz muda com
  colonizacao e biocida, com alerta de solvente. DOI 10.1016/j.isci.2025.113484.
- Pleurotus ostreatus serie longa: evento mediano de minutos, intervalo de
  horas e atraso entre canais. DOI 10.1038/s41598-026-47035-2.
- Pleurotus e outras especies: amplitudes de microvolts a poucos milivolts e
  duracoes de minutos a horas conforme geometria e contato.
- Critica de linguagem fungica: deriva, Donnan, umidade, referencia e contato
  imitam biologia. DOI 10.1016/j.funeco.2023.101326.

Desenho congruente: dois ramos. Evento de segundos pede bruto rapido com
antialias. Oscilacao lenta pede serie de minutos a dias. STFT e wavelet sao
ramo de artefato e comparacao, nao relogio principal.

## Contrato CSV

Obrigatorias:

```text
tempo_s,colonia_id,unidade_id,lote_inoculo,lote_substrato,semana,tratamento,canal,sinal_uv
```

Opcionais:

```text
regime,linhagem,temperatura_c,umidade_relativa,co2_ppm,luz_umol_m2_s,impedancia_ohm,raio_colonia_mm
```

Regras validadas no codigo:

- tempo monotonico por colonia e canal;
- tratamento constante dentro da colonia;
- valores finitos, sem NaN nem infinito;
- janela em segundos, nao em amostras soltas;
- `regime` em `petri`, `substrato_controlado` ou `in_situ`, padrao
  `substrato_controlado` quando ausente;
- `linhagem` relaciona Petri, substrato e in situ da mesma origem;
- unidade eletrica em microvolts no campo `sinal_uv`.

`unidade_id` e o recipiente fisico generico: bloco, saco, bandeja, caixa ou
placa. `placa_id` segue aceito como alias legado na leitura.

Unidade estatistica e colonia independente, limitada por unidade fisica, lote,
semana e incubadora ou camara. Janela e repeticao correlacionada, nao replica.

## Uso

```bash
cargo run --release -- shiitake-eval --demo --window-s 3600
cargo run --release -- shiitake-eval --csv contrato.csv --window-s 3600 --alpha 0.10
./run.sh
```

Demo e sintetico deterministico e sempre rotulado. Nenhum resultado de demo
vira biologia.

## Features

- Eletrico lento: mediana, MAD, media, inclinacao, curvatura, quantis, IQR,
  area, minimo, maximo, eventos por hora, duracao e area de evento,
  dispersao entre canais e lead-lag.
- Eletrico rapido: RMS da diferenca, maximo da diferenca, cruzamentos de zero
  e bandas log de 0,001 a 0,3 Hz, 0,3 a 10 Hz e 10 a 100 Hz.
- Ambiente: temperatura, umidade, CO2, luz e presenca.
- Impedancia: log10 de ohm, inclinacao e presenca.
- Imagem: raio da colonia, velocidade da frente e presenca.
- Tempo de inicio fica fora do modelo principal para nao aprender calendario.

## Metodos implementados

- Ridge: campeao inicial tabular, scores expostos para calibracao.
- ESN ensemble: reservatorios esparsos deterministicos, entrada padronizada
  pela dobra de treino, pooling de estado atual e media corrida, leitura Ridge.
- GP pequeno: kernel RBF, teto de treino com subamostragem deterministica,
  scores e incerteza aproximada.
- HMM gaussiano diagonal: forward, Viterbi e EM limitado, loglik fora da dobra.
- CUSUM: primeiro alarme por colonia sobre nivel lento, com baseline inicial.
- Platt um contra resto sobre scores fora da dobra.
- Conformal por colonia: probabilidade media da colonia, cobertura, tamanho
  do conjunto e abstencao quando o conjunto nao tem exatamente uma classe.
- Metricas: balanced accuracy, Brier e logloss.
- Ablacao: so ambiente, so eletrico, so impedancia, so imagem, sem ambiente,
  tudo sem tempo, ambiente permutado e rotulo permutado por colonia.

Aviso de calibracao: Platt ajustado sobre o mesmo fora da dobra e otimista.
Calibracao final pede colonias de calibracao separadas do teste. Conformal por
colonia nao garante lote novo.

## DL, especificacao sem treino fingido

- Menos de 24 colonias ou menos de 8 por classe: sem DL supervisionado.
- TCN causal e primeiro DL, GRU e segundo, com 60 a 150 colonias, 4 a 6 lotes
  e vitoria fora do lote sobre Ridge e ESN.
- TCN de referencia: kernel 3, dilatacoes 1, 2, 4, 8, 16 e 32, campo
  receptivo de 127 janelas. Com janela de 1 hora, sao 127 horas.
- LSTM so com dependencia longa demonstrada.
- Transformer, autoencoder profundo e contrastivo perto de 500 colonias sem
  pretreino forte, ou com pretreino externo validado.
- O relatorio JSON informa elegibilidade por colonias e lotes. Nenhum treino
  DL e fingido em amostra pequena.

## Protocolo de laboratorio controlado

Ordem: Petri fungo puro, substrato controlado, in situ. In vitro cobre as
duas primeiras fases, laboratorio de ambiente controlado.

Fase Petri, calibracao de mecanismo:

- Placa de vidro de 90 mm, PDA ou MEA, fungo puro, frente visivel.
- Mesma linhagem que vai para substrato, mesmo eletrodo, mesma aquisicao,
  mesmas janelas e metricas.
- Saida da fase: ruido, deriva, impedancia basal, evento, lead-lag, optica e
  limiares candidatos travados antes do substrato.
- Compra e checklist ponta a ponta: `docs/bom-fase-petri-shiitake.md`.

Fase substrato, transferencia real controlada:

- Unidade fisica principal: bloco, saco, bandeja ou caixa de substrato de
  shiitake, com massa, geometria, umidade gravimetrica e posicao registradas.
- Serragem: 79 por cento madeira dura, 20 por cento farelo de trigo, 1 por
  cento carbonato de calcio, umidade de 62 por cento base umida mais ou menos
  3 pontos, pH 5,5 a 6,0, particulas de 1 a 3 mm. Camada, profundidade e
  compactacao declaradas por unidade.
- Inoculo padronizado por massa ou disco da margem ativa, idade e linhagem
  constantes, ponto de inoculacao registrado em coordenadas da unidade.
- Eletrodos diferenciais em profundidades e distancias conhecidas, dois
  conjuntos lineares quando couber, adjacentes a 5 mm como referencia inicial,
  sensor exposto de 2 mm, externos injetam corrente na impedancia tetrapolar
  e internos medem diferencial.
- Ambiente de camara: 25 graus C mais ou menos 0,5, umidade externa de 85 por
  cento mais ou menos 5, escuro salvo pulso de imagem, CO2 monitorado e luz
  declarada. Temperatura, umidade, CO2 e luz entram no contrato, nao na
  memoria de quem conduziu.
- Referencia Ag AgCl com ponte salina de agar a 2 por cento fora do caminho
  esperado da frente, ou referencia declarada equivalente.
- Aquisicao diferencial isolada, bruto de 250 amostras por segundo por canal
  com antialias quando o ramo rapido for usado, arquivo imutavel com checksum.
  Serie lenta preservada para minutos, horas e dias.
- Impedancia tetrapolar de 0,1 Hz a 100 kHz, varredura diaria, janelas passivas
  vizinhas excluidas da analise primaria.
- Faraday ou blindagem equivalente com ponto unico de terra, teste de curto,
  aberto, fantasma RC, blindagem aberta e fechada.
- Imagem de superficie calibrada com escala e cor, massa da unidade e, quando
  possivel, corte ou janela de observacao sem destruir a colonia.

Transferencia Petri para substrato:

- Resultado em placa nao transfere automaticamente para bloco de serragem.
- Comparar mesma linhagem, eletrodo, ganho, fs, janela, feature e metrica.
- Validacao deixando regime inteiro fora: treinar Petri e testar substrato,
  depois treinar substrato e testar lote novo.

In situ, depois:

- Tronco, solo, estufa ou campo entram como regime separado, com campo de
  regime no contrato e validacao deixando local e estacao fora.
- Controle sem fungo e morto continua obrigatorio. Sem isso, in situ mede
  clima e eletroquimica do local, nao micelio.

## Controles e parada

Controles por substrato e lote: vivo, sem fungo com disco esteril, morto por
calor antes, morto apos colonizacao, veiculo, manipulacao simulada, fantasma
RC e entrada em curto. Troca de cabos deve inverter diferencial real e nao
artefato de canal. Randomizar tratamento, posicao, canal, eletrodo, orientacao
e ordem. Cegar analise de sinal e imagem.

Piloto: dois lotes em semanas diferentes, por lote e substrato 6 vivas, 4 sem
fungo, 3 morto e 3 veiculo ou manipulacao. Confirmatoria com pelo menos
quatro lotes, tamanho pela variancia do piloto.

Parar ou redesenhar se controle sem fungo classificar igual, ambiente sozinho
igualar eletrico, deriva explicar classe, lead-lag sumir com eletrodo trocado,
impedancia nao concordar com optica ou ganho sobre umidade e imagem for zero.

Mesmo com evidencia repetida contra controles, a conclusao inicial e
associacao com crescimento. Comunicacao e linguagem seguem nao provadas.
