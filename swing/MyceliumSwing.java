import java.awt.*;
import java.awt.event.*;
import java.awt.image.BufferedImage;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.List;
import javax.imageio.ImageIO;
import javax.swing.*;
import javax.swing.border.*;
import javax.swing.table.*;

/**
 * Mycelium-Net Swing Metal.
 * Ferramenta cientifica: sinal, espectrograma, features, imagem,
 * modos classico, reservoir, CNN, Random Forest e SVM RBF.
 * O nucleo numerico continua em Rust e e chamado por subprocesso.
 */
public class MyceliumSwing {
    static final Color BG = new Color(238, 240, 242);
    static final Color PANEL = new Color(250, 250, 248);
    static final Color INK = new Color(24, 34, 38);
    static final Color ACCENT = new Color(0, 105, 92);
    static final Color ACCENT2 = new Color(183, 28, 84);
    static final Color GOLD = new Color(255, 193, 7);

    final JPanel root = new JPanel(new BorderLayout(8, 8));
    final JTextField csvField = new JTextField("dados_test/sinais_timecourse.csv", 34);
    final JTextField imageField = new JTextField("", 24);
    final JComboBox<String> modeBox = new JComboBox<>(new String[]{"classical", "reservoir", "cnn", "rf", "svm"});
    final JSlider costSlider = slider(0, 400, 200);
    final JSlider gammaSlider = slider(0, 400, 100);
    final JSlider leakSlider = slider(1, 100, 30);
    final JSlider waveletSlider = slider(0, 200, 50);
    final JSpinner reservoirSpinner = new JSpinner(new SpinnerNumberModel(100, 16, 4096, 4));
    final JSpinner treesSpinner = new JSpinner(new SpinnerNumberModel(50, 1, 1000, 10));
    final JSpinner epochsSpinner = new JSpinner(new SpinnerNumberModel(50, 1, 10000, 10));
    final JLabel paramLabel = new JLabel();
    final JLabel status = new JLabel("Pronto. Carregue CSV ou use dado sintetico de demonstracao.");
    final JTextArea log = new JTextArea(8, 60);
    final DefaultTableModel resultModel = new DefaultTableModel(
        new Object[]{"Inicio s", "Fim s", "Predicao", "Real", "Confianca", "Correto"}, 0);
    final DefaultTableModel featureModel = new DefaultTableModel(new Object[]{"Metrica", "Valor"}, 0);
    final SignalPanel signalPanel = new SignalPanel();
    final SpectrogramPanel spectrogramPanel = new SpectrogramPanel();
    final ImagePanel imagePanel = new ImagePanel();
    final OscilloscopePanel oscilloscope = new OscilloscopePanel();
    JTabbedPane tabs;
    List<Double> signal = new ArrayList<>();
    List<String> labels = new ArrayList<>();
    javax.swing.Timer scopeTimer;

    static JSlider slider(int min, int max, int value) {
        JSlider s = new JSlider(min, max, value);
        s.setPaintTicks(true);
        s.setMajorTickSpacing(Math.max(1, (max - min) / 4));
        return s;
    }
    double cost() { return Math.pow(10.0, -2.0 + costSlider.getValue() / 100.0); }
    double gamma() { return Math.pow(10.0, -3.0 + gammaSlider.getValue() / 100.0); }
    void refreshParams() {
        paramLabel.setText(String.format(Locale.US,
            "<html>SVM C=%.4g gamma=%.4g<br>leak=%.2f wavelet=%.2f N=%s arvores=%s epocas=%s</html>",
            cost(), gamma(), leakSlider.getValue() / 100.0, waveletSlider.getValue() / 100.0,
            reservoirSpinner.getValue(), treesSpinner.getValue(), epochsSpinner.getValue()));
    }

    MyceliumSwing() {
        root.setBackground(BG);
        root.setBorder(new EmptyBorder(10, 10, 10, 10));
        root.add(buildHeader(), BorderLayout.NORTH);
        root.add(buildCenter(), BorderLayout.CENTER);
        root.add(buildFooter(), BorderLayout.SOUTH);
        for (JSlider s : List.of(costSlider, gammaSlider, leakSlider, waveletSlider)) {
            s.addChangeListener(e -> refreshParams());
        }
        alignLeft(root);
        refreshParams();
        loadSyntheticDemo();
    }

    JPanel buildHeader() {
        JPanel p = new JPanel(new BorderLayout(8, 4));
        p.setBackground(BG);
        JLabel title = new JLabel("Mycelium-Net  |  laboratorio de sinais miceliais");
        title.setFont(new Font(Font.SANS_SERIF, Font.BOLD, 22));
        title.setForeground(INK);
        JLabel sub = new JLabel("Swing Metal  •  nucleo Rust  •  STFT, wavelet db4, ESN, CNN, RF e SVM RBF  •  dado sintetico sempre rotulado");
        sub.setForeground(new Color(70, 82, 88));
        JPanel titles = new JPanel(new GridLayout(2, 1));
        titles.setBackground(BG); titles.add(title); titles.add(sub);
        p.add(titles, BorderLayout.WEST);
        JPanel kpis = new JPanel(new GridLayout(1, 4, 6, 0));
        kpis.setBackground(BG);
        kpis.add(kpi("Modos", "5"));
        kpis.add(kpi("Features", "8 + imagem"));
        kpis.add(kpi("Classes R", "8 sinteticas"));
        kpis.add(kpi("Interface", "Swing Metal"));
        p.add(kpis, BorderLayout.EAST);
        return p;
    }
    JPanel kpi(String name, String value) {
        JPanel p = new JPanel(new GridLayout(2, 1));
        p.setBackground(PANEL);
        p.setBorder(new CompoundBorder(new LineBorder(ACCENT, 1), new EmptyBorder(5, 9, 5, 9)));
        JLabel a = new JLabel(name); a.setForeground(new Color(90, 100, 105));
        JLabel b = new JLabel(value); b.setFont(new Font(Font.SANS_SERIF, Font.BOLD, 15)); b.setForeground(ACCENT);
        p.add(a); p.add(b);
        return p;
    }

