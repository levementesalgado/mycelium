# Mudanças realizadas — 19/jun

## Mizu OS Kernel

### GPF — causa raiz
- **Problema**: LLVM inline asm emite prefixo `66` (16-bit operand) em `pop gs`/`pop fs`/`pop es`/`pop ds` no Rust, consumindo 2 bytes cada em vez de 4. O stack frame de `create_user()` (68 bytes) era consumido como se fosse 34 bytes, desalinhando o `popa`/`iretd`.
- **Correção**: substituir todos os pops de segmento por `.byte` puro:
  - `pop gs` → `.byte 0x0f, 0xa9`
  - `pop fs` → `.byte 0x0f, 0xa1`
  - `pop es` → `.byte 0x07`
  - `pop ds` → `.byte 0x1f`
  - Afetados: `scheduler_enter()`, `switch_to_next()` (2 ocorrências), `context_switch_handler()`

### GPF handler
- **Antes**: o handler de GPF em `interrupts.rs` tentava ler CS/EIP via `core::arch::asm!("mov ..., [esp+60]")` inline — valores errados porque o layout da pilha mudava.
- **Depois**: `interrupts.asm` lê CS e EIP da pilha antes de chamar `interrupt_handler`, passa como argumentos. Assinatura mudou para `interrupt_handler(isr: u32, err: u32, eip: u32, cs: u32)`.

### Fork — stack copy incorreta
- **Problema**: `sys_fork()` usava `PPROCS[cur].saved_esp` (do syscall anterior) junto com `PPROCS[cur].kstack_base` (pilha do processo atual). Como TSS.esp0 nunca era atualizado por processo, `saved_esp` apontava para a pilha do PID 1 (usada por todos os syscalls), enquanto `kstack_base` era do PID 2. A diferença entre os dois endereços produzia um `parent_stack_size` enorme (~14KB), copiando lixo para a pilha do filho.
- **Correção**: usar `SYSCALL_ESP` (setado no início de cada syscall por `rust_handle_syscall()`) que sempre aponta para o frame de contexto correto. Copiar apenas 68 bytes (12 registros + 5 valores pushados pela CPU) para o topo da pilha do filho. `child_esp = kstack - 68`.

### TSS.esp0 — nunca atualizado
- **Problema**: TSS.esp0 era setado uma vez durante GDT init para a pilha do PID 1. Todos os syscalls de QUALQUER processo usavam a pilha do PID 1 via stack switch automático da CPU (ring 3→0).
- **Correção**: adicionar `TSS.esp0 = kstack_base + KSTACK_SIZE` em:
  - `context_switch_handler()` — quando fica no mesmo processo e quando troca
  - `switch_to_next()` — nos 2 paths de troca (parent-priority e round-robin)
- **Impacto**: cada processo agora usa sua PRÓPRIA pilha de kernel nos syscalls. `saved_esp` e `kstack_base` sempre apontam para a mesma região.

### Pipe + FD table
- `FdType` enum, `FdEntry` struct, `FDTABLE[[FdEntry; 32]; 256]`
- `PIPE_CTL[64]` + `PIPE_DATA[64 × 4096]` — buffers de pipe estáticos
- `sys_pipe()`, `sys_dup()`, `sys_dup2()`, `sys_fcntl()` implementados
- `sys_read()/write()/open()/close()` movidos para `process.rs` com dispatch via FD table
- Fork copia FD table e incrementa refcounts de pipes
- Init/setup_pid1/create_user configuram FDs 0/1/2 (stdin/stdout/stderr)
- `EPIPE = 32`, `FD_CLOEXEC = 1` adicionados

### Escalonamento
- `context_switch_handler()` agora só troca de processo quando o atual está Blocked ou Zombie (antes trocava em todo syscall — processo nunca voltava a executar depois de um pipe())
- `switch_to_next()` tenta o pai do zumbi primeiro (parent-priority)
- `sys_exit()` acorda o pai (seta Ready se estava Blocked)

### Teste hello2.elf
- Assembly que testa pipe() → fork() → child escreve "hello" → parent lê → write(stdout) → waitpid() → exit
- Ciclo completo funcionando: pipe → fork → comunicação → espera → saída limpa

---

## Mycelium-Net

### Pipeline — parâmetros conectados

**Reservoir:**
- `Reservoir::new()` agora aceita `leak_rate: f64` (antes hardcoded 0.3)
- `Pipeline::reservoir()` aceita `leak_rate` e passa para o Reservoir
- GUI slider `leak_rate` vinculado

**CNN:**
- `RcCnnReadout::new()` aceita `conv1_ch, conv2_ch, kernel: usize`
- `Pipeline::cnn()` armazena `cnn_lr`, `cnn_epochs`, `conv1_channels`, `conv2_channels`, `kernel_size`
- `Pipeline::train()` usa `self.cnn_lr` e `self.cnn_epochs` (antes hardcoded 0.01 e 50)
- GUI sliders `conv1_channels`, `conv2_channels`, `kernel_size`, `learning_rate` vinculados
- `TrainingParams.epochs` vinculado ao número de épocas do CNN

