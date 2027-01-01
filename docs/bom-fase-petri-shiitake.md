# BOM primeira fase, shiitake em Petri, 12 placas, 15 dias

Data de preco: 2027-01-01. Sem compra feita. Precos de pagina lida ou indice de busca no Brasil, sem frete, sem estoque garantido. Conferir pagina, validade, linhagem, voltagem e frete antes de pagar. Item marcado cotar nao entrou como promessa de preco.

Objetivo: aprender sinal real de micelio com controle. Fluxo: metrologia sem fungo, Petri fungo puro, substrato em laboratorio controlado, depois in situ. Petri calibra mecanismo e artefato, nao prova agricultura nem comunicacao.

## Desenho fechado para dimensionar compra

Uma gaiola de Faraday, 12 placas de Petri de 90 mm, 1 aquisitor a bateria, coleta de 15 dias com garantia de desenho, nao garantia biologica.

Canais por placa: 2 pares diferenciais, um perto da frente esperada e um longe como controle espacial, mais 1 referencia comum da placa. Total: 24 canais diferenciais, 48 eletrodos de sinal, 12 referencias, 60 pontos de contato. Impedancia tetrapolar entra em janela separada e marcada, nunca misturada com potencial passivo durante excitacao.

Aquisicao lenta principal: 1 amostra por segundo por canal, com antialias analogico e media interna quando o ADC permitir. Rajada rapida: 250 amostras por segundo por canal, 5 minutos por hora programados, mais rajada por evento se o firmware provar que nao perde o lento. Se rajada e lento brigarem, lento manda.

Frente analogica recomendada para 12 placas: ADS1115 com ganho programavel por par diferencial, protecao, filtro passa baixas e resistor de polarizacao definido por placa. AD620, INA128 e INA333 entram em poucos canais de comparacao, nao em 24 modulos caros sem prova de ganho. ADS124S08 e upgrade de segunda etapa com PCB propria.

HW-50: identidade nao confirmada. Nao comprar. O nome apareceu como conector Samtec, sistema de soldagem, sensor industrial, freezer, carabina e brinquedo. Sem foto, serigrafia, fabricante e link de origem, HW-50 fica fora da BOM e fora dos totais.

## Cartao de memoria, conta completa

Tempo: 15 dias igual a 1.296.000 segundos.

Registro lento binario: carimbo compartilhado, 24 canais em inteiro de 16 bits e campos de ambiente e qualidade, 64 bytes por segundo. Total lento: 82,9 MB.

Registro lento em inteiro de 32 bits: 112 bytes por segundo. Total: 145,2 MB.

CSV lento: cerca de 222 bytes por segundo com 24 canais e metadados curtos. Total: 287,7 MB.

Rajada de 250 Hz por 5 minutos a cada hora: 1800 minutos igual a 108.000 segundos de rajada em 15 dias. Binario de 64 bytes por quadro: 1,73 GB. CSV de 222 bytes por quadro: 6,00 GB.

Rajada continua de 250 Hz por 15 dias: binario 20,74 GB, CSV 71,93 GB. Nao e o desenho recomendado.

Foto: 12 placas, foto a cada 6 horas, 3 MB por foto: 2,16 GB. Foto diaria de 5 MB: 0,90 GB.

HDF5: tamanho perto do binario se guardar inteiro e comprimir por bloco, mas cabecalho, metadado e recuperacao apos queda de energia pesam. No aquisitor, gravar binario simples com bloco, sequencia e CRC. Converter para HDF5 e CSV no computador, com hash do arquivo bruto.

Compra: 2 cartoes microSD de 64 GB, classe 10 ou UHS I, um principal e um reserva clonado e testado. Minimo aceitavel: 32 GB se foto for diaria e rajada for 1 minuto por hora. Garantia de desenho: 64 GB, porque CSV, foto, log, copia de seguranca e erro de firmware cabem sem apagar nada no meio.

Preco observado: SanDisk Ultra 64 GB por R$ 124,90 na LIG Imports, indice e pagina em 2027-01-01, link https://www.ligimports.com.br/produto/cartao-de-memoria-sandisk-microsd-64gb-e-adaptador-classe-10/ . Dois cartoes: R$ 249,80 sem frete.

## Bateria, consumo e fallback

