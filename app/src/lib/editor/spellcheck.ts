// Thiết lập `ed.spellcheck` (phiếu P-E57) đi thẳng từ vỏ app tới mọi vùng viết: khung Soạn thảo và bài hồ sơ nằm dưới
// nhiều tầng thành phần không cần biết thiết lập này.
import { getContext, setContext } from "svelte";

const KEY = Symbol("editor-spellcheck");

// Tắt: tên riêng tiếng Việt và tên tự đặt bị gạch đỏ khắp trang (MD-140).
export const DEFAULT_SPELLCHECK = false;

export function provideSpellcheck(read: () => boolean): void {
  setContext(KEY, read);
}

export function spellcheckSetting(): () => boolean {
  return (
    getContext<(() => boolean) | undefined>(KEY) ?? (() => DEFAULT_SPELLCHECK)
  );
}