**Random Forest:**
- `RandomForest::new()` aceita `n_estimators, max_depth` parametrizáveis
- `Pipeline::random_forest()` recebe `n_estimators, max_depth`
- GUI sliders `n_estimators`, `max_depth` vinculados

### n_reservoir — quadrado perfeito
- `nearest_square(n)` calcula o quadrado perfeito mais próximo
- `Pipeline::cnn()` ajusta `n_reservoir` automaticamente com warning
- Modo CNN naufraga menos (reshape Tensor não quebra mais)

### CNN — Dropout
- `RcCnnReadout::new()` agora aceita `dropout_rate: f64`
- Se `dropout_rate > 0.0`, cria `Dropout::new(dropout_rate as f32)` e aplica em `forward()` após a ReLU da segunda conv
- `Pipeline.cnn_dropout` armazenado e passado ao construtor
- GUI slider `dropout` vinculado

### Wavelet Threshold
- `extract_features_opts(signal, Option<f64>)` criada em `classify.rs` — aplica `wavelet_denoise` com threshold configurável antes da STFT
- `Pipeline.wavelet_threshold` lido do slider e usado em `extract_features()`
- Thresholds ≤ 0.01 usam Donoho-Johnstone universal (comportamento original)

### Pipeline Diagram Clicável
- `gui/pipeline.rs` reescrito: estágios são clicáveis por `resp.response.clicked()`, alteram `mode` e `active_stage`
- 4 estágios com descrições (Clássico/Reservoir/CNN/RF)
- Removeu `active_max` (lógica derivada do mode string)

### GUI — Novas Features
- **Drag & drop**: `ui.input(|i| i.raw.dropped_files)` tratado para CSV (carrega) e PNG (exibe)
- **Atalhos de teclado**: Ctrl+O (`load_test_csv`), Ctrl+S (exporta para `csv_export_path`), Ctrl+L (limpa input label)
- **Botão Parar**: seta `self.pipe.cancelled = true`; `Pipeline::train()` verifica `self.cancelled` no loop de treino CNN
- **Tema escuro persistido**: `Config` struct serializada como `config.json`, botão ☀/🌙 alterna e salva
- **Exportar CSV**: botão "💾 Export CSV" escreve `csv_export_path` (default `export.csv`) com colunas time_start, time_end, predicted_class, confidence
- **Carregar URL**: campo de texto + botão ⬇ que chama `reqwest::blocking::get()` → `load_csv_from_str()`
- **CV temporal**: botão "⏱ CV" → `Pipeline::temporal_cv(segments, 5)` → time-series leave-last-fold-out → mostra média de accuracy

### CLI — Novos argumentos
- `--leak` (leak rate reservoir), `--lr` (learning rate CNN), `--epochs` (épocas CNN)
- `--conv1`, `--conv2`, `--kernel` (arquitetura CNN)
- `--wthresh` (wavelet threshold), `--dropout` (CNN dropout)
- CNN constructor corrigido: antes passava `ridge_lambda` como `lr` e `ridge_lambda` como `epochs`
- `pipe.wavelet_threshold` e `pipe.cnn_dropout` setados após construção

### Dependências
- `serde = { version = "1", features = ["derive"] }` adicionado ao Cargo.toml
- `ml/mod.rs` removido de `main.rs` (deixa de compilar `RcReadoutRidge`/`GradientBoosting`)

### GUI — treinamento corrigido
- `train_from_labels()` agora copia os labels do usuário para `raw_segments[].ground_truth` e chama `Pipeline::train()` (que lida com TODOS os modos, incluindo CNN — antes o CNN nunca era treinado pela GUI porque o código bypassava o `Pipeline::train()`)

### Dead code removido
- `ml/mod.rs` inteiro (254 linhas): `RcReadoutRidge` e `GradientBoosting` — duplicados por `learn.rs::RidgeClassifier` e never usados
- `classify_segments()` em `classify.rs` — duplicado por `Pipeline::classify()`
- `compute_metrics()` — nunca chamado
- `ReportHistory` + `ReportEntry` em `interpret/mod.rs` — structs nunca usadas
- `ensemble_average()` em `signal/mod.rs` — nunca chamado

### Documentação
- README.md: seção RAG adicionada (Agnes AI cloud + Ollama local + formato do arquivo de chave)
- `Pipeline::summary()` mostra parâmetros reais (ex: "RF (100 trees)" em vez de "Random Forest (STFT + RF)")
- `PRECISO_DE_VOCE.md`: coisas que dependem de ação do usuário
- `TODO.md`: atualizado com itens concluídos marcados

### Bugs corrigidos
- **Pivô zero na Gaussiana**: adicionado `eps = 1e-12` na diagonal da matriz aumentada
- **Pipeline CNN ignorava learning_rate**: agora armazena e passa `cnn_lr` para `RcCnnReadout::train()`
- **Pipeline CNN hardcoded 50 épocas**: agora usa `cnn_epochs` dos parâmetros
- **forward() do RcCnnReadout hardcoded**: antes usava `grid.saturating_sub(4)` e `64` fixo; agora calcula `after` e `flat` baseado nos canais/kernel reais