Meta de consumo medio medida na bateria: no maximo 20 mA medios no envelope de garantia, incluindo lento de 1 Hz, rajada de 5 minutos por hora, escrita em cartao em lotes, sensores de ambiente e camera amortizada. Se medir mais que isso no fantasma, a conta de bateria refaz antes de inocular.

Conta: 20 mA por 360 horas igual a 7,2 Ah na tensao da bateria. Em pack 2S de 7,4 V nominais, energia pedida perto de 53 Wh antes de margem, se o consumo for referido a 7,4 V. Para nao misturar tensao, a regra de compra e energia: pelo menos 75 Wh nominais no pack principal e outro pack igual de fallback.

Celula 18650 de 2600 mAh: 9,62 Wh nominais por celula. Oito celulas: 77,0 Wh nominais. Desenho: pack principal com 8 celulas em 2S4P, pack fallback com 8 celulas em 2S4P, total 16 celulas. Usavel prudente de 70 por cento: cerca de 54 Wh por pack. Isso cobre o envelope de 20 mA medios em 7,4 V por 15 dias com pouca folga, por isso a medicao no fantasma manda. Se consumo medio passar de 20 mA, ou reduz rajada e camera, ou sobe para 12 celulas por pack.

Fallback sem perder coleta: dois packs ligados por OR ideal ou diodos de baixa queda dimensionados, fusivel por pack, conector polarizado, troca com o outro pack ja conectado. Nunca desligar os dois. Firmware grava bloco com CRC, fecha arquivo por hora, mantem relogio RTC com bateria propria e retoma com marcador de reinicio se cair.

Power bank de 10000 mAh serve para teste curto e comparacao de ruido, nao como garantia de 15 dias, porque desligamento com carga baixa e ruido do conversor interno precisam prova.

Precos observados: celula 18650 de 2600 mAh por R$ 35,59 na Natal Makers, fora de estoque no indice, link https://natalmakers.lojavirtualnuvem.com.br/produtos/bateria-recarregavel-li-ion-36v-2600mah-18650-sem-top-zhdf7 . Dezesseis celulas pela referencia: R$ 569,44 sem frete. BMS 2S, suportes, niquel, isoladores, fusivel e carregador 2S: cotar, nao montar pack sem protecao.

## Gaiola, prateleiras, ventilacao e camera

Placa de 90 mm com passo de 120 mm: 3 por 2 por prateleira ocupa 360 mm por 240 mm. Duas prateleiras fecham 12 placas.

Dimensao interna recomendada da gaiola: 560 mm de largura, 380 mm de profundidade, 560 mm de altura. Largura extra guarda aquisitor, bateria e caixa blindada fora da area das placas. Altura: 2 prateleiras com 200 mm livres cada, mais topo para camera e luz de foto.

Estrutura: moldura de madeira, PVC ou aluminio isolado, revestida com tecido ou malha condutora continua. Porta com sobreposicao de malha de pelo menos 50 mm em todo o perimetro. Costura e emenda com continuidade medida no multimetro. Ponto unico de referencia da blindagem, definido e anotado. Cabo que sai da gaiola ou e blindado com malha terminada na gaiola, ou nao sai durante a coleta.

Ventilacao: gaiola de Faraday nao e incubadora selada. Respiro com malha condutora fina em duas faces opostas, sem furo aberto grande. Temperatura e umidade dentro e fora registradas. Se aquecer, ventilador fica fora da zona de medicao ou desligado durante janela primaria, porque motor e fonte chaveada viram ruido.

Camera: 1 camera por prateleira ou celular em suporte fixo com foto programada e luz breve marcada no log. Escala milimetrada no mesmo plano da placa. Foto a cada 6 horas no desenho de memoria. Luz de foto nao pode virar tratamento escondido: mesmo horario, mesma duracao, registrado.

Tecido Faraday observado: peca de 55 cm por 150 cm por R$ 66,24 no Mercado Livre, indice em 2027-01-01. Para gaiola de 560 por 380 por 560 mm, comprar 4 pecas para parede, porta, respiro, sobra e remendo. Referencia: R$ 264,96 sem frete.

## Fios, jumpers, conectores e terminais

