import { iconCheck } from "./icons";

const timers = new WeakMap<HTMLElement, number>();

export function showToast(root: HTMLElement, message: string): void {
  let toast = root.querySelector<HTMLElement>("[data-toast]");
  if (!toast) {
    toast = document.createElement("div");
    toast.className = "toast";
    toast.dataset.toast = "";
    toast.setAttribute("role", "status");
    const icon = document.createElement("span");
    icon.className = "toast-icon";
    icon.innerHTML = iconCheck;
    const text = document.createElement("span");
    text.dataset.toastText = "";
    toast.append(icon, text);
    root.appendChild(toast);
  }
  const textEl = toast.querySelector<HTMLElement>("[data-toast-text]");
  if (textEl) textEl.textContent = message;

  const prev = timers.get(toast);
  if (prev !== undefined) window.clearTimeout(prev);

  // Restart the CSS transition from the hidden state.
  toast.classList.remove("show");
  void toast.offsetWidth;
  toast.classList.add("show");
  const id = window.setTimeout(() => toast?.classList.remove("show"), 1600);
  timers.set(toast, id);
}
