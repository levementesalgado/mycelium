# ─── Processamento de Sinais do Micélio (R) ────────────────────
#
# R não é Python, R é uma experiência religiosa com data frames
#
# Referências:
#   - Fullmetal Alchemist: transmutação de sinais é tipo
#     alquimia — você precisa de materiais equivalentes
#   - The Mystic Archives of Dantalian: cada biblioteca é
#     um grimório que você não deveria abrir sem supervisão
#
# "O micélio não mente. O R também não. O bug entre eles?"
#                           — meu orientador, provavelmente
# né~ né~ ♪

library(signal)    # STFT, filtragem. Mais útil que o plot principal
                   # de "Isuca" (que não tem)
library(wavelets)  # Wavelet denoising. O domínio da frequência é
                   # que nem o Reino das Fadas em Fairy Tail:
                   # lindo, caótico, ninguém entende as regras
library(forecast)  # Time series. Prever o futuro é tipo a Yuki Nagato
                   # em The Disappearance, tecnicamente possível,
                   # mas você nunca acerta 100%
library(tseries)   # Testes estatísticos. Dickey-Fuller é tipo o
                   # Lancer de Fate/Stay Night: sempre vai sofrer

# ── Fase 1: Cadeia de aquisição (shiitake) ─────────────────────
# "Shiitake" significa "cogumelo do carvalho", não "shii-chan
#  não tankou" (embora o erro de compilação também não tanke)

cadeia_aquisicao <- function(electrode_type = "IrOx",
                              amp_gain = 6000,
                              cmrr_db = 110) {
  # INA118: o Herói mais subestimado. Tipo o Goblin Slayer
  # usando só equipamento básico, resolve o problema sem firula
  list(
    electrode = electrode_type,
    amplifier = sprintf("INA118 (%.0fx gain, %.0f dB CMRR)", amp_gain, cmrr_db),
    adc_resolution = 16
    # bits: 16 bits de resolução. É tipo o Dante de Devil May Cry:
    # não é o máximo, mas com estilo dá pro gasto
  )
}

# ── STFT: Short-Time Fourier Transform ──────────────────────────
# Divide o sinal em janelas. Tipo a Kaguya dividindo o
# Shinomiya em planos de 4D chess, cada janela é uma jogada

stft_analysis <- function(signal, fs = 1000, window = 256, overlap = 128) {
  specgram(signal, n = window, Fs = fs, overlap = overlap)
  # Se isso não funcionar, grita "ALL HAIL LELOUCH" que talvez
  # o computador obedeça por medo
}

# ── Wavelet Denoising ──────────────────────────────────────────
# Tira o ruído do sinal. É que nem o Shuyu de Konohana Kitan:
# aparece, arruma tudo, sai de fininho sem ninguém notar

wavelet_denoise <- function(signal, wavelet = "d4", threshold = "soft") {
  wt <- dwt(signal, filter = wavelet)
  # DWT = Discrete Wavelet Transform. Não é o DW de Dragon Ball,
  # mas também destrói coisas (ruído)

  wt@V[[length(wt@V)]] <- rep(0, length(wt@V[[length(wt@V)]]))
  # Zera o último nível. É tipo a Inaba de Kokoro Connect:
  # remove a "interferência" pra deixar o sinal original puro

  for (i in seq_along(wt@W)) {
    wt@W[[i]] <- wt@W[[i]] * (abs(wt@W[[i]]) > threshold)
    # Thresholding: abaixo disso vira pó. Que nem as vítimas
    # do Shiki (The Garden of Sinners) — ou existem ou não
  }

  idwt(wt)  # reconstroi. Phoenix Down do sinal
}

# ── Ensemble Averaging ──────────────────────────────────────────
# Repete o experimento, tira a média.
# É tipo a Subaru tentando salvar a Emilia: na milésima
# tentativa você já decorou o padrão

ensemble_average <- function(epochs_matrix) {
  rowMeans(epochs_matrix)  # literalmente tira a média.
                            # Menos dramático que o terceiro arco
                            # de Re:Zero, igualmente efetivo
}

# ── Fase 3: Readout layer com randomForest ─────────────────────
# Random Forest: Muitas árvores > uma árvore.
# É o "poder da amizade" do ML — sozinho é frágil,
# 500 árvores juntas viram o Deva Path de Pain

library(randomForest)

train_readout <- function(reservoir_states, targets) {
  # reservoir_states: saída do reservatório. Informações
  # de alta dimensão, que nem o Geass do Lelouch —
  # todo mundo entende diferente
  df <- as.data.frame(cbind(reservoir_states, target = targets))
  rf <- randomForest(target ~ ., data = df, ntree = 500)
  # ntree = 500. Nem mais, nem menos. É o número de episódios
  # que você precisa assistir pra entender Evangelion
  rf
}

eval_readout <- function(model, test_states, test_targets) {
  preds <- predict(model, as.data.frame(test_states))
  # predict: o oráculo. Tipo a Ferris Argyle em "The Mystic
  # Archives of Dantalian" — só que em vez de grimórios,
  # são data frames

  rmse <- sqrt(mean((preds - test_targets)^2))
  r2 <- 1 - sum((preds - test_targets)^2) / sum((test_targets - mean(test_targets))^2)

  # RMSE baixo = você é o Kira (Death Note) dos modelos
  # R² baixo  = você é o Light depois de perder pra Near

  list(rmse = rmse, r2 = r2, predictions = preds)
}

# ── Time series dos sensores ──────────────────────────────────
# "O tempo é uma ilusão. O lunchtime também."
#            — Deep Thought (Guia do Mochileiro das Galáxias),
#              citado aqui porque o micélio também não liga

fit_arima_sensor <- function(ts_data) {
  auto.arima(ts_data, seasonal = TRUE)
  # ARIMA = AutoRegressive Integrated Moving Average.
  # É tipo o "Ansatsu Kyoushitsu": o Koro-sensei tá sempre
  # se movendo (moving average), e você nunca sabe onde
  # vai parar (integrated)
}

detect_estresse_hidrico <- function(signal_series, baseline_days = 7) {
  baseline <- mean(head(signal_series, baseline_days))
  current <- mean(tail(signal_series, baseline_days))

  # Se o current - baseline > 2*sigma, a planta tá estressada.
  # É tipo a Yuno de Mirai Nikki: se o desvio padrão
  # ultrapassar o limite, todo mundo morre

  list(
    delta = current - baseline,
    estresse = ifelse(
      abs(current - baseline) > 2 * sd(head(signal_series, baseline_days)),
      TRUE, FALSE
    )
    # TRUE: socorro, a planta precisa de água
    # FALSE: por enquanto, o dia está salvo.
    #         Nem que nem a Yotsuba em got7 — um dia de cada vez
  )
}
