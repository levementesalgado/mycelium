#!/usr/bin/env Rscript
#
# ─── Gerador de Sinais Sintéticos + STFT + Wavelet Denoising ──
#
# Gera CSVs com assinaturas elétricas de micélio para cada classe
# biológica, aplica STFT (spectrograma), wavelet denoising (dwt),
# plota antes/depois e salva dados limpos pro RC-CNN classificar.
#
# "Se o sinal é ruidoso demais, é porque você não usou wavelet."
#                    — alguém que nunca tentou explicar wavelet pra
#                      plateia de um congresso de agronomia
#
# Uso:
#   Rscript generate_signals.R                    # gera tudo
#   Rscript generate_signals.R --plot-only        # só plota
#   Rscript generate_signals.R --csv-only         # só gera CSVs
#
# kyun~ kyun~ (som de coeficiente wavelet sendo thresholdado)

suppressPackageStartupMessages({
    library(signal)    # specgram, filtfilt, hanning
    library(wavelets)  # dwt, idwt, modwt
    library(ggplot2)   # plots bonitos
    library(grid)       # layout de múltiplos plots
})

# ─── Configuração ─────────────────────────────────────────

FS        <- 1000         # taxa de amostragem (Hz)
DURATION  <- 10           # segundos por classe
N_REPS    <- 10           # repeticoes por classe (cada uma com ruido/fase/amp diferentes)
N_SAMPLES <- FS * DURATION
SEED      <- 42
OUT_DIR   <- "dados_test"  # ambiente de teste com dados sintéticos

dir.create(OUT_DIR, showWarnings = FALSE, recursive = TRUE)

# Cores pros plots (esquema mycelium-net: verde musgo + laranja ferrugem)
COL_ORIG  <- "#4a8c5e"   # verde micélio
COL_DEN   <- "#d4733d"   # laranja cogumelo
COL_NOISE <- "#3a3a3a"   # ruído
COL_GRID  <- "#2a2a2a"
BG_COLOR  <- "#121212"
TXT_COLOR <- "#c8c8c8"

# ─── Geradores de Sinal por Classe ────────────────────────
# Cada função retorna uma lista: list(signal, label, desc)
# O parâmetro `rep` (1..N_REPS) varia ruído, fase e amplitude
# pra produzir diversidade intra-classe.

gen_vegetativo <- function(n, fs, rep = 1) {
    t <- seq(0, n/fs, length.out = n)
    # Varia com a repetição
    seed_offset <- rep * 100
    set.seed(SEED + seed_offset)
    freq_base <- 8 + runif(1, -2, 2)        # 6-10 Hz
    amp <- 15 + runif(1, -5, 5)              # 10-20 uV
    phase <- runif(1, 0, 2 * pi)
    noise_scale <- 0.06 + rep * 0.005       # ruido cresce levemente com as repeticoes
    noise <- rnorm(n, 0, amp * noise_scale)
    s <- amp * sin(2 * pi * freq_base * t + phase) +
         amp * 0.3 * sin(2 * pi * freq_base * 2.3 * t + phase * 0.5) +
         amp * 0.1 * sin(2 * pi * freq_base * 0.45 * t + phase * 0.3) +
         noise
    list(signal = s, label = "Vegetativo",
         desc = "Crescimento vegetativo: oscilacao lenta (6-10 Hz), amplitude moderada, ruido baixo")
}

gen_estresse_hidrico <- function(n, fs, rep = 1) {
    t <- seq(0, n/fs, length.out = n)
    set.seed(SEED + rep * 100 + 1)
    freq_base <- 30 + runif(1, -8, 8)        # maior variacao
    amp <- 10 + runif(1, -5, 5)
    phase <- runif(1, 0, 2 * pi)
    burst_rate <- 0.3 + rep * 0.04
    burst <- (sin(2 * pi * burst_rate * t) * 0.5 + 0.5)
    s <- amp * sin(2 * pi * freq_base * t + phase) * (1 + burst * 0.8) +
         amp * 0.4 * sin(2 * pi * freq_base * 1.7 * t + phase * 0.7) +
         rnorm(n, 0, amp * (0.10 + rep * 0.005))
    list(signal = s, label = "EstresseHidrico",
         desc = "Estresse hidrico: alta frequencia (25-35 Hz), bursting modulado, amplitude reduzida")
}