Por placa: 3 cabos blindados de par trancado, 2 pares diferenciais e 1 referencia com retorno. Comprimento medio de 0,9 m por cabo. Total bruto: 12 placas vezes 3 cabos vezes 0,9 m igual a 32,4 m. Com sobra de 30 por cento: 42,1 m. Comprar rolo ou corte de 50 m de cabo manga blindado de 2 vias.

Cabo observado: manga 2 por 26 AWG com malha de cobre por R$ 3,14 por metro na Proton Cabos, pagina lida em 2027-01-01, link https://loja.protoncabos.com.br/cabo-manga-2-x-26awg-vias-col-blind-malha-cobre-verde-palha.html . Cinquenta metros: R$ 157,00 sem frete. Cabo controle 2 por 0,50 mm2 por R$ 5,51 por metro fica como alternativa robusta, mas pode tracionar eletrodo.

Jumpers e chicotes internos: 120 jumpers Dupont femea femea e macho femea de 20 cm, 40 jumpers de 10 cm para I2C e alimentacao curta, 24 chicotes JST XH de 2 vias, 12 chicotes JST XH de 3 vias, 72 terminais ferrule para fio flexivel, 36 conectores de parafuso ou borne, 24 pares de conector polarizado para eletrodo, 10 BNC femea de painel para fantasma e comparacao, 20 garras jacare pequenas para bancada, 1 rolo de fio flexivel vermelho, 1 preto, 1 verde ou amarelo para referencia, termo retratil sortido, abracadeiras, etiqueta para cada cabo nas duas pontas.

Regra de fiacao: par diferencial trancado ate perto do eletrodo, malha ligada em um ponto definido, referencia nao vira antena, cabo de bateria longe de cabo de sinal, I2C curto, SPI curto, cartao e camera longe da frente analogica.

## Eletronica, itens e precos observados

