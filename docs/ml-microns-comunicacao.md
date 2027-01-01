# ML, microns e comunicacao fungica

## Veredito curto
O mycelium atual classifica segmentos sinteticos de canal unico. Ele ainda nao identifica mudanca de microns, nao le comunicacao e nao diagnostica estresse. A escala biologica util e lenta: crescimento de ponta, transporte ionico, calcio, ROS, mecanossensacao e mudanca de impedancia podem produzir eventos de minutos a horas. Segmento de 4 s a 1000 Hz serve como ramo de artefato e baseline, nao como relogio principal.

## Todos os metodos atuais
| Metodo | Papel honesto | Forca | Limite central | Decisao |
|---|---|---|---|---|
| Ridge classico | Baseline linear sobre 8 features | Rapido, auditavel, pouca amostra | Features resumem demais, softmax nao e probabilidade calibrada | Manter como baseline principal |
| ESN reservoir | Memoria temporal nao linear | Barato, estado rico | Entrada em microvolts crus, so estado final, leak sem unidade de tempo, raio espectral estimado | Reformular com normalizacao, multiplas escalas e estado medio |
| CNN sobre ESN | Readout espacial | Aprende padrao nao linear | Grade de neuronios tem vizinhanca arbitraria, pouca amostra, confianca softmax sem calibracao | Rebaixar, preferir TCN 1D multicanal quando houver dado |
| Random Forest | Baseline tabular nao linear | Robustez e importancia | Bootstrap por segmento vaza grupo, probabilidade de voto nao calibrada | Manter com validacao agrupada |
| SVM RBF | Margem em feature tabular | Bom em amostra pequena | Gamma sensivel a escala, confianca softmax inventada sobre margem | Manter, calibrar fora da amostra |
| Interpret | Relatorio descritivo | Nao inventa fisiologia apos correcao | Coherence e fracao de energia, nao coerencia entre canais | Renomear na documentacao e nao usar como prova |
| RAG LLM | Resumo textual opcional | Organiza limite e proximo teste | Nao e sensor, nao e ML de sinal, pode narrar rotulo | Fora do caminho cientifico padrao |
| R baselines | Comparacao externa | SVM, RF e Ridge reproduziveis | Holdout por linha vaza vaso, bloco e semana | Exigir grupo no CSV |
| Features STFT wavelet | Resumo espectral | Hertz e segundos apos correcao | Janela curta para evento lento, wavelet pode apagar deriva real | Dois ramos, lento bruto e rapido artefato |
| Aquisicao serial mock | Contrato de entrada | Checksum e sequencia no caminho serial | Canal unico, sem calibracao ADC, sem impedancia, sem geometria | Multicanal diferencial com metadados |

## Micron nao e voltagem
Mudanca de 1 micron na ponta da hifa nao tem conversao universal para microvolts. O sinal depende de distancia ponta eletrodo, area, material, impedancia de interface, caminho ionico, umidade, salinidade, temperatura, referencia e geometria do micelio. Sem calibracao optica simultanea, afirmar resolucao de microns a partir de voltagem e invencao.

Orcamento minimo:
1. Registrar posicao de cada eletrodo em microns, distancia entre pares, area e material.
2. Medir impedancia antes, durante e depois.
3. Fotografar ponta e rede com escala calibrada em microns por pixel.
4. Estimar velocidade de crescimento em microns por hora por vaso.
5. Relacionar evento eletrico e deslocamento optico com atraso, incerteza e controle sem fungo.
6. Reportar menor deslocamento detectavel somente no arranjo medido, com intervalo.

ADC: LSB referido a entrada igual fundo de escala dividido por 2 elevado a bits e ganho. Exemplo implementado: 16 bits, fundo 3,3 V e ganho 1000 dao LSB perto de 0,05 microvolt. Isso nao garante resolucao real, porque ruido de eletrodo, deriva, 60 Hz, quantizacao e amplificador mandam. Resolucao efetiva precisa ENOB, ruido RMS em banda, deriva de 24 h e fantasma resistivo.

## Comunicacao, sem mito
Evidencia segura: fungos geram potenciais eletricos, ondas de calcio e ROS, respostas a toque, luz, umidade e nutrientes, e propagacao espacial pode ser medida. Evidencia fraca: linguagem, palavras, intencao e conversa entre plantas mediada por AMF. AMF e biotrofico obrigatorio, entao micelio AMF solto sem raiz nao e peca de sensor sustentavel.