gen_estresse_nutricional <- function(n, fs, rep = 1) {
    t <- seq(0, n/fs, length.out = n)
    set.seed(SEED + rep * 100 + 2)
    freq_base <- 3 + runif(1, -1.5, 1.5)    # 1.5-4.5 Hz
    amp <- 6 + runif(1, -3, 3)
    phase <- runif(1, 0, 2 * pi)
    s <- amp * sin(2 * pi * freq_base * t + phase) +
         amp * 0.15 * sin(2 * pi * freq_base * 3.1 * t + phase * 0.4) +
         rnorm(n, 0, amp * (0.04 + rep * 0.004))
    list(signal = s, label = "EstresseNutricional",
         desc = "Estresse nutricional: frequencia muito baixa (2-4 Hz), amplitude fraca, entropia baixa")
}

gen_resposta_lesao <- function(n, fs, rep = 1) {
    t <- seq(0, n/fs, length.out = n)
    set.seed(SEED + rep * 100 + 3)
    amp_spike <- 100 + runif(1, -20, 40)
    decay <- 2.5 + runif(1, -1, 1.5)        # 1.5-4.0
    freq_damped <- 12 + runif(1, -4, 6)
    spike <- amp_spike * exp(-t * decay) * sin(2 * pi * freq_damped * t)
    damped <- 30 * exp(-t * 1.5) * sin(2 * pi * 8 * t)
    late_noise <- rnorm(n, 0, 3) * (1 - exp(-t * 2))
    s <- spike + damped + late_noise
    list(signal = s, label = "RespostaLesao",
         desc = "Resposta a lesao: pico >100 uV seguido de oscilacao amortecida exponencialmente")
}

gen_comunicacao <- function(n, fs, rep = 1) {
    t <- seq(0, n/fs, length.out = n)
    set.seed(SEED + rep * 100 + 4)
    freq_base <- 10 + runif(1, -3, 3)
    amp <- 20 + runif(1, -8, 8)
    phase <- runif(1, 0, 2 * pi)
    rapid_freq <- 40 + runif(1, -10, 15)
    mod_rate <- 0.6 + rep * 0.04
    base <- amp * sin(2 * pi * freq_base * t + phase)
    rapid <- amp * 0.3 * sin(2 * pi * rapid_freq * t + phase * 0.3) *
             (sin(2 * pi * mod_rate * t) * 0.5 + 0.5)
    s <- base + rapid + rnorm(n, 0, amp * (0.03 + rep * 0.003))
    list(signal = s, label = "ComunicacaoMicelial",
         desc = "Comunicacao: oscilacao coordenada (10 Hz) com spikes rapidos modulados, alta coerencia")
}

gen_esporulacao <- function(n, fs, rep = 1) {
    t <- seq(0, n/fs, length.out = n)
    set.seed(SEED + rep * 100 + 5)
    freq_base <- 3 + runif(1, -1.5, 1.5)
    amp <- 25 + runif(1, -8, 8)
    phase <- runif(1, 0, 2 * pi)
    envelope <- seq(0, 1, length.out = n) * (0.5 + rep * 0.02) + 0.4
    s <- amp * envelope * sin(2 * pi * freq_base * t + phase) +
         amp * 0.2 * sin(2 * pi * freq_base * 4 * t + phase * 0.6) * envelope +
         rnorm(n, 0, amp * (0.05 + rep * 0.003))
    list(signal = s, label = "Esporulacao",
         desc = "Esporulacao: oscilacao ritmica 2-4 Hz com envelope crescente, possivel formacao de esporangioforos")
}