| Item | Quantidade fase 12 placas | Funcao e especificacao | Preco observado 2027-01-01, sem frete |
|---|---:|---|---:|
| ADS1115 modulo | 12 | ADC 16 bits, 2 pares diferenciais por modulo, ganho programavel | R$ 21,90 cada, Magazine Luiza, total R$ 262,80 |
| Multiplexador I2C TCA9548A | 2 | Enderecos repetidos dos ADS1115, barramento curto | Kit com 6 por R$ 233,27 em importador, cotar nacional |
| ESP32 DevKit ou ESP32 S3 | 2, um reserva | Aquisitor, RTC, cartao, sensores, sono entre amostras | R$ 97,90 referencia Elecvora ESP32 DevKitC |
| Modulo microSD SPI | 2 | Gravacao local binaria com CRC | Cotar, conferir nivel de 3,3 V |
| Cartoes microSD 64 GB | 2 | Principal e reserva testado | R$ 124,90 cada, total R$ 249,80 |
| AD620 modulo | 2 | Comparacao de frente analogica em poucos canais | R$ 21,75 no Pix, MakerHero, total R$ 43,50 |
| INA128P | 1 | Comparacao precisao, procedenca conferir | R$ 48,00 indice Mercado Livre |
| INA333 modulo | 1 | Comparacao baixo consumo bateria | R$ 152,78 indice importacao incerta |
| ADS124S08 chip | 1 | Upgrade 24 bits segunda etapa, exige PCB | R$ 107,92 indice Mercado Livre |
| Power bank 10000 mAh | 1 | Teste curto e ruido, nao garantia 15 dias | R$ 68,39 KaBuM |
| Celulas 18650 2600 mAh | 16 | Pack principal 2S4P e fallback 2S4P | R$ 35,59 cada referencia, total R$ 569,44 |
| BMS 2S, suporte, fusivel, carregador 2S | 2 conjuntos | Protecao e carga fora da coleta | Cotar |
| TP4056 com protecao | 2 | Carga de celula unica em bancada | R$ 13,29 cada Natal Makers |
| Fonte USB 5 V | 1 | Recarga fora da medicao | R$ 15,90 indice, conferir corrente |
| Isolador USB ADuM3160 | 1 reserva | Quebrar loop de terra com computador | R$ 78,75 MakerHero, fora de estoque na leitura |
| Conversor isolado B0505S 1W | 4 | Alimentacao isolada frente analogica, ruido testar | R$ 9,90 cada Multi Robotica, total R$ 39,60 |
| Tecido Faraday 55 por 150 cm | 4 | Gaiola, porta, respiro, sobra | R$ 66,24 cada indice, total R$ 264,96 |
| Cabo blindado 2 vias | 50 m | Eletrodos, pares trancados, sobra 30 por cento | R$ 3,14 por metro, total R$ 157,00 |
| Caixa Hammond 1550B ou similar | 1 | Blindagem eletronica e BNC | R$ 97,65 indice |
| BNC femea painel kit 10 | 1 | Fantasma, gerador, comparacao | R$ 27,90 indice |
| Eletrodo Ag AgCl descartavel pacote 50 | 4 | Triagem e comparacao, gel limita cultura | R$ 20,60 cada Drogasil, total R$ 82,40 |
| Grafite pacote 10 | 6 | Eletrodo carbono comparacao, 60 pontos | R$ 33,46 cada indice, total R$ 200,76 |
| Fio inox 304L 0,50 mm rolo 0,5 kg | 1 | Eletrodo reutilizavel comparacao | R$ 124,51 indice |
| Eletrodo ouro PCB ENIG | 5 a 10 depois | Area conhecida, geometria fechada antes | Cotar fabricacao, Micropress referencia |
| Referencia ponte salina Ag AgCl | 1 a 2 | Referencia estavel separada do meio | Cotar modelo certo, combinado pH R$ 887,40 nao e o item ideal |
| Multimetro True RMS 6000 contagens | 1 | Continuidade, alimentacao, fantasma, offset | R$ 229,90 Loja do Mecanico |
| Gerador DDS | 1 | Injecao conhecida com atenuador | R$ 149,90 indice |
| Protoboard 830 pontos | 2 | Fantasma rapido, depois soldar rede | R$ 12,90 cada Curto Circuito |
| Resistores filme metalico 1 por cento | 8 kits de valor | Ganho, atenuador, fantasma, terminacao | R$ 23,88 por kit indice |
| Capacitores filme | 4 kits | Fantasma RC, passa baixas, desacoplamento | R$ 39,11 kit poliester indice |
| Jumpers, JST, ferrule, borne, termo retratil, etiqueta | 1 lote completo | Fiacao repetivel e identificada | Cotar lote, nao improvisar no dia |
| Sensor temperatura umidade I2C | 2 | Dentro e fora da gaiola | Cotar BME280 ou SHT, calibrar |
| RTC DS3231 com bateria | 1 | Tempo sem rede por 15 dias | Cotar |
| Camera por prateleira ou suporte celular | 2 | Frente, cobertura, contaminacao, escala | Suporte R$ 15,99 indice, camera cotar |

Totais eletronica de referencia, sem frete e sem itens cotar: minimo 1 canal R$ 410,95. Comparacao recomendada de bancada R$ 1.692,88. Desenho 12 placas soma ADS1115, cartoes, baterias, tecido, cabo e eletrodos, entao nao comparar direto com bancada de 1 canal.

## Biologia e laboratorio, itens e precos observados

