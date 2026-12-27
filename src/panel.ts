import { listen } from "@tauri-apps/api/event";
import { api, type Item, type Settings } from "./api";
import { iconSearch } from "./icons";
import { setLang, t } from "./i18n";
import { buildRow } from "./rows";
import { showToast } from "./toast";

const $ = <T extends HTMLElement>(id: string) =>
  document.getElementById(id) as T;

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
  lastSeenVersion: "0.2.0",
};
let items: Item[] = [];
let activeIndex = 0;
let searchTimer: number | undefined;

let hideTimer: number | undefined;

async function copyFromPanel(item: Item, plain: boolean): Promise<void> {
  try {
    await api.copyItem(item.id, plain);
  } catch (e) {
    showToast(document.body, String(e));
    return;
  }
  showToast(document.body, t("copied"));
  window.clearTimeout(hideTimer);
  hideTimer = window.setTimeout(() => void api.hidePanel(), 900);
}

function render(): void {
  const rowsEl = $("rows");
  rowsEl.replaceChildren();
  items.forEach((item, i) => {
    const row = buildRow(item, settings.language, i === activeIndex, {
      onCopy: (it, plain) => void copyFromPanel(it, plain),
      onTogglePin: (it) => void api.togglePin(it.id).then(refresh),
      onDelete: (it) => void api.deleteItem(it.id).then(refresh),
    });
    row.addEventListener("click", () => {
      activeIndex = i;
      render();
    });
    row.addEventListener("dblclick", () => {
      void copyFromPanel(item, false);
    });
    rowsEl.appendChild(row);
  });
  const empty = $("empty");
  empty.hidden = items.length > 0;
  empty.textContent = t("panelEmpty");
  rowsEl
    .querySelectorAll<HTMLElement>(".row.active")
    .forEach((el) => el.scrollIntoView({ block: "nearest" }));
}

async function refresh(): Promise<void> {
  const query = $<HTMLInputElement>("search").value;
  try {
    items = await api.listItems(query, false);
  } catch {
    items = [];
  }
  if (activeIndex >= items.length) activeIndex = 0;
  render();
}

async function init(): Promise<void> {
  try {
    settings = await api.getSettings();
  } catch {
    /* defaults */
  }
  setLang(settings.language);
  document.documentElement.dataset.theme = settings.theme;
  $("search-icon").innerHTML = iconSearch;
  const input = $<HTMLInputElement>("search");
  input.placeholder = t("panelSearch");
  $("foot-nav").textContent = "";
  $("foot-copy").textContent = t("copyHint");

  await refresh();

  input.addEventListener("input", () => {
    activeIndex = 0;
    window.clearTimeout(searchTimer);
    searchTimer = window.setTimeout(() => void refresh(), 80);
  });

  input.addEventListener("keydown", (e) => {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      if (items.length) {
        activeIndex = Math.min(items.length - 1, activeIndex + 1);
        render();
      }
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (items.length) {
        activeIndex = Math.max(0, activeIndex - 1);
        render();
      }
    } else if (e.key === "Delete") {
      const item = items[activeIndex];
      if (item) {
        void api.deleteItem(item.id).then(() => {
          if (activeIndex >= items.length - 1 && activeIndex > 0) {
            activeIndex -= 1;
          }
          void refresh();
        });
      }
    } else if (e.key === "Enter") {
      const item = items[activeIndex];
      if (item) void copyFromPanel(item, e.ctrlKey);
    } else if (e.key === "Escape") {
      void api.hidePanel();
    }
  });

  // The global shortcut toggles visibility from Rust; when shown we reset
  // the query and focus the input.
  void listen("panel://shown", () => {
    input.value = "";
    activeIndex = 0;
    void refresh().then(() => {
      input.focus();
      input.select();
    });
  });
  void listen("clip://changed", () => void refresh());
  void listen<Settings>("settings://changed", (event) => {
    settings = event.payload;
    setLang(settings.language);
    document.documentElement.dataset.theme = settings.theme;
    input.placeholder = t("panelSearch");
    $("foot-copy").textContent = t("copyHint");
    render();
  });

  input.focus();
}

void init();
