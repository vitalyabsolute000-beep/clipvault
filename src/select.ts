export interface SelectOption {
  value: string;
  label: string;
}

export interface SelectHandle {
  refresh: () => void;
}

const chevron = `<svg class="select-chevron" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg>`;

export function createSelect(
  root: HTMLElement,
  getOptions: () => SelectOption[],
  getValue: () => string,
  onChange: (value: string) => void,
): SelectHandle {
  root.classList.add("select");

  const button = document.createElement("button");
  button.type = "button";
  button.className = "select-btn";
  button.setAttribute("aria-haspopup", "listbox");
  button.setAttribute("aria-expanded", "false");

  const valueEl = document.createElement("span");
  valueEl.className = "select-value";
  button.append(valueEl);
  button.insertAdjacentHTML("beforeend", chevron);

  const menu = document.createElement("div");
  menu.className = "select-menu";
  menu.setAttribute("role", "listbox");
  menu.hidden = true;

  root.append(button, menu);

  let open = false;

  function renderValue(): void {
    const opts = getOptions();
    const current = opts.find((o) => o.value === getValue());
    valueEl.textContent = current ? current.label : getValue();
  }

  function close(): void {
    if (!open) return;
    open = false;
    menu.classList.remove("open");
    window.setTimeout(() => {
      if (!open) menu.hidden = true;
    }, 120);
    button.setAttribute("aria-expanded", "false");
    root.classList.remove("open");
  }

  function openMenu(): void {
    menu.replaceChildren();
    for (const opt of getOptions()) {
      const item = document.createElement("button");
      item.type = "button";
      item.className = "select-option" + (opt.value === getValue() ? " selected" : "");
      item.setAttribute("role", "option");
      item.setAttribute("aria-selected", String(opt.value === getValue()));
      item.textContent = opt.label;
      item.addEventListener("click", (e) => {
        e.stopPropagation();
        onChange(opt.value);
        renderValue();
        close();
        button.focus();
      });
      menu.appendChild(item);
    }
    open = true;
    menu.hidden = false;
    button.setAttribute("aria-expanded", "true");
    root.classList.add("open");
    requestAnimationFrame(() => menu.classList.add("open"));
  }

  button.addEventListener("click", (e) => {
    e.stopPropagation();
    if (open) close();
    else openMenu();
  });
  button.addEventListener("keydown", (e) => {
    if (e.key === "Escape") close();
  });
  document.addEventListener("click", (e) => {
    if (open && !root.contains(e.target as Node)) close();
  });
  document.addEventListener("keydown", (e) => {
    if (open && e.key === "Escape") close();
  });

  renderValue();
  return { refresh: renderValue };
}
