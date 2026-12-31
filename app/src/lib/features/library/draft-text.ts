// Chữ của một Bản thảo trong danh sách và ở đầu Studio (phiếu P-B59).
import { t } from "../../i18n/translate";

export { firstLine } from "../../text/first-line";

const DAY_MS = 86_400_000;
const DAYS_PER_WEEK = 7;

const RELATIVE = new Intl.RelativeTimeFormat("vi", { numeric: "auto" });
const DATE = new Intl.DateTimeFormat("vi", {
  day: "numeric",
  month: "numeric",
  year: "numeric",
});

// Chữ thay cho tên khi bản thảo chưa đặt tên; nơi dùng in mờ.
export function draftStandIn(line: string): string {
  return line.trim() || t("studio.page.draft_untitled");
}

// «Hôm nay», «Hôm qua», «3 ngày trước» theo ngày địa phương; từ một tuần trở đi ghi ngày.
export function editedText(editedMs: number, now = new Date()): string {
  const edited = new Date(editedMs);
  const days = Math.round((dayStart(now) - dayStart(edited)) / DAY_MS);
  if (days < 0 || days >= DAYS_PER_WEEK) return DATE.format(edited);
  const text = RELATIVE.format(-days, "day");
  return text.charAt(0).toLocaleUpperCase("vi") + text.slice(1);
}

function dayStart(date: Date): number {
  return Date.UTC(date.getFullYear(), date.getMonth(), date.getDate());
}
