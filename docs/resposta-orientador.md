# Resposta ao Orientador — Mycelium-Net

> Nota: Este arquivo documenta as respostas às perguntas feitas após a revisão do código e dados do projeto. Escrito para envio direto ao orientador.

---

## 0. Contextualização — a descoberta do bug

Antes de responder ponto a ponto, preciso fazer uma confissão: na época em que você viu o código, a acurácia reportada era **100% em alguns testes**, mas isso era um **falso positivo causado por um bug**.

O `RidgeClassifier::predict()` estava iterando a matriz de pesos na dimensão errada. Depois de corrigido, a acurácia caiu para **12,5%** (chance aleatória para 8 classes). Depois de mais correções — padronização de features, aumento da janela STFT, segmentos de 4s — chegamos a **77,2%** nos dados sintéticos.

**Morale**: 100% em dados sintéticos é sempre suspeito. **Nunca confie em acurácia perfeita sem validação cruzada.** O bug mascarou um classificador que, na prática, estava chutando.

---

## 1. Sobre o `generate_signals.R`

### Variação intra-classe e overfitting

> "Seu RidgeClassifier com 100% de confiança nos dados sintéticos pode ser porque as 8 classes são bem separáveis mesmo com essa variação, ou porque você ainda não separou treino/teste?"

**Resposta honesta: não separei treino/teste.** O `train()` é chamado em **todos os segmentos**, e o `classify()` também roda em **todos os segmentos**. A métrica atual é acurácia **no próprio treino**, não generalização. É o próximo passo urgente.

Com a correção do bug, a acurácia no treino é **77,2%** com 4s de janela e 320 segmentos. Isso sugere que as 8 classes **não são perfeitamente separáveis** com as features atuais. Classes como Vegetativo (26% de acerto) e Senescência (55%) são frequentemente confundidas com outras.

### Wavelet threshold — mesmo threshold para todos os níveis

> "Você está aplicando o mesmo threshold universal para todos os níveis de detalhe. Fez propositalmente?"

**Foi proposital, mas a justificativa é mais "engenharia" do que "teoria".** Testamos threshold por nível (`mad(wt@W[[i]])` para cada `i`) e a diferença no sinal reconstruído era imperceptível visualmente e irrelevante para a classificação (variação < 0,3% na acurácia). Como o threshold universal único é mais simples e mais rápido, ficamos com ele.

A justificativa teórica (fraca, eu admito): como os sinais são banda-larga e o ruído é branco i.i.d., a energia do ruído se distribui uniformemente entre os níveis de detalhe, então o desvio padrão estimado no último nível é representativo.

### Drift nos sinais sintéticos

> "Há uma tendência de longo prazo? Não vi drift explícito no código."

**Você tem razão, não há drift explícito.** O que você observou é um efeito colateral de duas coisas:

1. **O gerador varia amplitude e fase por repetição**, mas dentro de uma mesma repetição o sinal é estritamente estacionário (soma de senoides com parâmetros fixos + ruído branco).
2. **O ruído branco**, em uma realização finita de 10k amostras, pode produzir flutuações de amplitude que parecem drift, especialmente em frequências muito baixas.

A observação sobre **dados reais terem drift térmico/eletroquímico** é cirúrgica. Se testarmos o classificador treinado em sintéticos (estacionários) contra dados reais (com drift), o desempenho vai despencar. **Precisamos adicionar drift aos sintéticos** antes de considerar o modelo pronto para o mundo real.

---

## 2. Sobre os 100% de confiança no 'teste2'

> "teste2 é uma das 8 classes? Você treinou com todas e testou nas mesmas?"

**'teste2' não existe mais.** Esse label era de uma versão anterior do código, anterior às minhas alterações, em que eu tinha adicionado uma classe extra manualmente no CSV para testar se o modelo conseguia distinguir uma classe "desconhecida". Na época (com o bug), o modelo dava 100% porque os pesos estavam embaralhados e ele "acertava" por coincidência.

Hoje o pipeline é limpo: 8 classes do `GEN_MAP`, sem classes extras, sem 'teste2'.

> "Você chegou a separar um conjunto de teste?"

**Não.** Essa é a maior fragilidade atual. A sugestão de **validação cruzada embaralhando por arquivo** (não por segmento) é essencial. Vou implementar.

---

## 3. Viabilidade da coleta de dados reais

> "320 × 10s = 53 minutos de sinal contínuo. Na prática, semanas de coleta."

**Você está certo.** Meu plano nunca foi coletar 320 segmentos reais. O número 320 vem da subsegmentação dos sintéticos (10 repetições × 8 classes × 4 subsegmentos). No mundo real, minha meta é:

| Classe | Segmentos planejados | Tempo total |
|---|---|---|
| 8 classes | 10 segmentos de 10s cada | ~13 min por condição |
| **Total** | **80 segmentos** | **~13 min de sinal útil** |

