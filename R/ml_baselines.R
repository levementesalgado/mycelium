# ─── ML Baselines pro Paper ───────────────────────────────────
#
# Antes de chamar a CNN, deixa o randomForest mostrar serviço.
# É a "navalha de Occam" do ML: se uma floresta resolver, pra
# que complicar com deep learning? (spoiler: o orientador vai
# pedir deep learning mesmo assim)
#
# Referências:
#   - Hellsing: esse script é o Alucard — não morre nunca, sempre
#     volta, e quando menos esperar já matou tudo
#   - Nichijou: o SVM é o Professor — parece inofensivo,
#     mas causa caos se mexer nos parâmetros errados
#
# NYAA~ <3

library(e1071)        # SVM. "Support Vector Machine".
                       # E não, não tem nada a ver com Vector
                       # do "Metal Gear Solid". Infelizmente
library(randomForest) # Random Forest. O que o Tanjirou faria
                       # se respirasse 500 árvores em vez de água

# ── Readout layer: SVM ────────────────────────────────────────
# SVM com kernel radial. É tipo o poder do Jashin-chan:
# caótico, imprevisível, mas quando funciona é hilário

train_svm_readout <- function(states, targets) {
  df <- as.data.frame(cbind(states, target = targets))
  svm(target ~ ., data = df, kernel = "radial", cost = 1)
  # cost = 1. Não é caro. É mais barato que qualquer setup
  # gamer do Kirito, e funciona igualmente bem com treino
}

# ── Classificação de padrões elétricos ────────────────────────
# O micélio dispara em padrões. A gente classifica.
# É o "Gomoku" da ciencia — você coloca os sensores,
# e o fungo responde (ou não, ele é um cogumelo, não um oráculo)

train_rf_classifier <- function(features, labels) {
  df <- as.data.frame(cbind(features, label = as.factor(labels)))
  randomForest(label ~ ., data = df, ntree = 1000, importance = TRUE)
  # ntree = 1000. Mil árvores. A "Floresta dos Conselhos"
  # de Mushishi — você entra, e sai com uma resposta
  # que não sabia que precisava
}

# ── Métricas do paper ─────────────────────────────────────────
# O paper não se escreve sozinho. Mas essas métricas,
# pelo menos, se calculam sozinhas (se o código rodar)

metrics_paper <- function(actual, predicted) {
  # actual: o que realmente aconteceu
  # predicted: o que o modelo achou que ia acontecer
  # diferença = tamanho da decepção

  mse <- mean((actual - predicted)^2)
  rmse <- sqrt(mse)
  mae <- mean(abs(actual - predicted))

  r2 <- 1 - sum((actual - predicted)^2) / sum((actual - mean(actual))^2)
  # R² = 1.0: parabéns, você é o Lelouch — manipulou tudo
  # R² = 0.0: parabéns, você é o Aqua — não manipulou nada
  # R² < 0.0: você é o Subaru na primeira tentativa

  cat(sprintf("RMSE: %.4f | MAE: %.4f | R²: %.4f\n", rmse, mae, r2))

  invisible(list(rmse = rmse, mae = mae, r2 = r2))
  # invisible: o resultado existe, mas você precisa
  # pedir educadamente — tipo a Shirogane pedindo pra
  # Kaguya admitir que gosta dele
}


