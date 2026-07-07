#!/usr/bin/env Rscript
#
# ─── Processador de Dados Experimentais Reais ───────────
#
# Uso:
#   Rscript process_experiment.R <caminho_do_csv> [dir_saida] [label]
#
# Exemplos:
#   Rscript process_experiment.R ../dados_real/experimento_01.csv
#   Rscript process_experiment.R ../dados_real/coleta_02.csv ./saida "fungo_A"
#   Rscript process_experiment.R ../dados_test/sinal_Vegetativo.csv ../dados_real/ "teste"
#
# Lê QUALQUER CSV com colunas: time_ms, signal_uV (ou signal_denoised_uV)
# Aplica STFT + wavelet denoising
# Gera: espectrograma, sinal denoised, coeficientes wavelet,
#       CSV limpo + relatório de métricas
#
# "Dado real é melhor que simulação. Mas simulação é melhor
#  que nada." — algum estatístico desesperado
#
# pitch~ (som de CSV real sendo processado)

suppressPackageStartupMessages({
    library(signal)
    library(wavelets)
    library(ggplot2)
})

# ─── Configuração ────────────────────────────────────────

DEFAULT_FS <- 1000   # Hz (usado se não detectado do CSV)
COL_ORIG  <- "#4a8c5e"
COL_DEN   <- "#d4733d"
BG_COLOR  <- "#121212"
TXT_COLOR <- "#c8c8c8"
COL_GRID  <- "#2a2a2a"

# ─── Utilitários ─────────────────────────────────────────

wavelet_denoise <- function(signal, threshold_type = "soft", level = 4) {
    wt <- dwt(signal, filter = "d4", n.levels = level)
    sigma <- mad(wt@W[[level]])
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
    denoised[1:length(signal)]
}

compute_stft <- function(signal, fs, window_size = 256) {
    specgram(signal, n = window_size, Fs = fs,
             window = hanning(window_size),
             overlap = floor(window_size * 0.75))
}

# ─── Plots ───────────────────────────────────────────────

plot_denoised <- function(t, orig, denoised, label, out_path, fs) {
    df <- data.frame(time = t, original = orig, denoised = denoised)
    p <- ggplot(df, aes(x = time)) +
        geom_line(aes(y = original, color = "Original"), linewidth = 0.3, alpha = 0.5) +
        geom_line(aes(y = denoised, color = "Denoised"), linewidth = 0.6, alpha = 0.9) +
        scale_color_manual(values = c("Original" = COL_ORIG, "Denoised" = COL_DEN)) +
        labs(title = paste("Sinal:", label),
             subtitle = sprintf("STFT + Wavelet DWT (fs=%d Hz, N=%d)", fs, length(orig)),
             x = "Tempo (s)", y = "Amplitude (uV)", color = NULL) +
        theme_minimal(base_size = 10) +
        theme(plot.background = element_rect(fill = BG_COLOR, color = NA),
              panel.background = element_rect(fill = BG_COLOR, color = NA),
              panel.grid.major = element_line(color = COL_GRID, linewidth = 0.3),
              panel.grid.minor = element_line(color = COL_GRID, linewidth = 0.15),
              plot.title = element_text(color = TXT_COLOR, face = "bold"),
              plot.subtitle = element_text(color = "#888888", size = 9),
              axis.title = element_text(color = TXT_COLOR),
              axis.text = element_text(color = "#888888", size = 8),
              legend.text = element_text(color = TXT_COLOR),
              legend.position = "bottom",
              legend.background = element_rect(fill = BG_COLOR))
    ggsave(out_path, p, width = 14, height = 5, dpi = 150)
    cat(sprintf("  [plot] %s\n", out_path))
}

plot_spectrogram <- function(stft_result, fs, label, out_path) {
    S <- abs(stft_result$S)
    t <- stft_result$t
    f <- stft_result$f
    f_max <- which.min(abs(f - 100))
    if (length(f_max) > 0 && f_max > 1) {
        S <- S[1:f_max, , drop = FALSE]
        f <- f[1:f_max]
    }
    df_spec <- expand.grid(t = t, f = f)
    df_spec$amp <- log10(as.vector(S) + 1)
    p <- ggplot(df_spec, aes(x = t, y = f, fill = amp)) +
        geom_raster(interpolate = TRUE) +
        scale_fill_viridis_c(option = "magma", name = "log10|S|") +
        labs(title = paste("Espectrograma STFT:", label),
             x = "Tempo (s)", y = "Frequencia (Hz)") +
        theme_minimal(base_size = 10) +
        theme(plot.background = element_rect(fill = BG_COLOR, color = NA),
              panel.background = element_rect(fill = BG_COLOR, color = NA),
              panel.grid = element_blank(),
              plot.title = element_text(color = TXT_COLOR, face = "bold"),
              axis.title = element_text(color = TXT_COLOR),
              axis.text = element_text(color = "#888888", size = 8),
              legend.text = element_text(color = TXT_COLOR),
              legend.background = element_rect(fill = BG_COLOR))
    ggsave(out_path, p, width = 14, height = 4, dpi = 150)
    cat(sprintf("  [spec] %s\n", out_path))
}