gen_senescencia <- function(n, fs, rep = 1) {
    t <- seq(0, n/fs, length.out = n)
    set.seed(SEED + rep * 100 + 6)
    decl_rate <- 0.25 + rep * 0.01          # declinio varia
    decl <- exp(-t * decl_rate)
    freq_start <- 8 + runif(1, -3, 3)
    amp_start <- 20 + runif(1, -5, 5)
    freq_base <- (freq_start - t * 5) * decl + 1
    amp <- amp_start * decl
    noise_amp <- 5 * (1 - decl)
    s <- amp * sin(2 * pi * freq_base * pmax(t, 0.01)) +
         rnorm(n, 0, noise_amp + 1)
    list(signal = s, label = "Senescencia",
         desc = "Senescencia: declinio exponencial de amplitude e frequencia, ruido crescente")
}

gen_ruido <- function(n, fs, rep = 1) {
    t <- seq(0, n/fs, length.out = n)
    set.seed(SEED + rep * 100 + 7)
    amp <- 5 + runif(1, 0, 15)
    s <- rnorm(n, 0, amp) +
         0.3 * amp * sin(2 * pi * 60 * t)
    list(signal = s, label = "RuidoInespecifico",
         desc = "Ruido inespecifico: sem padrao biologico identificavel, possivel interferencia instrumental")
}

# ─── Mapa de geradores ────────────────────────────────────

# Catalogo canonico das 8 classes sinteticas. Rotulos ASCII nos CSVs
# para nao quebrar ferramenta antiga. Nome bonito fica no catalogo.
CLASS_CATALOG <- data.frame(
    label = c("Vegetativo", "EstresseHidrico", "EstresseNutricional",
              "RespostaLesao", "ComunicacaoMicelial", "Esporulacao",
              "Senescencia", "RuidoInespecifico"),
    nome = c("Vegetativo", "Estresse Hidrico", "Estresse Nutricional",
             "Resposta a Lesao", "Comunicacao Micelial", "Esporulacao",
             "Senescencia", "Ruido Inespecifico"),
    sintetico = TRUE,
    stringsAsFactors = FALSE
)
stopifnot(nrow(CLASS_CATALOG) == 8, !anyDuplicated(CLASS_CATALOG$label))

GEN_MAP <- list(
    Vegetativo          = gen_vegetativo,
    EstresseHidrico     = gen_estresse_hidrico,
    EstresseNutricional = gen_estresse_nutricional,
    RespostaLesao       = gen_resposta_lesao,
    ComunicacaoMicelial = gen_comunicacao,
    Esporulacao         = gen_esporulacao,
    Senescencia         = gen_senescencia,
    RuidoInespecifico   = gen_ruido
)

stopifnot(identical(names(GEN_MAP), CLASS_CATALOG$label))
write.csv(CLASS_CATALOG, file.path(OUT_DIR, "catalogo_classes_sinteticas.csv"), row.names = FALSE)

# ─── 1. Gera CSVs ─────────────────────────────────────────