    JComponent buildCenter() {
        tabs = new JTabbedPane();
        tabs.addTab("Sinal e espectrograma", buildSignalTab());
        tabs.addTab("Treino e resultados", buildTrainTab());
        tabs.addTab("Imagem do fungo", buildImageTab());
        tabs.addTab("Aquisicao e IoT", buildAcquisitionTab());
        tabs.addTab("Serie longa e microns", buildLongTab());
        tabs.addTab("Shiitake laboratorio", buildShiitakeTab());
        tabs.addTab("Protocolo monitor", buildProtocoloTab());
        tabs.addTab("Benchmark e memoria", buildBenchTab());
        JPanel left = buildControls();
        JSplitPane split = new JSplitPane(JSplitPane.HORIZONTAL_SPLIT, left, tabs);
        split.setDividerLocation(330);
        split.setResizeWeight(0.0);
        return split;
    }

    JPanel buildControls() {
        JPanel p = new JPanel();
        p.setLayout(new BoxLayout(p, BoxLayout.Y_AXIS));
        p.setBackground(PANEL);
        p.setBorder(new CompoundBorder(new TitledBorder("Experimento"), new EmptyBorder(8, 8, 8, 8)));
        p.add(label("CSV de sinal"));
        csvField.setMaximumSize(new Dimension(320, 28));
        p.add(csvField);
        JPanel row = new JPanel(new FlowLayout(FlowLayout.LEFT, 4, 4)); row.setBackground(PANEL);
        JButton open = new JButton("Abrir CSV");
        open.addActionListener(e -> chooseCsv());
        JButton load = new JButton("Carregar");
        load.addActionListener(e -> loadCsv(Path.of(csvField.getText().trim())));
        JButton demo = new JButton("Sintetico demo");
        demo.addActionListener(e -> loadSyntheticDemo());
        row.add(open); row.add(load); row.add(demo);
        p.add(row);
        p.add(label("Modo de classificacao"));
        modeBox.setSelectedItem("svm");
        modeBox.setMaximumSize(new Dimension(320, 28));
        p.add(modeBox);
        p.add(label("SVM cost C, escala log"));
        costSlider.setMaximumSize(new Dimension(320, 34));
        p.add(costSlider);
        p.add(label("SVM gamma RBF, escala log"));
        gammaSlider.setMaximumSize(new Dimension(320, 34));
        p.add(gammaSlider);
        p.add(label("Reservoir leak"));
        leakSlider.setMaximumSize(new Dimension(320, 34));
        p.add(leakSlider);
        p.add(label("Wavelet threshold"));
        waveletSlider.setMaximumSize(new Dimension(320, 34));
        p.add(waveletSlider);
        JPanel grid = new JPanel(new GridLayout(3, 2, 6, 6)); grid.setBackground(PANEL); grid.setMaximumSize(new Dimension(320, 96));
        grid.add(new JLabel("Neuronios ESN")); grid.add(reservoirSpinner);
        grid.add(new JLabel("Arvores RF")); grid.add(treesSpinner);
        grid.add(new JLabel("Epocas CNN")); grid.add(epochsSpinner);
        p.add(grid);
        paramLabel.setFont(new Font(Font.MONOSPACED, Font.PLAIN, 11));
        paramLabel.setPreferredSize(new Dimension(320, 52));
        paramLabel.setMaximumSize(new Dimension(320, 52));
        p.add(paramLabel);
        JButton train = new JButton("Treinar e classificar");
        train.setBackground(GOLD);
        train.setFont(new Font(Font.SANS_SERIF, Font.BOLD, 14));
        train.addActionListener(e -> runRustClassify());
        p.add(Box.createVerticalStrut(10));
        train.setMaximumSize(new Dimension(320, 36));
        p.add(train);
        JButton export = new JButton("Treinar e exportar CSV");
        export.addActionListener(e -> runRustClassifyExport());
        export.setMaximumSize(new Dimension(320, 32));
        p.add(export);
        p.add(Box.createVerticalGlue());
        JLabel note = new JLabel("<html>Cost e gamma vao para o SVM Rust.<br>Sem dado real, nenhum resultado vira biologia.</html>");
        note.setForeground(new Color(90, 70, 20));
        note.setPreferredSize(new Dimension(320, 44));
        note.setMaximumSize(new Dimension(320, 44));
        p.add(note);
        return p;
    }
    JLabel label(String text) {
        JLabel l = new JLabel(text);
        l.setFont(new Font(Font.SANS_SERIF, Font.BOLD, 12));
        l.setForeground(INK);
        l.setBorder(new EmptyBorder(8, 0, 3, 0));
        return l;
    }

