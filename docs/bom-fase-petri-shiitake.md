# BOM primeira fase, shiitake em Petri, 12 placas, 15 dias

## Esquema pesquisa brasileira, gambiarra responsavel, 2027-01-01

Pedido de Mateus: placa mais barata, eletrodo na gambiarra, Petri ja tem na faculdade. Entao Petri sai da compra, custo zero, emprestada da faculdade com permissao e devolucao limpa ou descarte combinado. Nada de laboratorio completo, nada de tecido Faraday importado, nada de pack 18650 montado, nada de rolo de inox. Bateria e 12 V de chumbo selada, daquelas de nobreak e alarme, que qualquer loja de eletronica ou material eletrico de Capao Bonito tem ou encomenda.

Desenho que a conta paga: 1 gaiola caseira de tela de aluminio, 12 placas de Petri da faculdade, 1 par diferencial por placa no minimo, 12 canais, 6 modulos ADS1115, 1 ESP32, bateria 12 V com buck, cartao microSD, coleta de 15 dias a 1 Hz com rajada curta. Segundo par por placa entra no recomendado, nao no minimo.

### Minimo gambiarra responsavel

Preco de indice de busca nao e pagina conferida nem estoque garantido. Conferir na pagina e somar frete antes de pagar. Provisao esta marcada como provisao.

| Item | Qtd | Preco usado | Fonte em 2027-01-01 | Subtotal |
|---|---:|---:|---|---:|
| Placa de Petri 90 mm | 12 mais controles | R$ 0,00 | Faculdade, dito por Mateus. Pedir a mais para controle sem fungo e morto | R$ 0,00 |
| ADS1115 modulo, a placa mais barata que serve | 6 | R$ 20,75 | Indice Mercado Livre. Kit com 10 por R$ 185,15 no indice so vale se for para o segundo par | R$ 124,50 |
| ESP32 DevKit V1 30 pinos | 1 | R$ 46,90 | Indice Multi Robotica, em estoque no indice | R$ 46,90 |
| Modulo microSD SPI | 1 | R$ 19,00 | Indice Magazine Luiza marketplace, da auditoria anterior | R$ 19,00 |
| microSD 32 GB | 1 | R$ 75,00 | Indice Magazine Luiza, conferir originalidade. Cartao velho de celular testado zera a linha | R$ 75,00 |
| Bateria 12 V 7 Ah chumbo selada VRLA | 1 | R$ 93,92 | Indice KaBuM, Elgin. Obramax indice R$ 99,90. Usada de nobreak so com teste de capacidade e tensao sob carga | R$ 93,92 |
| Buck LM2596 ajustavel | 1 | R$ 16,74 | Indice Magazine Luiza. Ajustar para 5 V e medir antes de ligar no ESP32 | R$ 16,74 |
| Fusivel, porta fusivel e fio de bateria | 1 lote | Provisao R$ 10,00 | Provisao loja de eletronica. Fusivel perto do terminal positivo, sem excecao | R$ 10,00 |
| Tela de aluminio mosquiteiro 50 cm por 1 m | 2 | R$ 29,99 | Indice Mercado Livre. Tela de fibra de vidro com PVC nao serve, tem que ser metal e conduzir | R$ 59,98 |
| Moldura da gaiola, madeira ou PVC reaproveitado, parafuso e abracadeira | 1 lote | Provisao R$ 15,00 | Provisao. Caixa de papelao revestida serve para piloto se a tela fechar continua | R$ 15,00 |
| Cabo de rede reaproveitado, par trancado | 15 m | R$ 0,00 | Sucata de instalacao. Um par por placa, malha nao existe, entao par trancado curto dentro da gaiola | R$ 0,00 |
| Jumpers e conectores | 1 lote | Provisao R$ 20,00 | Provisao. Soldar o que for fixo, jumper so onde troca | R$ 20,00 |
| Eletrodo gambiarra, grafite de lapiseira 0,5 mm e fio inox ou cobre estanhado de sucata | 1 lote | R$ 5,99 mais provisao R$ 9,01 | Grafite kit 2 tubos indice Magazine Luiza R$ 5,99. Cobre nu no agar oxida e vira variavel, usar grafite no contato e cobre so fora do meio | R$ 15,00 |
| Agar agar culinario 100 g | 1 | R$ 10,99 | Indice Saude a Granel, R$ 10,99 por 100 g. Loja de produto natural ou mercado municipal | R$ 10,99 |
| Batata, dextrose ou acucar e agua destilada para PDA caseiro | 1 lote | Provisao R$ 10,00 | Provisao mercado. Receita registrada, mesmo lote para todas as placas | R$ 10,00 |
| Spawn de shiitake 2 kg | 1 | R$ 30,00 | Postagem Reino Ecofungi em 2026-07, indice social, confirmar preco e frete. Spawn nao e cultura pura | R$ 30,00 |
| Alcool 70 por cento 1 L | 1 | R$ 16,24 | Indice da auditoria anterior, farmacia | R$ 16,24 |
| Luva, mascara e filme PVC | 1 lote | Provisao R$ 35,00 | Provisao farmacia e mercado | R$ 35,00 |
| Caixa de isopor grande | 1 | R$ 50,00 | Postagem local indice, caixa a R$ 50,00. Isopor de entrega reaproveitado zera a linha | R$ 50,00 |
| Termometro simples | 1 | Provisao R$ 25,00 | Provisao. Sem registro de temperatura, deriva vira misterio | R$ 25,00 |
| Total minimo gambiarra |  |  | Sem frete, sem cultura pura, Petri da faculdade | R$ 673,27 |