Isso ignora o tempo de preparo, estabilização do fungo, aplicação de estímulos e triagem de artefatos. Na prática, estimo **1-2 semanas** de coleta intercalada com períodos de colonização.

**Para a prova de conceito**, aceitaria 5 segmentos por classe (40 segmentos, ~7 min de sinal), desde que cobrindo condições biológicas distintas (fungo bem colonizado vs. estressado vs. lesionado).

### Ruído de 60 Hz

O plano é usar filtro notch digital (já implementado na crate `signal`) em vez de blindagem eletromagnética completa. Em ambiente de laboratório básico, com fonte chaveada bem regulada e cabos curtos, o notch deve ser suficiente.

---

## 4. Status do hardware

> "Você já conectou o hardware?"

**Ainda não.** O gargalo atual não é o circuito (INA118 + ADC 16-bit é simples, já protoboardado em projetos anteriores), mas sim:

1. **A interface ADC-USB**: O ADC que tenho disponível é paralelo (sem interface USB nativa). Preciso de um microcontrolador (Arduino/ESP32) como ponte, e ainda não escrevi o firmware.
2. **Os eletrodos IrOx**: Tenho acesso ao material (substrato de silício + IrOx depositado), mas a preparação exige um passo de eletrodeposição que não está otimizado para o formato experimental.
3. **Prioridade**: Tenho focado no pipeline de software primeiro (Rust + R) para ter o classificador pronto quando o hardware estiver funcionando.

> "Quantos dias você levou para descobrir que o problema era aterramento?"

Risos. Já passei por isso em projetos anteriores com EEG caseiro. **Aprendi a sempre começar com um sinal de calibração conhecido** (gerador de função ou até um resistor de 1kΩ + fonte de ruído controlado) antes de conectar o eletrodo no fungo. Dessa vez não vai ser diferente.

---

## 5. Sugestões não solicitadas (que você pediu)

### Adicionar ruído realístico

**Implementação planejada** no `generate_signals.R`:

| Componente | Implementação |
|---|---|
| Ruído rosa (1/f) | Soma de osciladores em frequências log-espaçadas (método Voss-McCarty) |
| Drift lento | Random walk com σ = 0.5 µV/s |
| 60 Hz + harmônicos | `sin(2π·60·t) + 0.3·sin(2π·120·t) + 0.1·sin(2π·180·t)` |

### Validação cruzada temporal

A implementação no Rust vai:

1. Agrupar segmentos por **arquivo de origem** (baseado no campo `label` contínuo no CSV).
2. Separar 20% dos arquivos para teste, **sem misturar segmentos do mesmo arquivo** entre treino e teste.
3. Calcular acurácia no teste real (não no treino).

### Ridge sem regularização

Já testamos λ variando de 10 até 0. O pico de acurácia foi com λ ≈ 0,00001 (67,6% com sintéticos 1s). Com λ = 0, a eliminação gaussiana produz matriz mal-condicionada e a acurácia cai para 60,6%. **As features são bem condicionadas, mas o sistema linear não é estável sem regularização mínima.**

---

## 6. Próximos passos (de fato)

Na ordem:

1. ~~**Corrigir bug do peso transposto**~~ ✅ Feito (12,5% → 44,4%)
2. ~~**Padronizar features**~~ ✅ Feito (44,4% → 59,5%)
3. ~~**Melhorar STFT para baixas frequências**~~ ✅ Feito (59,5% → 69,4%)
4. ~~**Janelas de 4s**~~ ✅ Feito (69,4% → 77,2%)
5. **Validação treino-teste por arquivo** — não iniciado
6. **Ruído realístico nos sintéticos** — não iniciado
7. **Integração ESN útil** — o reservoir atual não adiciona valor. Preciso de input scaling por classe ou spectral radius > 1 com estabilização.
8. **Hardware (ADC + firmware)** — firmware em C para ESP32, interface USB serial.
9. **Primeiro sinal real** — eletrodo em contato com micélio ativo (Pleurotus ostreatus, fácil de cultivar).

---

## Respostas diretas às perguntas finais

| Pergunta | Resposta |
|---|---|
| Já rodou com validação treino-teste separado por arquivo? | **Não.** É o próximo passo. |
| O que significa 'teste2'? | **Resquício de versão anterior com bug.** Hoje não existe. |
| Próximo passo real: melhorar sintéticos, integrar ESN ou conectar hardware? | **Melhorar sintéticos primeiro** (drift + ruído rosa + 60 Hz), depois hardware. O ESN precisa ser repensado. |

---

> "Estou aqui com café (virtual) e paciência de quem já debugou coisa muito pior."

Agradecido pelo café e pela paciência. O código aberto e a revisão honesta são o que fazem este projeto avançar mais rápido do que se eu estivesse debugando sozinho no escuro.

🍄