    JPanel buildSignalTab() {
        JPanel p = new JPanel(new BorderLayout(8, 8));
        p.setBackground(BG);
        JPanel plots = new JPanel(new GridLayout(2, 1, 8, 8));
        plots.setBackground(BG);
        plots.add(titled(signalPanel, "Sinal eletrico, microvolts por amostra"));
        plots.add(titled(spectrogramPanel, "Espectrograma STFT, magnitude log"));
        p.add(plots, BorderLayout.CENTER);
        JTable features = new JTable(featureModel);
        features.setFillsViewportHeight(true);
        JScrollPane scroll = new JScrollPane(features);
        scroll.setPreferredSize(new Dimension(280, 220));
        p.add(titled(scroll, "Features do trecho carregado"), BorderLayout.EAST);
        return p;
    }
    JPanel buildTrainTab() {
        JPanel p = new JPanel(new BorderLayout(8, 8));
        p.setBackground(BG);
        JTable table = new JTable(resultModel);
        table.setAutoCreateRowSorter(true);
        table.setFillsViewportHeight(true);
        p.add(titled(new JScrollPane(table), "Segmentos classificados pelo nucleo Rust"), BorderLayout.CENTER);
        JPanel modes = new JPanel(new GridLayout(1, 5, 6, 0));
        modes.setBackground(BG);
        modes.add(modeCard("Classico", "STFT + Ridge", "baseline rapido"));
        modes.add(modeCard("Reservoir", "ESN + Ridge", "memoria temporal"));
        modes.add(modeCard("CNN", "ESN + Conv2d", "padrao espacial"));
        modes.add(modeCard("RF", "Random Forest", "nao linear tabular"));
        modes.add(modeCard("SVM", "RBF SMO", "margem e kernel"));
        p.add(modes, BorderLayout.NORTH);
        return p;
    }
    JPanel modeCard(String a, String b, String c) {
        JPanel p = new JPanel(new GridLayout(3, 1));
        p.setBackground(PANEL);
        p.setBorder(new CompoundBorder(new LineBorder(ACCENT), new EmptyBorder(6, 8, 6, 8)));
        JLabel x = new JLabel(a); x.setFont(new Font(Font.SANS_SERIF, Font.BOLD, 14)); x.setForeground(ACCENT);
        p.add(x); p.add(new JLabel(b)); p.add(new JLabel(c));
        return p;
    }
    JPanel buildImageTab() {
        JPanel p = new JPanel(new BorderLayout(8, 8));
        p.setBackground(BG);
        JPanel top = new JPanel(new FlowLayout(FlowLayout.LEFT));
        top.setBackground(BG);
        top.add(new JLabel("PNG"));
        top.add(imageField);
        JButton open = new JButton("Abrir PNG");
        open.addActionListener(e -> chooseImage());
        JButton analyze = new JButton("Calcular ImageFeatures");
        analyze.addActionListener(e -> analyzeImage());
        top.add(open); top.add(analyze);
        p.add(top, BorderLayout.NORTH);
        p.add(titled(imagePanel, "Imagem e mascara visual"), BorderLayout.CENTER);
        JTextArea text = new JTextArea(
            "Densidade por Otsu, largura media de corridas, ramificacao aproximada e variancia de cor.\n" +
            "Metrica geometrica auditavel. Nao e segmentacao biologica validada sem calibracao com foto real.");
        text.setEditable(false); text.setLineWrap(true); text.setWrapStyleWord(true);
        p.add(text, BorderLayout.SOUTH);
        return p;
    }
    JPanel buildAcquisitionTab() {
        JPanel p = new JPanel(new BorderLayout(8, 8));
        p.setBackground(BG);
        p.add(titled(oscilloscope, "Osciloscopio simulado deterministico, nao e ADC real"), BorderLayout.CENTER);
        JPanel controls = new JPanel(new FlowLayout(FlowLayout.LEFT));
        controls.setBackground(BG);
        JButton start = new JButton("Ligar osciloscopio mock");
        start.addActionListener(e -> toggleScope(start));
        JButton acquire = new JButton("Adquirir mock e exportar");
        acquire.addActionListener(e -> runCommand(List.of(rustBinary(), "acquire", "--mock", "--samples", "12000",
            "--export", "dados/sintetico_mock.csv", "--label", "Sintetico", "--log", "dados/experimento_mock.h5")));
        JButton serial = new JButton("Porta serial");
        serial.addActionListener(e -> JOptionPane.showMessageDialog(root,
            "Compile com cargo build --release --features serial e use:\n" +
            "mycelium-net acquire --port /dev/ttyUSB0 --baud 115200 --samples 4000 --export dados/serial.csv\n" +
            "ADC real depende do hardware ligado."));
        JTextField topic = new JTextField("micelio/sinal", 16);
        JTextField payload = new JTextField("42", 8);
        JButton mqtt = new JButton("Publicar MQTT");
        mqtt.addActionListener(e -> runCommand(List.of(rustBinary(), "mqtt-publish", "--host", "localhost",
            "--port", "1883", "--topic", topic.getText(), "--payload", payload.getText())));
        controls.add(start); controls.add(acquire); controls.add(serial);
        controls.add(new JLabel("Topico")); controls.add(topic);
        controls.add(new JLabel("Payload")); controls.add(payload); controls.add(mqtt);
        p.add(controls, BorderLayout.SOUTH);
        return p;
    }
    JPanel buildLongTab() {
        JPanel p = new JPanel(new BorderLayout(8, 8));
        p.setBackground(BG);
        JTextArea text = new JTextArea(
            "Serie longa multicanal, minutos a horas e dias.\n\n" +
            "Change point: segmentacao binaria com penalidade BIC robusta.\n" +
            "Evento: residuo contra mediana movel, limiar MAD, duracao e area em uV s.\n" +
            "Lead-lag: correlacao cruzada das diferencas entre canais. Atraso nao prova comunicacao.\n" +
            "Metrologia: LSB do ADC referido a entrada, ruido de quantizacao e ganho para alvo em uV.\n\n" +
            "Micron nao vira voltagem sem calibracao geometrica. Crescimento de ponta, distancia ao eletrodo, impedancia, umidade e salinidade entram como metadados e controles.\n" +
            "Comando: mycelium-net analyze-long --csv serie.csv --max-lag-s 3600 --adc-bits 16 --gain 1000");
        text.setEditable(false); text.setLineWrap(true); text.setWrapStyleWord(true);
        text.setFont(new Font(Font.MONOSPACED, Font.PLAIN, 13));
        p.add(titled(new JScrollPane(text), "Mudanca, evento, atraso e metrologia"), BorderLayout.CENTER);
        JPanel cards = new JPanel(new GridLayout(1, 4, 6, 0)); cards.setBackground(BG);
        cards.add(modeCard("Escala", "minutos a dias", "nao so 4 s"));
        cards.add(modeCard("Canais", "diferencial", "geometria registrada"));
        cards.add(modeCard("Validacao", "bloco e semana fora", "sem vazamento"));
        cards.add(modeCard("Causalidade", "cautelosa", "controle abiotico"));
        p.add(cards, BorderLayout.NORTH);
        return p;
    }
    JPanel buildShiitakeTab() {
        JPanel p = new JPanel(new BorderLayout(8, 8));
        p.setBackground(BG);
        JPanel cards = new JPanel(new GridLayout(1, 4, 6, 0));
        cards.setBackground(BG);
        cards.add(modeCard("Unidade", "colonia", "janela nao e replica"));
        cards.add(modeCard("ML leve", "Ridge ESN GP", "HMM CUSUM conformal"));
        cards.add(modeCard("DL", "TCN e GRU depois", "60 a 150 colonias"));
        cards.add(modeCard("Controle", "sem fungo e morto", "ambiente permutado"));
        p.add(cards, BorderLayout.NORTH);
        JTextArea text = new JTextArea(
            "Shiitake em laboratorio controlado, Lentinula edodes.\n" +
            "Fluxo: Petri fungo puro calibra mecanismo, substrato controlado transfere, in situ valida no local real.\n" +
            "Mesma linhagem, eletrodo, aquisicao e metricas ligam as fases.\n\n" +
            "Contrato CSV: tempo_s, colonia_id, unidade_id, lote_inoculo, lote_substrato, semana, tratamento, canal, sinal_uv.\n" +
            "Opcionais: regime petri/substrato_controlado/in_situ, linhagem, temperatura_c, umidade, co2, luz, impedancia, raio.\n\n" +
            "Features lentas causais por janela em segundos, ramo rapido de artefato, ambiente, impedancia e imagem.\n" +
            "Validacao agrupada por colonia, Platt, Brier, balanced accuracy, conformal com abstencao e ablacao por modalidade.\n" +
            "ESN ensemble com leitura Ridge, GP com incerteza, HMM de fase e CUSUM sobre nivel lento.\n\n" +
            "Protocolo: Petri puro, depois substrato em bloco, saco ou bandeja, eletrodos diferenciais, Faraday, 25 C, imagem e impedancia.\n" +
            "Controles sem fungo, morto, veiculo, fantasma, troca de cabos e analise cega.\n" +
            "LaRocco 2025 e memristor shiitake desidratado, nao spike vivo. Comunicacao nao esta provada.\n\n" +
            "Comando: mycelium-net shiitake-eval --csv contrato.csv --window-s 3600");
        text.setEditable(false); text.setLineWrap(true); text.setWrapStyleWord(true);
        text.setFont(new Font(Font.MONOSPACED, Font.PLAIN, 13));
        p.add(titled(new JScrollPane(text), "Contrato, metodos, protocolo e limites"), BorderLayout.CENTER);
        JPanel controls = new JPanel(new FlowLayout(FlowLayout.LEFT));
        controls.setBackground(BG);
        JButton demo = new JButton("Rodar shiitake-eval demo sintetico");
        demo.setBackground(GOLD);
        demo.addActionListener(e -> runCommand(List.of(rustBinary(), "shiitake-eval", "--demo", "--window-s", "3600")));
        controls.add(demo);
        controls.add(new JLabel("Demo sempre rotulado. CSV real entra pelo contrato acima."));
        p.add(controls, BorderLayout.SOUTH);
        return p;
    }