Se reaproveitar cartao, isopor e moldura, o desembolso cai para perto de R$ 533,27. Se a bateria 12 V usada de nobreak passar no teste de capacidade, cai mais. O que nao cai: ADS1115, ESP32 e bateria confiavel, porque sem aquisitor e sem energia limpa nao ha dado.

Conta de energia da bateria 12 V: 7 Ah nominais sao 84 Wh. Usavel prudente em chumbo, metade, perto de 42 Wh. Envelope de 20 mA medios em 5 V sao 0,1 W, em 15 dias perto de 36 Wh na saida do buck, mais perda do buck. Fecha apertado. Medir consumo real no fantasma antes de inocular. Se passar, ou corta rajada e foto, ou segunda bateria em paralelo com fusivel proprio, ou bateria de 12 V maior. Bateria de carro usada e barata em ferro velho, mas acido aberto, peso e vapor nao combinam com gaiola fechada e placa de Petri. Selada VRLA manda.

### Recomendado gambiarra, ainda pe no chao

Minimo mais segundo par por placa com 6 ADS1115 a R$ 20,75, R$ 124,50, cartao reserva R$ 75,00, ESP32 reserva R$ 46,90, STC 1000 indice anterior R$ 40,76 mais atuador provisao R$ 50,00 e segunda bateria 12 V de fallback R$ 93,92. Total recomendado perto de R$ 1.104,35 sem frete e sem cultura pura. Fallback de bateria troca sem desligar, com fusivel por bateria e diodo ou chave que nunca deixe as duas desconectadas ao mesmo tempo.

### Eletrodo na gambiarra, com cautela

Grafite de lapiseira e o eletrodo barato honesto: inerte o bastante, area pequena, quebra facil, contato com fio de cobre enrolado e soldado fora do agar, ponta exposta medida com regua e fotografada. Fio inox fino de sucata, agulha de seringa sem uso ou corda de violao de aco servem para comparacao, com limpeza e flambagem compativel. Cobre nu dentro do agar e proibido no desenho principal: oxida, solta ion cobre, inibe fungo e cria potencial eletroquimico que imita sinal. Cobre estanhado so fora do meio, como condutor.

Ag AgCl caseiro fica fora do minimo. Fazer de verdade pede fio de prata, cloreto, fonte controlada e descarte do banho. Gambiarra com moeda, fio banhado sem saber o banho ou eletrodo de ECG com gel dentro da cultura contamina e nao prova referencia. Se um dia entrar, entra como comparacao em placa separada, com receita, foto e controle sem fungo. Referencia do piloto e o segundo grafite longe da frente, mais placa controle sem fungo na mesma gaiola.

### Meio caseiro e lamparina, seguranca

