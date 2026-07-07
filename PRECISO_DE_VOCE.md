> 📝 Notas internas da equipe — ignore se veio parar aqui por acaso.
> (Mas se quiser ver como o projeto realmente é feito, fique à vontade.)


# Coisas que preciso de você (Tsukio)

## Setup & dados

1. **Chave da Agnes AI** — criar `/root/agnes_ai_free_key.md` com:
   ```
   key: sk-agnes-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
   ```
   Ou definir `AGNES_KEY_FILE` com caminho personalizado.

2. **CSV real de experimento** — colocar CSVs em `dados_real/` pra testar pipeline com dados reais. Formato: `time_ms,signal_uV,label` ou diretório com `sinal.csv` + `labels.csv`.

3. **Imagens de fungo reais** — fotos microscópicas de micélio (PNG) em `dados_real/`.

## Decisões de design

4. **Comentários anime** — manter ou remover? (Code Geass, Frieren, No Game No Life etc.)

5. **Sub-projetos Python** — `images/mycelium_cnn_project/` e `images/mycelium_ml_project/` têm protótipos com modelo `.pt`. Integrar na pipeline Rust ou manter separado?

## O que eu fiz enquanto você dormia (19/jun)

- **Pipeline**: todos os parâmetros da GUI agora conectados (leak_rate, dropout, wavelet_threshold, conv_channels, kernel, epochs, lr, n_estimators, max_depth)
- **Pipeline diagrama**: clicável — clica no estágio, muda o modo
- **Drag & drop**: solta CSV/PNG na janela
- **Atalhos**: Ctrl+O/Ctrl+S/Ctrl+L
- **Botão parar**: 🛑 Stop interrompe treino
- **Tema escuro**: persistido em `config.json`
- **Export CSV**: botão 💾 exporta classificação
- **URL remota**: carrega CSV de qualquer URL
- **CV temporal**: validação cruzada leave-last-fold-out
- **CLI**: novos argumentos (`--leak`, `--lr`, `--epochs`, `--conv1`, `--conv2`, `--kernel`, `--wthresh`, `--dropout`)
- **Dead code removido**: `ml/mod.rs`, `classify_segments`, `ReportHistory`, `ensemble_average`
- **Build**: `cargo check` 0 erros

## Testes pendentes (você)

6. **Rodar GUI** — `cargo run --release`, carregar dados, testar cada modo
Ficou bom, mas quebra um pouco a parte dos parametros sobe nas rotulagens quando tá em modo teste, colocar opção de selecionar os csv's por escrita, tipo: 0-320, porque ficar rotulando 300 arquivos é muito chato, tambem por uma parte que mostra a resposta da agnes sobre a medição

→ **Feito (20/jun)**:
   - Range input: campo "Range:" + "→" + rótulo + botão "🏷 Aplicar". Digita `0-320` + `EstresseHídrico` → rotula todos de uma vez
   - Agnes na GUI: botão "🧠 Agnes" no painel de resultados, chama `LlmClient::default()`, mostra resposta inline

7. **Rodar gerador R** — `Rscript R/generate_signals.R`
Perfeito, muito ganho em dB

8. **Protocolo 30/60/90 dias** — Fase 1 (vaso), Fase 2 (rizosfera), Fase 3 (soja/milho)
Isso é mais dificil, mas estou tentando submeter o artigo que escrevi a PIBITC, enquanto atualizo meu Lattes para ser compativel a bolsa de pesquisa mestre

9. **Paper** — `images/mycelium_cnn_project/mycelium_net_v6_ABA.txt` rascunho do artigo
Já tenho .docx impresso, mas obrigado
