import type { JourGoalProgressGetRes } from "../lib/types/gen/JourGoalProgressGetRes";

// Tổng đã đo từ đầu kỳ tới `today`. `null` khi hôm nay tạm dừng hoặc chưa ngày nào có số: «chưa đo» không đọc thành 0.
// `partial` khi có ngày đã qua thiếu số vì tắt ghi hay thiếu căn cứ; ngày tạm dừng không tính là thiếu.
export function periodCount(
  { days }: Pick<JourGoalProgressGetRes, "days">,
  today: string,
): { readonly value: number; readonly partial: boolean } | null {
  const past = days.filter(({ day }) => day <= today);
  if (past.at(-1)?.status === "paused") return null;
  const counted = past.filter(({ value }) => value !== null);
  if (counted.length === 0) return null;
  return {
    value: counted.reduce((sum, { value }) => sum + (value ?? 0), 0),
    partial: past.some(
      ({ status }) => status !== "measured" && status !== "paused",
    ),
  };
}
