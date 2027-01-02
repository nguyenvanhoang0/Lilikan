// Nhớ vị trí cuộn của trang theo từng mục lịch sử (phiếu P-E18). Trình duyệt chỉ tự nhớ cho cửa sổ; trang nay cuộn
// trong vùng riêng nên Lùi, Tiến và tải lại trang phải tự đặt lại.
import { routeHref, type Route } from "./router";

const STORAGE_KEY = "lilikan.page_scroll";

// Hai tuyến cùng khóa là cùng một trang, giữ chỗ cuộn (phiếu P-U16): tab của trang Truyện, nhóm của Cài đặt và bộ lọc
// trong địa chỉ có tuyến riêng nhưng không phải trang khác. Màn theo thư mục khác nhau ở hồ sơ, ý hay Truyện đang mở.
export function scrolledPageOf(route: Route): string {
  switch (route.page) {
    case "story":
      return routeHref({ page: "story", storyId: route.storyId });
    case "settings":
      return routeHref({ page: "settings" });
    case "feature": {
      const opened = ["id", "story"].map((name) => route.params.get(name));
      return JSON.stringify([route.id, ...opened]);
    }
    default:
      return routeHref(route);
  }
}

export interface PageScroll {
  // Gọi ngay trước khi trang khác dựng vào vùng cuộn, khi trang cũ còn hiện (phiếu P-U16): trang mới tự cuộn tới mục
  // cần xem trong lúc dựng thì chỗ đó còn nguyên.
  startAtTop: () => void;
  // Gọi sau khi trang của tuyến mới đã dựng.
  follow: () => void;
  dispose: () => void;
}

export function rememberPageScroll(pane: HTMLElement): PageScroll {
  const view = pane.ownerDocument.defaultView ?? globalThis.window;
  const { navigation, sessionStorage } = view;
  const tops = new Map(
    JSON.parse(sessionStorage.getItem(STORAGE_KEY) ?? "[]") as [
      string,
      number,
    ][],
  );
  let entry: string | null = null;
  // Vị trí đang chờ đặt lại; trang nạp dữ liệu dần nên lúc đầu có thể chưa đủ dài.
  let wanted: number | null = null;
  let applied = 0;
  const growth = new ResizeObserver(apply);

  function apply(): void {
    if (wanted === null) return;
    pane.scrollTop = wanted;
    applied = pane.scrollTop;
    // Màn hình tỉ lệ lẻ làm tròn vị trí cuộn theo điểm ảnh thật.
    if (Math.abs(applied - wanted) < 1) stopWaiting();
  }

  function stopWaiting(): void {
    wanted = null;
    growth.disconnect();
  }

  function onScroll(): void {
    if (wanted !== null) {
      // Chính lượt đặt lại phát sự kiện này; vị trí khác đi là trang hoặc tác giả đã cuộn, thôi không đặt nữa.
      if (pane.scrollTop === applied) return;
      stopWaiting();
    }
    if (entry !== null) tops.set(entry, pane.scrollTop);
  }

  function startAtTop(): void {
    stopWaiting();
    pane.scrollTop = 0;
  }

  function follow(): void {
    const key = navigation.currentEntry?.key ?? null;
    if (key === entry) return;
    stopWaiting();
    entry = key;
    if (key === null) return;
    const saved = tops.get(key);
    if (saved === undefined) {
      tops.set(key, pane.scrollTop);
      return;
    }
    wanted = saved;
    for (const child of pane.children) growth.observe(child);
    apply();
  }

  function save(): void {
    const alive = new Set(navigation.entries().map(({ key }) => key));
    sessionStorage.setItem(
      STORAGE_KEY,
      JSON.stringify([...tops].filter(([key]) => alive.has(key))),
    );
  }

  const inputs = ["wheel", "keydown", "pointerdown"] as const;
  pane.addEventListener("scroll", onScroll);
  view.addEventListener("pagehide", save);
  for (const type of inputs)
    view.addEventListener(type, stopWaiting, { capture: true, passive: true });

  return {
    startAtTop,
    follow,
    dispose() {
      stopWaiting();
      save();
      pane.removeEventListener("scroll", onScroll);
      view.removeEventListener("pagehide", save);
      for (const type of inputs)
        view.removeEventListener(type, stopWaiting, { capture: true });
    },
  };
}
