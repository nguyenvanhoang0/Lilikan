// Mở địa chỉ ở trình duyệt mặc định (phiếu P-F07). Quyền của Tauri ở `src-tauri/capabilities/default.json` chặn thêm
// một lớp: chỉ `http`, `https`, `mailto`.
import { openUrl } from "@tauri-apps/plugin-opener";
import { isTauri } from "../bridge/runtime";
import { linkAddress } from "./link-address";

export async function openLink(value: string): Promise<void> {
  const href = linkAddress(value);
  if (href === null) throw new Error("Link address is not allowed");
  // Quyền so mẫu theo chữ thường, còn địa chỉ tác giả gõ có thể là `HTTPS://`.
  const address = new URL(href).href;
  if (isTauri()) await openUrl(address);
  else window.open(address, "_blank", "noopener,noreferrer");
}