PDA caseiro: infusao de batata, dextrose ou acucar e agar culinario, receita unica registrada com massa, volume, pH de fita se tiver e tempo de panela de pressao. Agar culinario varia de lote e pode trazer acucar e sal junto. Mesmo lote para vivo, controle e morto, senao meio vira tratamento escondido. Panela de pressao domestica nao e autoclave validada: anotar tempo apos pegar pressao, deixar esfriar fechada e incubar placa de meio sem inoculo junto. Se controle contaminar, lote inteiro perde valor.

Lamparina caseira de pote de vidro com pavio de algodao e alcool so em bandeja de metal, longe de papel, filme PVC e caixa de isopor, com tampa para apagar e nunca reabastecer quente. Alcool 70 apaga mal e queima com chama pouco visivel. Se a faculdade tiver bico de Bunsen ou lamparina de laboratorio, usar o da faculdade e zerar esse risco em casa. Alca e pinca da faculdade tambem zeram compra, se emprestarem.

Caixa de isopor e camara termica pobre: segura variacao, nao controla. STC 1000 so entra com atuador testado vazio, fusivel e limite de temperatura, porque aquecedor dentro de isopor sem supervisao e risco de incendio. Sem STC, registrar temperatura dentro e fora e aceitar ambiente da casa como variavel medida, nao como desculpa depois.

### Riscos que a gambiarra aumenta

Contaminacao sobe com meio caseiro, spawn nao puro, Petri emprestada de historico desconhecido e lamparina caseira. Controle sem fungo e morto na mesma gaiola deixam de ser enfeite e viram o preco da gambiarra. Deriva sobe com grafite de area variavel, cabo de rede sem malha, buck chaveando perto da entrada e bateria caindo de tensao no fim. Buck fica longe dos ADS1115, com capacitor de desacoplamento, fio de alimentacao trancado e teste de ruido com entrada em curto dentro da gaiola fechada antes de inocular. Se o curto mostrar 60 Hz ou chaveamento do buck acima do ruido aceito, a coleta nao comeca.

Links indice usados nesta secao, conferir antes de pagar: ADS1115 https://www.magazinevoce.com.br/magazinesonhosdolar/modulo-conversor-analogico-digital-i2c-16-bits-ads1115-bbacomercio/p/ec7bgccee4/et/cndg/?seller_id=bbacomercio94 . ESP32 https://multirobotica.com.br/produto/placa-de-desenvolvimento-esp32-devkit-v1-type-c-30-pinos/ . Bateria 12 V https://www.kabum.com.br/produto/497109/bateria-selada-de-chumbo-vrla-12v-7ah-elgin?seller_offer_id=695293 . Buck LM2596 https://m.magazineluiza.com.br/regulador-de-tensao-ajustavel-lm2596-dc-dc-stepdown-display-minymix/p/cjc9gjh4fh/pi/ivst/ . Agar https://saudeagranel.com/ . Grafite https://www.magazineluiza.com.br/grafite-para-lapiseira-0-5mm-hb-kit-2x12-yins-traco-claro-yinsbrasil/p/cff4d20ak9/pa/laps/?seller_id=lojablitzpresentes . Cartao https://m.magazineluiza.com.br/cartao-de-memoria-micro-sd-sandisk-com-adaptador-ultra-32gb-80mb-s/p/df57782ca9/in/ctdm/ .

O restante deste documento guarda auditorias e desenho completo como referencia. A lista de compra do piloto e esta secao.


## Auditoria de preco, 2027-01-01, onde os 2 mil foram

Mateus tinha razao em estranhar. O total de R$ 2.343,63 nao era preco de loja somado, era desenho inflado: 12 modulos ADS1115 para 2 pares por placa, 50 m de cabo, tecido Faraday importado, rolo de inox de 0,5 kg, caixa termica mais controlador mais atuador, balanca, fita de pH, regua, frascos e consumiveis em pacote grande, tudo como se nada ja existisse em casa e toda provisao fosse compra certa. Provisao nao e preco. Indice de busca nao e pagina conferida. Abaixo, cada linha diz fonte, tipo de fonte e corte.

### Minimo real, 1 gaiola, 12 Petri, 1 par diferencial por placa, 15 dias

