# Guia de Uso — Mycelium-Net

Coleta, preparação e classificação de sinais elétricos de micélio.

---

## 1. Coleta de Sinais

### Hardware necessário

| Componente | Especificação |
|---|---|
| Eletrodos | IrOx (óxido de irídio) — alta estabilidade em meio úmido |
| Amplificador | INA118 (ganho ~6000×) — amplifica µV para mV |
| ADC | 16-bit, ≥ 1000 Hz — converte analógico para digital |
| Conexão | USB — leitura em tempo real no computador |

### Configuração

```
Micélio (placa de Petri / solo)
    │
    ├─ Eletrodo 1 (+)
    ├─ Eletrodo 2 (−)
    └─ Eletrodo 3 (referência / terra)
         │
         ▼
    INA118 (ganho 6000×)
         │
         ▼
    ADC 16-bit @ 1000 Hz
         │
         ▼
    Arquivo .csv no computador
```

### Procedimento

1. Posicione os eletrodos no micélio (substrato ou placa de Petri).
2. Conecte ao amplificador INA118 e ao ADC.
3. Inicie a gravação a 1000 amostras/segundo.
4. Anote o estado biológico observado (ex: "Vegetativo", "EstresseHídrico").
5. Grave segmentos de **pelo menos 10 segundos** por estado.
6. Salve cada estado em um arquivo CSV separado.

---

## 2. Formato do CSV

### Arquivo individual (uma classe por arquivo)

```
"time_ms","signal_uV","label"
0,-2.126,"Vegetativo"
1,-0.788,"Vegetativo"
2,-1.205,"Vegetativo"
...
```

| Coluna | Descrição | Unidade |
|---|---|---|
| `time_ms` | Tempo desde o início | milissegundos |
| `signal_uV` | Sinal elétrico amplificado | microvolts |
| `label` | Classe/estado biológico | texto (ex: "Vegetativo") |

### Arquivo de time course (múltiplas classes concatenadas)

Mesmas colunas, mas o `label` muda conforme o segmento:

```
"time_ms","signal_uV","label"
0,-2.126,"Vegetativo"
...
9999,1.234,"Vegetativo"
10000,-3.567,"Bipolar"
...
```

### Regras

- **Header obrigatório**: `time_ms`, `signal_uV`, `label`
- A coluna `label` é opcional no CSV. Sem ela, todos os segmentos são inseridos sem rótulo.
- Frequência de amostragem: **1000 Hz** (1 amostra por milissegundo).
- Cada segmento rotulado deve ter **≥ 4 segundos** para extração confiável de features.
- O separador é vírgula (formato CSV padrão).
- Valores numéricos usam ponto (`.`) como separador decimal.

### Formato Experimento (recomendado)

Estrutura com sinal e labels em arquivos separados + opcionalmente imagens:

```
experimento_001/
├── sinal.csv         ← time_ms, signal_uV (sem label)
├── labels.csv        ← time_start_ms, time_end_ms, classe, imagem
└── imagens/          ← fotos da bandeja
    ├── antes_001.jpg
    └── depois_001.jpg
```

**sinal.csv:**
```
time_ms,signal_uV
0,-2.126
1,-0.788
...
```

**labels.csv:**
```
time_start_ms,time_end_ms,classe,imagem
0,10000,Vegetativo,imagens/veg_001.jpg
10000,20000,EstresseHidrico,imagens/seca_001.jpg
```

A coluna `imagem` é opcional (pode ficar vazia). O sistema carrega automaticamente se o caminho existir.

**CLI:**
```bash
cargo run --release -- --csv dados_real/experimento_001
```

---

## 3. Inserção dos Dados

### Estrutura de diretórios

```
mycelium-net/
├── dados_test/                ← dados sintéticos
│   ├── sinais_timecourse.csv
│   ├── experimento_001/       ← formato novo
│   │   ├── sinal.csv
│   │   ├── labels.csv
│   │   └── imagens/
├── dados_real/                ← SEUS DADOS (criar)
│   └── experimento_001/
│       ├── sinal.csv
│       ├── labels.csv
│       └── imagens/
└── dados/                     ← legados
```