plot_wavelet_coeffs <- function(signal, label, out_path, level = 4) {
    wt <- dwt(signal, filter = "d4", n.levels = level)
    png(out_path, width = 1400, height = 800, res = 120)
    par(bg = BG_COLOR, fg = TXT_COLOR, col.lab = TXT_COLOR,
        col.main = TXT_COLOR, col.axis = "#888888",
        mfrow = c(level + 1, 1), mar = c(3, 3, 1.5, 1), oma = c(2, 2, 2, 0))
    plot(wt)
    title(main = paste("Wavelet DWT Coefficients:", label), col.main = TXT_COLOR)
    dev.off()
    cat(sprintf("  [dwt] %s\n", out_path))
}

# ─── Processamento Principal ─────────────────────────────

process_csv <- function(csv_path, out_dir, label = NULL) {
    if (!file.exists(csv_path)) {
        stop("Arquivo nao encontrado: ", csv_path)
    }

    dir.create(out_dir, showWarnings = FALSE, recursive = TRUE)
    base_name <- tools::file_path_sans_ext(basename(csv_path))
    if (is.null(label)) label <- base_name

    cat(sprintf("📄 Processando: %s\n", csv_path))
    cat(sprintf("🏷  Rotulo: %s\n", label))
    cat(sprintf("📁 Saida: %s/\n", out_dir))

    # Lê CSV
    df <- read.csv(csv_path)
    cat(sprintf("   Linhas: %d | Colunas: %s\n", nrow(df), paste(colnames(df), collapse = ", ")))

    # Detecta coluna de sinal
    sig_col <- if ("signal_denoised_uV" %in% colnames(df)) "signal_denoised_uV"
          else if ("signal_uV" %in% colnames(df)) "signal_uV"
          else if ("signal" %in% colnames(df)) "signal"
          else colnames(df)[2]  # fallback: segunda coluna

    # Detecta coluna de tempo
    time_col <- if ("time_ms" %in% colnames(df)) "time_ms"
          else if ("time" %in% colnames(df)) "time"
          else colnames(df)[1]  # fallback: primeira coluna

    cat(sprintf("   Sinal: %s | Tempo: %s\n", sig_col, time_col))

    s <- df[[sig_col]]
    t <- df[[time_col]] / 1000  # converte ms → s

    # Detecta taxa de amostragem do CSV
    if (length(t) > 1) {
        fs <- 1 / mean(diff(t), na.rm = TRUE)
    } else {
        fs <- DEFAULT_FS
    }
    cat(sprintf("   Taxa: %.0f Hz | Duracao: %.1f s\n", fs, length(s) / fs))

    # ── Processamento ──
    cat("\n[proc] STFT...\n")
    stft_r <- compute_stft(s, fs)
    plot_spectrogram(stft_r, fs, label,
        file.path(out_dir, paste0("specgram_", base_name, ".png")))

    cat("[proc] Wavelet denoising...\n")
    s_den <- wavelet_denoise(s, "soft", 4)
    plot_denoised(t, s, s_den, label,
        file.path(out_dir, paste0("denoised_", base_name, ".png")), fs)

    cat("[proc] Coeficientes wavelet...\n")
    plot_wavelet_coeffs(s, label,
        file.path(out_dir, paste0("dwt_", base_name, ".png")), 4)

    # ── Salva CSV limpo ──
    df_out <- data.frame(
        time_ms = df[[time_col]],
        signal_orig_uV = s,
        signal_denoised_uV = s_den
    )
    out_csv <- file.path(out_dir, paste0("denoised_", base_name, ".csv"))
    write.csv(df_out, out_csv, row.names = FALSE)
    cat(sprintf("  [save] %s\n", out_csv))

    # ── Métricas ──
    noise <- s - s_den
    snr_before <- 20 * log10(sd(s) / sd(head(s, 100)) + 1e-10)
    snr_after  <- 20 * log10(sd(s_den) / sd(noise) + 1e-10)
    cat(sprintf("\n📊 Metricas:\n"))
    cat(sprintf("   SNR original:  %.1f dB\n", snr_before))
    cat(sprintf("   SNR denoised:  %.1f dB\n", snr_after))
    cat(sprintf("   Ganho:         %.1f dB\n", snr_after - snr_before))
    cat(sprintf("   Amplitude media: %.1f uV\n", mean(abs(s))))
    cat(sprintf("   Amplitude pico:  %.1f uV\n", max(abs(s))))

    # ── Relatório TXT ──
    report <- sprintf(
        "Mycelium-Net — Processamento de Dados Experimentais\n%s\n\n\
         Arquivo: %s\nRotulo: %s\n\
         Taxa: %.0f Hz | Duração: %.1f s | Amostras: %d\n\n\
         --- Métricas ---\n\
         SNR original: %.1f dB\n\
         SNR denoised: %.1f dB\n\
         Ganho:        %.1f dB\n\
         Amplitude média: %.1f uV\n\
         Amplitude pico:  %.1f uV\n\n\
         --- Arquivos Gerados ---\n\
         %s\n  %s\n  %s\n  %s\n",
        paste(rep("=", 50), collapse = ""),
        csv_path, label, fs, length(s)/fs, length(s),
        snr_before, snr_after, snr_after - snr_before,
        mean(abs(s)), max(abs(s)),
        file.path(out_dir, paste0("specgram_", base_name, ".png")),
        file.path(out_dir, paste0("denoised_", base_name, ".png")),
        file.path(out_dir, paste0("dwt_", base_name, ".png")),
        out_csv
    )
    report_path <- file.path(out_dir, paste0("relatorio_", base_name, ".txt"))
    writeLines(report, report_path)
    cat(sprintf("  [report] %s\n", report_path))

    cat(sprintf("\n✅ Processamento concluido: %s/\n", out_dir))
    invisible(list(
        signal = s, denoised = s_den, fs = fs,
        snr_before = snr_before, snr_after = snr_after,
        files = c(specgram = file.path(out_dir, paste0("specgram_", base_name, ".png")),
                  denoised = file.path(out_dir, paste0("denoised_", base_name, ".png")),
                  dwt = file.path(out_dir, paste0("dwt_", base_name, ".png")),
                  csv = out_csv, report = report_path)
    ))
}