Mecanismos plausiveis:
1. Canais ionicos e bombas alteram potencial de membrana.
2. Calcio intracelular propaga como onda quimica e eletrica acoplada.
3. ROS participa de sinalizacao e estresse oxidativo.
4. Mecanossensacao responde a deformacao, toque e crescimento contra obstaculo.
5. Transporte de nutrientes e agua muda condutividade e impedancia do meio.
6. Eletroquimica do eletrodo imita biologia quando umidade, sal, pH e corrosao mudam.

Teste de comunicacao exige emissor, receptor, canal interrompivel, mensagem variavel, resposta especifica e controle abiotico. Correlacao e lead-lag sozinhos nao bastam.

## Arquitetura ML recomendada
Entrada: serie longa multicanal bruta preservada, 1 a 10 Hz principal, rajadas curtas para artefato, ambiente sincronizado, imagem calibrada e metadados completos.

Camada 1, metrologia: fantasma, curto, aberto, salina, solo esteril, deriva, impedancia e rejeicao de 60 Hz.
Camada 2, descritiva: change point, evento MAD, duracao, area, taxa, lead-lag, coerencia real entre canais e espectro lento.
Camada 3, estado: HMM ou modelo de estado espaco para regimes, GP para deriva e incerteza, CUSUM para alarme.
Camada 4, classificacao: Ridge e SVM em features lentas, RF como baseline, TCN 1D multicanal quando houver unidades independentes suficientes.
Camada 5, sequencia: transformer pequeno somente com muitos vasos e semanas independentes, senao memoriza calendario.
Camada 6, causalidade cautelosa: intervencao randomizada, canal cortado, fungo morto, eletrodo trocado, polaridade invertida e controle abiotico. Granger e lead-lag sao triagem, nao prova.

Validacao: deixar fora vaso, bloco, semana e lote de inoculo inteiros. Purge e embargo entre treino e teste. Metricas balanced accuracy, AUC, Brier, calibracao, falso alarme por dia, latencia e custo por ponto. Ablacao ambiente, eletrico, imagem, combinacoes e controle sem fungo.

## Implementado nesta rodada
Modulo longseries com change point por segmentacao binaria e penalidade BIC robusta, evento por residuo contra mediana movel e MAD, lead-lag multicanal por correlacao cruzada de diferencas, metrologia ADC, tempo de crescimento em microns e balanced accuracy. CLI analyze-long le CSV tempo mais canais e emite JSON. Swing ganhou aba Serie longa e microns.

Uso:
mycelium-net analyze-long --csv serie.csv --max-lag-s 3600 --adc-bits 16 --full-scale-uv 3300000 --gain 1000

CSV: primeira coluna tempo em segundos, demais colunas canais em microvolts.

## Criterio de parada
Parar ou redesenhar se controle sem fungo classificar igual, se ambiente sozinho igualar eletrico, se deriva explicar classe, se lead-lag sumir com eletrodo trocado, ou se ganho sobre umidade capacitiva for zero.

## Orcamento quantitativo de projeto
Velocidade nominal de frente para dimensionar: 3 microns por minuto, faixa de projeto 0,5 a 10 microns por minuto, medir por especie e meio. Eletrodo de 30 microns e atravessado em cerca de 10 minutos. Passo de 250 microns separa chegadas por cerca de 83 minutos. Matriz 16 por 16 com passo 250 microns cobre 3,75 mm e cerca de 21 horas de frente. Geometria multiescala: centro denso 50 a 100 microns, matriz 200 a 300 microns, bracos 400 e 800 microns.

Eletrodo circular raio 15 microns: area 707 microns quadrados, capacitancia interfacial perto de 141 pF a 20 microfarad por cm quadrado, reatancia cerca de 1,1 megaohm em 1 kHz e 113 kiloohm em 10 kHz. Varrer impedancia em 1, 10, 30 e 100 kHz, escolher frequencia por sensibilidade e medir espectro completo periodicamente. Cobertura de 10 por cento pode elevar impedancia perto de 11 por cento, cobertura de 50 por cento perto de 100 por cento, mas exsudato e ion podem inverter sinal.

Ruido termico nao manda: 100 kiloohm em 10 Hz da cerca de 0,13 microvolt RMS. Deriva manda: eletrodo 10 microvolts a 1 milivolt por hora, temperatura diferencial 0,2 a 1 milivolt por kelvin, polarizacao 1 nanoampere em 100 kiloohm gera 100 microvolts, modo comum com descasamento de 1 por cento transforma 10 milivolts em 100 microvolts. Orcamento residual realista perto de 39 microvolts RMS. Evento isolado de 10 microvolts em um canal nao e confiavel sem padrao espacial e impedancia concordante.

