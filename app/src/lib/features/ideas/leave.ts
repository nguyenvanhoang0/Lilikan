// Ngăn chuyển màn trước khi vỏ hoặc nhóm tab tháo cột chi tiết.
import { nextIndex } from "../../ui/basic/roving";

export function guardIdeas(
  root: HTMLElement,
  dirty: () => boolean,
  finish: () => Promise<boolean>,
) {
  const { navigation, location } = globalThis.window;
  let leaving = false;
  function guard(event: Event, proceed: () => void) {
    if (!leaving && !dirty()) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    if (leaving) return;
    leaving = true;
    void finish().then((ok) => {
      leaving = false;
      if (ok) proceed();
    });
  }
  function navigate(event: NavigateEvent) {
    if (!event.cancelable || !event.destination.sameDocument) return;
    const { url, key } = event.destination;
    if (url === location.href) return;
    guard(event, () => {
      if (event.navigationType === "traverse") navigation.traverseTo(key);
      else location.hash = new URL(url).hash;
    });
  }
  // Tab Thư viện thay bảng tại chỗ, không đổi URL. Chỉ nghe dải điều khiển đúng bảng này.
  const panel = root.closest('[role="tabpanel"]');
  const strip = panel?.parentElement?.querySelector<HTMLElement>(
    ':scope > [role="tablist"]',
  );
  function switchTab(event: MouseEvent | KeyboardEvent) {
    if (!(event.target instanceof Element) || !strip) return;
    const tab = event.target.closest<HTMLElement>('[role="tab"]');
    if (!tab) return;
    const tabs = Array.from(
      strip.querySelectorAll<HTMLElement>('[role="tab"]'),
    );
    const index =
      event instanceof KeyboardEvent
        ? nextIndex(event.key, tabs.indexOf(tab), tabs.length, "horizontal")
        : tabs.indexOf(tab);
    const target = index === null ? undefined : tabs[index];
    if (!target || target.getAttribute("aria-selected") === "true") return;
    guard(event, () => {
      target.click();
      target.focus();
    });
  }
  navigation.addEventListener("navigate", navigate);
  strip?.addEventListener("click", switchTab, true);
  strip?.addEventListener("keydown", switchTab, true);
  return () => {
    navigation.removeEventListener("navigate", navigate);
    strip?.removeEventListener("click", switchTab, true);
    strip?.removeEventListener("keydown", switchTab, true);
  };
}
