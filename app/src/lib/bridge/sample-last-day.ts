// Mốc trong 24 giờ gần nhất của bộ lệnh mẫu, theo luật của `select_day_history` ở lõi (phiếu P-E95). Tệp mẫu
// `tests/fixtures/versions-last-day.json` kiểm cả hai bên.
import type { DayRevisions } from "../types/gen/DayRevisions";
import { PARAMS } from "../types/gen/params";
import type { VerListRes } from "../types/gen/VerListRes";

const MINUTE_MS = 60_000;

export function lastDay(
  list: Omit<VerListRes, "last_day">,
  now: number,
): DayRevisions {
  const rules = PARAMS.lich_su;
  const window = rules.moc_ky_thuat_cua_so * 60 * MINUTE_MS;
  const interval = rules.moc_trong_ngay_moi * MINUTE_MS;
  const held = new Set([
    ...list.versions.map((item) => item.tip_revision_id),
    ...list.checkpoints.map((item) => item.revision_id),
  ]);
  const intervals = new Set<string>();
  const counts = new Map<string, number>();
  const points = new Set<string>();
  const saves = new Set<string>();
  // `revisions` xếp theo thứ tự ghi trong từng phiên bản; đi từ lần ghi sau cùng.
  for (const item of list.revisions.toReversed()) {
    const { revision_id, version_id, saved_utc_ms } = item;
    if (saved_utc_ms < now - window) continue;
    const slot = Math.floor(Math.min(saved_utc_ms, now + window) / interval);
    const key = `${version_id}:${slot}`;
    if (!intervals.has(key)) points.add(revision_id);
    intervals.add(key);
    const count = counts.get(version_id) ?? 0;
    if (
      item.save_kind === "auto" &&
      !held.has(revision_id) &&
      count < rules.moc_ky_thuat_so_luong
    ) {
      counts.set(version_id, count + 1);
      saves.add(revision_id);
    }
  }
  const pick = (ids: ReadonlySet<string>) =>
    list.revisions.filter((item) => ids.has(item.revision_id));
  return { day_points: pick(points), latest_saves: pick(saves) };
}