Um par por placa basta no piloto. O segundo par, perto e longe, e recomendado, nao obrigatorio. Com 12 canais diferenciais sao 6 modulos ADS1115, 3 em cada barramento I2C do ESP32, sem multiplexador.

| Item | Qtd | Preco usado | Fonte em 2027-01-01 | Subtotal |
|---|---:|---:|---|---:|
| ADS1115 modulo | 6 | R$ 20,99 | Indice Natal Makers, conferir estoque. Magalu indice R$ 21,90 | R$ 125,94 |
| ESP32 DevKit V1 | 1 | R$ 46,90 | Indice Multi Robotica | R$ 46,90 |
| Modulo microSD | 1 | R$ 19,00 | Indice Magazine Luiza marketplace | R$ 19,00 |
| microSD 32 GB | 1 | R$ 75,00 | Indice Magazine Luiza, conferir originalidade. Terabyte indice R$ 99,90 | R$ 75,00 |
| Celula 18650 2600 mAh | 8 | Pacote de 4 por R$ 95,84 | Indice Mercado Livre, celula reaproveitada de pack, testar capacidade. Nova indice R$ 29,50 cada | R$ 191,68 |
| BMS 2S, suporte e carregador | 1 lote | Provisao R$ 65,00 | Provisao, nao preco conferido | R$ 65,00 |
| Tela mosquiteiro aluminio 1,2 por 1 m | 2 | R$ 39,55 | Indice MadeiraMadeira. Substitui tecido Faraday importado, continuidade medida manda | R$ 79,10 |
| Cabo manga blindado 2 vias | 15 m | R$ 3,14 por m | Pagina Proton Cabos lida na rodada anterior. Cabo de rede ja em casa zera esta linha | R$ 47,10 |
| Jumpers e conectores | 1 lote | Provisao R$ 40,00 | Provisao | R$ 40,00 |
| Eletrodo fio inox fino ou grafite | 1 lote | Provisao R$ 25,00 | Provisao. Rolo de 0,5 kg de R$ 124,51 era exagero | R$ 25,00 |
| Petri descartavel 90 mm, pacote 10 | 2 | R$ 9,56 | Indice Instrumental Tecnico. 20 placas, nao 40 | R$ 19,12 |
| PDA sache para 1 L | 1 | R$ 78,51 | Indice Sullab. Meio caseiro pode cortar, sem fonte barata conferida aqui | R$ 78,51 |
| Alca, bisturi e pinca | 1 lote | Provisao R$ 30,00 | Provisao. Pinca provavel ja em casa | R$ 30,00 |
| Alcool, luva, mascara e filme | 1 lote | Provisao R$ 70,00 | Provisao farmacia. Pacote grande anterior somava R$ 164,77 | R$ 70,00 |
| Caixa isopor e termometro | 1 lote | Provisao R$ 55,00 | Provisao. Sem STC no minimo, ambiente da casa registrado | R$ 55,00 |
| Total minimo real |  |  | Sem frete, sem cultura pura | R$ 967,35 |

Se ja tiver celulas 18650 testadas, cabo de rede, balanca, regua, frasco de vidro, pinca e multimetro, o desembolso cai para perto de R$ 700,00. Bateria e a maior linha, R$ 256,68 com BMS e carregador, e mesmo ela cai se houver pack reaproveitavel em casa.

### Recomendado, sem inflar

Minimo real mais segundo par por placa com 6 ADS1115 e cabo extra, perto de R$ 156,00, cartao reserva R$ 75,00, ESP32 reserva R$ 46,90 e STC 1000 indice R$ 40,76 mais atuador provisao R$ 50,00. Total recomendado perto de R$ 1.336,00 sem frete e sem cultura pura. Multimetro e gerador so entram se nao tiver, e sao ferramenta de bancada, nao custo do experimento.

### Cortes da auditoria

