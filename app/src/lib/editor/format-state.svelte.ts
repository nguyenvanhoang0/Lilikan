// Trạng thái định dạng của Doc đang sửa, dùng chung cho thanh định dạng, thanh nổi và menu chuột phải (P-B75, P-F03).
import { untrack } from "svelte";
import type { DocEditor } from "./create-editor";
import { LOCKED_FORMAT, type FormatSnapshot } from "./format";

// Gọi lúc dựng thành phần. `docEditor` trả `null` khi không Doc nào sửa được.
export function followFormat(docEditor: () => DocEditor | null): {
  readonly current: FormatSnapshot;
} {
  let snapshot = $state.raw<FormatSnapshot>(LOCKED_FORMAT);
  $effect(() => {
    const format = docEditor()?.format;
    if (format === undefined) {
      snapshot = LOCKED_FORMAT;
      return;
    }
    const refresh = () => {
      const next = format.snapshot();
      const keys = Object.keys(next) as (keyof FormatSnapshot)[];
      // Gõ chữ thường không đổi trạng thái nút nào: khỏi dựng lại thanh.
      if (keys.some((key) => next[key] !== snapshot[key])) snapshot = next;
    };
    // Chỉ đăng ký lại khi đổi trình soạn, không phải mỗi lần trạng thái đổi.
    untrack(refresh);
    return format.subscribe(refresh);
  });
  return {
    get current() {
      return snapshot;
    },
  };
}
