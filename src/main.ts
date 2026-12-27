import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import {
  api,
  type Item,
  type Settings,
  type UpdateInfo,
} from "./api";
import { changelog, isOlderVersion } from "./changelog";
import { iconFolder, iconSearch } from "./icons";
import { setLang, t } from "./i18n";
import { buildRow } from "./rows";
import { createSelect, type SelectHandle } from "./select";
import { showToast } from "./toast";

const $ = <T extends HTMLElement>(id: string) =>
  document.getElementById(id) as T;

const FALLBACK_VERSION = "0.2.0";

let settings: Settings = {
  language: "en",
  paused: false,
  historyLimit: 500,
  unlimited: false,
  theme: "auto",
  autostart: false,
  autoUpdate: true,
  captureImages: true,
  showMainOnStart: true,
  lastSeenVersion: FALLBACK_VERSION,
};
let currentItems: Item[] = [];
let searchTimer: number | undefined;
let draftLanguage = settings.language;
let draftTheme = settings.theme;
let langSelect: SelectHandle | undefined;
let themeSelect: SelectHandle | undefined;

function applyTheme(theme: string): void {
  document.documentElement.dataset.theme = theme;
}

function applyI18n(): void {
  setLang(settings.language);
  $("tagline").textContent = t("tagline");
  const search = $<HTMLInputElement>("search");
  search.placeholder = t("search");
  $("search-icon").innerHTML = iconSearch;
  $("h-data").textContent = t("data");
  $("h-settings").textContent = t("settings");
  $("h-clear").textContent = t("clear");
  $("st-total-label").textContent = t("statsTotal");
  $("st-pinned-label").textContent = t("statsPinned");
  $("st-texts-label").textContent = t("statsText");
  $("st-images-label").textContent = t("statsImages");
  $("btn-folder").innerHTML = `${iconFolder}<span>${t("openFolder")}</span>`;
  $("opt-paused-label").textContent = t("paused");
  $("opt-paused-hint").textContent = t("pausedHint");
  $("opt-capture-images-label").textContent = t("captureImages");
  $("opt-pinned-label").textContent = t("pinned");
  $("opt-theme-label").textContent = t("theme");
  $("opt-lang-label").textContent = t("language");
  $("opt-limit-label").textContent = t("historyLimit");
  $("opt-limit-hint").textContent = t("historyLimitHint");
  $("opt-unlimited-label").textContent = t("unlimited");
  $("opt-autostart-label").textContent = t("autostart");
  $("opt-autostart-hint").textContent = t("autostartHint");
  $("opt-show-on-start-label").textContent = t("showOnStart");
  $("opt-auto-update-label").textContent = t("autoUpdate");
  $("opt-auto-update-hint").textContent = t("autoUpdateHint");
  $("btn-save").textContent = t("apply");
  $("btn-check-updates").textContent = t("checkUpdates");
  $("ud-title").textContent = t("unlimitedTitle");
  $("ud-text").textContent = t("unlimitedText");
  $("ud-cancel").textContent = t("cancel");
  $("clr-title").textContent = t("clearTitle");
  $("clr-text").textContent = t("clearText");
  $("clr-cancel").textContent = t("cancel");
  $("clr-confirm").textContent = t("clearConfirm");
  $("clear-hint").textContent = t("clearHint");
  $("btn-clear").textContent = t("clear");
  $("status-meta").textContent = t("itemsMeta");
  $("status-paused").textContent = t("pausedNote");
  $("status-paused").hidden = !settings.paused;
  const confirmBtn = $<HTMLButtonElement>("ud-confirm");
  confirmBtn.textContent = confirmBtn.disabled
    ? `${t("unlimitedConfirm")} · 5`
    : t("unlimitedConfirm");
  langSelect?.refresh();
  themeSelect?.refresh();
}

async function refreshStats(): Promise<void> {
  try {
    const s = await api.getStats();
    $("st-total").textContent = String(s.total);
    $("st-pinned").textContent = String(s.pinned);
    $("st-texts").textContent = String(s.texts);
    $("st-images").textContent = String(s.images);
    $("status-text").textContent = `${t("statsTotal")}: ${s.total}`;
  } catch {
    /* backend not ready yet */
  }
}

async function copyWithToast(item: Item, plain: boolean): Promise<void> {
  try {
    await api.copyItem(item.id, plain);
    showToast(document.body, t("copied"));
  } catch (e) {
    showToast(document.body, String(e));
  }
}