# ── Tabela comparativa SVM x RF x Ridge ─────────────────────
# Entrada: data.frame com coluna label e colunas numericas de features.
# Saida: tabela com acuracia em holdout deterministico e tempo.
# Nenhum numero nasce aqui sem dado de entrada.
compare_baselines <- function(features, labels, train_fraction = 0.7, seed = 42) {
  stopifnot(nrow(features) == length(labels), nrow(features) >= 8)
  set.seed(seed)
  labels <- as.factor(labels)
  train_idx <- unlist(lapply(split(seq_along(labels), labels), function(idx) {
    idx[sample.int(length(idx), size = max(1, floor(length(idx) * train_fraction)))]
  }))
  test_idx <- setdiff(seq_along(labels), train_idx)
  if (length(test_idx) == 0) stop("holdout vazio, aumente amostras por classe")
  train <- data.frame(label = labels[train_idx], features[train_idx, , drop = FALSE], check.names = FALSE)
  test <- data.frame(label = labels[test_idx], features[test_idx, , drop = FALSE], check.names = FALSE)
  run_one <- function(name, fit_predict) {
    started <- proc.time()[["elapsed"]]
    predicted <- fit_predict(train, test)
    elapsed <- proc.time()[["elapsed"]] - started
    data.frame(modelo = name,
               acuracia_holdout = mean(predicted == test$label),
               balanced_accuracy = mean(tapply(predicted == test$label, test$label, mean)),
               tempo_s = elapsed,
               n_treino = nrow(train), n_teste = nrow(test),
               stringsAsFactors = FALSE)
  }
  results <- rbind(
    run_one("SVM_RBF", function(train, test) {
      model <- e1071::svm(label ~ ., data = train, kernel = "radial", cost = 1, gamma = 0.1)
      predict(model, test)
    }),
    run_one("RandomForest", function(train, test) {
      model <- randomForest::randomForest(label ~ ., data = train, ntree = 500)
      predict(model, test)
    }),
    run_one("Ridge_one_hot", function(train, test) {
      x_train <- as.matrix(train[, -1, drop = FALSE])
      x_test <- as.matrix(test[, -1, drop = FALSE])
      center <- colMeans(x_train)
      scale_v <- apply(x_train, 2, sd); scale_v[scale_v == 0] <- 1
      x_train <- scale(x_train, center = center, scale = scale_v)
      x_test <- scale(x_test, center = center, scale = scale_v)
      classes <- levels(train$label)
      y <- sapply(classes, function(cl) as.numeric(train$label == cl))
      lambda <- 1e-3
      weights <- solve(crossprod(cbind(1, x_train)) + diag(c(0, rep(lambda, ncol(x_train)))),
                       crossprod(cbind(1, x_train), y))
      scores <- cbind(1, x_test) %*% weights
      factor(classes[max.col(scores)], levels = classes)
    })
  )
  results[order(-results$acuracia_holdout, results$tempo_s), ]
}

write_baseline_table <- function(results, csv_path = "docs/baselines_r.csv",
                                 md_path = "docs/baselines_r.md") {
  dir.create(dirname(csv_path), showWarnings = FALSE, recursive = TRUE)
  write.csv(results, csv_path, row.names = FALSE)
  lines <- c("# Baselines R", "",
             "Tabela gerada de dado fornecido ao script. Sem dado real, nao e resultado biologico.", "",
             "| Modelo | Acuracia holdout | Tempo s | Treino | Teste |",
             "|---|---:|---:|---:|---:|")
  for (i in seq_len(nrow(results))) {
    lines <- c(lines, sprintf("| %s | %.4f | %.4f | %d | %d |",
      results$modelo[i], results$acuracia_holdout[i], results$tempo_s[i],
      results$n_treino[i], results$n_teste[i]))
  }
  writeLines(lines, md_path)
  invisible(results)
}

# Uso direto:
# Rscript R/ml_baselines.R features.csv
# CSV precisa de coluna label e features numericas.
if (!interactive() && length(commandArgs(trailingOnly = TRUE)) >= 1) {
  input <- commandArgs(trailingOnly = TRUE)[1]
  data <- read.csv(input, check.names = FALSE)
  if (!"label" %in% names(data)) stop("CSV precisa de coluna label")
  feature_names <- setdiff(names(data), "label")
  features <- data[, feature_names, drop = FALSE]
  if (!all(vapply(features, is.numeric, logical(1)))) stop("features precisam ser numericas")
  results <- compare_baselines(features, data$label)
  print(results)
  write_baseline_table(results)
}