    JPanel buildProtocoloTab() {
        JPanel p = new JPanel(new BorderLayout(8, 8));
        p.setBackground(BG);
        JPanel cards = new JPanel(new GridLayout(1, 4, 6, 0));
        cards.setBackground(BG);
        cards.add(modeCard("Evento lento", "minutos a horas", "baseline causal MAD"));
        cards.add(modeCard("Propagacao", "atraso com nulo", "deslocamento circular"));
        cards.add(modeCard("12 placas", "piloto de variancia", "4-4-4 ou 6-3-3"));
        cards.add(modeCard("Proveniencia", "SHA-256 do bruto", "manifesto e cegamento"));
        p.add(cards, BorderLayout.NORTH);
        JTextArea text = new JTextArea(
            "Protocolo do monitor de estudo, rodadas de 2027-01-01 das 03:16 as 11:16.\n\n" +
            "Geometria manda: posicao, distancia do par, material, impedancia e referencia viajam com o CSV.\n" +
            "Amplitude sozinha e geometria mais acoplamento, nao fisiologia.\n\n" +
            "Detector: baseline por mediana causal, escala MAD do passado, histerese, duracao declarada,\n" +
            "tabela de eventos com inicio, pico, fim, amplitude, largura, area e qualidade.\n" +
            "Saturacao, lacuna e evento longo demais sao classe de artefato, nao silencio.\n\n" +
            "Propagacao: pareamento entre canais com nulo por deslocamento circular.\n" +
            "Frente de colonizacao e umidade comum tambem atrasam em ordem, atraso nao prova sinal viajando.\n\n" +
            "Fase 0 antes de fungo: offset diferencial, impedancia de cada eletrodo e deriva em meio esteril.\n" +
            "Vedacao identica, massa inicial e final, foto diaria, descarte de 12 a 24 h de transiente.\n" +
            "Shiitake vivo nao tem assinatura publicada, Pleurotus e o controle positivo da cadeia.\n\n" +
            "Estimulo com sham identico, mesmo LED, corrente, driver e calor, obturador opaco.\n" +
            "Estimando e interacao viva contra controle, detector congelado, analise cega por hash.\n\n" +
            "Bruto imutavel com manifesto SHA-256, metadado de sessao legivel, derivado reproduzivel.\n" +
            "Nome de arquivo opaco, nunca condicao experimental.\n\n" +
            "Comandos: mycelium-net protocolo-demo\n" +
            "          mycelium-net eventos-lentos --csv serie.csv --distance-cm 2\n" +
            "          mycelium-net proveniencia --arquivo bruto.csv");
        text.setEditable(false); text.setLineWrap(true); text.setWrapStyleWord(true);
        text.setFont(new Font(Font.MONOSPACED, Font.PLAIN, 13));
        p.add(titled(new JScrollPane(text), "Evento, propagacao, fase 0, desenho, sham e proveniencia"), BorderLayout.CENTER);
        JPanel controls = new JPanel(new FlowLayout(FlowLayout.LEFT));
        controls.setBackground(BG);
        JButton demo = new JButton("Rodar protocolo-demo sintetico");
        demo.setBackground(GOLD);
        demo.addActionListener(e -> runCommand(List.of(rustBinary(), "protocolo-demo")));
        controls.add(demo);
        controls.add(new JLabel("Demo sempre rotulado. Nao prova comunicacao nem causa."));
        p.add(controls, BorderLayout.SOUTH);
        return p;
    }
    JPanel buildBenchTab() {
        JPanel p = new JPanel(new BorderLayout(8, 8));
        p.setBackground(BG);
        JTextArea text = new JTextArea(
            "Benchmark sintetico deterministico com 8 classes.\n" +
            "Mede treino, classificacao, acuracia no proprio treino e RSS quando /proc existe.\n" +
            "Nao mede generalizacao nem validade biologica.");
        text.setEditable(false);
        p.add(text, BorderLayout.NORTH);
        JButton bench = new JButton("Rodar benchmark sintetico");
        bench.addActionListener(e -> runCommand(List.of(rustBinary(), "bench", "--reps", "4",
            "--export", "docs/benchmark-sintetico.md")));
        p.add(bench, BorderLayout.CENTER);
        return p;
    }
    JPanel buildFooter() {
        JPanel p = new JPanel(new BorderLayout(8, 4));
        p.setBackground(BG);
        status.setFont(new Font(Font.SANS_SERIF, Font.BOLD, 12));
        status.setForeground(ACCENT);
        p.add(status, BorderLayout.NORTH);
        log.setEditable(false);
        log.setFont(new Font(Font.MONOSPACED, Font.PLAIN, 11));
        JScrollPane scroll = new JScrollPane(log);
        scroll.setPreferredSize(new Dimension(900, 110));
        p.add(scroll, BorderLayout.CENTER);
        return p;
    }
    JPanel titled(JComponent child, String title) {
        JPanel p = new JPanel(new BorderLayout());
        p.setBackground(PANEL);
        p.setBorder(new TitledBorder(title));
        p.add(child, BorderLayout.CENTER);
        return p;
    }

