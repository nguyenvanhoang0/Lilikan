// Gom ví dụ catalog của mọi thành phần trong `lib/ui` (phiếu P-B02).
// Không có danh sách chung: thêm tệp `*.catalog.svelte` ở bất kỳ thư mục con nào là đủ.
import type { Component } from "svelte";

export interface CatalogEntry {
  // Thư mục con của lib/ui chứa ví dụ, ví dụ `token`.
  readonly area: string;
  // Tên tệp bỏ đuôi `.catalog.svelte`, ví dụ `Tokens`.
  readonly name: string;
  readonly component: Component;
}

const modules = import.meta.glob<Component>("../**/*.catalog.svelte", {
  eager: true,
  import: "default",
});

const SUFFIX = ".catalog.svelte";

// Đường dẫn glob luôn có dạng `../<thư mục>/.../<Tên>.catalog.svelte`.
export function toEntry(path: string, component: Component): CatalogEntry {
  const parts = path.split("/").slice(1);
  const file = parts[parts.length - 1] ?? path;
  return {
    area: parts.slice(0, -1).join("/"),
    name: file.slice(0, -SUFFIX.length),
    component,
  };
}

export const CATALOG_ENTRIES: readonly CatalogEntry[] = Object.entries(modules)
  .sort(([a], [b]) => a.localeCompare(b))
  .map(([path, component]) => toEntry(path, component));