generate_csvs <- function() {
    set.seed(SEED)
    cat("[gerar] Gerando sinais sinteticos...\n")
    cat(sprintf("[gerar] %d repeticoes por classe (total: %d segmentos labeled)\n",
        N_REPS, length(GEN_MAP) * N_REPS))

    all_signals <- list()
    all_labels  <- character()
    all_descs   <- character()

    # Gera N_REPS variantes de cada classe
    for (name in names(GEN_MAP)) {
        for (rep in 1:N_REPS) {
            result <- GEN_MAP[[name]](N_SAMPLES, FS, rep)
            s <- result$signal
            t <- seq(0, length(s)/FS - 1/FS, length.out = length(s))

            # CSV individual com sufixo da repeticao
            df_indiv <- data.frame(
                time_ms = t * 1000,
                signal_uV = s,
                label = name
            )
            indiv_path <- file.path(OUT_DIR, paste0("sinal_", name, "_rep", rep, ".csv"))
            write.csv(df_indiv, indiv_path, row.names = FALSE)

            key <- paste0(name, "_rep", rep)
            all_signals[[key]] <- s
            all_labels <- c(all_labels, name)
            all_descs  <- c(all_descs, result$desc)
        }
    }

    # Time course: concatena TODAS as variantes (alternando classes)
    cat("[gerar] Montando time course multi-classe multi-repeticao...\n")
    tc_signals <- list()
    tc_labels  <- character()
    transition <- 50

    class_names <- names(GEN_MAP)
    n_classes <- length(class_names)
    idx <- 1

    for (rep in 1:N_REPS) {
        for (cn in class_names) {
            key <- paste0(cn, "_rep", rep)
            s <- all_signals[[key]]

            if (idx > 1) {
                prev_s <- tc_signals[[idx - 1]]
                prev_end <- tail(prev_s, transition)
                curr_start <- head(s, transition)
                fade <- seq(1, 0, length.out = transition)
                blend <- prev_end * fade + curr_start * (1 - fade)
                tc_signals[[idx - 1]] <- c(
                    head(prev_s, length(prev_s) - transition), blend
                )
            }
            tc_signals[[idx]] <- s
            tc_labels <- c(tc_labels, rep(cn, length(s)))
            idx <- idx + 1
        }
    }

    tc_signal <- unlist(tc_signals)
    tc_t <- seq(0, length(tc_signal)/FS - 1/FS, length.out = length(tc_signal))

    df_tc <- data.frame(
        time_ms = tc_t * 1000,
        signal_uV = tc_signal,
        label = tc_labels
    )
    tc_path <- file.path(OUT_DIR, "sinais_timecourse.csv")
    write.csv(df_tc, tc_path, row.names = FALSE)
    cat(sprintf("  [ok] Time course: %d amostras, %d segmentos -> %s\n",
        length(tc_signal), length(GEN_MAP) * N_REPS, tc_path))

    # ── Experimento (formato novo: sinal.csv + labels.csv) ──
    exp_dir <- file.path(OUT_DIR, "experimento_001")
    dir.create(exp_dir, showWarnings = FALSE)
    img_dir <- file.path(exp_dir, "imagens")
    dir.create(img_dir, showWarnings = FALSE)

    df_sinal <- data.frame(time_ms = tc_t * 1000, signal_uV = tc_signal)
    write.csv(df_sinal, file.path(exp_dir, "sinal.csv"), row.names = FALSE)
    cat(sprintf("  [ok] sinal.csv -> %s\n", file.path(exp_dir, "sinal.csv")))

    label_intervals <- data.frame(
        time_start_ms = integer(), time_end_ms = integer(),
        classe = character(), imagem = character(),
        stringsAsFactors = FALSE
    )
    current_label <- tc_labels[1]
    chunk_start <- 1
    for (i in seq_along(tc_labels)) {
        if (tc_labels[i] != current_label || i == length(tc_labels)) {
            end_idx <- if (i == length(tc_labels)) i else i - 1
            img_name <- paste0(current_label, ".png")
            label_intervals <- rbind(label_intervals, data.frame(
                time_start_ms = round((chunk_start - 1) / FS * 1000),
                time_end_ms = round(end_idx / FS * 1000),
                classe = current_label,
                imagem = file.path("imagens", img_name),
                stringsAsFactors = FALSE
            ))
            img_path <- file.path(img_dir, img_name)
            if (!file.exists(img_path)) {
                png(img_path, width = 244, height = 360)
                par(mar = c(0, 0, 0, 0), bg = "#1a1a1a")
                col <- switch(current_label,
                    Vegetativo = "#2d6a4f", EstresseHidrico = "#8b4513",
                    EstresseNutricional = "#a0a0a0", RespostaLesao = "#8b0000",
                    ComunicacaoMicelial = "#4a90d9", Esporulacao = "#d4a017",
                    Senescencia = "#555555", RuidoInespecifico = "#333333", "#333")
                plot(1, type = "n", xlim = c(0, 1), ylim = c(0, 1), axes = FALSE, xlab = "", ylab = "")
                rect(0, 0, 1, 1, col = col, border = NA)
                text(0.5, 0.5, current_label, col = "white", cex = 2, font = 2)
                dev.off()
            }
            if (i < length(tc_labels)) {
                chunk_start <- i
                current_label <- tc_labels[i]
            }
        }
    }
    write.csv(label_intervals, file.path(exp_dir, "labels.csv"), row.names = FALSE)
    cat(sprintf("  [ok] labels.csv (%d intervalos) -> %s\n", nrow(label_intervals), file.path(exp_dir, "labels.csv")))

    # Metadata
    meta <- data.frame(
        class = all_labels[1:n_classes],
        description = all_descs[1:n_classes],
        duration_s = DURATION,
        n_reps = N_REPS,
        sample_rate = FS,
        stringsAsFactors = FALSE
    )
    meta_path <- file.path(OUT_DIR, "metadata.csv")
    write.csv(meta, meta_path, row.names = FALSE)
    cat(sprintf("  [ok] Metadata -> %s\n", meta_path))

    cat(sprintf("[gerar] Pronto! %d CSVs gerados em %s/\n",
        length(GEN_MAP) * N_REPS + 2, OUT_DIR))

    list(tc_signal = tc_signal, tc_labels = tc_labels, tc_t = tc_t, meta = meta)
}