    void loadSyntheticDemo() {
        signal.clear(); labels.clear();
        String[] classes = {"Vegetativo", "EstresseHidrico", "Senescencia"};
        double[] freqs = {8, 30, 2};
        double[] amps = {20, 9, 4};
        for (int c = 0; c < classes.length; c++) {
            for (int i = 0; i < 4000; i++) {
                double t = i / 1000.0;
                signal.add(amps[c] * Math.sin(2 * Math.PI * freqs[c] * t) + 2 * Math.sin(2 * Math.PI * freqs[c] * 2.7 * t));
                labels.add(classes[c]);
            }
        }
        updatePlots("Dado sintetico de demonstracao carregado: 12000 amostras, 3 classes.");
    }
    void chooseCsv() {
        JFileChooser chooser = new JFileChooser(new File("."));
        if (chooser.showOpenDialog(root) == JFileChooser.APPROVE_OPTION) {
            csvField.setText(chooser.getSelectedFile().getPath());
            loadCsv(chooser.getSelectedFile().toPath());
        }
    }
    void loadCsv(Path path) {
        try {
            List<String> lines = Files.readAllLines(path);
            signal.clear(); labels.clear();
            for (int i = 1; i < lines.size(); i++) {
                String[] parts = lines.get(i).split(",");
                if (parts.length >= 2) {
                    try {
                        signal.add(Double.parseDouble(parts[1].trim()));
                        labels.add(parts.length >= 3 ? parts[2].trim() : "");
                    } catch (NumberFormatException ignored) { }
                }
            }
            updatePlots("CSV carregado: " + path + " com " + signal.size() + " amostras.");
        } catch (Exception e) {
            status.setText("Erro CSV: " + e.getMessage());
        }
    }
    void updatePlots(String message) {
        signalPanel.setSignal(signal);
        spectrogramPanel.setSignal(signal);
        updateFeatures();
        status.setText(message);
        appendLog(message);
        root.repaint();
    }
    void updateFeatures() {
        featureModel.setRowCount(0);
        if (signal.isEmpty()) return;
        double mean = signal.stream().mapToDouble(Math::abs).average().orElse(0);
        double peak = signal.stream().mapToDouble(Math::abs).max().orElse(0);
        double rms = Math.sqrt(signal.stream().mapToDouble(v -> v * v).average().orElse(0));
        long spikes = signal.stream().filter(v -> Math.abs(v) > 3 * rms).count();
        Set<String> classes = new TreeSet<>(labels);
        classes.remove("");
        featureModel.addRow(new Object[]{"Amostras", signal.size()});
        featureModel.addRow(new Object[]{"Classes no CSV", String.join(", ", classes)});
        featureModel.addRow(new Object[]{"Amplitude media uV", String.format(Locale.US, "%.3f", mean)});
        featureModel.addRow(new Object[]{"Pico uV", String.format(Locale.US, "%.3f", peak)});
        featureModel.addRow(new Object[]{"RMS uV", String.format(Locale.US, "%.3f", rms)});
        featureModel.addRow(new Object[]{"Spikes acima de 3 RMS", spikes});
        featureModel.addRow(new Object[]{"SVM C", String.format(Locale.US, "%.4g", cost())});
        featureModel.addRow(new Object[]{"SVM gamma", String.format(Locale.US, "%.4g", gamma())});
    }
    String rustBinary() {
        String env = System.getenv("MYCELIUM_BIN");
        if (env != null && !env.isBlank()) return env;
        Path release = Path.of("target/release/mycelium-net");
        if (Files.exists(release)) return release.toString();
        Path debug = Path.of("target/debug/mycelium-net");
        if (Files.exists(debug)) return debug.toString();
        return "target/release/mycelium-net";
    }
    List<String> classifyCommand(String exportPath) {
        List<String> cmd = new ArrayList<>(List.of(rustBinary(), "train",
            "--csv", csvField.getText().trim(),
            "--mode", String.valueOf(modeBox.getSelectedItem()),
            "--cost", String.valueOf(cost()),
            "--gamma", String.valueOf(gamma()),
            "--leak", String.valueOf(leakSlider.getValue() / 100.0),
            "--wthresh", String.valueOf(waveletSlider.getValue() / 100.0),
            "--n", String.valueOf(reservoirSpinner.getValue()),
            "--trees", String.valueOf(treesSpinner.getValue()),
            "--epochs", String.valueOf(epochsSpinner.getValue())));
        if (exportPath != null) { cmd.add("--export"); cmd.add(exportPath); }
        return cmd;
    }
    void runRustClassify() { runCommand(classifyCommand(null)); }
    void runRustClassifyExport() { runCommand(classifyCommand("dados/predicoes.csv")); }
    void runCommand(List<String> command) {
        status.setText("Rodando nucleo Rust...");
        appendLog("$ " + String.join(" ", command));
        new SwingWorker<String, String>() {
            protected String doInBackground() throws Exception {
                ProcessBuilder pb = new ProcessBuilder(command);
                pb.redirectErrorStream(true);
                Process process = pb.start();
                String output;
                try (BufferedReader reader = new BufferedReader(new InputStreamReader(process.getInputStream()))) {
                    StringBuilder sb = new StringBuilder();
                    String line;
                    while ((line = reader.readLine()) != null) { sb.append(line).append('\n'); publish(line); }
                    output = sb.toString();
                }
                int code = process.waitFor();
                if (code != 0) throw new IOException("processo terminou com codigo " + code + "\n" + output);
                return output;
            }
            protected void process(List<String> chunks) {
                for (String line : chunks) appendLog(line);
            }
            protected void done() {
                try {
                    String output = get();
                    parseResults(output);
                    status.setText("Concluido pelo nucleo Rust.");
                } catch (Exception e) {
                    status.setText("Erro: " + e.getMessage());
                    appendLog("Erro: " + e.getMessage());
                }
            }
        }.execute();
    }
    void parseResults(String output) {
        resultModel.setRowCount(0);
        for (String line : output.split("\n")) {
            String clean = line.trim();
            if (!clean.startsWith("[") || !clean.contains("pred:")) continue;
            try {
                String range = clean.substring(1, clean.indexOf(']')).replace("s", "");
                String[] times = range.split("-");
                String pred = clean.substring(clean.indexOf("pred:") + 5, clean.indexOf("gt:")).trim();
                String gt = clean.substring(clean.indexOf("gt:") + 3, clean.indexOf("conf:")).trim();
                String conf = clean.substring(clean.indexOf("conf:") + 5).trim();
                resultModel.addRow(new Object[]{times[0], times.length > 1 ? times[1] : "", pred, gt, conf,
                    pred.equals(gt) ? "sim" : "nao"});
            } catch (Exception ignored) { }
        }
    }
    void chooseImage() {
        JFileChooser chooser = new JFileChooser(new File("."));
        if (chooser.showOpenDialog(root) == JFileChooser.APPROVE_OPTION) {
            imageField.setText(chooser.getSelectedFile().getPath());
            loadImage(Path.of(imageField.getText()));
        }
    }
    void loadImage(Path path) {
        try {
            BufferedImage img = ImageIO.read(path.toFile());
            if (img == null) throw new IOException("PNG nao reconhecido");
            imagePanel.setImage(img);
            status.setText("Imagem carregada: " + path);
        } catch (Exception e) { status.setText("Erro imagem: " + e.getMessage()); }
    }
    void analyzeImage() {
        if (imageField.getText().isBlank()) { status.setText("Escolha um PNG primeiro."); return; }
        loadImage(Path.of(imageField.getText().trim()));
        runCommand(List.of(rustBinary(), "image-features", "--png", imageField.getText().trim()));
    }
    void toggleScope(JButton button) {
        if (scopeTimer != null && scopeTimer.isRunning()) {
            scopeTimer.stop(); button.setText("Ligar osciloscopio mock"); return;
        }
        button.setText("Parar osciloscopio mock");
        scopeTimer = new javax.swing.Timer(40, e -> oscilloscope.tick());
        scopeTimer.start();
    }
    void appendLog(String text) {
        log.append(text + "\n");
        log.setCaretPosition(log.getDocument().getLength());
    }