| Item | Quantidade primeira fase | Funcao e especificacao | Preco observado 2027-01-01, sem frete |
|---|---:|---|---:|
| Placa Petri descartavel esteril 90 por 15 mm pacote 10 | 4 pacotes | 12 placas, controles, repeticao, descarte | R$ 9,56 pacote Instrumental Tecnico |
| Placa Petri vidro borossilicato 90 mm | 12 | Reuso, foto, eletrodo fixo | R$ 17,76 unidade catalogo antigo, total R$ 213,12 |
| PDA sache para 1000 mL | 2 | Meio principal, cerca de 40 placas por litro | R$ 78,51 cada Sullab |
| PDA Merck 500 g | 0 ou 1 | Padrao laboratorio, excesso primeira fase | R$ 439,12 Pro Analise |
| DME 500 g mais agar 15 g | 1 conjunto | MEA caseiro comparacao, registrar receita | R$ 58,60 total indice |
| MEA Merck 500 g | 0 ou 1 | Meio malte padronizado | R$ 880,37 Pro Analise |
| Spawn shiitake 2 kg | 1 | Aprender tecnica, nao prova cultura pura | R$ 30,00 anuncio antigo, confirmar |
| Cultura pura shiitake tubo ou placa | 2 a 4 | Fungo puro com linhagem e data | Cotar Fungitake ou colecao |
| Alca inoculacao descartavel pacote 100 | 1 | Transferencia esteril | R$ 29,45 Forlab Express |
| Cabo bisturi numero 4 e laminas | 1 mais caixa | Cubo de agar repetivel | Cabo R$ 19,89, laminas desde R$ 29,90 indice |
| Pinca anatomica inox 14 cm | 2 | Fragmento e tampa sem mao | R$ 20,90 indice |
| Bico Bunsen ou lamparina | 1 | Flambar metal e boca de frasco | Bico R$ 47,65 Alfa Mare, gas nao incluido |
| Alcool 70 por cento 1 L | 2 | Bancada, luva, exterior placa | R$ 16,24 cada indice |
| Hipoclorito 2,5 por cento 1 L | 1 | Desinfeccao e descarte conforme protocolo | R$ 21,01 indice |
| Luvas nitrilicas caixa 100 | 1 | Barreira e troca entre placas | R$ 65,13 indice |
| Mascara PFF2 | 20 | Respiracao e contaminante | R$ 2,57 unidade indice antigo |
| Filme PVC 30 m | 2 | Vedacao borda, registrar que nao e Parafilm | R$ 10,99 cada Prezunic |
| Caixa termica 34 L | 1 | Camara escura isolada de apoio | R$ 113,99 indice |
| Controlador STC 1000 | 1 | Temperatura, falta atuador termico | R$ 40,76 indice |
| Atuador termico seguro | 1 | Cabo aquecedor ou resfriamento controlado | Cotar com caixa, fusivel e teste vazio |
| Incubadora BOD 120 L | 0 ou 1 | Alternativa completa laboratorio | R$ 6.442,58 ata 2025, cotar novo |
| Termo higrometro | 2 | Dentro e fora, maxima minima | R$ 24,97 Leroy Merlin |
| Monitor CO2 NDIR | 1 | Ambiente da camara, nao dentro da placa | Generico R$ 447,15 indice, Senseair S8 R$ 815,22 indice |
| Luximetro 200000 lux | 1 | Luz bancada e fotoperiodo | R$ 116,98 indice |
| Balanca 500 g resolucao 0,01 g | 1 | Meio, agar, extrato | R$ 47,40 indice |
| Fita pH 150 tiras | 1 | Triagem pH meio | R$ 37,75 indice |
| pHmetro com calibradores | 0 ou 1 | pH preciso, solucao armazenamento falta | R$ 349,90 indice |
| Lupa camera USB | 1 | Borda colonia e contaminacao visivel | R$ 84,97 indice |
| Microscopio biologico trinocular | 0 ou 1 | Hifa, fibula, contaminante, camera | R$ 3.532,36 indice antigo |
| Regua aco 30 cm | 2 | Escala foto e raio colonia | R$ 19,50 cada indice |
| Suporte tripe celular | 2 | Foto repetivel por prateleira | R$ 15,99 cada indice |
| Panela pressao 7 L | 1 | Esterilizar meio e frasco em casa | R$ 179,99 indice |
| Autoclave 12 L | 0 ou 1 | Esterilizacao repetivel | Desde R$ 2.802,49 indice |
| Frasco reagente 500 mL tampa rosca | 4 | PDA, MEA, agua, reserva | Referencia R$ 19,00 unidade, varejo conferir |
| Coletor rigido perfurocortante | 1 | Lamina e eletrodo contaminado | Cotar |
| Saco descarte biologico e caixa transporte | 1 lote | Descarte e mudanca sem vazar | Cotar |

Totais biologia de referencia, sem frete: minimo viavel R$ 1.076,41, recomendado R$ 1.818,14, laboratorio completo com BOD, autoclave, microscopio e meios Merck R$ 16.038,46. Cultura pura cotada e atuador termico nao estavam fechados nesses totais.

## Checklist ponta a ponta para nao esquecer nada

Preparo: definir linhagem, lote, meio, desenho de placa, posicao de eletrodo, codigo cego, criterio de exclusao, arquivo de metadados, etiqueta de placa, etiqueta de cabo, foto de bancada vazia.