# ─── 2. Wavelet Denoising ─────────────────────────────────

wavelet_denoise <- function(signal, threshold_type = "soft", level = 4) {
    # Aplica DWT, thresholda coeficientes, reconstroi
    # threshold_type: "soft" (suave) ou "hard" (corte seco)
    wt <- dwt(signal, filter = "d4", n.levels = level)

    # Coeficientes de detalhe estao em wt@W (lista por nivel)
    # Coeficientes de aproximacao em wt@V

    # Threshold universal (Donoho & Johnstone)
    sigma <- mad(wt@W[[level]])  # mediana do desvio absoluto no ultimo nivel
    thr <- sigma * sqrt(2 * log(length(signal)))

    for (i in 1:level) {
        d <- wt@W[[i]]
        if (threshold_type == "soft") {
            d <- sign(d) * pmax(abs(d) - thr, 0)
        } else {
            d <- d * (abs(d) > thr)
        }
        wt@W[[i]] <- d
    }

    denoised <- as.numeric(idwt(wt))
    # Ajusta comprimento (dwt/idwt pode adicionar alguns samples)
    denoised <- denoised[1:length(signal)]
    denoised
}

# ─── 3. STFT (Spectrograma) ───────────────────────────────

compute_stft <- function(signal, fs, window_size = 256) {
    specgram(signal, n = window_size, Fs = fs, window = hanning(window_size),
             overlap = floor(window_size * 0.75))
}

# ─── 4. Plot ──────────────────────────────────────────────

plot_signal <- function(t, orig, denoised, label, out_path, tc_bounds = NULL) {
    df <- data.frame(
        time = t,
        original = orig,
        denoised = denoised
    )

    # Monta breaks do time axis
    time_breaks <- pretty(t, n = 8)

    p <- ggplot(df, aes(x = time)) +
        geom_line(aes(y = original, color = "Original"), linewidth = 0.4, alpha = 0.6) +
        geom_line(aes(y = denoised, color = "Denoised"), linewidth = 0.7, alpha = 0.9) +
        scale_color_manual(values = c("Original" = COL_ORIG, "Denoised" = COL_DEN),
                          labels = c("Original" = "Original", "Denoised" = "Wavelet Denoised")) +
        labs(
            title = paste("Sinal:", label),
            subtitle = sprintf("STFT + Wavelet DWT Denoising (fs=%d Hz, N=%d)", FS, length(orig)),
            x = "Tempo (s)", y = "Amplitude (uV)",
            color = NULL
        ) +
        theme_minimal(base_size = 11) +
        theme(
            plot.background    = element_rect(fill = BG_COLOR, color = NA),
            panel.background   = element_rect(fill = BG_COLOR, color = NA),
            panel.grid.major   = element_line(color = COL_GRID, linewidth = 0.3),
            panel.grid.minor   = element_line(color = COL_GRID, linewidth = 0.15),
            plot.title         = element_text(color = TXT_COLOR, face = "bold"),
            plot.subtitle      = element_text(color = "#888888", size = 9),
            axis.title         = element_text(color = TXT_COLOR, size = 10),
            axis.text          = element_text(color = "#888888", size = 8),
            legend.text        = element_text(color = TXT_COLOR, size = 9),
            legend.position    = "bottom",
            legend.background  = element_rect(fill = BG_COLOR, color = NA),
            plot.margin        = margin(10, 10, 5, 5)
        ) +
        scale_x_continuous(breaks = time_breaks)

    # Linhas de transicao (time course)
    if (!is.null(tc_bounds)) {
        for (b in tc_bounds[-length(tc_bounds)]) {
            p <- p + geom_vline(xintercept = b / FS, linetype = "dashed",
                               color = "#d4a040", linewidth = 0.4, alpha = 0.6)
        }
    }

    ggsave(out_path, p, width = 14, height = 5, dpi = 150)
    cat(sprintf("  [plot] %s\n", out_path))
    invisible(p)
}