    static class SignalPanel extends JPanel {
        List<Double> data = List.of();
        SignalPanel() { setBackground(Color.WHITE); setPreferredSize(new Dimension(760, 230)); }
        void setSignal(List<Double> values) { data = new ArrayList<>(values); repaint(); }
        protected void paintComponent(Graphics g) {
            super.paintComponent(g);
            Graphics2D g2 = (Graphics2D) g;
            g2.setRenderingHint(RenderingHints.KEY_ANTIALIASING, RenderingHints.VALUE_ANTIALIAS_ON);
            int w = getWidth(), h = getHeight();
            g2.setColor(new Color(225, 232, 235));
            for (int i = 1; i < 8; i++) g2.drawLine(w * i / 8, 0, w * i / 8, h);
            for (int i = 1; i < 5; i++) g2.drawLine(0, h * i / 5, w, h * i / 5);
            if (data.size() < 2) { g2.setColor(INK); g2.drawString("Sem sinal", 16, 24); return; }
            double max = data.stream().mapToDouble(Math::abs).max().orElse(1);
            if (max == 0) max = 1;
            g2.setColor(ACCENT);
            g2.setStroke(new BasicStroke(1.6f));
            int step = Math.max(1, data.size() / Math.max(1, w));
            int prevX = 0, prevY = h / 2;
            for (int x = 0, idx = 0; idx < data.size(); x++, idx += step) {
                int y = (int) (h / 2 - data.get(idx) / max * h * 0.42);
                if (x > 0) g2.drawLine(prevX, prevY, x, y);
                prevX = x; prevY = y;
            }
            g2.setColor(INK);
            g2.drawString(String.format(Locale.US, "pico %.1f uV  amostras %d", max, data.size()), 12, 20);
        }
    }
    static class SpectrogramPanel extends JPanel {
        List<Double> data = List.of();
        SpectrogramPanel() { setBackground(new Color(16, 24, 32)); setPreferredSize(new Dimension(760, 230)); }
        void setSignal(List<Double> values) { data = new ArrayList<>(values); repaint(); }
        protected void paintComponent(Graphics g) {
            super.paintComponent(g);
            int w = getWidth(), h = getHeight();
            if (data.size() < 256) { g.setColor(Color.WHITE); g.drawString("Sinal curto para STFT", 16, 24); return; }
            int window = 256, hop = 128;
            int frames = 1 + (data.size() - window) / hop;
            int bins = 32;
            double maxLog = 0;
            double[][] mag = new double[frames][bins];
            for (int frame = 0; frame < frames; frame++) {
                for (int bin = 0; bin < bins; bin++) {
                    double re = 0, im = 0;
                    for (int i = 0; i < window; i += 2) {
                        double hann = 0.5 * (1 - Math.cos(2 * Math.PI * i / (window - 1)));
                        double v = data.get(frame * hop + i) * hann;
                        double angle = -2 * Math.PI * bin * i / window;
                        re += v * Math.cos(angle); im += v * Math.sin(angle);
                    }
                    mag[frame][bin] = Math.log1p(Math.hypot(re, im));
                    maxLog = Math.max(maxLog, mag[frame][bin]);
                }
            }
            int cellW = Math.max(1, w / Math.max(1, frames));
            int cellH = Math.max(1, h / bins);
            for (int frame = 0; frame < frames; frame++) {
                for (int bin = 0; bin < bins; bin++) {
                    float v = maxLog == 0 ? 0 : (float) (mag[frame][bin] / maxLog);
                    g.setColor(Color.getHSBColor(0.72f - 0.72f * v, 0.85f, 0.15f + 0.85f * v));
                    g.fillRect(frame * cellW, h - (bin + 1) * cellH, cellW + 1, cellH + 1);
                }
            }
            g.setColor(Color.WHITE);
            g.drawString("tempo ->", 12, h - 10);
            g.drawString("frequencia ^", 12, 20);
        }
    }
    static class ImagePanel extends JPanel {
        BufferedImage image;
        ImagePanel() { setBackground(Color.WHITE); setPreferredSize(new Dimension(760, 420)); }
        void setImage(BufferedImage img) { image = img; repaint(); }
        protected void paintComponent(Graphics g) {
            super.paintComponent(g);
            if (image == null) {
                g.setColor(INK);
                g.drawString("Abra um PNG de fungo, espectrograma ou fixture sintetica declarada.", 18, 30);
                return;
            }
            double scale = Math.min((double) getWidth() / image.getWidth(), (double) getHeight() / image.getHeight());
            int w = (int) (image.getWidth() * scale), h = (int) (image.getHeight() * scale);
            g.drawImage(image, (getWidth() - w) / 2, (getHeight() - h) / 2, w, h, null);
        }
    }
    static class OscilloscopePanel extends JPanel {
        final ArrayDeque<Double> values = new ArrayDeque<>();
        int index = 0;
        OscilloscopePanel() {
            setBackground(new Color(8, 24, 18));
            setPreferredSize(new Dimension(760, 320));
            for (int i = 0; i < 600; i++) tickValue();
        }
        void tickValue() {
            double t = index++ / 1000.0;
            double burst = index % 1000 > 920 ? 30 * Math.exp(-Math.pow(index % 1000 - 950, 2) / 180.0) : 0;
            values.addLast(18 * Math.sin(2 * Math.PI * 8 * t) + 6 * Math.sin(2 * Math.PI * 23 * t) + burst);
            while (values.size() > 600) values.removeFirst();
        }
        void tick() { for (int i = 0; i < 12; i++) tickValue(); repaint(); }
        protected void paintComponent(Graphics g) {
            super.paintComponent(g);
            int w = getWidth(), h = getHeight();
            g.setColor(new Color(30, 90, 65));
            for (int i = 1; i < 10; i++) g.drawLine(w * i / 10, 0, w * i / 10, h);
            for (int i = 1; i < 6; i++) g.drawLine(0, h * i / 6, w, h * i / 6);
            g.setColor(new Color(120, 255, 170));
            int i = 0, prevX = 0, prevY = h / 2;
            for (double v : values) {
                int x = i * w / Math.max(1, values.size());
                int y = (int) (h / 2 - v / 55.0 * h * 0.42);
                if (i > 0) g.drawLine(prevX, prevY, x, y);
                prevX = x; prevY = y; i++;
            }
            g.setColor(Color.WHITE);
            g.drawString("mock deterministico, 8 Hz + 23 Hz + burst", 14, 22);
        }
    }