Doze ADS1115 viram seis no minimo. Multiplexador TCA9548A sai, dois barramentos I2C resolvem. Cinquenta metros de cabo viram quinze. Tecido Faraday de R$ 198,72 vira tela de aluminio de R$ 79,10, com prova de continuidade e ruido, nao por fe. Cartao de 64 GB de R$ 124,90 vira 32 GB, porque o bruto de 15 dias cabe com folga no desenho lento com rajada curta. Rolo de inox de R$ 124,51 vira lote de eletrodo de R$ 25,00. Caixa, controlador e atuador de R$ 234,75 viram isopor e termometro no minimo. Termo higrometro, balanca, fita de pH, regua, suporte e frascos de R$ 220,61 saem do obrigatorio, quase tudo ja existe em casa ou e opcional. Consumivel em pacote grande cai pela metade. Petri de quatro pacotes cai para dois.

Links indice usados nesta auditoria, conferir antes de pagar: ADS1115 https://natalmakers.lojavirtualnuvem.com.br/produtos/conversor-analogico-digital-ads1115-16-bit-4-channel/ . ESP32 https://multirobotica.com.br/produto/placa-de-desenvolvimento-esp32-devkit-v1-type-c-30-pinos/ . microSD 32 GB https://m.magazineluiza.com.br/cartao-de-memoria-micro-sd-sandisk-com-adaptador-ultra-32gb-80mb-s/p/df57782ca9/in/ctdm/ . Tela aluminio https://www.madeiramadeira.com.br/busca/tela%20mosquiteiro%20de%20aluminio . TCA9548A indice R$ 20,70 em https://www.magazinevoce.com.br/magazinedicasdesucessol/modulo-multiplexador-tca9548a-i2c-1-a-8-canais/p/bagj7k0e53/cj/paaa/?seller_id=rmsrobotica , fora do minimo.

O restante deste documento guarda o desenho completo de 24 canais como referencia de validacao forte, nao como lista de compra do piloto.


## Correcao de orcamento, leitura obrigatoria

A recomendacao anterior de R$ 16.038,46 estava errada como recomendacao de compra. Esse numero somava laboratorio completo opcional, BOD, autoclave, microscopio, meios Merck, CO2 e duplicacoes. Ele nao e o total principal, nao e meta e nao deve ser comprado na primeira fase.

Totais corrigidos, sem frete, precos Brasil observados em 2027-01-01 e provisoes marcadas onde a cotacao ainda falta:

| Nivel | Total | O que significa |
|---|---:|---|
| Obrigatorio enxuto | R$ 2.343,63 | 1 gaiola, 12 Petri, 24 canais, 1 aquisitor a bateria, 15 dias, controles e consumiveis minimos |
| Recomendado | R$ 3.929,76 | Obrigatorio mais reserva de cartao e ESP32, quarta peca Faraday, comparacao AD620, multimetro e gerador se nao tiver, sensores, RTC, lupa, luximetro e Petri de vidro |
| Teto primeira fase | R$ 4.500,00 | Parar e recotar se passar disso antes de cultura pura e frete. Acima do teto vira segunda etapa |
| Nao comprar agora | Fora dos totais | BOD, autoclave, microscopio trinocular, CO2 NDIR caro, pHmetro, meios Merck 500 g, ADS124S08, INA333 caro, eletrodo ouro PCB, referencia combinada de pH cara e HW-50 sem identidade |

Cultura pura de shiitake com linhagem ainda precisa cotacao fechada e entra a parte, porque spawn barato nao prova cultura pura. Frete tambem entra a parte. Se ja tiver multimetro, gerador, panela de pressao, celular para foto, ferramentas e balanca, subtrair do recomendado.

### Obrigatorio enxuto, conta fechada

