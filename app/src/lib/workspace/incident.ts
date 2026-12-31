import { emit } from "@tauri-apps/api/event";
import { isTauri } from "../bridge/runtime";
import type { CfgIncidentGetRes } from "../types/gen/CfgIncidentGetRes";

export type IncidentNotice = "reloaded" | "forced_close";

// Kết cục lần trước giữ nguyên trong IPC suốt tiến trình. Dải 2d chỉ hiện một lần trong tab này.
const FORCED_CLOSE_SEEN = "lilikan:forced-close-seen";

export function incidentNotice(
  incident: CfgIncidentGetRes,
): IncidentNotice | null {
  if (incident.reloaded > 0) return "reloaded";
  if (
    incident.previous_outcome !== "forced_close" ||
    sessionStorage.getItem(FORCED_CLOSE_SEEN)
  )
    return null;
  return "forced_close";
}

export function markIncidentShown(notice: IncidentNotice): void {
  if (notice === "forced_close") sessionStorage.setItem(FORCED_CLOSE_SEEN, "1");
}

// Adapter chỉ mở thư mục phần chẩn đoán của ứng dụng; giao diện không gửi đường dẫn.
export function openIncidentLogs(): void {
  if (isTauri())
    void emit("lilikan://incident-open-logs").catch(() => undefined);
}