Metrologia antes de biologia: entrada em curto, entrada aberta, fantasma RC, solucao salina, agar sem fungo, gaiola aberta e fechada, bateria contra rede, power bank contra pack, troca de cabos, inversao de polaridade, ruido RMS, deriva de 24 horas, rejeicao de 60 Hz, impedancia de eletrodo, consumo medio em mA, escrita e leitura do cartao, queda de energia simulada.

Esterilizacao: meio pesado, pH antes, frasco com respiro, panela ou autoclave com tempo e pressao anotados, resfriamento sem abrir, placa vertida em area limpa, controle de meio sem inoculo incubado junto, instrumental flambado ou descartavel, descarte de lamina em coletor rigido.

Inoculo: cultura pura com especie, linhagem, data e meio, ou spawn declarado como nao puro. Disco de margem ativa com tamanho constante, idade constante, posicao constante, placa controle sem fungo, placa morto por calor, placa veiculo ou manipulacao simulada.

Eletrodo: material, area, distancia, altura no agar, limpeza, esterilizacao compativel, contato fora do meio, referencia fora da frente, foto com regua, impedancia inicial, troca de cabo para provar sinal diferencial.

Gaiola: continuidade da malha, porta com sobreposicao, respiro com malha, ponto unico de referencia, cabo blindado terminado, bateria dentro ou fora com passagem blindada, camera e luz marcadas no log, temperatura e umidade dentro e fora.

Aquisitor: firmware com versao, ganho, fs, filtro, canal, placa, eletrodo, unidade, calibracao, RTC sincronizado, cartao formatado e testado, arquivo binario com sequencia e CRC, fechamento por hora, marcador de reinicio, log de bateria.

Calibracao: gerador com atenuador medido, degrau conhecido, senoide lenta, fantasma RC com valor medido, ganho real por canal, offset por canal, saturacao, faixa util, ruido com entrada em curto.

Controles: sem fungo, morto, veiculo, fantasma, curto, aberto, eletrodo trocado, polaridade invertida, gaiola aberta em janela separada, ambiente sozinho, imagem sozinha, impedancia sozinha.

Coleta de 15 dias: lento de 1 Hz sempre, rajada de 250 Hz por 5 minutos por hora, foto a cada 6 horas, ambiente a cada minuto, impedancia diaria em janela marcada, inspecao visual sem abrir placa, troca de pack sem desligar, copia de cartao sem apagar original.

Backup: hash do bruto, copia em outro disco, CSV e HDF5 derivados, metadado junto, foto com escala, caderno de lote, versao de firmware, lista de exclusao antes de abrir codigo cego.

Analise: unidade estatistica e colonia, nao janela. Validacao deixando fora placa, lote e semana. Ablacao ambiente, eletrico, impedancia, imagem e controle abiotico. Calibracao e abstencao. Parar se controle sem fungo classificar igual.

Descarte: placa contaminada fechada, hipoclorito conforme protocolo local, perfurocortante em coletor rigido, bateria de litio nunca no lixo comum, eletrodo com gel e meio como residuo biologico.

Reposicao: placas, meio, alca, lamina, luva, mascara, filme, eletrodo descartavel, cartao reserva, celula reserva, fusivel, jumper, conector, etiqueta, alcool, hipoclorito.

## Decisao de compra em fila

Fila 1, metrologia: ADS1115, AD620 de comparacao, fantasma RC, multimetro, gerador, tecido Faraday, cabo blindado, bateria e cartao. Sem isso, nao inocular para medir.

Fila 2, biologia minima: cultura pura cotada, PDA, placas, alca, bisturi, pinca, alcool, luva, filme, caixa termica, controlador com atuador, balanca, regua e suporte.

Fila 3, 12 placas por 15 dias: 12 ADS1115, multiplexador I2C, ESP32 reserva, 2 cartoes de 64 GB, 16 celulas 18650 com BMS, 4 pecas de tecido Faraday, 50 m de cabo blindado, jumpers e conectores completos, camera por prateleira, sensores dentro e fora.

Fila 4, validacao forte: referencia ponte salina cotada, eletrodo ouro PCB depois da geometria, ADS124S08 com PCB, pHmetro, CO2 NDIR nomeado, microscopio biologico, autoclave ou BOD se o piloto justificar.
