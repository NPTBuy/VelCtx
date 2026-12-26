"use strict";

(() => {
  const CLIPBOARD_WARN_BYTES = 5 * 1024 * 1024;
  const i18n = window.VelCtxI18n;
  const { t, formatNumber, formatBytes, formatSkipReason, formatSecretType, formatBackendError } =
    i18n;

  const tauriCore = window.__TAURI__?.core;
  const tauriDialog = window.__TAURI__?.dialog;
  const tauriWebview = window.__TAURI__?.webview;

  const PRESET_KEYS = {
    all: { labelKey: "presetAllLabel", descKey: "presetAllDesc" },
    web: { labelKey: "presetWebLabel", descKey: "presetWebDesc" },
    aspnet: { labelKey: "presetAspnetLabel", descKey: "presetAspnetDesc" },
    rust_tauri: { labelKey: "presetRustLabel", descKey: "presetRustDesc" },
    flutter_dart: { labelKey: "presetFlutterLabel", descKey: "presetFlutterDesc" },
  };

  const COMPACT_SUMMARY_KEYS = {
    raw: "compactSummaryRaw",
    basic: "compactSummaryBasic",
    medium: "compactSummaryMedium",
    ultra: "compactSummaryUltra",
  };

  const state = {
    sourceRoots: [],
    rootInfos: [],
    files: [],
    skipped: [],
    selectedPaths: new Set(),
    collapsedDirs: new Set(),
    activeTab: "tree",
    filterText: "",
    activePreviewFile: null,
    activePreviewData: null,
    previewView: "compacted",
    tokenEstimate: null,
    isEstimating: false,
    estimateTimer: null,
    estimateToken: 0,
    saveConfigTimer: null,
    pendingAction: null,
    lastStatus: null, // { key, params, kind }
    lastError: null,  // { key, params }
    isScanning: false,
    isExporting: false,
    scanToken: 0,
    previewToken: 0,
    options: {
      language: i18n.getCachedLang(),
      format: "txt",
      compactMode: "basic",
      respectGitignore: true,
      lineNumbers: false,
      includeBinaryInTree: false,
      secretGuardEnabled: true,
      maxFileSizeKb: 500,
      activePreset: "all",
      extraExcludeDirs: [],
      extraExtensions: [],
    },
  };

  const el = {
    dropOverlay: document.getElementById("drop-overlay"),
    btnAddFolder: document.getElementById("btn-add-folder"),
    btnEmptyAdd: document.getElementById("btn-empty-add"),
    btnRescan: document.getElementById("btn-rescan"),
    btnClearRoots: document.getElementById("btn-clear-roots"),
    btnSettings: document.getElementById("btn-settings"),
    btnLangVi: document.getElementById("btn-lang-vi"),
    btnLangEn: document.getElementById("btn-lang-en"),
    activePresetPill: document.getElementById("active-preset-pill"),
    sourcesEmpty: document.getElementById("sources-empty"),
    sourcesList: document.getElementById("sources-list"),
    errorBanner: document.getElementById("error-banner"),
    errorBannerText: document.getElementById("error-banner-text"),
    btnDismissError: document.getElementById("btn-dismiss-error"),
    tabTree: document.getElementById("tab-tree"),
    tabHeavy: document.getElementById("tab-heavy"),
    tabSkipped: document.getElementById("tab-skipped"),
    tabTreeCount: document.getElementById("tab-tree-count"),
    tabHeavyCount: document.getElementById("tab-heavy-count"),
    tabSkippedCount: document.getElementById("tab-skipped-count"),
    panelTree: document.getElementById("panel-tree"),
    panelHeavy: document.getElementById("panel-heavy"),
    panelSkipped: document.getElementById("panel-skipped"),
    heavyEmpty: document.getElementById("heavy-empty"),
    heavyList: document.getElementById("heavy-list"),
    filterInput: document.getElementById("filter-input"),
    btnClearFilter: document.getElementById("btn-clear-filter"),
    treeBulkActions: document.getElementById("tree-bulk-actions"),
    btnSelectAll: document.getElementById("btn-select-all"),
    btnDeselectAll: document.getElementById("btn-deselect-all"),
    treeLoading: document.getElementById("tree-loading"),
    treeEmptyInitial: document.getElementById("tree-empty-initial"),
    treeEmptyFiltered: document.getElementById("tree-empty-filtered"),
    treeEmptyScanned: document.getElementById("tree-empty-scanned"),
    btnEmptyResetFilter: document.getElementById("btn-empty-reset-filter"),
    treeRoot: document.getElementById("tree-root"),
    skippedEmpty: document.getElementById("skipped-empty"),
    skippedList: document.getElementById("skipped-list"),
    formatRadios: Array.from(document.querySelectorAll('input[name="export-format"]')),
    compactRadios: Array.from(document.querySelectorAll('input[name="compact-mode"]')),
    btnCompactHelp: document.getElementById("btn-compact-help"),
    compactSummary: document.getElementById("compact-summary"),
    optGitignore: document.getElementById("opt-gitignore"),
    optLineNumbers: document.getElementById("opt-line-numbers"),
    optBinaryTree: document.getElementById("opt-binary-tree"),
    optSecretGuard: document.getElementById("opt-secret-guard"),
    optMaxKb: document.getElementById("opt-max-kb"),
    previewPath: document.getElementById("preview-path"),
    previewMeta: document.getElementById("preview-meta"),
    previewModeBar: document.getElementById("preview-mode-bar"),
    btnPreviewRaw: document.getElementById("btn-preview-raw"),
    btnPreviewCompacted: document.getElementById("btn-preview-compacted"),
    previewSaving: document.getElementById("preview-saving"),
    previewEmpty: document.getElementById("preview-empty"),
    previewLoading: document.getElementById("preview-loading"),
    previewError: document.getElementById("preview-error"),
    previewErrorDesc: document.getElementById("preview-error-desc"),
    previewCode: document.getElementById("preview-code"),
    previewCodeInner: document.getElementById("preview-code-inner"),
    statFiles: document.getElementById("stat-files"),
    statSize: document.getElementById("stat-size"),
    statTokens: document.getElementById("stat-tokens"),
    statusMessage: document.getElementById("status-message"),
    btnCopy: document.getElementById("btn-copy"),
    btnSave: document.getElementById("btn-save"),
    confirmDialog: document.getElementById("confirm-large-dialog"),
    confirmBody: document.getElementById("confirm-large-body"),
    btnConfirmCancel: document.getElementById("btn-confirm-cancel"),
    btnConfirmCopy: document.getElementById("btn-confirm-copy"),
    helpDialog: document.getElementById("compact-help-dialog"),
    btnHelpClose: document.getElementById("btn-help-close"),
    btnHelpCloseX: document.getElementById("btn-help-close-x"),
    helpLevels: Array.from(document.querySelectorAll(".help-level")),
    secretDialog: document.getElementById("secret-guard-dialog"),
    secretIntro: document.getElementById("secret-guard-intro"),
    secretFindingsList: document.getElementById("secret-findings-list"),
    btnSecretCloseX: document.getElementById("btn-secret-close-x"),
    btnSecretCancel: document.getElementById("btn-secret-cancel"),
    btnSecretExclude: document.getElementById("btn-secret-exclude"),
    btnSecretRedact: document.getElementById("btn-secret-redact"),
    settingsDialog: document.getElementById("settings-dialog"),
    btnSettingsCloseX: document.getElementById("btn-settings-close-x"),
    btnSettingsReset: document.getElementById("btn-settings-reset"),
    btnSettingsCancel: document.getElementById("btn-settings-cancel"),
    btnSettingsSave: document.getElementById("btn-settings-save"),
    setLanguage: document.getElementById("set-language"),
    setPreset: document.getElementById("set-preset"),
    setPresetDesc: document.getElementById("set-preset-desc"),
    setExtraDirs: document.getElementById("set-extra-dirs"),
    setExtraExts: document.getElementById("set-extra-exts"),
  };

  function invoke(cmd, args) {
    if (!tauriCore || typeof tauriCore.invoke !== "function") {
      return Promise.reject(new Error(t("errTauriOnly")));
    }
    return tauriCore.invoke(cmd, args);
  }

  function resolveMessage(key, params) {
    if (!key) return "";
    const resolved = {};
    if (params) {
      for (const [k, v] of Object.entries(params)) {
        if (k === "rawErr") {
          resolved.detail = formatBackendError(v);
        } else if (k === "redactedBool") {
          resolved.redact = v ? t("statusRedactedTag") : "";
        } else if (k === "sizeBytes") {
          resolved.size = formatBytes(v);
        } else if (typeof v === "number") {
          resolved[k] = formatNumber(v);
        } else {
          resolved[k] = v;
        }
      }
    }
    return t(key, resolved);
  }

  function renderErrorBanner() {
    if (!state.lastError) {
      el.errorBanner.hidden = true;
      el.errorBannerText.textContent = "";
      return;
    }
    el.errorBannerText.textContent = resolveMessage(
      state.lastError.key,
      state.lastError.params
    );
    el.errorBanner.hidden = false;
  }

  function renderStatusLine() {
    el.statusMessage.classList.remove("is-success", "is-error");
    if (!state.lastStatus) {
      el.statusMessage.textContent = "";
      return;
    }
    el.statusMessage.textContent = resolveMessage(
      state.lastStatus.key,
      state.lastStatus.params
    );
    if (state.lastStatus.kind === "success") el.statusMessage.classList.add("is-success");
    if (state.lastStatus.kind === "error") el.statusMessage.classList.add("is-error");
  }

  function showError(key, params) {
    state.lastError = { key, params };
    state.lastStatus = { key, params, kind: "error" };
    renderErrorBanner();
    renderStatusLine();
  }

  function hideError() {
    state.lastError = null;
    renderErrorBanner();
  }

  function setStatus(key, params = null, kind = "normal") {
    state.lastStatus = key ? { key, params, kind } : null;
    renderStatusLine();
  }

  function getFilteredFiles() {
    const q = state.filterText.trim().toLowerCase();
    if (!q) return state.files;
    return state.files.filter((f) => f.displayPath.toLowerCase().includes(q));
  }

  function getFilteredSkipped() {
    const q = state.filterText.trim().toLowerCase();
    if (!q) return state.skipped;
    return state.skipped.filter(
      (s) =>
        s.displayPath.toLowerCase().includes(q) ||
        formatSkipReason(s).toLowerCase().includes(q)
    );
  }

  function buildTreeModel(files) {
    const root = { key: "", name: "", dirs: new Map(), files: [] };

    for (const file of files) {
      const parts = file.displayPath.split(/[\\/]/).filter(Boolean);
      let cursor = root;
      let prefix = "";
      for (let i = 0; i < parts.length - 1; i++) {
        const seg = parts[i];
        prefix = prefix ? `${prefix}\\${seg}` : seg;
        const mapKey = seg.toLowerCase();
        let next = cursor.dirs.get(mapKey);
        if (!next) {
          next = { key: prefix, name: seg, dirs: new Map(), files: [] };
          cursor.dirs.set(mapKey, next);
        }
        cursor = next;
      }
      cursor.files.push({
        file,
        name: parts[parts.length - 1] || file.displayPath,
      });
    }

    function annotate(node) {
      const dirList = Array.from(node.dirs.values()).sort((a, b) =>
        a.name.localeCompare(b.name, undefined, { sensitivity: "base" })
      );
      node.sortedDirs = dirList;
      node.files.sort((a, b) =>
        a.name.localeCompare(b.name, undefined, { sensitivity: "base" })
      );

      let total = 0;
      let checked = 0;
      const descendantPaths = [];

      for (const dir of dirList) {
        const sub = annotate(dir);
        total += sub.total;
        checked += sub.checked;
        for (const p of sub.descendantPaths) descendantPaths.push(p);
      }
      for (const item of node.files) {
        total += 1;
        if (state.selectedPaths.has(item.file.fullPath)) checked += 1;
        descendantPaths.push(item.file.fullPath);
      }

      node.totalCount = total;
      node.checkedCount = checked;
      node.descendantPaths = descendantPaths;
      return { total, checked, descendantPaths };
    }

    annotate(root);
    return root;
  }

  function renderSources() {
    const hasRoots = state.sourceRoots.length > 0;
    el.btnRescan.disabled = !hasRoots || state.isScanning;
    el.btnClearRoots.disabled = !hasRoots || state.isScanning;
    el.sourcesEmpty.hidden = hasRoots;
    el.sourcesList.hidden = !hasRoots;

    if (!hasRoots) {
      el.sourcesList.innerHTML = "";
      return;
    }

    const displayItems =
      state.rootInfos.length === state.sourceRoots.length
        ? state.rootInfos
        : state.sourceRoots.map((p) => ({ path: p, label: p, useFullPath: true }));

    const frag = document.createDocumentFragment();
    displayItems.forEach((root, idx) => {
      const li = document.createElement("li");
      li.className = "source-chip";
      li.title = root.path;

      const label = document.createElement("span");
      label.className = "source-chip-label";
      label.textContent = root.useFullPath ? root.path : root.label;

      const removeBtn = document.createElement("button");
      removeBtn.type = "button";
      removeBtn.className = "source-chip-remove";
      removeBtn.textContent = "×";
      removeBtn.setAttribute("aria-label", t("ariaRemoveSource", { path: root.path }));
      removeBtn.addEventListener("click", () => removeSourceRoot(idx));

      li.append(label, removeBtn);
      frag.appendChild(li);
    });

    el.sourcesList.innerHTML = "";
    el.sourcesList.appendChild(frag);
  }

  function renderTree() {
    const filtered = getFilteredFiles();
    const hasRoots = state.sourceRoots.length > 0;
    const hasFiles = state.files.length > 0;

    el.tabTreeCount.textContent = formatNumber(state.files.length);
    el.btnSelectAll.disabled = filtered.length === 0 || state.isScanning;
    el.btnDeselectAll.disabled = filtered.length === 0 || state.isScanning;

    el.treeLoading.hidden = !state.isScanning;
    el.treeEmptyInitial.hidden = state.isScanning || hasRoots;
    el.treeEmptyScanned.hidden = state.isScanning || !hasRoots || hasFiles;
    el.treeEmptyFiltered.hidden =
      state.isScanning || !hasFiles || filtered.length > 0;
    el.treeRoot.hidden = state.isScanning || filtered.length === 0;

    if (state.isScanning || filtered.length === 0) {
      el.treeRoot.innerHTML = "";
      return;
    }

    const model = buildTreeModel(filtered);
    const frag = document.createDocumentFragment();
    const autoExpand = state.filterText.trim().length > 0;

    function renderNode(node, depth) {
      for (const dir of node.sortedDirs) {
        const collapsed = !autoExpand && state.collapsedDirs.has(dir.key);

        const row = document.createElement("div");
        row.className = "tree-row";
        row.setAttribute("role", "treeitem");
        row.setAttribute("aria-expanded", String(!collapsed));
        row.style.paddingLeft = `${6 + depth * 14}px`;

        const toggleBtn = document.createElement("button");
        toggleBtn.type = "button";
        toggleBtn.className = "tree-toggle";
        toggleBtn.setAttribute("aria-expanded", String(!collapsed));
        toggleBtn.setAttribute(
          "aria-label",
          t(collapsed ? "ariaExpandDir" : "ariaCollapseDir", { name: dir.name })
        );
        toggleBtn.innerHTML =
          '<svg width="10" height="10" viewBox="0 0 10 10" fill="none" aria-hidden="true"><path d="M2 3.5L5 6.5L8 3.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="square"/></svg>';
        toggleBtn.addEventListener("click", () => {
          if (state.collapsedDirs.has(dir.key)) {
            state.collapsedDirs.delete(dir.key);
          } else {
            state.collapsedDirs.add(dir.key);
          }
          renderTree();
        });

        const cb = document.createElement("input");
        cb.type = "checkbox";
        cb.className = "tree-checkbox";
        cb.checked = dir.checkedCount === dir.totalCount && dir.totalCount > 0;
        cb.indeterminate = dir.checkedCount > 0 && dir.checkedCount < dir.totalCount;
        cb.setAttribute("aria-label", t("ariaSelectDir", { name: dir.name }));
        cb.addEventListener("change", () => {
          const check = cb.checked;
          for (const fullPath of dir.descendantPaths) {
            if (check) state.selectedPaths.add(fullPath);
            else state.selectedPaths.delete(fullPath);
          }
          renderTree();
          updateMetrics();
        });

        const labelBtn = document.createElement("button");
        labelBtn.type = "button";
        labelBtn.className = "tree-label-btn tree-dir-label";
        labelBtn.textContent = dir.name;
        labelBtn.title = dir.key;
        labelBtn.addEventListener("click", () => toggleBtn.click());

        const meta = document.createElement("span");
        meta.className = "tree-meta";
        meta.textContent = `${dir.checkedCount}/${dir.totalCount}`;

        row.append(toggleBtn, cb, labelBtn, meta);
        frag.appendChild(row);

        if (!collapsed) {
          renderNode(dir, depth + 1);
        }
      }

      for (const item of node.files) {
        const f = item.file;
        const row = document.createElement("div");
        row.className = "tree-row";
        row.setAttribute("role", "treeitem");
        if (state.activePreviewFile && state.activePreviewFile.fullPath === f.fullPath) {
          row.classList.add("is-selected");
        }
        row.style.paddingLeft = `${6 + depth * 14}px`;

        const spacer = document.createElement("span");
        spacer.className = "tree-spacer";
        spacer.setAttribute("aria-hidden", "true");

        const cb = document.createElement("input");
        cb.type = "checkbox";
        cb.className = "tree-checkbox";
        cb.checked = state.selectedPaths.has(f.fullPath);
        cb.setAttribute("aria-label", t("ariaSelectFile", { path: f.displayPath }));
        cb.addEventListener("change", () => {
          if (cb.checked) state.selectedPaths.add(f.fullPath);
          else state.selectedPaths.delete(f.fullPath);
          renderTree();
          updateMetrics();
        });

        const labelBtn = document.createElement("button");
        labelBtn.type = "button";
        labelBtn.className = "tree-label-btn";
        labelBtn.textContent = item.name;
        labelBtn.title = f.displayPath;
        labelBtn.addEventListener("click", () => openPreview(f));

        const meta = document.createElement("span");
        meta.className = "tree-meta";
        meta.textContent = formatBytes(f.sizeBytes);

        row.append(spacer, cb, labelBtn, meta);
        frag.appendChild(row);
      }
    }

    renderNode(model, 0);
    el.treeRoot.innerHTML = "";
    el.treeRoot.appendChild(frag);
  }

  function renderHeavyFiles() {
    const q = state.filterText.trim().toLowerCase();
    const selectedAll = getSelectedFileEntries();
    const totalSelectedBytes = selectedAll.reduce((sum, f) => sum + f.sizeBytes, 0);

    const matching = q
      ? selectedAll.filter((f) => f.displayPath.toLowerCase().includes(q))
      : selectedAll;

    const top15 = matching
      .slice()
      .sort((a, b) => b.sizeBytes - a.sizeBytes || b.charCount - a.charCount)
      .slice(0, 15);

    el.tabHeavyCount.textContent = formatNumber(top15.length);
    el.heavyEmpty.hidden = top15.length > 0;
    el.heavyList.hidden = top15.length === 0;

    if (top15.length === 0) {
      el.heavyList.innerHTML = "";
      return;
    }

    const frag = document.createDocumentFragment();
    for (const f of top15) {
      const li = document.createElement("li");
      li.className = "heavy-item";
      if (state.activePreviewFile && state.activePreviewFile.fullPath === f.fullPath) {
        li.classList.add("is-selected");
      }

      const parts = f.displayPath.split(/[\\/]/);
      const baseName = parts[parts.length - 1] || f.displayPath;
      const pct =
        totalSelectedBytes > 0 ? ((f.sizeBytes / totalSelectedBytes) * 100).toFixed(1) : "0.0";

      const mainBtn = document.createElement("button");
      mainBtn.type = "button";
      mainBtn.className = "heavy-main";
      mainBtn.title = f.displayPath;
      mainBtn.addEventListener("click", () => openPreview(f));

      const nameSpan = document.createElement("span");
      nameSpan.className = "heavy-name";
      nameSpan.textContent = baseName;

      const pathSpan = document.createElement("span");
      pathSpan.className = "heavy-path";
      pathSpan.textContent = f.displayPath;

      mainBtn.append(nameSpan, pathSpan);

      const right = document.createElement("div");
      right.className = "heavy-right";

      const sizeSpan = document.createElement("span");
      sizeSpan.className = "tree-meta";
      sizeSpan.textContent = formatBytes(f.sizeBytes);

      const shareSpan = document.createElement("span");
      shareSpan.className = "heavy-share";
      shareSpan.textContent = `${pct}%`;

      const uncheckBtn = document.createElement("button");
      uncheckBtn.type = "button";
      uncheckBtn.className = "btn-uncheck";
      uncheckBtn.textContent = t("btnUncheck");
      uncheckBtn.setAttribute("aria-label", t("ariaUncheckFile", { path: f.displayPath }));
      uncheckBtn.addEventListener("click", () => {
        state.selectedPaths.delete(f.fullPath);
        renderTree();
        renderHeavyFiles();
        updateMetrics();
      });

      right.append(sizeSpan, shareSpan, uncheckBtn);
      li.append(mainBtn, right);
      frag.appendChild(li);
    }

    el.heavyList.innerHTML = "";
    el.heavyList.appendChild(frag);
  }

  function renderSkipped() {
    const filtered = getFilteredSkipped();
    el.tabSkippedCount.textContent = formatNumber(state.skipped.length);
    el.skippedEmpty.hidden = filtered.length > 0;
    el.skippedList.hidden = filtered.length === 0;

    if (filtered.length === 0) {
      el.skippedList.innerHTML = "";
      return;
    }

    const frag = document.createDocumentFragment();
    for (const item of filtered) {
      const li = document.createElement("li");
      li.className = "skipped-item";

      const pathSpan = document.createElement("span");
      pathSpan.className = "skipped-path";
      pathSpan.textContent = item.displayPath;
      pathSpan.title = item.fullPath;

      const right = document.createElement("span");
      right.className = "skipped-right";

      const sizeSpan = document.createElement("span");
      sizeSpan.className = "tree-meta";
      sizeSpan.textContent = formatBytes(item.sizeBytes);

      const tag = document.createElement("span");
      tag.className = `reason-tag kind-${item.kind}`;
      tag.textContent = formatSkipReason(item);

      right.append(sizeSpan, tag);
      li.append(pathSpan, right);
      frag.appendChild(li);
    }

    el.skippedList.innerHTML = "";
    el.skippedList.appendChild(frag);
  }

  function getSelectedFileEntries() {
    return state.files.filter((f) => state.selectedPaths.has(f.fullPath));
  }

  function computeSelectedTotals() {
    let count = 0;
    let totalBytes = 0;
    let totalChars = 0;
    for (const f of state.files) {
      if (state.selectedPaths.has(f.fullPath)) {
        count += 1;
        totalBytes += f.sizeBytes;
        totalChars += f.charCount;
      }
    }
    return { count, totalBytes, totalChars };
  }

  function renderCompactSummary() {
    const mode = state.options.compactMode;
    const summaryKey = COMPACT_SUMMARY_KEYS[mode] || COMPACT_SUMMARY_KEYS.basic;
    el.compactSummary.textContent = t(summaryKey);

    if (state.options.lineNumbers && (mode === "medium" || mode === "ultra")) {
      const note = document.createElement("span");
      note.className = "compact-summary-note";
      note.textContent = t("compactLineNumNote");
      el.compactSummary.appendChild(note);
    }
  }

  function syncHelpDialogHighlight() {
    const current = state.options.compactMode;
    for (const card of el.helpLevels) {
      const isCurrent = card.dataset.mode === current;
      card.classList.toggle("is-current", isCurrent);
      const badge = card.querySelector(".help-active-badge");
      if (badge) badge.hidden = !isCurrent;
    }
  }

  function renderMetricsDisplay() {
    const { count, totalBytes, totalChars } = computeSelectedTotals();
    const rawTokens = Math.round(totalChars / 4);

    el.statFiles.textContent = t("metricFilesCount", { count: formatNumber(count) });

    if (count === 0) {
      el.statSize.textContent = "0 KB";
      el.statTokens.textContent = "~0";
    } else if (state.options.compactMode === "raw") {
      el.statSize.textContent = formatBytes(totalBytes);
      el.statTokens.textContent = `~${formatNumber(rawTokens)}`;
    } else if (state.tokenEstimate) {
      const est = state.tokenEstimate;
      el.statSize.textContent = formatBytes(est.compactedBytes);
      el.statTokens.textContent = "";
      el.statTokens.append(
        document.createTextNode(
          t("metricTokensCompact", {
            raw: formatNumber(est.rawTokens),
            compacted: formatNumber(est.compactedTokens),
          })
        )
      );
      const pct = document.createElement("span");
      pct.className = "token-saved";
      pct.textContent = `(-${est.savedPercent}%)`;
      el.statTokens.appendChild(pct);
    } else if (state.isEstimating) {
      el.statSize.textContent = formatBytes(totalBytes);
      el.statTokens.textContent = t("metricEstimating", {
        raw: formatNumber(rawTokens),
      });
    } else {
      el.statSize.textContent = formatBytes(totalBytes);
      el.statTokens.textContent = `~${formatNumber(rawTokens)}`;
    }

    const canExport = count > 0 && !state.isScanning && !state.isExporting;
    el.btnCopy.disabled = !canExport;
    el.btnSave.disabled = !canExport;
  }

  function scheduleTokenEstimate() {
    if (state.estimateTimer) {
      clearTimeout(state.estimateTimer);
      state.estimateTimer = null;
    }

    const selected = getSelectedFileEntries();
    if (selected.length === 0 || state.options.compactMode === "raw") {
      state.estimateToken += 1;
      state.tokenEstimate = null;
      state.isEstimating = false;
      renderMetricsDisplay();
      return;
    }

    state.tokenEstimate = null;
    state.isEstimating = true;
    renderMetricsDisplay();

    const token = ++state.estimateToken;
    const mode = state.options.compactMode;
    const entries = selected.map((f) => ({
      fullPath: f.fullPath,
      displayPath: f.displayPath,
    }));

    state.estimateTimer = setTimeout(async () => {
      state.estimateTimer = null;
      try {
        const res = await invoke("estimate_bundle_tokens", {
          files: entries,
          compactMode: mode,
        });
        if (token !== state.estimateToken) return;
        state.tokenEstimate = res;
        state.isEstimating = false;
        renderMetricsDisplay();
      } catch (_err) {
        if (token !== state.estimateToken) return;
        state.isEstimating = false;
        renderMetricsDisplay();
      }
    }, 120);
  }

  function updateMetrics() {
    renderMetricsDisplay();
    renderHeavyFiles();
    scheduleTokenEstimate();
  }

  function formatWithLineNumbers(text) {
    if (!text) return "";
    const lines = text.split("\n");
    const width = String(lines.length).length;
    return lines
      .map((line, i) => `${String(i + 1).padStart(width, " ")} | ${line}`)
      .join("\n");
  }

  function renderPreviewText() {
    const data = state.activePreviewData;
    const file = state.activePreviewFile;
    if (!data || !file) {
      if (!file) {
        el.previewPath.textContent = t("previewDefaultTitle");
      }
      return;
    }

    const showingCompacted =
      state.options.compactMode !== "raw" && state.previewView === "compacted";
    const text = showingCompacted ? data.compactedContent : data.rawContent;
    const lineCount = showingCompacted ? data.compactedLines : data.rawLines;
    const trunc = data.truncated ? t("previewTruncated") : "";

    el.previewMeta.textContent = t("previewMeta", {
      lines: formatNumber(lineCount),
      size: formatBytes(file.sizeBytes),
      trunc,
    });
    el.previewCodeInner.textContent = state.options.lineNumbers
      ? formatWithLineNumbers(text)
      : text;

    const showToggle = state.options.compactMode !== "raw";
    el.previewModeBar.hidden = !showToggle;
    if (showToggle) {
      el.btnPreviewRaw.classList.toggle("is-active", !showingCompacted);
      el.btnPreviewRaw.setAttribute("aria-pressed", String(!showingCompacted));
      el.btnPreviewCompacted.classList.toggle("is-active", showingCompacted);
      el.btnPreviewCompacted.setAttribute("aria-pressed", String(showingCompacted));
      el.previewSaving.textContent = data.savedPercent > 0 ? `-${data.savedPercent}%` : "0%";
      el.previewSaving.classList.toggle("has-saving", data.savedPercent > 0);
    }
  }

  function resetPreview() {
    state.activePreviewFile = null;
    state.activePreviewData = null;
    el.previewPath.textContent = t("previewDefaultTitle");
    el.previewMeta.textContent = "";
    el.previewModeBar.hidden = true;
    el.previewEmpty.hidden = false;
    el.previewLoading.hidden = true;
    el.previewError.hidden = true;
    el.previewCode.hidden = true;
    el.previewCodeInner.textContent = "";
  }

  async function openPreview(file) {
    state.activePreviewFile = file;
    state.activePreviewData = null;
    renderTree();
    renderHeavyFiles();

    const token = ++state.previewToken;
    el.previewPath.textContent = file.displayPath;
    el.previewPath.title = file.fullPath;
    el.previewMeta.textContent = formatBytes(file.sizeBytes);
    el.previewModeBar.hidden = true;
    el.previewEmpty.hidden = true;
    el.previewError.hidden = true;
    el.previewCode.hidden = true;
    el.previewLoading.hidden = false;

    try {
      const res = await invoke("read_file_preview", {
        path: file.fullPath,
        displayPath: file.displayPath,
        compactMode: state.options.compactMode,
        maxChars: 200000,
      });
      if (token !== state.previewToken) return;

      state.activePreviewData = res;
      renderPreviewText();
      el.previewLoading.hidden = true;
      el.previewCode.hidden = false;
    } catch (err) {
      if (token !== state.previewToken) return;
      el.previewLoading.hidden = true;
      el.previewErrorDesc.textContent = formatBackendError(err);
      el.previewError.hidden = false;
    }
  }

  async function rescan(preserveSelection = false) {
    hideError();
    if (state.sourceRoots.length === 0) {
      state.rootInfos = [];
      state.files = [];
      state.skipped = [];
      state.selectedPaths.clear();
      renderSources();
      renderTree();
      renderHeavyFiles();
      renderSkipped();
      resetPreview();
      updateMetrics();
      setStatus(null);
      return;
    }

    const token = ++state.scanToken;
    const prevSelected = preserveSelection ? new Set(state.selectedPaths) : null;
    const prevKnown = preserveSelection
      ? new Set(state.files.map((f) => f.fullPath))
      : null;

    state.isScanning = true;
    renderSources();
    renderTree();
    updateMetrics();
    setStatus("statusScanning");

    try {
      const res = await invoke("scan_sources", {
        roots: state.sourceRoots,
        respectGitignore: state.options.respectGitignore,
        maxFileSizeKb: state.options.maxFileSizeKb,
        activePreset: state.options.activePreset,
        extraExcludeDirs: state.options.extraExcludeDirs,
        extraExtensions: state.options.extraExtensions,
      });
      if (token !== state.scanToken) return;

      state.rootInfos = res.roots;
      state.sourceRoots = res.roots.map((r) => r.path);
      state.files = res.files;
      state.skipped = res.skipped;

      const nextSelected = new Set();
      for (const f of res.files) {
        if (!prevSelected || !prevKnown.has(f.fullPath) || prevSelected.has(f.fullPath)) {
          nextSelected.add(f.fullPath);
        }
      }
      state.selectedPaths = nextSelected;

      if (
        state.activePreviewFile &&
        !res.files.some((f) => f.fullPath === state.activePreviewFile.fullPath)
      ) {
        resetPreview();
      }

      state.isScanning = false;
      renderSources();
      renderTree();
      renderSkipped();
      updateMetrics();
      setStatus("statusScanned", {
        files: res.files.length,
        skipped: res.skipped.length,
      });
    } catch (err) {
      if (token !== state.scanToken) return;
      state.isScanning = false;
      renderSources();
      renderTree();
      updateMetrics();
      showError("errScanFail", { rawErr: err });
    }
  }

  async function addSourceFolders(newPaths) {
    const existingLower = new Set(state.sourceRoots.map((p) => p.toLowerCase()));
    let added = 0;
    for (const p of newPaths) {
      if (!p || typeof p !== "string") continue;
      const key = p.toLowerCase();
      if (!existingLower.has(key)) {
        existingLower.add(key);
        state.sourceRoots.push(p);
        added += 1;
      }
    }
    if (added > 0) {
      await rescan(true);
    } else if (newPaths.length > 0) {
      setStatus("statusDuplicateFolder");
    }
  }

  async function removeSourceRoot(index) {
    state.sourceRoots.splice(index, 1);
    await rescan(true);
  }

  async function openFolderPicker() {
    if (!tauriDialog || typeof tauriDialog.open !== "function") {
      showError("errOpenDialogOnly");
      return;
    }
    try {
      const picked = await tauriDialog.open({
        directory: true,
        multiple: true,
        title: t("dialogOpenFolderTitle"),
      });
      if (!picked) return;
      const paths = Array.isArray(picked) ? picked : [picked];
      await addSourceFolders(paths);
    } catch (err) {
      showError("errOpenDialogFail", { rawErr: err });
    }
  }

  function buildExportRequest(redactSecrets = false) {
    const selectedFiles = getSelectedFileEntries().map((f) => ({
      fullPath: f.fullPath,
      displayPath: f.displayPath,
    }));
    const binaryDisplayPaths = state.skipped
      .filter((s) => s.kind === "binary")
      .map((s) => s.displayPath);

    return {
      format: state.options.format,
      files: selectedFiles,
      binaryDisplayPaths,
      includeTree: true,
      includeBinaryInTree: state.options.includeBinaryInTree,
      lineNumbers: state.options.lineNumbers,
      compactMode: state.options.compactMode,
      redactSecrets,
    };
  }

  function renderSecretFindingsList(findings) {
    const uniqueFiles = new Set(findings.map((f) => f.fullPath));
    el.secretIntro.textContent = t("secretIntro", {
      findings: formatNumber(findings.length),
      files: formatNumber(uniqueFiles.size),
    });

    const frag = document.createDocumentFragment();
    for (const item of findings) {
      const li = document.createElement("li");
      li.className = "finding-item";

      const loc = document.createElement("span");
      loc.className = "finding-loc";
      loc.title = t("secretLocTitle", {
        path: item.displayPath,
        line: formatNumber(item.lineNumber),
      });
      loc.append(document.createTextNode(`${item.displayPath} `));
      const lineSpan = document.createElement("span");
      lineSpan.className = "finding-line";
      lineSpan.textContent = `:${item.lineNumber}`;
      loc.appendChild(lineSpan);

      const right = document.createElement("span");
      right.className = "finding-right";

      const preview = document.createElement("span");
      preview.className = "finding-preview";
      preview.textContent = item.maskedPreview;

      const typeTag = document.createElement("span");
      typeTag.className = "finding-type";
      typeTag.textContent = formatSecretType(item.secretType);

      right.append(preview, typeTag);
      li.append(loc, right);
      frag.appendChild(li);
    }

    el.secretFindingsList.innerHTML = "";
    el.secretFindingsList.appendChild(frag);
  }

  function openSecretGuardDialog(actionKind, findings, triggerEl) {
    state.pendingAction = { kind: actionKind, findings, triggerEl };
    renderSecretFindingsList(findings);
    el.secretDialog.showModal();
  }

  function closeSecretGuardDialog() {
    const trigger = state.pendingAction?.triggerEl || null;
    state.pendingAction = null;
    if (el.secretDialog.open) el.secretDialog.close();
    if (trigger) trigger.focus();
  }

  async function runSecretGuardGate(actionKind, triggerEl, proceedFn) {
    if (!state.options.secretGuardEnabled) {
      await proceedFn(false);
      return;
    }

    const entries = getSelectedFileEntries().map((f) => ({
      fullPath: f.fullPath,
      displayPath: f.displayPath,
    }));
    if (entries.length === 0) return;

    state.isExporting = true;
    renderMetricsDisplay();
    setStatus("statusSecretScanning");

    try {
      const findings = await invoke("scan_secrets", { files: entries });
      state.isExporting = false;
      renderMetricsDisplay();

      if (findings.length > 0) {
        setStatus("statusSecretFound", { count: findings.length }, "error");
        openSecretGuardDialog(actionKind, findings, triggerEl);
        return;
      }

      await proceedFn(false);
    } catch (err) {
      state.isExporting = false;
      renderMetricsDisplay();
      showError("errSecretScanFail", { rawErr: err });
    }
  }

  async function executeCopyClipboard(redactSecrets = false) {
    hideError();
    state.isExporting = true;
    renderMetricsDisplay();
    setStatus("statusCopying");

    try {
      const stats = await invoke("copy_bundle_to_clipboard", {
        request: buildExportRequest(redactSecrets),
      });
      setStatus(
        "statusCopied",
        {
          count: stats.fileCount,
          sizeBytes: stats.bytesWritten,
          redactedBool: redactSecrets,
        },
        "success"
      );
    } catch (err) {
      showError("errCopyFail", { rawErr: err });
    } finally {
      state.isExporting = false;
      renderMetricsDisplay();
    }
  }

  function checkSizeAndCopy(redactSecrets = false) {
    const { totalBytes, count } = computeSelectedTotals();
    if (count === 0) return;

    const effectiveBytes =
      state.options.compactMode !== "raw" && state.tokenEstimate
        ? state.tokenEstimate.compactedBytes
        : totalBytes;

    if (effectiveBytes > CLIPBOARD_WARN_BYTES) {
      el.confirmDialog.dataset.redact = redactSecrets ? "1" : "0";
      el.confirmBody.textContent = t("dialogConfirmLargeBody", {
        size: formatBytes(effectiveBytes),
      });
      el.confirmDialog.showModal();
      return;
    }

    executeCopyClipboard(redactSecrets);
  }

  function handleCopyClick() {
    const { count } = computeSelectedTotals();
    if (count === 0 || state.isScanning || state.isExporting) return;
    runSecretGuardGate("copy", el.btnCopy, (redact) => checkSizeAndCopy(redact));
  }

  async function executeSaveFile(redactSecrets = false) {
    hideError();
    if (!tauriDialog || typeof tauriDialog.save !== "function") {
      showError("errSaveDialogOnly");
      return;
    }

    const fmt = state.options.format;
    try {
      const defaultPath = await invoke("suggest_output_path", {
        roots: state.sourceRoots,
        format: fmt,
      });

      const filters =
        fmt === "md"
          ? [{ name: "Markdown", extensions: ["md"] }]
          : [{ name: "Text", extensions: ["txt"] }];

      const chosen = await tauriDialog.save({
        title: t("dialogSaveFileTitle"),
        defaultPath,
        filters,
      });
      if (!chosen) return;

      state.isExporting = true;
      renderMetricsDisplay();
      setStatus("statusSaving");

      const stats = await invoke("export_to_file", {
        request: buildExportRequest(redactSecrets),
        outputPath: chosen,
      });

      setStatus(
        "statusSaved",
        {
          count: stats.fileCount,
          sizeBytes: stats.bytesWritten,
          redactedBool: redactSecrets,
          path: chosen,
        },
        "success"
      );
    } catch (err) {
      showError("errSaveFail", { rawErr: err });
    } finally {
      state.isExporting = false;
      renderMetricsDisplay();
    }
  }

  function handleSaveClick() {
    const { count } = computeSelectedTotals();
    if (count === 0 || state.isScanning || state.isExporting) return;
    runSecretGuardGate("save", el.btnSave, (redact) => executeSaveFile(redact));
  }

  function setActiveTab(tab) {
    state.activeTab = tab;
    const tabs = [
      { id: "tree", btn: el.tabTree, panel: el.panelTree },
      { id: "heavy", btn: el.tabHeavy, panel: el.panelHeavy },
      { id: "skipped", btn: el.tabSkipped, panel: el.panelSkipped },
    ];
    for (const item of tabs) {
      const active = item.id === tab;
      item.btn.classList.toggle("is-active", active);
      item.btn.setAttribute("aria-selected", String(active));
      item.panel.hidden = !active;
    }
    el.treeBulkActions.hidden = tab !== "tree";
  }

  function buildConfigPayload() {
    return {
      language: state.options.language,
      defaultFormat: state.options.format,
      compactMode: state.options.compactMode,
      respectGitignore: state.options.respectGitignore,
      lineNumbers: state.options.lineNumbers,
      includeBinaryInTree: state.options.includeBinaryInTree,
      secretGuardEnabled: state.options.secretGuardEnabled,
      maxFileKb: state.options.maxFileSizeKb,
      extraExcludeDirs: state.options.extraExcludeDirs,
      extraExtensions: state.options.extraExtensions,
      activePreset: state.options.activePreset,
    };
  }

  function scheduleSaveConfig() {
    if (!tauriCore || typeof tauriCore.invoke !== "function") return;
    if (state.saveConfigTimer) clearTimeout(state.saveConfigTimer);
    state.saveConfigTimer = setTimeout(() => {
      state.saveConfigTimer = null;
      invoke("save_app_config", { config: buildConfigPayload() }).catch(() => {});
    }, 150);
  }

  function renderPresetIndicator() {
    const key = state.options.activePreset || "all";
    const meta = PRESET_KEYS[key] || PRESET_KEYS.all;
    const isCustom = key !== "all";
    el.activePresetPill.hidden = !isCustom;
    if (isCustom) {
      el.activePresetPill.textContent = t("presetBadge", { label: t(meta.labelKey) });
      el.activePresetPill.title = t(meta.descKey);
    }
  }

  function syncLanguageButtons() {
    const isEn = state.options.language === "en";
    el.btnLangVi.classList.toggle("is-active", !isEn);
    el.btnLangVi.setAttribute("aria-pressed", String(!isEn));
    el.btnLangEn.classList.toggle("is-active", isEn);
    el.btnLangEn.setAttribute("aria-pressed", String(isEn));
    el.setLanguage.value = state.options.language;
  }

  function applyLanguageUi() {
    i18n.applyDomTranslations(document);
    syncLanguageButtons();
    renderPresetIndicator();
    updatePresetDescription();
    renderCompactSummary();
    syncHelpDialogHighlight();
    renderSources();
    renderTree();
    renderHeavyFiles();
    renderSkipped();
    renderMetricsDisplay();
    renderPreviewText();
    renderErrorBanner();
    renderStatusLine();
    if (state.pendingAction && el.secretDialog.open) {
      renderSecretFindingsList(state.pendingAction.findings);
    }
  }

  function changeLanguage(nextLang, persist = true) {
    const normalized = i18n.setLang(nextLang, persist);
    state.options.language = normalized;
    applyLanguageUi();
    if (persist) {
      scheduleSaveConfig();
    }
  }

  function applyConfigToUi(cfg) {
    const lang = i18n.setLang(cfg.language || "vi", true);
    state.options.language = lang;
    state.options.format = cfg.defaultFormat || "txt";
    state.options.compactMode = cfg.compactMode || "basic";
    state.options.respectGitignore = cfg.respectGitignore !== false;
    state.options.lineNumbers = Boolean(cfg.lineNumbers);
    state.options.includeBinaryInTree = Boolean(cfg.includeBinaryInTree);
    state.options.secretGuardEnabled = cfg.secretGuardEnabled !== false;
    state.options.maxFileSizeKb = Number.isFinite(cfg.maxFileKb) ? cfg.maxFileKb : 500;
    state.options.activePreset = cfg.activePreset || "all";
    state.options.extraExcludeDirs = Array.isArray(cfg.extraExcludeDirs)
      ? cfg.extraExcludeDirs
      : [];
    state.options.extraExtensions = Array.isArray(cfg.extraExtensions)
      ? cfg.extraExtensions
      : [];

    for (const r of el.formatRadios) r.checked = r.value === state.options.format;
    for (const r of el.compactRadios) r.checked = r.value === state.options.compactMode;
    el.optGitignore.checked = state.options.respectGitignore;
    el.optLineNumbers.checked = state.options.lineNumbers;
    el.optBinaryTree.checked = state.options.includeBinaryInTree;
    el.optSecretGuard.checked = state.options.secretGuardEnabled;
    el.optMaxKb.value = String(state.options.maxFileSizeKb);

    applyLanguageUi();
  }

  function parseCsvList(raw, stripDot = false) {
    return raw
      .split(",")
      .map((s) => {
        let trimmed = s.trim().toLowerCase();
        if (stripDot) trimmed = trimmed.replace(/^\.+/, "");
        return trimmed;
      })
      .filter(Boolean);
  }

  function updatePresetDescription() {
    const meta = PRESET_KEYS[el.setPreset.value] || PRESET_KEYS.all;
    el.setPresetDesc.textContent = t(meta.descKey);
  }

  function openSettingsDialog() {
    el.setLanguage.value = state.options.language;
    el.setPreset.value = state.options.activePreset;
    el.setExtraDirs.value = state.options.extraExcludeDirs.join(", ");
    el.setExtraExts.value = state.options.extraExtensions.map((e) => `.${e}`).join(", ");
    updatePresetDescription();
    el.settingsDialog.showModal();
  }

  function closeSettingsDialog() {
    if (el.settingsDialog.open) el.settingsDialog.close();
    el.btnSettings.focus();
  }

  async function initConfig() {
    if (!tauriCore || typeof tauriCore.invoke !== "function") return;
    try {
      const cfg = await invoke("load_app_config");
      if (cfg) applyConfigToUi(cfg);
    } catch (_err) {
      // Keep cached language and safe defaults if config load fails
    }
  }

  function setDropHighlight(active) {
    el.dropOverlay.hidden = !active;
  }

  async function setupNativeDragDrop() {
    if (!tauriWebview || typeof tauriWebview.getCurrentWebview !== "function") {
      return;
    }
    try {
      const webview = tauriWebview.getCurrentWebview();
      await webview.onDragDropEvent(async (event) => {
        const payload = event?.payload;
        if (!payload) return;

        if (payload.type === "enter" || payload.type === "over") {
          setDropHighlight(true);
        } else if (payload.type === "leave") {
          setDropHighlight(false);
        } else if (payload.type === "drop") {
          setDropHighlight(false);
          const dropped = Array.isArray(payload.paths) ? payload.paths : [];
          if (dropped.length === 0) return;

          try {
            const res = await invoke("filter_directories", { paths: dropped });
            if (res.dirs.length > 0) {
              await addSourceFolders(res.dirs);
            }
            if (res.ignoredCount > 0 && res.dirs.length === 0) {
              setStatus("statusDropIgnored", { count: res.ignoredCount }, "error");
            }
          } catch (err) {
            showError("errDropFail", { rawErr: err });
          }
        }
      });
    } catch (err) {
      showError("errDropHookFail", { rawErr: err });
    }
  }

  function bindEvents() {
    el.btnAddFolder.addEventListener("click", openFolderPicker);
    el.btnEmptyAdd.addEventListener("click", openFolderPicker);
    el.btnRescan.addEventListener("click", () => rescan(true));
    el.btnClearRoots.addEventListener("click", () => {
      state.sourceRoots = [];
      rescan(false);
    });
    el.btnSettings.addEventListener("click", openSettingsDialog);
    el.btnLangVi.addEventListener("click", () => changeLanguage("vi", true));
    el.btnLangEn.addEventListener("click", () => changeLanguage("en", true));
    el.btnDismissError.addEventListener("click", hideError);

    el.tabTree.addEventListener("click", () => setActiveTab("tree"));
    el.tabHeavy.addEventListener("click", () => setActiveTab("heavy"));
    el.tabSkipped.addEventListener("click", () => setActiveTab("skipped"));

    const tabOrder = [
      { id: "tree", btn: el.tabTree },
      { id: "heavy", btn: el.tabHeavy },
      { id: "skipped", btn: el.tabSkipped },
    ];
    tabOrder.forEach((entry, idx) => {
      entry.btn.addEventListener("keydown", (e) => {
        if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
          e.preventDefault();
          const next =
            tabOrder[(idx + (e.key === "ArrowRight" ? 1 : -1) + tabOrder.length) % tabOrder.length];
          setActiveTab(next.id);
          next.btn.focus();
        }
      });
    });

    el.filterInput.addEventListener("input", () => {
      state.filterText = el.filterInput.value;
      el.btnClearFilter.hidden = state.filterText.length === 0;
      renderTree();
      renderHeavyFiles();
      renderSkipped();
    });

    const clearFilter = () => {
      state.filterText = "";
      el.filterInput.value = "";
      el.btnClearFilter.hidden = true;
      renderTree();
      renderHeavyFiles();
      renderSkipped();
      el.filterInput.focus();
    };
    el.btnClearFilter.addEventListener("click", clearFilter);
    el.btnEmptyResetFilter.addEventListener("click", clearFilter);

    el.btnSelectAll.addEventListener("click", () => {
      for (const f of getFilteredFiles()) state.selectedPaths.add(f.fullPath);
      renderTree();
      updateMetrics();
    });

    el.btnDeselectAll.addEventListener("click", () => {
      for (const f of getFilteredFiles()) state.selectedPaths.delete(f.fullPath);
      renderTree();
      updateMetrics();
    });

    for (const radio of el.formatRadios) {
      radio.addEventListener("change", () => {
        if (radio.checked) {
          state.options.format = radio.value;
          scheduleSaveConfig();
        }
      });
    }

    for (const radio of el.compactRadios) {
      radio.addEventListener("change", () => {
        if (radio.checked) {
          state.options.compactMode = radio.value;
          if (radio.value !== "raw") {
            state.previewView = "compacted";
          }
          renderCompactSummary();
          syncHelpDialogHighlight();
          updateMetrics();
          scheduleSaveConfig();
          if (state.activePreviewFile) {
            openPreview(state.activePreviewFile);
          }
        }
      });
    }

    el.btnCompactHelp.addEventListener("click", () => {
      syncHelpDialogHighlight();
      el.helpDialog.showModal();
    });

    const closeHelpDialog = () => {
      el.helpDialog.close();
      el.btnCompactHelp.focus();
    };
    el.btnHelpClose.addEventListener("click", closeHelpDialog);
    el.btnHelpCloseX.addEventListener("click", closeHelpDialog);
    el.helpDialog.addEventListener("click", (e) => {
      if (e.target === el.helpDialog) closeHelpDialog();
    });
    el.helpDialog.addEventListener("cancel", () => {
      queueMicrotask(() => el.btnCompactHelp.focus());
    });

    el.btnPreviewRaw.addEventListener("click", () => {
      state.previewView = "raw";
      renderPreviewText();
    });
    el.btnPreviewCompacted.addEventListener("click", () => {
      state.previewView = "compacted";
      renderPreviewText();
    });

    el.optGitignore.addEventListener("change", () => {
      state.options.respectGitignore = el.optGitignore.checked;
      scheduleSaveConfig();
      rescan(true);
    });

    el.optLineNumbers.addEventListener("change", () => {
      state.options.lineNumbers = el.optLineNumbers.checked;
      renderCompactSummary();
      renderPreviewText();
      scheduleSaveConfig();
    });

    el.optBinaryTree.addEventListener("change", () => {
      state.options.includeBinaryInTree = el.optBinaryTree.checked;
      scheduleSaveConfig();
    });

    el.optSecretGuard.addEventListener("change", () => {
      state.options.secretGuardEnabled = el.optSecretGuard.checked;
      scheduleSaveConfig();
    });

    const applyMaxKb = () => {
      const parsed = Number.parseInt(el.optMaxKb.value, 10);
      const clamped = Number.isFinite(parsed) ? Math.min(50000, Math.max(1, parsed)) : 500;
      el.optMaxKb.value = String(clamped);
      if (clamped !== state.options.maxFileSizeKb) {
        state.options.maxFileSizeKb = clamped;
        scheduleSaveConfig();
        rescan(true);
      }
    };
    el.optMaxKb.addEventListener("change", applyMaxKb);
    el.optMaxKb.addEventListener("keydown", (e) => {
      if (e.key === "Enter") applyMaxKb();
    });

    el.btnCopy.addEventListener("click", handleCopyClick);
    el.btnSave.addEventListener("click", handleSaveClick);

    el.btnConfirmCancel.addEventListener("click", () => {
      el.confirmDialog.close();
      el.btnCopy.focus();
    });
    el.btnConfirmCopy.addEventListener("click", () => {
      const redact = el.confirmDialog.dataset.redact === "1";
      el.confirmDialog.close();
      executeCopyClipboard(redact);
    });
    el.confirmDialog.addEventListener("click", (e) => {
      if (e.target === el.confirmDialog) {
        el.confirmDialog.close();
        el.btnCopy.focus();
      }
    });

    el.btnSecretCloseX.addEventListener("click", closeSecretGuardDialog);
    el.btnSecretCancel.addEventListener("click", closeSecretGuardDialog);
    el.secretDialog.addEventListener("click", (e) => {
      if (e.target === el.secretDialog) closeSecretGuardDialog();
    });
    el.secretDialog.addEventListener("cancel", () => {
      const trigger = state.pendingAction?.triggerEl || null;
      state.pendingAction = null;
      if (trigger) queueMicrotask(() => trigger.focus());
    });
    el.btnSecretRedact.addEventListener("click", () => {
      const pending = state.pendingAction;
      closeSecretGuardDialog();
      if (!pending) return;
      if (pending.kind === "copy") checkSizeAndCopy(true);
      else executeSaveFile(true);
    });
    el.btnSecretExclude.addEventListener("click", () => {
      const pending = state.pendingAction;
      closeSecretGuardDialog();
      if (!pending) return;
      for (const f of pending.findings) {
        state.selectedPaths.delete(f.fullPath);
      }
      renderTree();
      renderHeavyFiles();
      updateMetrics();

      if (getSelectedFileEntries().length === 0) {
        setStatus("statusExcludedAll", null, "error");
        return;
      }
      if (pending.kind === "copy") checkSizeAndCopy(false);
      else executeSaveFile(false);
    });

    el.setPreset.addEventListener("change", updatePresetDescription);
    el.btnSettingsCloseX.addEventListener("click", closeSettingsDialog);
    el.btnSettingsCancel.addEventListener("click", closeSettingsDialog);
    el.settingsDialog.addEventListener("click", (e) => {
      if (e.target === el.settingsDialog) closeSettingsDialog();
    });
    el.settingsDialog.addEventListener("cancel", () => {
      queueMicrotask(() => el.btnSettings.focus());
    });
    el.btnSettingsSave.addEventListener("click", async () => {
      const nextLang = el.setLanguage.value || "vi";
      const prevPreset = state.options.activePreset;
      const prevDirs = state.options.extraExcludeDirs.join(",");
      const prevExts = state.options.extraExtensions.join(",");

      state.options.language = i18n.setLang(nextLang, true);
      state.options.activePreset = el.setPreset.value || "all";
      state.options.extraExcludeDirs = parseCsvList(el.setExtraDirs.value, false);
      state.options.extraExtensions = parseCsvList(el.setExtraExts.value, true);

      applyLanguageUi();
      closeSettingsDialog();

      try {
        await invoke("save_app_config", { config: buildConfigPayload() });
        setStatus("statusConfigSaved", null, "success");
      } catch (err) {
        showError("errConfigSaveFail", { rawErr: err });
      }

      const scanFilterChanged =
        prevPreset !== state.options.activePreset ||
        prevDirs !== state.options.extraExcludeDirs.join(",") ||
        prevExts !== state.options.extraExtensions.join(",");
      if (scanFilterChanged && state.sourceRoots.length > 0) {
        await rescan(true);
      }
    });
    el.btnSettingsReset.addEventListener("click", async () => {
      try {
        const defaults = await invoke("reset_app_config");
        if (defaults) applyConfigToUi(defaults);
        closeSettingsDialog();
        setStatus("statusConfigReset", null, "success");
        if (state.sourceRoots.length > 0) {
          await rescan(true);
        }
      } catch (err) {
        showError("errConfigResetFail", { rawErr: err });
      }
    });

    window.addEventListener("keydown", (e) => {
      if (document.querySelector("dialog[open]")) return;
      const active = document.activeElement;
      const tag = active ? active.tagName : "";
      if (
        tag === "INPUT" ||
        tag === "TEXTAREA" ||
        tag === "SELECT" ||
        (active && active.isContentEditable)
      ) {
        return;
      }

      if (e.ctrlKey && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "o") {
        e.preventDefault();
        openFolderPicker();
      } else if (e.ctrlKey && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "s") {
        e.preventDefault();
        if (!el.btnSave.disabled) handleSaveClick();
      } else if (e.ctrlKey && e.shiftKey && !e.altKey && e.key.toLowerCase() === "c") {
        e.preventDefault();
        if (!el.btnCopy.disabled) handleCopyClick();
      } else if (e.key === "F5") {
        e.preventDefault();
        if (!el.btnRescan.disabled) rescan(true);
      }
    });

    window.addEventListener("dragover", (e) => e.preventDefault());
    window.addEventListener("drop", (e) => e.preventDefault());
  }

  // Apply cached language synchronously before IPC resolves (anti-flicker)
  i18n.setLang(state.options.language, false);
  bindEvents();
  setupNativeDragDrop();
  applyLanguageUi();
  updateMetrics();
  initConfig();
})();