| Grupo | Conta | Subtotal |
|---|---|---:|
| ADS1115, 12 modulos | 12 vezes R$ 24,29, Natal Makers | R$ 291,48 |
| TCA9548A, 2 | Provisao R$ 25,00 cada, cotar nacional | R$ 50,00 |
| ESP32 DevKit, 1 | Referencia Brasil R$ 60,00 | R$ 60,00 |
| Modulo microSD, 1 | Provisao | R$ 15,00 |
| microSD 64 GB, 1 | SanDisk Ultra, LIG Imports | R$ 124,90 |
| Packs 2S 2600 mAh com BMS, 8 | 8 vezes R$ 38,00, indice Mercado Livre, conferir capacidade real | R$ 304,00 |
| Carregador 2S | Provisao | R$ 60,00 |
| Tecido Faraday, 3 pecas | 3 vezes R$ 66,24, indice Mercado Livre | R$ 198,72 |
| Cabo blindado 50 m | 50 vezes R$ 3,14, Proton Cabos | R$ 157,00 |
| Jumpers, JST, ferrules, bornes, etiquetas | Provisao de lote | R$ 120,00 |
| Fio inox 304L para eletrodos | 1 rolo, indice | R$ 124,51 |
| Petri descartavel, 4 pacotes de 10 | 4 vezes R$ 9,56, Instrumental Tecnico | R$ 38,24 |
| PDA, 1 sache para 1 L | Sullab | R$ 78,51 |
| Alca, bisturi, laminas e pinca | Soma dos precos observados | R$ 101,14 |
| Alcool, hipoclorito, luvas, mascaras e filme | Soma dos precos observados | R$ 164,77 |
| Caixa termica, STC 1000 e atuador | Caixa e controlador observados, atuador provisao R$ 80,00 | R$ 234,75 |
| Termo higrometro, balanca, fita pH, regua, suporte e frascos | Soma dos precos observados | R$ 220,61 |
| Total obrigatorio enxuto | Sem frete e sem cultura pura cotada | R$ 2.343,63 |

Links de preco conferidos ou indice: ADS1115 https://natalmakers.lojavirtualnuvem.com.br/produtos/conversor-analogico-digital-ads1115-16-bit-roxo-kufry/ . Petri https://www.instrumentaltecnico.com.br/descartaveis-laboratorio/placa-de-petri-descartavel-esteril-90x15mm-c10-unidades-cralplast?parceiro=8023 . Cabo https://loja.protoncabos.com.br/cabo-manga-2-x-26awg-vias-col-blind-malha-cobre-verde-palha.html . Cartao https://www.ligimports.com.br/produto/cartao-de-memoria-sandisk-microsd-64gb-e-adaptador-classe-10/ . Bateria 18650 referencia https://natalmakers.lojavirtualnuvem.com.br/produtos/bateria-recarregavel-li-ion-36v-2600mah-18650-sem-top-zhdf7 .

### Recomendado, extras que valem

Extras sobre o obrigatorio: microSD reserva R$ 124,90, ESP32 reserva R$ 60,00, quarta peca Faraday R$ 66,24, 2 AD620 R$ 43,50, multimetro R$ 229,90 se nao tiver, gerador DDS R$ 149,90 se nao tiver, protoboards R$ 25,80, resistores e capacitores R$ 62,99, sensores de ambiente, RTC e camera com provisao R$ 180,00, Ag AgCl de comparacao R$ 82,40, grafite de comparacao R$ 66,92, lupa USB R$ 84,97, luximetro R$ 116,98, segundo PDA R$ 78,51 e 12 Petri de vidro R$ 213,12. Extras somam R$ 1.586,13. Total recomendado R$ 3.929,76 sem frete e sem cultura pura cotada.

### Ja tem provavel, nao comprar de novo

Computador, celular com camera, panela de pressao domestica, ferramentas de bancada, ferro de solda, multimetro basico, fonte USB, cabos USB, regua, suporte de celular, caixa termica e balanca de cozinha podem ja existir. Conferir antes e subtrair. Panela de pressao domestica nao vira autoclave validada, entao tempo, pressao e controle de meio sem inoculo ficam registrados.

### Opcional e nao comprar agora

BOD, autoclave, microscopio trinocular, monitor CO2 NDIR, pHmetro, PDA Merck 500 g, MEA Merck 500 g, ADS124S08, INA128 e INA333 de comparacao cara, eletrodo ouro PCB, referencia combinada de pH e HW-50 ficam fora da primeira compra. So voltam se o piloto separar vivo de controle sem fungo e morto, com metrologia limpa.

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

Totais eletronica antigos de bancada de 1 canal nao mandam na compra. O total principal corrigido esta no topo: obrigatorio enxuto R$ 2.343,63 e recomendado R$ 3.929,76 para 12 placas por 15 dias, sem frete e sem cultura pura cotada.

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

Biologia opcional cara fica fora do total principal. BOD, autoclave, microscopio e meios Merck sao segunda etapa, nao recomendacao da primeira fase. O total corrigido esta no topo.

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
