# Protocolo do monitor de estudo

Rodadas de estudo de 2027-01-01, das 03:16 as 11:16 America/Sao_Paulo,
transformadas em sistema. Codigo em `src/protocolo.rs`, aba Swing
"Protocolo monitor", comandos no fim. Sem lista de compra: aqui entra
metodo, numero e limite, nao carrinho.

## O que o estudo mudou no desenho

1. **Geometria manda.** Sinal extracelular depende de pontas hifais ativas
   perto do eletrodo, distancia, caminho condutivo ate a referencia e rede
   em evolucao. Posicao de cada eletrodo, distancia do par diferencial,
   distancia entre canais, material, impedancia e onde esta a referencia
   viajam com o CSV. Sem isso, comparar amplitude entre vasos e comparar
   acoplamento.
2. **Escala lenta.** Evento de fungo cultivavel e de minutos a horas,
   largura mediana perto de 420 s e atraso mediano perto de 180 s em 2 cm
   na literatura de Pleurotus. Segmento de 4 s a 1000 Hz com wavelet e STFT
   fica como ramo de artefato. O caminho principal guarda o bruto lento sem
   filtro destrutivo.
3. **Propagacao e relacao entre canais.** A afirmacao defensavel e atraso
   ordenado com nulo, nao classificacao de segmento isolado. Frente de
   colonizacao e umidade comum tambem atrasam em ordem, entao atraso
   sozinho nao prova sinal viajando.

## Detector de evento lento

`detect_slow_events` em `src/protocolo.rs`:

- baseline por mediana causal em blocos, janela passada maior que o evento;
- escala robusta por MAD do passado, com piso de sigma declarado;
- histerese: limiar alto abre, limiar baixo fecha, ambos em multiplos de
  MAD, nunca em microvolts absolutos;
- duracao minima e maxima declaradas, fusao por periodo refratario;
- saida e tabela de eventos: inicio, pico, fim, amplitude sobre baseline,
  largura, area, canal e qualidade;
- saturacao, lacuna e evento longo demais sao classe de artefato explicita,
  nao silencio;
- taxa e eventos por hora valida, com tempo valido sem lacuna no
  denominador.

Unidade estatistica continua placa ou bloco independente. Evento, segmento
e canal da mesma placa nunca se separam entre treino e teste. Purge e
embargo dimensionados pela duracao do trem e pela autocorrelacao da deriva,
em horas. Limiar, baseline, MAD e hiperparametro ajustados dentro do fold
ou no controle abiotico, nunca no conjunto inteiro.

## Propagacao com nulo obrigatorio

`propagation` pareia eventos entre dois canais dentro de janela de atraso
declarada e reporta fracao pareada, atraso mediano, velocidade so com
distancia conhecida e nulo por deslocamento circular dos tempos, que
preserva intervalos entre eventos. Se o nulo mantem o pareamento, e
artefato comum. Correlograma continuo entra como conferencia, nao substitui
o nulo, porque deriva comum correlaciona todos os canais.

## Frente analogica e fase 0

Eletronica nao e o gargalo, acoplamento e. `front_end` calcula:

- ADS1115 em PGA 16: fundo de escala de mais ou menos 0,256 V, LSB de
  7,8125 microvolts. Spike de 0,5 mV sao cerca de 64 LSB, quantizacao nao
  limita. O problema e impedancia de entrada perto de 710 kohm no PGA
  maximo: fonte de 100 kohm ja divide perto de 12 por cento.
- Amplificador de instrumentacao vale como buffer de alta impedancia e
  rejeicao de modo comum, nao como ganho. Offset diferencial de 100 mV
  vezes ganho 100 satura. Corrente de bias de 0,5 nA em desequilibrio de
  100 kohm gera 50 microvolts, em 1 Mohm gera o spike inteiro.
- Conversor de 24 bits muda o desenho por headroom simultaneo com
  resolucao e rejeicao de 50 e 60 Hz, nao por piso de ruido. Multiplexacao
  sequencial exige timestamp por canal ou skew declarado.

`fase0_problems` reprova ou aprova cada par antes de qualquer fungo, por
tres numeros: offset diferencial, impedancia de cada eletrodo e deriva em
meio esteril, com observacao minima de 72 h. Material que deriva milivolts
por dia em esteril nao entra em coleta viva.