async function refresh(): Promise<void> {
  const query = $<HTMLInputElement>("search").value;
  const pinnedOnly = $<HTMLInputElement>("opt-pinned").checked;
  try {
    currentItems = await api.listItems(query, pinnedOnly);
  } catch {
    currentItems = [];
  }
  const rowsEl = $("rows");
  rowsEl.replaceChildren();
  for (const item of currentItems) {
    rowsEl.appendChild(
      buildRow(item, settings.language, false, {
        onCopy: (it, plain) => void copyWithToast(it, plain),
        onTogglePin: (it) => void api.togglePin(it.id).then(refresh),
        onDelete: (it) => void api.deleteItem(it.id).then(refresh),
      }),
    );
  }
  const empty = $("empty");
  empty.hidden = currentItems.length > 0;
  empty.textContent = query.trim() ? t("emptySearch") : t("empty");
  await refreshStats();
}

function syncSettingsInputs(): void {
  draftLanguage = settings.language;
  draftTheme = settings.theme;
  applyTheme(settings.theme);
  $<HTMLInputElement>("opt-paused").checked = settings.paused;
  $<HTMLInputElement>("opt-capture-images").checked = settings.captureImages;
  const limit = $<HTMLInputElement>("opt-limit");
  limit.value = String(settings.historyLimit);
  limit.disabled = settings.unlimited;
  $<HTMLInputElement>("opt-unlimited").checked = settings.unlimited;
  $<HTMLInputElement>("opt-autostart").checked = settings.autostart;
  $<HTMLInputElement>("opt-show-on-start").checked = settings.showMainOnStart;
  $<HTMLInputElement>("opt-auto-update").checked = settings.autoUpdate;
  langSelect?.refresh();
  themeSelect?.refresh();
}

async function reloadSettings(): Promise<void> {
  try {
    settings = await api.getSettings();
  } catch {
    /* keep defaults */
  }
  syncSettingsInputs();
  applyI18n();
  $("status-paused").hidden = !settings.paused;
}

async function saveImmediate(patch: Partial<Settings>): Promise<boolean> {
  try {
    settings = await api.saveSettings({ ...settings, ...patch });
    applyTheme(settings.theme);
    return true;
  } catch (e) {
    showToast(document.body, String(e));
    syncSettingsInputs();
    return false;
  }
}

/* ---------- unlimited-history confirm dialog ---------- */

let confirmTimer: number | undefined;

function closeUnlimitedDialog(): void {
  $("unlimited-dialog").hidden = true;
  window.clearInterval(confirmTimer);
  confirmTimer = undefined;
}

function openUnlimitedDialog(): void {
  const dialog = $("unlimited-dialog");
  const confirmBtn = $<HTMLButtonElement>("ud-confirm");
  dialog.hidden = false;
  confirmBtn.disabled = true;
  confirmBtn.classList.add("waiting");
  confirmBtn.classList.remove("ready");
  confirmBtn.textContent = `${t("unlimitedConfirm")} · 5`;
  const start = Date.now();
  window.clearInterval(confirmTimer);
  confirmTimer = window.setInterval(() => {
    const elapsed = (Date.now() - start) / 1000;
    if (elapsed >= 5) {
      window.clearInterval(confirmTimer);
      confirmTimer = undefined;
      confirmBtn.disabled = false;
      confirmBtn.classList.remove("waiting");
      confirmBtn.classList.add("ready");
      confirmBtn.textContent = t("unlimitedConfirm");
      confirmBtn.focus();
    } else {
      const left = Math.ceil(5 - elapsed);
      confirmBtn.textContent = `${t("unlimitedConfirm")} · ${left}`;
    }
  }, 200);
  $<HTMLButtonElement>("ud-cancel").focus();
}

async function applyUnlimited(): Promise<void> {
  closeUnlimitedDialog();
  const box = $<HTMLInputElement>("opt-unlimited");
  box.checked = true;
  $<HTMLInputElement>("opt-limit").disabled = true;
  if (await saveImmediate({ unlimited: true })) {
    showToast(document.body, t("saved"));
  } else {
    box.checked = settings.unlimited;
    $<HTMLInputElement>("opt-limit").disabled = settings.unlimited;
  }
}

function cancelUnlimited(): void {
  closeUnlimitedDialog();
  $<HTMLInputElement>("opt-unlimited").checked = settings.unlimited;
}

/* ---------- update dialog (What's New + remote update) ---------- */

let pendingUpdate: UpdateInfo | undefined;

