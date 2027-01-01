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
    final JComboBox<String> sessionBox = new JComboBox<>();
    final JTextField sessionNameField = new JTextField("Sessao 1", 24);
    final JTextArea notesArea = new JTextArea(5, 28);
    final JTextField costField = new JTextField(10);
    final JTextField gammaField = new JTextField(10);
    final JTextField leakField = new JTextField(10);
    final JTextField waveletField = new JTextField(10);
    final JLabel stepLabel = new JLabel();
    final DefaultTableModel resultModel = new DefaultTableModel(
        new Object[]{"Inicio s", "Fim s", "Predicao", "Real", "Confianca", "Correto", "Anotacao editavel"}, 0) {
        public boolean isCellEditable(int row, int column) { return column == 6; }
    };
    final DefaultTableModel featureModel = new DefaultTableModel(new Object[]{"Metrica", "Valor"}, 0);
    final SignalPanel signalPanel = new SignalPanel();
    final SpectrogramPanel spectrogramPanel = new SpectrogramPanel();
    final ImagePanel imagePanel = new ImagePanel();
    final OscilloscopePanel oscilloscope = new OscilloscopePanel();
    JTabbedPane tabs;
    List<Double> signal = new ArrayList<>();
    List<String> labels = new ArrayList<>();
    javax.swing.Timer scopeTimer;
    final List<Session> sessions = new ArrayList<>();
    int activeSession = 0;
    boolean applyingSession = false;

    static class Session {
        String name;
        String csv = "dados_test/sinais_timecourse.csv";
        String image = "";
        String mode = "svm";
        int cost = 200, gamma = 100, leak = 30, wavelet = 50;
        int reservoir = 100, trees = 50, epochs = 50;
        String notes = "";
        String logText = "";
        String statusText = "Pronto.";
        int selectedTab = 0;
        List<Double> signal = new ArrayList<>();
        List<String> labels = new ArrayList<>();
        List<Object[]> results = new ArrayList<>();
        Session(String name) { this.name = name; }
        Session copy(String copyName) {
            Session s = new Session(copyName);
            s.csv = csv; s.image = image; s.mode = mode;
            s.cost = cost; s.gamma = gamma; s.leak = leak; s.wavelet = wavelet;
            s.reservoir = reservoir; s.trees = trees; s.epochs = epochs;
            s.notes = notes; s.logText = logText; s.statusText = statusText;
            s.selectedTab = selectedTab;
            s.signal = new ArrayList<>(signal);
            s.labels = new ArrayList<>(labels);
            for (Object[] row : results) s.results.add(Arrays.copyOf(row, row.length));
            return s;
        }
    }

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
        syncField(costField, String.format(Locale.US, "%.4g", cost()));
        syncField(gammaField, String.format(Locale.US, "%.4g", gamma()));
        syncField(leakField, String.format(Locale.US, "%.2f", leakSlider.getValue() / 100.0));
        syncField(waveletField, String.format(Locale.US, "%.2f", waveletSlider.getValue() / 100.0));
    }
    void syncField(JTextField field, String value) {
        if (!field.isFocusOwner()) field.setText(value);
    }
    static JScrollPane scroll(JComponent child) {
        JScrollPane pane = new JScrollPane(child,
            ScrollPaneConstants.VERTICAL_SCROLLBAR_AS_NEEDED,
            ScrollPaneConstants.HORIZONTAL_SCROLLBAR_AS_NEEDED);
        pane.getVerticalScrollBar().setUnitIncrement(18);
        pane.getHorizontalScrollBar().setUnitIncrement(18);
        pane.setBorder(null);
        return pane;
    }
    static JScrollPane horizontalBar(JComponent child, int height) {
        JScrollPane pane = new JScrollPane(child,
            ScrollPaneConstants.VERTICAL_SCROLLBAR_NEVER,
            ScrollPaneConstants.HORIZONTAL_SCROLLBAR_AS_NEEDED);
        pane.getHorizontalScrollBar().setUnitIncrement(24);
        pane.setBorder(null);
        pane.setPreferredSize(new Dimension(600, height));
        pane.setMinimumSize(new Dimension(180, height));
        return pane;
    }
    static JPanel bar(Component... children) {
        JPanel p = new JPanel();
        p.setLayout(new BoxLayout(p, BoxLayout.X_AXIS));
        p.setBackground(BG);
        for (Component child : children) {
            p.add(child);
            p.add(Box.createHorizontalStrut(6));
        }
        return p;
    }
    JPanel section(String title, JComponent content, boolean expanded) {
        JPanel p = new JPanel(new BorderLayout(0, 4));
        p.setBackground(PANEL);
        p.setBorder(new CompoundBorder(new LineBorder(new Color(196, 205, 208)),
            new EmptyBorder(4, 6, 6, 6)));
        JButton header = new JButton((expanded ? "▼ " : "▶ ") + title);
        header.setHorizontalAlignment(SwingConstants.LEFT);
        header.setFont(new Font(Font.SANS_SERIF, Font.BOLD, 13));
        header.setForeground(INK);
        header.setBackground(new Color(226, 238, 235));
        content.setVisible(expanded);
        header.addActionListener(e -> {
            boolean show = !content.isVisible();
            content.setVisible(show);
            header.setText((show ? "▼ " : "▶ ") + title);
            p.revalidate();
            root.revalidate();
            root.repaint();
        });
        p.add(header, BorderLayout.NORTH);
        p.add(content, BorderLayout.CENTER);
        p.setAlignmentX(Component.LEFT_ALIGNMENT);
        return p;
    }
    JPanel formColumn() {
        JPanel p = new JPanel();
        p.setLayout(new BoxLayout(p, BoxLayout.Y_AXIS));
        p.setBackground(PANEL);
        return p;
    }
    JPanel editRow(String name, JSlider slider, JTextField field) {
        JPanel p = new JPanel(new BorderLayout(6, 2));
        p.setBackground(PANEL);
        p.add(label(name), BorderLayout.NORTH);
        slider.setPreferredSize(new Dimension(210, 34));
        p.add(slider, BorderLayout.CENTER);
        field.setPreferredSize(new Dimension(82, 28));
        field.setToolTipText("Edite o valor e pressione Enter");
        p.add(field, BorderLayout.EAST);
        p.setMaximumSize(new Dimension(340, 68));
        return p;
    }
    void bindNumericFields() {
        bindField(costField, () -> costSlider.setValue(clamp(
            (int) Math.round((Math.log10(parseField(costField, cost())) + 2.0) * 100), 0, 400)));
        bindField(gammaField, () -> gammaSlider.setValue(clamp(
            (int) Math.round((Math.log10(parseField(gammaField, gamma())) + 3.0) * 100), 0, 400)));
        bindField(leakField, () -> leakSlider.setValue(clamp(
            (int) Math.round(parseField(leakField, leakSlider.getValue() / 100.0) * 100), 1, 100)));
        bindField(waveletField, () -> waveletSlider.setValue(clamp(
            (int) Math.round(parseField(waveletField, waveletSlider.getValue() / 100.0) * 100), 0, 200)));
    }
    void bindField(JTextField field, Runnable apply) {
        field.addActionListener(e -> { apply.run(); refreshParams(); saveSession(); });
        field.addFocusListener(new FocusAdapter() {
            public void focusLost(FocusEvent e) { apply.run(); refreshParams(); saveSession(); }
        });
    }
    double parseField(JTextField field, double fallback) {
        try {
            double value = Double.parseDouble(field.getText().trim().replace(',', '.'));
            return Double.isFinite(value) && value > 0 ? value : fallback;
        } catch (NumberFormatException e) {
            status.setText("Valor invalido, mantido o anterior: " + field.getText());
            return fallback;
        }
    }
    static int clamp(int value, int min, int max) {
        return Math.max(min, Math.min(max, value));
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
        for (JSpinner s : List.of(reservoirSpinner, treesSpinner, epochsSpinner)) {
            s.addChangeListener(e -> refreshParams());
        }
        bindNumericFields();
        sessions.add(new Session("Sessao 1"));
        rebuildSessionBox();
        sessionBox.addActionListener(e -> {
            if (!applyingSession && sessionBox.getSelectedIndex() >= 0
                    && sessionBox.getSelectedIndex() != activeSession) {
                switchSession(sessionBox.getSelectedIndex());
            }
        });
        notesArea.setLineWrap(true);
        notesArea.setWrapStyleWord(true);
        alignLeft(root);
        refreshParams();
        loadSyntheticDemo();
        saveSession();
        updateStep();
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
        JPanel kpis = bar(kpi("Modos", "5"), kpi("Features", "8 + imagem"),
            kpi("Classes R", "8 sinteticas"), kpi("Sessoes", "varias, editaveis"),
            kpi("Interface", "Swing Metal com rolagem"));
        p.add(horizontalBar(kpis, 58), BorderLayout.EAST);
        return p;
    }
    JPanel kpi(String name, String value) {
        JPanel p = new JPanel(new GridLayout(2, 1));
        p.setBackground(PANEL);
        p.setPreferredSize(new Dimension(150, 52));
        p.setMinimumSize(new Dimension(150, 52));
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
        tabs.setTabLayoutPolicy(JTabbedPane.SCROLL_TAB_LAYOUT);
        tabs.addChangeListener(e -> updateStep());
        JPanel left = buildControls();
        JScrollPane leftScroll = scroll(left);
        leftScroll.setMinimumSize(new Dimension(260, 240));
        leftScroll.setPreferredSize(new Dimension(372, 700));
        tabs.setMinimumSize(new Dimension(320, 240));
        JSplitPane split = new JSplitPane(JSplitPane.HORIZONTAL_SPLIT, leftScroll, tabs);
        split.setDividerLocation(372);
        split.setResizeWeight(0.18);
        split.setOneTouchExpandable(true);
        split.setContinuousLayout(true);
        return split;
    }

    JPanel buildControls() {
        JPanel p = formColumn();
        p.setBorder(new EmptyBorder(8, 8, 8, 8));
        p.setPreferredSize(new Dimension(344, 1120));

        JPanel sessionForm = formColumn();
        sessionBox.setMaximumSize(new Dimension(340, 30));
        sessionForm.add(label("Sessao ativa"));
        sessionForm.add(sessionBox);
        JPanel sessionButtons = bar(button("Nova", e -> newSession(false)),
            button("Duplicar", e -> newSession(true)),
            button("Fechar", e -> closeSession()));
        sessionForm.add(horizontalBar(sessionButtons, 42));
        sessionForm.add(label("Nome editavel da sessao"));
        sessionNameField.setMaximumSize(new Dimension(340, 30));
        sessionForm.add(sessionNameField);
        JButton rename = button("Renomear sessao", e -> renameSession());
        rename.setMaximumSize(new Dimension(340, 32));
        sessionForm.add(rename);
        sessionForm.add(note("Cada sessao guarda CSV, imagem, modo,<br>parametros, sinal, resultados, log e notas."));
        p.add(section("1. Sessoes de trabalho", sessionForm, true));
        p.add(Box.createVerticalStrut(8));

        JPanel flow = formColumn();
        stepLabel.setFont(new Font(Font.SANS_SERIF, Font.BOLD, 13));
        stepLabel.setForeground(ACCENT);
        flow.add(stepLabel);
        JPanel flowButtons = bar(button("Anterior", e -> moveStep(-1)),
            button("Proxima etapa", e -> moveStep(1)));
        flow.add(horizontalBar(flowButtons, 42));
        flow.add(note("Fluxo: dados, treino, imagem, aquisicao,<br>serie longa, shiitake, protocolo, benchmark."));
        p.add(section("2. Fluxo da interface", flow, true));
        p.add(Box.createVerticalStrut(8));

        JPanel data = formColumn();
        data.add(label("CSV de sinal, caminho editavel"));
        csvField.setMaximumSize(new Dimension(340, 30));
        data.add(csvField);
        JPanel dataButtons = bar(button("Abrir CSV", e -> chooseCsv()),
            button("Carregar", e -> loadCsv(Path.of(csvField.getText().trim()))),
            button("Sintetico demo", e -> loadSyntheticDemo()));
        data.add(horizontalBar(dataButtons, 42));
        data.add(label("Modo de classificacao"));
        modeBox.setSelectedItem("svm");
        modeBox.setMaximumSize(new Dimension(340, 30));
        data.add(modeBox);
        p.add(section("3. Dados e modo", data, true));
        p.add(Box.createVerticalStrut(8));

        JPanel params = formColumn();
        params.add(editRow("SVM cost C, escala log", costSlider, costField));
        params.add(editRow("SVM gamma RBF, escala log", gammaSlider, gammaField));
        params.add(editRow("Reservoir leak", leakSlider, leakField));
        params.add(editRow("Wavelet threshold", waveletSlider, waveletField));
        JPanel grid = new JPanel(new GridLayout(3, 2, 6, 6));
        grid.setBackground(PANEL);
        grid.setMaximumSize(new Dimension(340, 104));
        grid.add(new JLabel("Neuronios ESN")); grid.add(reservoirSpinner);
        grid.add(new JLabel("Arvores RF")); grid.add(treesSpinner);
        grid.add(new JLabel("Epocas CNN")); grid.add(epochsSpinner);
        params.add(grid);
        paramLabel.setFont(new Font(Font.MONOSPACED, Font.PLAIN, 11));
        paramLabel.setPreferredSize(new Dimension(340, 52));
        paramLabel.setMaximumSize(new Dimension(340, 52));
        params.add(paramLabel);
        params.add(note("Slider e campo numerico sincronizados.<br>Edite o numero e pressione Enter."));
        p.add(section("4. Parametros editaveis", params, true));
        p.add(Box.createVerticalStrut(8));

        JPanel run = formColumn();
        JButton train = button("Treinar e classificar", e -> runRustClassify());
        train.setBackground(GOLD);
        train.setFont(new Font(Font.SANS_SERIF, Font.BOLD, 14));
        train.setMaximumSize(new Dimension(340, 38));
        run.add(train);
        JButton export = button("Treinar e exportar CSV", e -> runRustClassifyExport());
        export.setMaximumSize(new Dimension(340, 34));
        run.add(export);
        run.add(note("Cost e gamma vao para o SVM Rust.<br>Sem dado real, resultado nao vira biologia."));
        p.add(section("5. Execucao", run, true));
        p.add(Box.createVerticalStrut(8));

        JPanel notes = formColumn();
        notesArea.setFont(new Font(Font.SANS_SERIF, Font.PLAIN, 12));
        JScrollPane notesScroll = scroll(notesArea);
        notesScroll.setPreferredSize(new Dimension(340, 118));
        notesScroll.setMaximumSize(new Dimension(340, 118));
        notes.add(notesScroll);
        notes.add(note("Notas ficam na sessao ativa<br>e voltam ao trocar de sessao."));
        p.add(section("6. Notas e edicoes", notes, false));
        p.add(Box.createVerticalGlue());
        return p;
    }
    JButton button(String text, ActionListener action) {
        JButton b = new JButton(text);
        b.addActionListener(action);
        b.setPreferredSize(new Dimension(Math.max(96, text.length() * 9), 34));
        return b;
    }
    JLabel note(String text) {
        JLabel l = new JLabel("<html>" + text + "</html>");
        l.setForeground(new Color(72, 84, 90));
        l.setPreferredSize(new Dimension(330, 38));
        l.setMaximumSize(new Dimension(330, 38));
        return l;
    }
    void rebuildSessionBox() {
        boolean old = applyingSession;
        applyingSession = true;
        sessionBox.removeAllItems();
        for (Session s : sessions) sessionBox.addItem(s.name);
        if (!sessions.isEmpty()) sessionBox.setSelectedIndex(activeSession);
        applyingSession = old;
    }
    void saveSession() {
        if (sessions.isEmpty() || applyingSession) return;
        Session s = sessions.get(activeSession);
        s.csv = csvField.getText();
        s.image = imageField.getText();
        s.mode = String.valueOf(modeBox.getSelectedItem());
        s.cost = costSlider.getValue();
        s.gamma = gammaSlider.getValue();
        s.leak = leakSlider.getValue();
        s.wavelet = waveletSlider.getValue();
        s.reservoir = ((Number) reservoirSpinner.getValue()).intValue();
        s.trees = ((Number) treesSpinner.getValue()).intValue();
        s.epochs = ((Number) epochsSpinner.getValue()).intValue();
        s.notes = notesArea.getText();
        s.logText = log.getText();
        s.statusText = status.getText();
        s.selectedTab = tabs == null ? 0 : tabs.getSelectedIndex();
        s.signal = new ArrayList<>(signal);
        s.labels = new ArrayList<>(labels);
        s.results.clear();
        for (int r = 0; r < resultModel.getRowCount(); r++) {
            Object[] row = new Object[resultModel.getColumnCount()];
            for (int c = 0; c < row.length; c++) row[c] = resultModel.getValueAt(r, c);
            s.results.add(row);
        }
    }
    void applySession() {
        Session s = sessions.get(activeSession);
        applyingSession = true;
        sessionNameField.setText(s.name);
        csvField.setText(s.csv);
        imageField.setText(s.image);
        modeBox.setSelectedItem(s.mode);
        costSlider.setValue(s.cost);
        gammaSlider.setValue(s.gamma);
        leakSlider.setValue(s.leak);
        waveletSlider.setValue(s.wavelet);
        reservoirSpinner.setValue(s.reservoir);
        treesSpinner.setValue(s.trees);
        epochsSpinner.setValue(s.epochs);
        notesArea.setText(s.notes);
        log.setText(s.logText);
        signal = new ArrayList<>(s.signal);
        labels = new ArrayList<>(s.labels);
        resultModel.setRowCount(0);
        for (Object[] row : s.results) resultModel.addRow(row);
        if (tabs != null && s.selectedTab >= 0 && s.selectedTab < tabs.getTabCount()) {
            tabs.setSelectedIndex(s.selectedTab);
        }
        applyingSession = false;
        refreshParams();
        signalPanel.setSignal(signal);
        spectrogramPanel.setSignal(signal);
        updateFeatures();
        status.setText(s.statusText);
        rebuildSessionBox();
        updateStep();
        root.revalidate();
        root.repaint();
    }
    void switchSession(int index) {
        if (index < 0 || index >= sessions.size() || index == activeSession) return;
        saveSession();
        activeSession = index;
        applySession();
        appendLog("Sessao ativa: " + sessions.get(activeSession).name);
        saveSession();
    }
    void newSession(boolean duplicate) {
        saveSession();
        String name = "Sessao " + (sessions.size() + 1);
        Session s = duplicate ? sessions.get(activeSession).copy(name + " copia") : new Session(name);
        sessions.add(s);
        activeSession = sessions.size() - 1;
        applySession();
        if (!duplicate) loadSyntheticDemo();
        status.setText((duplicate ? "Sessao duplicada: " : "Nova sessao: ") + s.name);
        appendLog(status.getText());
        saveSession();
    }
    void closeSession() {
        if (sessions.size() == 1) {
            status.setText("A ultima sessao fica aberta. Crie outra antes de fechar esta.");
            return;
        }
        String closed = sessions.get(activeSession).name;
        sessions.remove(activeSession);
        activeSession = Math.min(activeSession, sessions.size() - 1);
        applySession();
        status.setText("Sessao fechada: " + closed + ". Ativa: " + sessions.get(activeSession).name);
        appendLog(status.getText());
        saveSession();
    }
    void renameSession() {
        String name = sessionNameField.getText().trim();
        if (name.isEmpty()) {
            status.setText("Nome de sessao vazio nao foi aplicado.");
            sessionNameField.setText(sessions.get(activeSession).name);
            return;
        }
        sessions.get(activeSession).name = name;
        rebuildSessionBox();
        status.setText("Sessao renomeada para " + name);
        appendLog(status.getText());
        saveSession();
    }
    void updateStep() {
        if (tabs == null) return;
        int index = Math.max(0, tabs.getSelectedIndex());
        stepLabel.setText("Etapa " + (index + 1) + " de " + tabs.getTabCount() + ": " + tabs.getTitleAt(index));
    }
    void moveStep(int delta) {
        if (tabs == null) return;
        int next = clamp(tabs.getSelectedIndex() + delta, 0, tabs.getTabCount() - 1);
        tabs.setSelectedIndex(next);
        updateStep();
        saveSession();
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
        JTable features = new JTable(featureModel);
        features.setFillsViewportHeight(true);
        features.setAutoResizeMode(JTable.AUTO_RESIZE_OFF);
        features.getColumnModel().getColumn(0).setPreferredWidth(230);
        features.getColumnModel().getColumn(1).setPreferredWidth(260);
        JScrollPane featureScroll = scroll(features);
        featureScroll.setMinimumSize(new Dimension(220, 180));
        JSplitPane split = new JSplitPane(JSplitPane.HORIZONTAL_SPLIT,
            plots, titled(featureScroll, "Features do trecho carregado"));
        split.setDividerLocation(690);
        split.setResizeWeight(0.78);
        split.setOneTouchExpandable(true);
        split.setContinuousLayout(true);
        p.add(split, BorderLayout.CENTER);
        return p;
    }
    JPanel buildTrainTab() {
        JPanel p = new JPanel(new BorderLayout(8, 8));
        p.setBackground(BG);
        JTable table = new JTable(resultModel);
        table.setAutoCreateRowSorter(true);
        table.setFillsViewportHeight(true);
        table.setAutoResizeMode(JTable.AUTO_RESIZE_OFF);
        int[] widths = {110, 110, 190, 190, 130, 100, 340};
        for (int i = 0; i < widths.length; i++) {
            table.getColumnModel().getColumn(i).setPreferredWidth(widths[i]);
        }
        p.add(titled(scroll(table), "Segmentos classificados, anotacao editavel na ultima coluna"), BorderLayout.CENTER);
        JPanel modes = bar(modeCard("Classico", "STFT + Ridge", "baseline rapido"),
            modeCard("Reservoir", "ESN + Ridge", "memoria temporal"),
            modeCard("CNN", "ESN + Conv2d", "padrao espacial"),
            modeCard("RF", "Random Forest", "nao linear tabular"),
            modeCard("SVM", "RBF SMO", "margem e kernel"));
        p.add(horizontalBar(modes, 96), BorderLayout.NORTH);
        return p;
    }
    JPanel modeCard(String a, String b, String c) {
        JPanel p = new JPanel(new GridLayout(3, 1));
        p.setBackground(PANEL);
        p.setPreferredSize(new Dimension(210, 82));
        p.setMinimumSize(new Dimension(210, 82));
        p.setBorder(new CompoundBorder(new LineBorder(ACCENT), new EmptyBorder(6, 8, 6, 8)));
        JLabel x = new JLabel(a); x.setFont(new Font(Font.SANS_SERIF, Font.BOLD, 14)); x.setForeground(ACCENT);
        p.add(x); p.add(new JLabel(b)); p.add(new JLabel(c));
        return p;
    }
    JPanel buildImageTab() {
        JPanel p = new JPanel(new BorderLayout(8, 8));
        p.setBackground(BG);
        imageField.setPreferredSize(new Dimension(420, 30));
        JPanel top = bar(new JLabel("PNG"), imageField);
        JButton open = new JButton("Abrir PNG");
        open.addActionListener(e -> chooseImage());
        JButton analyze = new JButton("Calcular ImageFeatures");
        analyze.addActionListener(e -> analyzeImage());
        top.add(open); top.add(Box.createHorizontalStrut(6)); top.add(analyze);
        p.add(horizontalBar(top, 48), BorderLayout.NORTH);
        p.add(titled(imagePanel, "Imagem e mascara visual"), BorderLayout.CENTER);
        JTextArea text = new JTextArea(
            "Densidade por Otsu, largura media de corridas, ramificacao aproximada e variancia de cor.\n" +
            "Metrica geometrica auditavel. Nao e segmentacao biologica validada sem calibracao com foto real.");
        text.setEditable(false); text.setLineWrap(true); text.setWrapStyleWord(true);
        JScrollPane textScroll = scroll(text);
        textScroll.setPreferredSize(new Dimension(700, 64));
        p.add(textScroll, BorderLayout.SOUTH);
        return p;
    }
    JPanel buildAcquisitionTab() {
        JPanel p = new JPanel(new BorderLayout(8, 8));
        p.setBackground(BG);
        p.add(titled(oscilloscope, "Osciloscopio simulado deterministico, nao e ADC real"), BorderLayout.CENTER);
        JPanel controls = bar();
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
        topic.setPreferredSize(new Dimension(180, 30));
        topic.setMaximumSize(new Dimension(180, 30));
        JTextField payload = new JTextField("42", 8);
        payload.setPreferredSize(new Dimension(90, 30));
        payload.setMaximumSize(new Dimension(90, 30));
        JButton mqtt = new JButton("Publicar MQTT");
        mqtt.addActionListener(e -> runCommand(List.of(rustBinary(), "mqtt-publish", "--host", "localhost",
            "--port", "1883", "--topic", topic.getText(), "--payload", payload.getText())));
        for (Component c : List.of(start, acquire, serial, new JLabel("Topico"), topic,
                new JLabel("Payload"), payload, mqtt)) {
            controls.add(c);
            controls.add(Box.createHorizontalStrut(6));
        }
        p.add(horizontalBar(controls, 52), BorderLayout.SOUTH);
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
        p.add(titled(scroll(text), "Mudanca, evento, atraso e metrologia"), BorderLayout.CENTER);
        JPanel cards = bar(modeCard("Escala", "minutos a dias", "nao so 4 s"),
            modeCard("Canais", "diferencial", "geometria registrada"),
            modeCard("Validacao", "bloco e semana fora", "sem vazamento"),
            modeCard("Causalidade", "cautelosa", "controle abiotico"));
        p.add(horizontalBar(cards, 96), BorderLayout.NORTH);
        return p;
    }
    JPanel buildShiitakeTab() {
        JPanel p = new JPanel(new BorderLayout(8, 8));
        p.setBackground(BG);
        JPanel cards = bar(modeCard("Unidade", "colonia", "janela nao e replica"),
            modeCard("ML leve", "Ridge ESN GP", "HMM CUSUM conformal"),
            modeCard("DL", "TCN e GRU depois", "60 a 150 colonias"),
            modeCard("Controle", "sem fungo e morto", "ambiente permutado"));
        p.add(horizontalBar(cards, 96), BorderLayout.NORTH);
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
        p.add(titled(scroll(text), "Contrato, metodos, protocolo e limites"), BorderLayout.CENTER);
        JPanel controls = bar();
        JButton demo = new JButton("Rodar shiitake-eval demo sintetico");
        demo.setBackground(GOLD);
        demo.addActionListener(e -> runCommand(List.of(rustBinary(), "shiitake-eval", "--demo", "--window-s", "3600")));
        controls.add(demo);
        controls.add(Box.createHorizontalStrut(6));
        controls.add(new JLabel("Demo sempre rotulado. CSV real entra pelo contrato acima."));
        p.add(horizontalBar(controls, 52), BorderLayout.SOUTH);
        return p;
    }

    JPanel buildProtocoloTab() {
        JPanel p = new JPanel(new BorderLayout(8, 8));
        p.setBackground(BG);
        JPanel cards = bar(modeCard("Evento lento", "minutos a horas", "baseline causal MAD"),
            modeCard("Propagacao", "atraso com nulo", "deslocamento circular"),
            modeCard("12 placas", "piloto de variancia", "4-4-4 ou 6-3-3"),
            modeCard("Proveniencia", "SHA-256 do bruto", "manifesto e cegamento"));
        p.add(horizontalBar(cards, 96), BorderLayout.NORTH);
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
        p.add(titled(scroll(text), "Evento, propagacao, fase 0, desenho, sham e proveniencia"), BorderLayout.CENTER);
        JPanel controls = bar();
        JButton demo = new JButton("Rodar protocolo-demo sintetico");
        demo.setBackground(GOLD);
        demo.addActionListener(e -> runCommand(List.of(rustBinary(), "protocolo-demo")));
        controls.add(demo);
        controls.add(Box.createHorizontalStrut(6));
        controls.add(new JLabel("Demo sempre rotulado. Nao prova comunicacao nem causa."));
        p.add(horizontalBar(controls, 52), BorderLayout.SOUTH);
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
        text.setLineWrap(true);
        text.setWrapStyleWord(true);
        p.add(scroll(text), BorderLayout.CENTER);
        JButton bench = new JButton("Rodar benchmark sintetico");
        bench.addActionListener(e -> runCommand(List.of(rustBinary(), "bench", "--reps", "4",
            "--export", "docs/benchmark-sintetico.md")));
        p.add(horizontalBar(bar(bench), 52), BorderLayout.SOUTH);
        return p;
    }
    JPanel buildFooter() {
        JPanel p = new JPanel(new BorderLayout(8, 4));
        p.setBackground(BG);
        status.setFont(new Font(Font.SANS_SERIF, Font.BOLD, 12));
        status.setForeground(ACCENT);
        p.add(status, BorderLayout.NORTH);
        log.setEditable(false);
        log.setLineWrap(false);
        log.setFont(new Font(Font.MONOSPACED, Font.PLAIN, 11));
        JScrollPane logScroll = scroll(log);
        logScroll.setPreferredSize(new Dimension(900, 110));
        logScroll.setMinimumSize(new Dimension(280, 72));
        p.add(logScroll, BorderLayout.CENTER);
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
        saveSession();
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
            saveSession();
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
                    saveSession();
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
                    pred.equals(gt) ? "sim" : "nao", ""});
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
            if (args.length >= 3 && args[2].toLowerCase().contains("sessao")) {
                app.newSession(true);
                app.sessionNameField.setText("Sessao 2, edicao e rolagem");
                app.renameSession();
                app.notesArea.setText("Notas editaveis desta sessao. Trocar de sessao preserva parametros, sinal, resultados e log.");
                app.saveSession();
            }
            if (args.length >= 3 && !args[2].isBlank()) {
                for (int i = 0; i < app.tabs.getTabCount(); i++) {
                    if (app.tabs.getTitleAt(i).toLowerCase().contains(args[2].toLowerCase())) {
                        app.tabs.setSelectedIndex(i);
                    }
                }
            }
            app.root.setSize(1440, 920);
            app.root.validate();
            layoutAll(app.root);
            app.root.validate();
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
            frame.setMinimumSize(new Dimension(860, 600));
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