# ─── Modo Lote: processa todos os CSVs de um diretório ──

process_dir <- function(dir_path, out_dir) {
    if (!dir.exists(dir_path)) {
        stop("Diretorio nao encontrado: ", dir_path)
    }
    csvs <- list.files(dir_path, pattern = "\\.csv$", full.names = TRUE)
    if (length(csvs) == 0) {
        cat("Nenhum CSV encontrado em", dir_path, "\n")
        return(invisible(NULL))
    }
    cat(sprintf("📁 Processando lote: %d CSVs em %s\n", length(csvs), dir_path))
    results <- list()
    for (csv in csvs) {
        tryCatch({
            results[[basename(csv)]] <- process_csv(csv, out_dir)
        }, error = function(e) {
            cat(sprintf("  ❌ Erro em %s: %s\n", csv, e$message))
        })
    }
    cat(sprintf("\n✅ Lote concluido: %d/%d processados\n",
        length(results), length(csvs)))
    invisible(results)
}

# ─── CLI ─────────────────────────────────────────────────

main <- function() {
    args <- commandArgs(trailingOnly = TRUE)

    if (length(args) == 0) {
        cat("Uso:\n")
        cat("  Rscript process_experiment.R <csv_path> [out_dir] [label]\n")
        cat("  Rscript process_experiment.R --dir <dir_path> [out_dir]\n")
        cat("\nExemplos:\n")
        cat("  Rscript process_experiment.R ../dados_real/coleta.csv\n")
        cat("  Rscript process_experiment.R ../dados_real/coleta.csv ../dados_real/ \"fungo_x\"\n")
        cat("  Rscript process_experiment.R --dir ../dados_real/\n")
        quit(status = 0)
    }

    if (args[1] == "--dir") {
        dir_path <- args[2]
        out_dir  <- if (length(args) >= 3) args[3] else dir_path
        process_dir(dir_path, out_dir)
    } else {
        csv_path <- args[1]
        out_dir  <- if (length(args) >= 2) args[2] else dirname(csv_path)
        label    <- if (length(args) >= 3) args[3] else NULL
        process_csv(csv_path, out_dir, label)
    }
}

if (sys.nframe() == 0) {
    main()
}
