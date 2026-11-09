# Pipeline Unificado — Mycelium-Net

Junção arquitetural do `src/pipeline.rs` (sem dados/API, só estrutura).

## O que foi juntado

### 1. Base única nos construtores
Antes: `classical()`, `reservoir()`, `cnn()` e `random_forest()` repetiam ~20 campos cada.

Agora:
- `Pipeline::base(mode)` centraliza defaults (reservoir, ridge, RF, CNN, wavelet 0.5, dropout 0).
- Cada construtor público só ajusta o que muda por modo (mantém as assinaturas usadas por `gui/mod.rs` e `main.rs`).

Isso remove a duplicação sem mudar comportamento.

### 2. CNN com mesmo vetor no treino e na predição
Bug corrigido em `Pipeline::train()` (modo CNN):

- Antes: o classificador fallback treinava só com 8 features (`extract_features`), mas o `predict()` fallback usava 8 features + estado do reservoir (`extract_features` com reservoir). Dimensões diferentes.
- Agora: `train()` usa `self.extract_features()` nos dois ramos, igual ao `predict()`. O vetor é 8 features espectrais + estado final do ESN (quando há reservoir).

O CNN em si continua treinando em cima dos estados puros (`run_reservoir` → `state_to_cnn_input`), como antes.

## O que NÃO foi juntado (de propósito)

- SVM em Rust: sliders existem, implementação não — fica para quando houver dados reais.
- `ImageFeatures` em `interpret/mod.rs`: struct existe, nunca populada — multimodal (sinal + imagem) fica para depois do protocolo 30/60/90 dias.
- RC → CNN end-to-end: o CNN atual ainda é readout separado; não vira grafo único sem validação em bancada.

## Fluxo atual

```
RawSegment (sinal + ground_truth)
  ├── extract_features(): wavelet_denoise(threshold) → STFT → 8 features
  ├── [Reservoir/CNN] + estado final ESN
  ├── Classical/Reservoir: RidgeClassifier.fit
  ├── RandomForest: RandomForest.fit
  └── CNN: Ridge fallback + RcCnnReadout.train(estados)
```

`cargo check` passa (só warnings pré-existentes).
