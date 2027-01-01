# Benchmark sintético mycelium

Dado sintético determinístico, 8 classes, sem validade biológica.

Segmentos: 32. Amostras por segmento: 4000. Sinal em memória: 1024000 bytes. RSS inicial KiB: Some(6504).

| Modo | Treino ms | Classificação ms | Acurácia no treino | RSS KiB |
|---|---:|---:|---:|---:|
| Clássico (STFT + Ridge) | 12.78 | 12.70 | 0.812 | Some(8192) |
| Reservoir (ESN 100 λ=1e-3) | 817.96 | 799.78 | 1.000 | Some(12500) |
| CNN (ESN 100 → 8:16 k3) | 1614.13 | 815.50 | 0.594 | Some(13356) |
| RF (50 trees) | 13.65 | 12.38 | 1.000 | Some(13356) |
| SVM RBF (C=10 gamma=0.05 vetores=57) | 12.94 | 12.77 | 0.812 | Some(13420) |

Acurácia no próprio treino mede encaixe e custo, não generalização.