    public static void main(String[] args) throws Exception {
        UIManager.setLookAndFeel("javax.swing.plaf.metal.MetalLookAndFeel");
        if (args.length >= 2 && args[0].equals("--screenshot")) {
            System.setProperty("java.awt.headless", "true");
            MyceliumSwing app = new MyceliumSwing();
            if (args.length >= 3) {
                for (int i = 0; i < app.tabs.getTabCount(); i++) {
                    if (app.tabs.getTitleAt(i).toLowerCase().contains(args[2].toLowerCase())) {
                        app.tabs.setSelectedIndex(i);
                    }
                }
            }
            app.root.setSize(1440, 920);
            layoutAll(app.root);
            BufferedImage image = new BufferedImage(1440, 920, BufferedImage.TYPE_INT_RGB);
            Graphics2D g = image.createGraphics();
            app.root.paint(g);
            g.dispose();
            Path out = Path.of(args[1]);
            if (out.getParent() != null) Files.createDirectories(out.getParent());
            ImageIO.write(image, "png", out.toFile());
            System.out.println("Screenshot Swing Metal: " + out.toAbsolutePath());
            return;
        }
        SwingUtilities.invokeLater(() -> {
            MyceliumSwing app = new MyceliumSwing();
            JFrame frame = new JFrame("Mycelium-Net Swing Metal");
            frame.setDefaultCloseOperation(JFrame.EXIT_ON_CLOSE);
            frame.setContentPane(app.root);
            frame.setSize(1440, 920);
            frame.setLocationRelativeTo(null);
            frame.setVisible(true);
        });
    }
    static void alignLeft(Container container) {
        for (Component child : container.getComponents()) {
            if (child instanceof JComponent jc) jc.setAlignmentX(Component.LEFT_ALIGNMENT);
            if (child instanceof Container c) alignLeft(c);
        }
    }
    static void layoutAll(Container container) {
        container.doLayout();
        for (Component child : container.getComponents()) {
            if (child instanceof Container c) layoutAll(c);
        }
    }
}
