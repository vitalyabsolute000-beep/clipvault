import { invoke } from "@tauri-apps/api/core";

export interface Item {
  id: number;
  kind: "text" | "image";
  kindDetail: string;
  preview: string;
  text: string | null;
  createdAt: number;
  pinned: boolean;
  width: number | null;
  height: number | null;
  thumbDataUrl: string | null;
}

export interface Settings {
  language: string;
  paused: boolean;
  historyLimit: number;
  unlimited: boolean;
  theme: string;
  autostart: boolean;
  autoUpdate: boolean;
  captureImages: boolean;
  showMainOnStart: boolean;
  lastSeenVersion: string;
}

export interface UpdateInfo {
  version: string;
  name: string;
  body: string;
  htmlUrl: string;
  publishedAt: string;
}

export interface Stats {
  total: number;
  pinned: number;
  texts: number;
  images: number;
}

export const api = {
  listItems: (query: string, pinnedOnly: boolean) =>
    invoke<Item[]>("list_items", { query, pinnedOnly }),
  copyItem: (id: number, plain: boolean) =>
    invoke<void>("copy_item", { id, plain }),
  deleteItem: (id: number) => invoke<void>("delete_item", { id }),
  togglePin: (id: number) => invoke<boolean>("toggle_pin", { id }),
  clearHistory: () => invoke<number>("clear_history"),
  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) =>
    invoke<Settings>("save_settings", { settings }),
  setPaused: (paused: boolean) => invoke<Settings>("set_paused", { paused }),
  getStats: () => invoke<Stats>("get_stats"),
  openDataDir: () => invoke<void>("open_data_dir"),
  hidePanel: () => invoke<void>("hide_panel"),
  getAppVersion: () => invoke<string>("get_app_version"),
  checkForUpdates: () => invoke<UpdateInfo | null>("check_for_updates"),
};

export function relTime(tsSeconds: number, lang: string): string {
  const diff = Math.max(0, Math.floor(Date.now() / 1000) - tsSeconds);
  const d = new Date(tsSeconds * 1000);
  const today = new Date();
  const sameDay =
    d.getFullYear() === today.getFullYear() &&
    d.getMonth() === today.getMonth() &&
    d.getDate() === today.getDate();
  const time = d.toLocaleTimeString(lang === "ru" ? "ru-RU" : "en-GB", {
    hour: "2-digit",
    minute: "2-digit",
  });
  if (diff < 60) return lang === "ru" ? "только что" : "just now";
  if (diff < 3600) {
    const m = Math.floor(diff / 60);
    return lang === "ru" ? `${m} мин назад` : `${m}m ago`;
  }
  if (sameDay) return time;
  return `${d.toLocaleDateString(lang === "ru" ? "ru-RU" : "en-GB", { day: "numeric", month: "short" })} ${time}`;
}

export function isColorText(text: string | null): boolean {
  if (!text) return false;
  const v = text.trim();
  return /^#([0-9a-fA-F]{6}|[0-9a-fA-F]{3})$/.test(v);
}
