// Trang đã hiện dải «chỉ đọc» ở đầu thì màn nằm trong nó không hiện thêm một dải giống hệt (phiếu P-F97).
import { getContext, setContext } from "svelte";

const KEY = Symbol("read-only-notice");

export function showsReadOnly(shown: () => boolean): void {
  setContext(KEY, shown);
}

// Gọi lúc dựng; hàm trả về cho biết trang chứa đang có dải hay không.
export const readOnlyShown = (): (() => boolean) =>
  getContext<(() => boolean) | undefined>(KEY) ?? (() => false);
