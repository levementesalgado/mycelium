# Mycelium-Net — Cheatsheet de Comandos

## Rust (CLI)

| Comando | O que faz |
|---|---|
| `cargo run --release` | GUI (requer display) |
| `cargo run --release -- --help` | Ajuda completa |
| `cargo run --release -- --csv dados_test/sinais_timecourse.csv` | Classifica CSV antigo |
| `cargo run --release -- --csv dados_test/experimento_001` | Classifica experimento (sinal.csv + labels.csv) |
| `cargo run --release -- --csv dados_real/meu_exp` | Seus dados reais |
| `cargo run --release -- --csv ... --mode rf` | Modo Random Forest |
| `cargo run --release -- --csv ... --mode reservoir` | Modo ESN + Ridge |
| `cargo run --release -- --csv ... --mode cnn` | Modo ESN + CNN |
| `cargo run --release -- --csv ... --lambda 0.0001` | Regularização mais fraca |
| `cargo run --release -- --csv ... --n 200 --sr 1.2` | ESN com 200 neurônios, raio 1.2 |
| `cargo run --release -- --csv dados_test/experimento_001 --rag` | Explicação via LLM (Agnes AI cloud, rápida) |
| `cargo run --release -- --csv dados_test/experimento_001 --rag-model tinyllama` | Explicação via LLM (Ollama local) |

### Flags

| Flag | Default | Descrição |
|---|---|---|
| `--csv <path>` | — | CSV ou diretório de experimento |
| `--mode <str>` | `classical` | `classical`, `reservoir`, `cnn`, `rf` |
| `--lambda <f64>` | `0.001` | Regularização Ridge |
| `--n <int>` | `100` | Neurônios do ESN (reservoir/cnn) |
| `--sr <f64>` | `0.9` | Raio espectral do ESN |
| `--rag` | — | Ativa explicação via LLM (default: Agnes AI cloud) |
| `--rag-model <str>` | — | Modelo: `agnes-2.0-flash` (default) ou `tinyllama` p/ Ollama local |

---

## R (geração de dados)

| Comando | O que faz |
|---|---|
| `Rscript R/generate_signals.R` | Gera tudo (CSVs + PNGs + denoising) |
| `Rscript R/generate_signals.R --csv-only` | Só CSVs (pula denoising e plots) |
| `Rscript R/generate_signals.R --plot-only` | Só plots (reusa CSVs existentes) |

Gera em `dados_test/`:
- `sinais_timecourse.csv` — formato antigo
- `experimento_001/sinal.csv` + `labels.csv` + `imagens/` — formato novo
- `sinal_<Classe>_rep<N>.csv` — CSVs individuais
- PNGs de espectrograma / wavelet / denoising

---

## Exemplos rápidos

```bash
# 1. Gerar dados sintéticos
Rscript R/generate_signals.R --csv-only

# 2. Classificar (modo clássico)
cargo run --release -- --csv dados_test/experimento_001

# 3. Classificar (modo Random Forest)
cargo run --release -- --csv dados_test/experimento_001 --mode rf

# 4. Classificar (modo ESN)
cargo run --release -- --csv dados_test/experimento_001 --mode reservoir --n 100 --lambda 0.0001

# 5. Classificar com análise via Agnes AI
cargo run --release -- --csv dados_test/experimento_001 --rag

# 6. Classificar com Ollama local (lento em CPU)
cargo run --release -- --csv dados_test/experimento_001 --rag-model tinyllama
```

---

## Cargo (build)

| Comando | O que faz |
|---|---|
| `cargo build --release` | Compilar otimizado |
| `cargo build` | Compilar debug |
| `cargo check` | Só verificar erros |
| `cargo clean` | Limpar build |

---

## Git

```bash
git status                  # O que mudou
git diff                    # Mudanças detalhadas
git add . && git commit -m "msg"   # Commitar
```

---

## Estrutura de dados

```
dados_real/
└── experimento_001/
    ├── sinal.csv         ← leitura do ADC (time_ms, signal_uV)
    ├── labels.csv        ← intervalos rotulados (time_start_ms, time_end_ms, classe, imagem)
    └── imagens/          ← fotos da bandeja (244×360 PNG)
```