Material e hipotese, nao acessorio. Ag/AgCl bem clorado deriva pouco, mas
segue atividade de cloreto perto de 59 mV por decada e le a quimica que o
fungo muda. Inox revestido e grafite sao polarizaveis, com potencial misto
sensivel a oxigenio, pH e biofilme: par diferencial casado e pergunta sobre
variacao e atraso, nunca potencial absoluto. Potencial de Donnan cresce
junto com a colonizacao e quebra a simetria do par, na mesma escala lenta
do evento procurado. Filtro nenhum separa, controle separa.

## Vedacao, contaminacao e evaporacao

Coleta longa defensavel e vaso fechado do inoculo ao descarte, eletrodos
fixados e selados na tampa antes do inoculo, foto pela tampa e massa total
como leituras nao invasivas.

- Vedacao identica em todos os vasos, incluindo controles, material e
  voltas registrados. Vedacao diferente entre tratamento e controle fabrica
  diferenca de deriva.
- Perder 2 mL de 20 mL em 15 dias concentra solutos perto de 11 por cento
  e move eletrodo e Donnan em milivolts. Massa inicial e final entram como
  covariavel e criterio de exclusao pre registrado.
- Descarte das primeiras 12 a 24 h como transiente de insercao, declarado
  no protocolo, nao escolhido olhando o sinal.
- Foto diaria com grade de eletrodos, criterio visual de contaminacao e de
  frente de crescimento pre registrado, exclusao cega ao sinal.
- Lote so e valido com controle esteril limpo e controle morto sem evento.
  Contaminacao no controle esteril reprova o processo de montagem.

`session_warnings` cobra esses itens e recusa identificador com condicao
experimental no nome, que quebra o cegamento toda vez que alguem lista a
pasta.

## Desenho das 12 placas

Doze placas sao piloto de variancia, nao confirmacao. Numeros em codigo,
`permutation_min_p`, `power_two_sample`, `expected_events`,
`contamination_loss_prob` e `allocation_options`:

- permutacao exata: 3 contra 3 tem p bilateral minimo de 0,10, so 4 contra
  4 alcanca perto de 0,029. Quatro condicoes em 12 placas e triagem
  descritiva, nao teste;
- poder com n igual a 4 por grupo: efeito d igual a 1 fica perto de 29 por
  cento, so d perto de 2 chega perto de 81 por cento. Ausencia de
  significancia aqui nao e ausencia de fenomeno;
- contaminacao de 10 por cento por placa da perto de 34 por cento de chance
  de perder pelo menos uma num grupo de 4;
- alocacao 4-4-4 para primeira afirmacao de existencia contra abiotico,
  6-3-3 para estimar variancia viva sem margem de perda. Escolha declarada
  antes, porque muda o que o resultado pode dizer;
- nenhum tratamento a mais nesta fase. Cada fator divide 12 por mais
  celulas e empurra tudo para baixo do limiar de permutacao;
- posicao na gaiola, par de eletrodos, canal do ADC e ordem de inoculacao
  aleatorizados e registrados. Um lote so e estrato com n igual a 1.

Desfecho primario pre registrado em nivel de placa: taxa de eventos por
hora valida, fracao de tempo em trem ou atraso mediano entre canais.
Amplitude bruta nao e primario.

## Especie: shiitake pergunta, Pleurotus calibra

Shiitake vivo nao tem assinatura eletrica primaria publicada com amplitude,
largura, taxa e propagacao proprias. LaRocco 2025 e memristor de micelio
desidratado e reidratado com tensao aplicada, nao spike vivo, e nenhum
parametro dele entra no protocolo vivo.

Pleurotus tem controle positivo publicado: evento lento, propagacao
multicanal com atraso, anisotropia e resposta a estimulo. Corrida curta de
Pleurotus com mesmo eletrodo, aquisitor, detector e nulo, fora das 12
placas, calibra a cadeia como fantasma biologico. Sem isso, negativo em
shiitake e ininterpretavel: especie quieta, cadeia surda ou frente de
crescimento mascarando tudo.