plot_spectrogram <- function(stft_result, fs, label, out_path) {
    # stft_result sai de specgram como uma lista com $S, $t, $f
    S <- abs(stft_result$S)
    t <- stft_result$t
    f <- stft_result$f

    # So ate 100 Hz (faixa de interesse biologico)
    f_max <- which.min(abs(f - 100))
    S <- S[1:f_max, ]
    f <- f[1:f_max]

    df_spec <- expand.grid(t = t, f = f)
    df_spec$amp <- as.vector(S)
    df_spec$amp <- log10(df_spec$amp + 1)

    p <- ggplot(df_spec, aes(x = t, y = f, fill = amp)) +
        geom_raster(interpolate = TRUE) +
        scale_fill_viridis_c(option = "magma", name = "log10(|S|)") +
        labs(
            title = paste("Espectrograma STFT:", label),
            x = "Tempo (s)", y = "Frequencia (Hz)"
        ) +
        theme_minimal(base_size = 11) +
        theme(
            plot.background    = element_rect(fill = BG_COLOR, color = NA),
            panel.background   = element_rect(fill = BG_COLOR, color = NA),
            panel.grid         = element_blank(),
            plot.title         = element_text(color = TXT_COLOR, face = "bold"),
            axis.title         = element_text(color = TXT_COLOR),
            axis.text          = element_text(color = "#888888", size = 8),
            legend.text        = element_text(color = TXT_COLOR, size = 8),
            legend.title       = element_text(color = TXT_COLOR, size = 9),
            legend.background  = element_rect(fill = BG_COLOR, color = NA),
            plot.margin        = margin(10, 10, 5, 5)
        )

    ggsave(out_path, p, width = 14, height = 4, dpi = 150)
    cat(sprintf("  [spec] %s\n", out_path))
    invisible(p)
}

plot_wavelet_coeffs <- function(signal, label, out_path, level = 4) {
    wt <- dwt(signal, filter = "d4", n.levels = level)
    png(out_path, width = 1400, height = 800, res = 120)
    par(bg = BG_COLOR, fg = TXT_COLOR, col.lab = TXT_COLOR,
        col.main = TXT_COLOR, col.axis = "#888888", mfrow = c(level + 1, 1),
        mar = c(3, 3, 1.5, 1), oma = c(2, 2, 2, 0))
    plot(wt)
    title(main = paste("Wavelet DWT Coefficients:", label), col.main = TXT_COLOR)
    dev.off()
    cat(sprintf("  [dwt] %s\n", out_path))
}

# ─── 5. Processamento Principal ───────────────────────────

