# Correcoes da revisao 2027-01-01

## Veredito
Banco de prova sintetico e interface cientifica. Nao e sensor agricola validado. Nenhum paper conferido valida AMF em solo diagnosticando estresse hidrico ou nutricional.

## Correcoes aplicadas
STFT em hertz e segundos com fs configuravel. Wavelet MAD absoluto do nivel fino. Dominante por pico, centroide ponderado, spike por evento com refratario e taxa por segundo. CSV rejeita invalido, NaN, infinito e tempo nao monotonico. CV expanding window so passado com purge de 1 segmento. RF limpa refit. CNN dropout desligado em predicao e confianca softmax. Interpret sem valores inventados. Serial aceita seq,time_ms,signal_uV,checksum_xor_hex. RAG sem /root, chave por ambiente, resumo descritivo sem fisiologia.

## Metadados obrigatorios do experimento
fs, ganho, eletrodo, distancia, impedancia, unidade, proveniencia, controle, vaso ou bloco, tratamento, umidade, temperatura, condutividade, calibracao e hash dos dados.

## Protocolo
Fase 0 metrologia sem biologia: curto, aberto, fantasma, salina, solo esteril umido e seco, ruido RMS, deriva 24 h, 60 Hz.
Fase 1 Pleurotus ou Lentinula, diferencial, 1 a 10 Hz e rajadas, controles sem inoculo, morto, polaridade e Faraday.
Fase 2 estimulo randomizado e cego, rotulo e evento experimental.
Fase 3 microcosmo planta AMF, agua e fosforo fatoriais, controles sem planta, sem AMF, AMF morto e solo esteril, verdade por umidade gravimetrica, biomassa, colonizacao e fosforo foliar.
Fase 4 campo piloto so se separar em unidades independentes, leave one block out e leave one week out.

## Metricas e parada
AUC, balanced accuracy, calibracao, latencia, falso alarme por dia, custo por ponto. Ablacao ambiente, eletrico, ambos e controle abiotico. Parar se controle sem fungo classificar igual, deriva explicar classe ou ganho sobre umidade capacitiva for zero.

## BOM Brasil, indice 2027-01-01, sem frete
Bancada 1 canal R$ 532,98. Campo piloto 2 canais R$ 2.135,01. Validacao seria R$ 6.473,80. Conferir pagina, estoque e procedencia antes de pagar. AD620 modulo e INA128 conferido sao rotas realistas, INA118PB de indice R$ 675,32 nao e caminho barato.

## Limites
Serializacao completa de modelo, ESN sequencial, Swing estruturado, R agrupado, HDF5 real, ADC, broker e GPU seguem pendentes de contrato ou hardware. Nenhum resultado biologico inventado.