Shiitake em agar avanca perto de 2 mm por dia. Em 15 dias a frente ainda
atravessa a grade, entao a coleta mede colonizacao, nao regime. Foto diaria
da frente entra como covariavel principal, e afirmacao de propagacao so na
janela pos cobertura ou com frente no modelo.

## Estimulo com sham e analise cega

Hierarquia para placa fechada: luz azul perto de 470 nm primeiro, sem
contato e reversivel; temperatura uniforme da gaiola inteira depois, so com
gradiente entre eletrodos do par abaixo de perto de 0,1 grau, porque 1 grau
de diferenca gera artefato do tamanho do spike; mecanico por ultimo;
quimico fora da fase fechada. UV fora da primeira fase.

Sham identico ou nao e estimulo: mesmo LED, corrente, driver, clique e
calor, com obturador opaco. `sham_problems` cobra o desenho. Todo vaso
recebe estimulo e sham na mesma agenda, incluindo esteril e morto. O
estimando pre registrado e interacao, em `interaction_estimand`: resposta
ao estimulo menos sham, em viva, menos a mesma diferenca em controle.

Crossover dentro da placa, ordem aleatorizada, blocos e lavagem em horas
dimensionados pelo trem. Detector congelado antes do primeiro estimulo.
Agenda gerada por script com hash de compromisso, tempos de estimulo em
arquivo separado no mesmo relogio da aquisicao, placas com identificador
opaco e chave de condicao separada. `blind_commitment` e
`verify_blind_commitment` implementam o compromisso por SHA-256. Pipeline
roda inteiro no dado cego e a chave abre uma vez. Analise depois da
abertura e exploratoria e rotulada assim.

## Registro e proveniencia

Tres camadas separadas e nomeadas:

1. **Bruto imutavel**: como o aquisitor gravou, codigo bruto do ADC,
   contador monotonico de amostra, timestamp e flags, sem conversao nem
   filtro, em blocos fechados com hash proprio em manifesto append only.
2. **Metadado de sessao legivel**: identificador opaco, geometria e
   material de cada eletrodo, ganho, fundo de escala, calibracao e data,
   firmware e commit, relogio e sincronizacao, vedacao, lote, massa e
   agenda de estimulo por hash.
3. **Derivado reproduzivel**: tabela de eventos e features geradas por
   script versionado a partir do bruto, com hash do bruto de entrada.
   Derivado se apaga e regenera, bruto nunca.

`sha256_hex` e SHA-256 puro sem dependencia nova, com vetor de teste
conhecido. `manifest_line` gera a linha do manifesto. Nenhum formato
dispensa manifesto externo com hash do bruto como foi gravado.

Relogio: RTC compensado perto de 2 ppm acumula perto de 2,6 s em 15 dias,
cristal comum de 10 a 20 ppm acumula 13 a 26 s, conta em `clock_drift_s`.
Mesmo aquisitor cancela a deriva no atraso entre canais. Relogios
diferentes contaminam latencia estimulo resposta e casamento com foto e
pesagem. Um relogio so por experimento sempre que der, contador monotonico
e tempo de parede guardados juntos, correcao de deriva so na camada
derivada com formula registrada, nunca editando timestamp do bruto.

Calibracao e dado, nao memoria: ganho, fundo de escala, offset medido e
temperatura do estagio por sessao, fantasma e curto de entrada no inicio e
no fim gravados como trechos identificados, impedancia inicial e final,
offset diferencial e massa com timestamp no metadado.

## Comandos

```bash
# Demo sintetico rotulado da cadeia inteira
cargo run --release -- protocolo-demo

# Eventos lentos e propagacao com nulo num CSV tempo_s,canal0,canal1 em microvolts
cargo run --release -- eventos-lentos --csv serie.csv --distance-cm 2 --max-lag-s 900

# Linha de manifesto SHA-256 do arquivo bruto
cargo run --release -- proveniencia --arquivo bruto.csv
```

## Limites honestos

Evento lento e atraso ordenado compativel nao provam comunicacao, linguagem
ou causa. Shiitake vivo segue sem assinatura publicada, a taxa de Pleurotus
dimensiona sem prometer, e 12 placas estimam variancia sem confirmar efeito
moderado. Negativo sem controle positivo nao mata hipotese, positivo sem
sham e sem nulo nao prova nada.