function closeUpdateDialog(): void {
  $("update-dialog").hidden = true;
  pendingUpdate = undefined;
}

async function markSeen(version: string): Promise<void> {
  if (settings.lastSeenVersion === version) return;
  await saveImmediate({ lastSeenVersion: version });
}

function showWhatsNew(currentVersion: string): void {
  const lang = settings.language === "ru" ? "ru" : "en";
  const entries = changelog.filter(
    (e) =>
      isOlderVersion(settings.lastSeenVersion, e.version) &&
      !isOlderVersion(currentVersion, e.version),
  );
  if (!entries.length) return;
  $("upd-title").textContent = `${t("whatsNew")} · v${currentVersion}`;
  const list = $("upd-list");
  list.replaceChildren();
  for (const entry of entries) {
    for (const line of entry[lang]) {
      const li = document.createElement("li");
      li.textContent = line;
      list.appendChild(li);
    }
  }
  list.hidden = false;
  $("upd-notes").hidden = true;
  const laterBtn = $<HTMLButtonElement>("upd-later");
  laterBtn.textContent = t("gotIt");
  $<HTMLButtonElement>("upd-download").hidden = true;
  $("update-dialog").hidden = false;
  laterBtn.focus();
}

function showUpdateDialog(info: UpdateInfo): void {
  pendingUpdate = info;
  $("upd-title").textContent = `${t("updateAvailable")} · v${info.version}`;
  $("upd-list").hidden = true;
  const notes = $<HTMLPreElement>("upd-notes");
  notes.textContent = info.body.trim() || info.name;
  notes.hidden = false;
  $<HTMLButtonElement>("upd-later").textContent = t("later");
  const downloadBtn = $<HTMLButtonElement>("upd-download");
  downloadBtn.textContent = t("download");
  downloadBtn.hidden = false;
  $("update-dialog").hidden = false;
  downloadBtn.focus();
}

async function runUpdateCheck(manual: boolean): Promise<void> {
  const btn = $<HTMLButtonElement>("btn-check-updates");
  if (manual) {
    btn.disabled = true;
    btn.textContent = t("checking");
  }
  try {
    const info = await api.checkForUpdates();
    if (info) {
      if (
        !manual &&
        localStorage.getItem("dismissedUpdate") === info.version
      ) {
        return;
      }
      showUpdateDialog(info);
    } else if (manual) {
      showToast(document.body, t("noUpdates"));
    }
  } catch (e) {
    if (manual) showToast(document.body, String(e));
  } finally {
    if (manual) {
      btn.disabled = false;
      btn.textContent = t("checkUpdates");
    }
  }
}

async function checkOnStart(): Promise<void> {
  let currentVersion = FALLBACK_VERSION;
  try {
    currentVersion = await api.getAppVersion();
  } catch {
    /* fallback constant */
  }
  if (
    settings.lastSeenVersion &&
    settings.lastSeenVersion !== currentVersion &&
    isOlderVersion(settings.lastSeenVersion, currentVersion)
  ) {
    showWhatsNew(currentVersion);
  }
  if (settings.autoUpdate) {
    await runUpdateCheck(false);
  }
}

/* ---------- clear-history confirm dialog ---------- */

function closeClearDialog(): void {
  $("clear-dialog").hidden = true;
}