Aquisicao: filtro analogico 10 a 30 Hz, bruto 250 a 1000 amostras por segundo ou sigma delta equivalente, rejeicao 60 Hz, decimacao para 1 a 10 Hz, features por minuto. ADC 24 bits ou ganho programavel com servo de offset evita saturacao por deriva. Potencial e impedancia intercalados, amostra de potencial durante excitacao marcada invalida.

Criterios bancada: deriva diferencial mediana menor que 20 microvolts em 6 horas em agar sem fungo, percentil 95 menor que 50 microvolts, ruido RMS menor que 5 microvolts na banda lenta, coeficiente de variacao de impedancia menor que 2 por cento em 24 horas sem fungo. Criterios modelo: erro medio de chegada menor que 30 minutos, F1 change point maior que 0,80 com tolerancia de 30 minutos, menos de 1 falso alarme por arranjo por dia em controle, balanced accuracy maior que 0,75 em colonias novas e ganho minimo de 0,10 sobre baseline simples, cobertura de intervalo de 90 por cento entre 85 e 95 por cento.

Unidade experimental e colonia, nao janela. Piloto cerca de 6 colonias por condicao estima variancia. Efeito pareado padronizado 0,8 pede cerca de 13 colonias. Efeito independente pede cerca de 25 por grupo.

## Papers e leitura
Ganoderma lucidum em MEA com 59 eletrodos, optica, impedancia, controle esteril e biocida: atividade sobe quando frente alcanca eletrodo, 16,3 microvolts perto contra 6,1 longe, impedancia cai 46,4 por cento perto contra 7,2 longe, DOI 10.1557/s43579-026-01041-7. Sustenta origem associada ao micelio e ponta em crescimento, nao linguagem.
Pleurotus ostreatus 8 canais diferenciais a 1 Hz por cerca de 15 dias: spike mediano 420 s, amplitude mediana 0,6 milivolt, intervalo mediano 1,8 hora, atraso adjacente cerca de 180 s a 2 cm, velocidade aparente 0,7 cm por minuto, DOI 10.1038/s41598-026-47035-2. Propagacao aparente, sem imagem simultanea, sem ion identificado, replicacao independente pendente.
Fusarium oxysporum diferencial com Faraday: PSD cerca de 1604 por cento maior com fungo, DOI 10.1016/j.isci.2025.113484. Farmacologia com 3 replicas nao significativa e DMSO imitando efeito em ouro alerta artefato quimico.
Aspergillus nidulans calcio local cerca de 1500 microns, DOI 10.1093/pnasnexus/pgad012. Sinalizacao local milimetrica, nao conversa de metros.
Revisao critica Buffi DOI 10.1093/femsre/fuaf009. Linguagem Adamatzky DOI 10.1098/rsos.211926 e critica Blatt DOI 10.1016/j.funeco.2023.101326. Unidades por limiar arbitrario nao viram palavras.
AMF dialogo quimico estrigolactona, Myc LCO e CO, oscilacao de calcio nuclear na planta, DOI 10.3390/genes16020143. Nao confundir com spike extracelular de Pleurotus. Redes micorrizicas comuns alegacao popular excede evidencia, DOI 10.1038/s41559-023-01986-1.
Mecanismos: H ATPase, K, Ca, Cl, corrente de ponta, poro septal, turgor, pH e condutividade. Cch1 Mid1 calcio sem analogia simples com potencial de acao neuronal, DOI 10.1074/jbc.M109.056218. ROS Nox e calcio local, DOI 10.1111/1462-2920.12326. Mecanossensacao MSL, DOI 10.1128/mbio.00788-26.

## Auditoria de validacao que continua aberta
Segmento sobreposto nao e replica. RawSegment ainda nao carrega vaso, bloco, canal, eletrodo, tratamento, semana e ambiente. Carga ainda segmenta por amostras. Confianca Ridge, RF, SVM e CNN nao e calibrada. CNN 2D sobre grade de neuronios segue rebaixada. RAG e resumidor LLM, nao recuperacao. Proxima ordem: contrato de dados por grupo, janela em segundos, feature v2 lenta, ablacao ambiente, calibracao, serializacao, ESN com pooling ja iniciado, TCN 1D so com colonias independentes.
