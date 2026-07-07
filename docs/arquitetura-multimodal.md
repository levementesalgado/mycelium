# Arquitetura Multimodal — Mycelium-Net

## Pipeline

```
Sinal µV ─→ Wavelet + STFT ─→ ESN (Reservoir) ─→ estados [N]
                                                        │
Imagem ──────────────────────→ CNN ─→ features [M] ─────┤
                                                        ▼
                                              Concat [N+M]
                                                        │
                                                    Ridge/MLP
                                                        │
                                                    Classe
```

## Classes (6)

| Classe | Sensor | Descrição |
|---|---|---|
| Vegetativo | Sinal + imagem | Baseline, fungo saudável |
| EstresseHídrico | Sinal + imagem | Falta/excesso d'água |
| EstresseNutricional | Sinal + imagem | Deficiência de nutrientes |
| EstresseTérmico | Sinal + termopar | Calor/frio extremo |
| Esporulação | Sinal + imagem | Ciclo reprodutivo |
| Senescência | Sinal + imagem | Fim do ciclo |

## Estrutura de dados

```
dados_real/
└── experimento_001/
    ├── sinal.csv         — time_ms, signal_uV
    ├── labels.csv        — time_start_ms, time_end_ms, classe, imagem
    └── imagens/
        ├── antes_001.jpg
        └── depois_001.jpg
```

### labels.csv

```
time_start_ms,time_end_ms,classe,imagem
0,10000,Vegetativo,imagens/vegetativo_001.jpg
10000,20000,EstresseTermico,imagens/termico_001.jpg
```