async function init(): Promise<void> {
  langSelect = createSelect(
    $("lang-select"),
    () => [
      { value: "en", label: "English" },
      { value: "ru", label: "Русский" },
    ],
    () => draftLanguage,
    (v) => {
      draftLanguage = v;
    },
  );
  themeSelect = createSelect(
    $("theme-select"),
    () => [
      { value: "auto", label: t("themeAuto") },
      { value: "light", label: t("themeLight") },
      { value: "dark", label: t("themeDark") },
    ],
    () => draftTheme,
    (v) => {
      draftTheme = v;
      applyTheme(v);
    },
  );

  await reloadSettings();
  await refresh();

  $<HTMLInputElement>("search").addEventListener("input", () => {
    window.clearTimeout(searchTimer);
    searchTimer = window.setTimeout(() => void refresh(), 120);
  });
  $<HTMLInputElement>("opt-pinned").addEventListener("change", () =>
    void refresh(),
  );
  $<HTMLInputElement>("opt-paused").addEventListener("change", async (e) => {
    settings = await api.setPaused((e.target as HTMLInputElement).checked);
    applyI18n();
  });

  // Toggles that apply right away, keeping other saved settings untouched.
  const immediateToggle = (id: string, apply: (v: boolean) => Promise<boolean>) => {
    $<HTMLInputElement>(id).addEventListener("change", async (e) => {
      const checked = (e.target as HTMLInputElement).checked;
      if (!(await apply(checked))) {
        (e.target as HTMLInputElement).checked = !checked;
      }
    });
  };
  immediateToggle("opt-capture-images", (v) =>
    saveImmediate({ captureImages: v }),
  );
  immediateToggle("opt-autostart", (v) => saveImmediate({ autostart: v }));
  immediateToggle("opt-show-on-start", (v) =>
    saveImmediate({ showMainOnStart: v }),
  );
  immediateToggle("opt-auto-update", (v) => saveImmediate({ autoUpdate: v }));

  $<HTMLInputElement>("opt-unlimited").addEventListener("change", async (e) => {
    const box = e.target as HTMLInputElement;
    if (box.checked) {
      // The checkbox itself stays off until the red confirm is pressed.
      box.checked = false;
      openUnlimitedDialog();
      return;
    }
    if (await saveImmediate({ unlimited: false })) {
      $<HTMLInputElement>("opt-limit").disabled = false;
    }
  });
  $("ud-confirm").addEventListener("click", () => void applyUnlimited());
  $("ud-cancel").addEventListener("click", cancelUnlimited);
  $("unlimited-dialog").addEventListener("click", (e) => {
    if (e.target === $("unlimited-dialog")) cancelUnlimited();
  });

  $("btn-save").addEventListener("click", async () => {
    const limit = Number($<HTMLInputElement>("opt-limit").value) || 500;
    settings = await api.saveSettings({
      ...settings,
      language: draftLanguage,
      theme: draftTheme,
      paused: $<HTMLInputElement>("opt-paused").checked,
      historyLimit: limit,
      unlimited: $<HTMLInputElement>("opt-unlimited").checked,
      autostart: $<HTMLInputElement>("opt-autostart").checked,
      autoUpdate: $<HTMLInputElement>("opt-auto-update").checked,
      captureImages: $<HTMLInputElement>("opt-capture-images").checked,
      showMainOnStart: $<HTMLInputElement>("opt-show-on-start").checked,
    });
    applyTheme(settings.theme);
    syncSettingsInputs();
    applyI18n();
    await refresh();
    showToast(document.body, t("saved"));
  });

  $("btn-check-updates").addEventListener("click", () =>
    void runUpdateCheck(true),
  );

  $("upd-later").addEventListener("click", async () => {
    const wasUpdate = pendingUpdate;
    if (wasUpdate) {
      localStorage.setItem("dismissedUpdate", wasUpdate.version);
    }
    closeUpdateDialog();
    try {
      const v = await api.getAppVersion();
      await markSeen(v);
    } catch {
      /* keep last seen as is */
    }
  });
  $("upd-download").addEventListener("click", async () => {
    const info = pendingUpdate;
    closeUpdateDialog();
    if (info) {
      localStorage.setItem("dismissedUpdate", info.version);
      try {
        await openUrl(info.htmlUrl);
      } catch {
        /* opener unavailable */
      }
    }
  });
  $("update-dialog").addEventListener("click", (e) => {
    if (e.target === $("update-dialog")) {
      $("upd-later").click();
    }
  });

  $("btn-folder").addEventListener("click", () => void api.openDataDir());
  $("btn-clear").addEventListener("click", () => {
    $("clear-dialog").hidden = false;
    $<HTMLButtonElement>("clr-cancel").focus();
  });
  $("clr-cancel").addEventListener("click", closeClearDialog);
  $("clear-dialog").addEventListener("click", (e) => {
    if (e.target === $("clear-dialog")) closeClearDialog();
  });
  $("clr-confirm").addEventListener("click", () => {
    closeClearDialog();
    void api
      .clearHistory()
      .then(async () => {
        await refresh();
        showToast(document.body, t("historyCleared"));
      })
      .catch((e) => showToast(document.body, String(e)));
  });

  document.addEventListener("keydown", (e) => {
    if (e.key !== "Escape") return;
    if (!$("unlimited-dialog").hidden) cancelUnlimited();
    else if (!$("clear-dialog").hidden) closeClearDialog();
    else if (!$("update-dialog").hidden) $("upd-later").click();
  });

  void listen("clip://changed", () => void refresh());
  void listen<Settings>("settings://changed", (event) => {
    settings = event.payload;
    syncSettingsInputs();
    applyI18n();
  });

  await checkOnStart();
}

void init();
