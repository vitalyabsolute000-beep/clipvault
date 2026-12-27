import { isColorText, relTime, type Item } from "./api";
import { iconCopy, iconPin, iconTrash } from "./icons";
import { t } from "./i18n";

export interface RowHandlers {
  onCopy: (item: Item, plain: boolean) => void;
  onTogglePin: (item: Item) => void;
  onDelete: (item: Item) => void;
}

function kindLabel(item: Item): string {
  const key =
    item.kind === "image"
      ? "kindImage"
      : item.kindDetail === "code"
        ? "kindCode"
        : item.kindDetail === "link"
          ? "kindLink"
          : item.kindDetail === "json"
            ? "kindJson"
            : item.kindDetail === "color"
              ? "kindColor"
              : "kindText";
  return t(key);
}

export function buildRow(
  item: Item,
  lang: string,
  active: boolean,
  handlers: RowHandlers,
): HTMLElement {
  const row = document.createElement("div");
  row.className = "row" + (active ? " active" : "");
  row.dataset.id = String(item.id);

  if (item.kind === "image" && item.thumbDataUrl) {
    const img = document.createElement("img");
    img.className = "thumb";
    img.src = item.thumbDataUrl;
    img.alt = "";
    row.appendChild(img);
  } else if (isColorText(item.text)) {
    const sw = document.createElement("span");
    sw.className = "swatch";
    sw.style.background = item.text!.trim();
    row.appendChild(sw);
  }

  const body = document.createElement("div");
  body.className = "body";

  const preview = document.createElement("div");
  preview.className =
    "preview" + (item.kindDetail === "code" || item.kindDetail === "json" ? " mono" : "");
  preview.textContent =
    item.kind === "image"
      ? item.width && item.height
        ? `${item.width} × ${item.height}`
        : t("kindImage")
      : item.preview || (item.text ?? "").slice(0, 180);
  body.appendChild(preview);

  const sub = document.createElement("div");
  sub.className = "sub";
  const tag = document.createElement("span");
  tag.className = "tag";
  tag.textContent = kindLabel(item);
  sub.appendChild(tag);
  const time = document.createElement("span");
  time.className = "meta";
  time.textContent = relTime(item.createdAt, lang);
  sub.appendChild(time);
  if (item.pinned) {
    const pin = document.createElement("span");
    pin.className = "pin-ind";
    pin.innerHTML = iconPin;
    sub.appendChild(pin);
  }
  body.appendChild(sub);
  row.appendChild(body);

  const actions = document.createElement("div");
  actions.className = "row-actions";

  const copyBtn = document.createElement("button");
  copyBtn.className = "icon-btn";
  copyBtn.title = t("copyHint");
  copyBtn.innerHTML = iconCopy;
  copyBtn.addEventListener("click", (e) => {
    e.stopPropagation();
    handlers.onCopy(item, false);
  });
  actions.appendChild(copyBtn);

  const pinBtn = document.createElement("button");
  pinBtn.className = "icon-btn";
  pinBtn.title = t("pinned");
  pinBtn.innerHTML = iconPin;
  pinBtn.addEventListener("click", (e) => {
    e.stopPropagation();
    handlers.onTogglePin(item);
  });
  actions.appendChild(pinBtn);

  const delBtn = document.createElement("button");
  delBtn.className = "icon-btn danger";
  delBtn.title = "Delete";
  delBtn.innerHTML = iconTrash;
  delBtn.addEventListener("click", (e) => {
    e.stopPropagation();
    handlers.onDelete(item);
  });
  actions.appendChild(delBtn);

  row.appendChild(actions);
  row.addEventListener("dblclick", () => handlers.onCopy(item, false));
  return row;
}
