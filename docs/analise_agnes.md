# Validação Agnes AI — Experimento 001

**Data:** Junho 2026
**Modelo:** Agnes-2.0-Flash
**Contexto:** Sensoriamento agrícola, fase de validação do classificador

---

## Veredito

> **Experimento validado.** O classificador distingue fases fisiológicas com alta precisão (>80% na maioria dos blocos). A estrutura cíclica é robusta.

## Sequência Validada

```
Vegetativo → EstresseHidrico → EstresseNutricional → RespostaLesao →
ComunicacaoMicelial → Esporulacao → Senescencia → RuidoInespecifico
```

**Biologicamente plausível** para um fungo sob estresse múltiplo sequencial.

## Insights de Calibração

1. **Ordem importa:** `ComunicacaoMicelial` antes de `Esporulacao` é correto — o fungo coordena a rede antes de investir em reprodução. Se inverter, rever rótulos de treino.

2. **Transição gradual:** `Senescencia → Ruido` não é binária. Considerar janela de suavização temporal pra evitar oscilação entre as duas classes.

3. **Decaimento de confiança em ciclos tardios:** Após ~200s, confiança em `Senescencia` e `ComunicacaoMicelial` cai. Possíveis causas:
   - Fadiga do micélio
   - Acúmulo de metabólitos tóxicos no meio
   - **Sugestão:** Ajustar pesos do classificador pra tolerar variação em ciclos tardios, ou incluir fator "idade da cultura" no modelo

4. **Fronteira difícil:** `EstresseNutricional` vs `RespostaLesao` compartilham características de "parada de crescimento". `RespostaLesao` deve ter marcadores de interrupção física/selagem.

## Assinatura por Classe

| Classe | Assinatura no Sensor |
|---|---|
| Vegetativo | Alta textura contínua, bordas definidas |
| EstresseHidrico | Redução brilho/reflexão, perda nitidez bordas |
| EstresseNutricional | Textura granular, ausência crescimento, escurecimento |
| RespostaLesao | Pontos interrupção, nós/espessamentos locais |
| ComunicacaoMicelial | Conexões entre redes, fluxo sincronizado |
| Esporulacao | Estruturas esféricas/ovais, agrupamentos densos |
| Senescencia | Fragmentação, perda contraste, "buracos" na rede |
| RuidoInespecifico | Aleatoriedade, sem estrutura |
