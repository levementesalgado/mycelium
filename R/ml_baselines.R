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
