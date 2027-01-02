// Nhớ liên kết hay nút đã mở một màn ghé qua, để quay lại thì focus về đúng chỗ đó, không về khung trang (phiếu P-F62,
// hàng 13). Trang cũ được dựng lại từ đầu nên nhớ cách tìm phần tử, không nhớ chính nó.
import { routeHref, type Route } from "./router";

interface Opener {
  readonly tag: string;
  readonly href: string | null;
  readonly name: string;
  // Thứ tự trong các phần tử giống hệt nhau.
  readonly index: number;
}

// Trang nạp dữ liệu dần nên liên kết có thể hiện sau.
const WAIT_MS = 5000;
const DETOURS = ["toolset", "feature-library"];

const isDetour = (route: Route): boolean =>
  route.page === "feature"
    ? DETOURS.includes(route.id)
    : route.page === "settings" && route.group === "tools";

const nameOf = (element: Element): string =>
  element.getAttribute("aria-label") ?? element.textContent.trim();

const alike = (
  pane: HTMLElement,
  { tag, href, name }: Omit<Opener, "index">,
): HTMLElement[] =>
  [...pane.querySelectorAll<HTMLElement>(tag)].filter(
    (element) =>
      element.getAttribute("href") === href && nameOf(element) === name,
  );

function describe(pane: HTMLElement): Opener | null {
  const active = pane.ownerDocument.activeElement;
  if (!active || active === pane || !pane.contains(active)) return null;
  const found = {
    tag: active.localName,
    href: active.getAttribute("href"),
    name: nameOf(active),
  };
  return {
    ...found,
    index: alike(pane, found).findIndex((element) => element === active),
  };
}

export class ReturnFocus {
  readonly #openers = new Map<string, Opener>();
  #stop: () => void = () => undefined;

  // Gọi ngay trước khi đổi tuyến, khi trang cũ còn trên màn.
  leave(from: Route, to: Route, pane: HTMLElement | undefined): void {
    this.#stop();
    if (!pane || !isDetour(to)) return;
    const opener = describe(pane);
    const key = routeHref(from);
    if (opener) this.#openers.set(key, opener);
    else this.#openers.delete(key);
  }

  remembers(route: Route): boolean {
    return this.#openers.has(routeHref(route));
  }

  // Gọi sau khi trang mới đã dựng. Tác giả bấm hay gõ trước thì thôi.
  arrive(from: Route, to: Route, pane: HTMLElement | undefined): void {
    const opener = this.#openers.get(routeHref(to));
    if (!pane || !opener || !isDetour(from)) return;
    const page = pane.ownerDocument;
    const view = page.defaultView ?? globalThis.window;
    const tryFocus = (): void => {
      const active = page.activeElement;
      // Trang đã tự đặt focus vào một chỗ khác ngoài tiêu đề thì giữ.
      if (active !== page.body && active !== pane) return this.#stop();
      const element = alike(pane, opener)[opener.index];
      if (!element) return;
      this.#stop();
      element.focus();
      element.scrollIntoView({ block: "nearest" });
    };
    const observer = new view.MutationObserver(tryFocus);
    const timer = view.setTimeout(() => this.#stop(), WAIT_MS);
    const inputs = ["keydown", "pointerdown"] as const;
    const cancel = () => this.#stop();
    for (const type of inputs) view.addEventListener(type, cancel, true);
    this.#stop = () => {
      this.#stop = () => undefined;
      observer.disconnect();
      view.clearTimeout(timer);
      for (const type of inputs) view.removeEventListener(type, cancel, true);
    };
    observer.observe(pane, { childList: true, subtree: true });
    tryFocus();
  }
}