### Passo a passo

1. **Crie a pasta** do experimento em `dados_real/`:
   ```bash
   mkdir -p dados_real/meu_exp/imagens
   ```

2. **Coloque os arquivos**:
   - `sinal.csv` — leitura do ADC
   - `labels.csv` — intervalos com classe
   - Fotos em `imagens/`

3. **Carregue na CLI**:
   ```bash
   cargo run --release -- --csv dados_real/meu_exp
   ```

4. **Ou na GUI**: clique **📂 Real** — ou passe o caminho completo.

### Nomenclatura sugerida

```
sinal_<Classe>_<descricao>.csv
```

Exemplos:
- `sinal_Vegetativo_placa1.csv`
- `sinal_EstresseHidrico_solo_esteril.csv`
- `sinal_Micelial_rep1.csv`

---

## 4. Treinamento

### Pela GUI (interativo)

```
📂 Teste       — carrega dados sintéticos de exemplo
📂 Real        — carrega seu primeiro CSV de dados_real/
🏋 Treinar     — treina o modelo com os rótulos fornecidos
🔄 Reset       — reinicia o modelo do zero
```

**Fluxo:**

1. Clique **📂 Teste** ou **📂 Real** para carregar os dados.
2. Navegue pelos segmentos com **◀ Anterior** / **Próximo ▶**.
3. No painel "🏷 Rotulagem", digite um rótulo e clique **💾**.
4. Repita para cada segmento (pelo menos 5-10 por classe).
5. Selecione o **Modo** (Clássico / Reservoir / CNN).
6. Clique **🏋 Treinar**.
7. Veja os resultados no painel "🎯 Resultados".

### Pela CLI (batch)

```bash
# Modo clássico (STFT + Ridge) — padrão
cargo run --release -- --csv dados_test/sinais_timecourse.csv

# Com regularização mais fraca (mais ajuste aos dados)
cargo run --release -- --csv dados_test/sinais_timecourse.csv --lambda 0.0001

# Modo reservoir (ESN de 100 neurônios + Ridge)
cargo run --release -- --csv dados_test/sinais_timecourse.csv \
    --mode reservoir --n 100 --sr 0.9

# Ajuda completa
cargo run --release -- --help
```

### Parâmetros

| Parâmetro | CLI | Default | Descrição |
|---|---|---|---|
| Regularização | `--lambda` | 0.001 | Menor = mais ajuste; maior = mais generalização |
| Neurônios ESN | `--n` | 100 | Tamanho do reservoir (só modo reservoir/cnn) |
| Raio espectral | `--sr` | 0.9 | < 1 = estável; > 1 = caótico (só reservoir/cnn) |

### Dica: lambda ideal

Comece com `--lambda 0.001`. Se a acurácia no treino for baixa, reduza para `0.0001` ou `0.00001`. Se o modelo superajustar (acurácia 100% no treino mas falha em novos dados), aumente para `0.01`.

---

## 5. Modos de Pipeline

### Clássico (STFT + Ridge) — padrão

```
Sinal → Wavelet denoise → STFT → 8 features espectrais → Ridge
```

Melhor para: **dados com bom SNR**, classes com diferenças claras de frequência/amplitude.

### Reservoir (ESN + Ridge)

```
Sinal → [STFT → 8 features] + [ESN → 100+ estados] → Ridge
```

Adiciona 100+ dimensões não-lineares ao vetor de features. Útil quando as 8 features clássicas não são suficientes.

### CNN (ESN + CNN)

```
Sinal → ESN → estados 2D → Conv2d → classificação
```

Usa rede neural convolucional como readout. Requer mais dados de treino (~20+ segmentos por classe).

---

## 6. Exemplo Completo

Coletando e classificando sinais reais:

```bash
# 1. Coloque seus CSVs em dados_real/
#    (formato: time_ms,signal_uV,label)

# 2. Treine e classifique
cargo run --release -- --csv dados_real/meus_sinais.csv --lambda 0.0001

# 3. Para mais iteração, use a GUI:
cargo run --release
# → clique 📂 Real → rotule → 🏋 Treinar
```
