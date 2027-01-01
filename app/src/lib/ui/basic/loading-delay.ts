// Khoảng chờ chung trước khi màn hay khối được hiện «Đang tải…» (phiếu P-E79). Chỉ đọc tham số ở đây.
import { PARAMS } from "../../types/gen/params";

export function afterLoadingDelay(run: () => void): () => void {
  const timer = globalThis.setTimeout(run, PARAMS.cua_so.hien_dang_tai);
  return () => globalThis.clearTimeout(timer);
}