process_all <- function(csv_only = FALSE, plot_only = FALSE) {
    cat("🍄 Mycelium-Net — Gerador de Sinais + Denoising\n")
    cat(rep("─", 60), "\n", sep = "")

    # Gera CSVs (se nao for plot-only)
    if (!plot_only) {
        data <- generate_csvs()
    } else {
        # Carrega time course existente
        tc_path <- file.path(OUT_DIR, "sinais_timecourse.csv")
        if (!file.exists(tc_path)) {
            stop("Arquivo nao encontrado: ", tc_path, "\n  Rode sem --plot-only primeiro.")
        }
        df_tc <- read.csv(tc_path)
        data <- list(
            tc_signal = df_tc$signal_uV,
            tc_labels = df_tc$label,
            tc_t = df_tc$time_ms / 1000,
            meta = read.csv(file.path(OUT_DIR, "metadata.csv"))
        )
    }

    if (csv_only) {
        cat("[fim] Modo csv-only. Pulando processamento.\n")
        return(invisible(data))
    }

    # ── Processa cada repeticao individual ──
    cat("\n[proc] Aplicando STFT + Wavelet Denoising...\n")

    for (name in names(GEN_MAP)) {
        for (rep in 1:N_REPS) {
            indiv_path <- file.path(OUT_DIR, paste0("sinal_", name, "_rep", rep, ".csv"))
            if (!file.exists(indiv_path)) next
            df <- read.csv(indiv_path)
            s <- df$signal_uV
            t <- df$time_ms / 1000
            tag <- paste0(name, "_rep", rep)
            cat(sprintf("\n--- %s ---\n", tag))

            # STFT
            stft_r <- compute_stft(s, FS)
            plot_spectrogram(stft_r, FS, tag,
                file.path(OUT_DIR, paste0("specgram_", tag, ".png")))

            # Wavelet denoising
            s_den <- wavelet_denoise(s, "soft", 4)
            plot_signal(t, s, s_den, tag,
                file.path(OUT_DIR, paste0("denoised_", tag, ".png")))

            # Coeficientes wavelet
            plot_wavelet_coeffs(s, tag,
                file.path(OUT_DIR, paste0("dwt_", tag, ".png")), 4)

            # Salva CSV denoised
            df_den <- data.frame(
                time_ms = t * 1000,
                signal_orig_uV = s,
                signal_denoised_uV = s_den,
                label = name
            )
            den_path <- file.path(OUT_DIR, paste0("denoised_", tag, ".csv"))
            write.csv(df_den, den_path, row.names = FALSE)
            cat(sprintf("  [save] Denoised -> %s\n", den_path))

            noise_est <- s - s_den
            snr_before <- 20 * log10(sd(s) / sd(head(s, 100)))
            snr_after  <- 20 * log10(sd(s_den) / sd(noise_est))
            cat(sprintf("  [snr]  SNR: %.1f dB -> %.1f dB (ganho: %.1f dB)\n",
                snr_before, snr_after, snr_after - snr_before))
        }
    }

    # ── Processa time course ──
    cat("\n--- Time Course Multi-Classe ---\n")
    s <- data$tc_signal
    t <- data$tc_t
    labels <- data$tc_labels

    # STFT do time course
    stft_tc <- compute_stft(s, FS)
    plot_spectrogram(stft_tc, FS, "TimeCourse",
        file.path(OUT_DIR, "specgram_timecourse.png"))

    # Wavelet denoising
    s_den <- wavelet_denoise(s, "soft", 4)
    plot_signal(t, s, s_den, "TimeCourse Multi-Classe (N_REPS variantes)",
        file.path(OUT_DIR, "denoised_timecourse.png"),
        tc_bounds = cumsum(rep(N_SAMPLES, length(GEN_MAP) * N_REPS)))

    # Salva time course denoised
    df_tc_den <- data.frame(
        time_ms = t * 1000,
        signal_orig_uV = s,
        signal_denoised_uV = s_den,
        label = labels
    )
    den_tc_path <- file.path(OUT_DIR, "denoised_timecourse.csv")
    write.csv(df_tc_den, den_tc_path, row.names = FALSE)
    cat(sprintf("  [save] Time course denoised -> %s\n", den_tc_path))

    noise_est <- s - s_den
    snr_before <- 20 * log10(sd(s) / sd(head(s, 100)))
    snr_after  <- 20 * log10(sd(s_den) / sd(noise_est))
    cat(sprintf("  [snr]  SNR time course: %.1f dB -> %.1f dB (ganho: %.1f dB)\n",
        snr_before, snr_after, snr_after - snr_before))

    cat(rep("─", 60), "\n", sep = "")
    cat(sprintf("Pronto! CSVs e PNGs em %s/\n", OUT_DIR))
    cat("Proximo passo: RC-CNN em Rust le os CSVs denoised e classifica.\n")

    invisible(data)
}

# ─── CLI ───────────────────────────────────────────────────

main <- function() {
    args <- commandArgs(trailingOnly = TRUE)
    csv_only  <- "--csv-only" %in% args
    plot_only <- "--plot-only" %in% args

    process_all(csv_only, plot_only)
}

if (sys.nframe() == 0) {
    main()
}
