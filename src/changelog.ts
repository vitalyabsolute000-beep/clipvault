export interface ChangelogEntry {
  version: string;
  en: string[];
  ru: string[];
}

export const changelog: ChangelogEntry[] = [
  {
    version: "0.2.0",
    en: [
      "Custom dropdown menus with a smooth opening animation",
      "Themes: Auto, Light and Dark",
      "Start with Windows and optional start to tray",
      "Option to stop saving images",
      "Update checks from GitHub with a What's New note after updating",
      "Clear history now asks for confirmation",
    ],
    ru: [
      "Свои выпадающие меню с плавной анимацией открытия",
      "Темы: Авто, Светлая и Тёмная",
      "Запуск вместе с Windows и опция старта сразу в трей",
      "Отключение сохранения картинок",
      "Проверка обновлений с GitHub и плашка «Что нового» после обновления",
      "Очистка истории теперь спрашивает подтверждение",
    ],
  },
];

export function isOlderVersion(a: string, b: string): boolean {
  const pa = a.split(".").map((n) => parseInt(n, 10) || 0);
  const pb = b.split(".").map((n) => parseInt(n, 10) || 0);
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    const x = pa[i] ?? 0;
    const y = pb[i] ?? 0;
    if (x !== y) return x < y;
  }
  return false;
}
