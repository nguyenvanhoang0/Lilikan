// Các dòng của hộp xem trước (phiếu P-B84, P-E04; A22 mục 1): hiệu giữa trước và sau mà lõi trả.
import type { CfgToolsChangeRes } from "../../types/gen/CfgToolsChangeRes";
import { CATALOG, isStoryWide, JOURNEY } from "./catalog";
import {
  isVolume,
  NEW_STORY_SCOPE,
  statesOf,
  type Mode,
  type ToolEdit,
  type ToolScope,
  type ToolState,
  type ToolStates,
} from "./toolset";

export type PreviewLine =
  | { kind: "on"; module: string; mode: Mode; volume?: string }
  | {
      kind: "off";
      module: string;
      missing: readonly string[];
      volume?: string;
    }
  | {
      kind: "level";
      module: string;
      from: Mode;
      to: Mode;
      added: readonly string[];
      removed: readonly string[];
      volume?: string;
    }
  | {
      kind: "features";
      module: string;
      added: readonly string[];
      removed: readonly string[];
      volume?: string;
    }
  | {
      kind: "blocked";
      module: string;
      missing: readonly string[];
      volume?: undefined;
    }
  | {
      kind: "volume";
      module: string;
      mode: Mode;
      volume: string;
    }
  | { kind: "story" }
  | { kind: "data" };

export interface Preview {
  // Không hàng nào đổi: vẫn áp được, để ghi nhận gói hoặc bỏ dấu tự chỉnh.
  readonly unchanged: boolean;
  readonly lines: readonly PreviewLine[];
  // Phần được chọn thêm mà bản này chưa có.
  readonly waiting: readonly string[];
}

const OFF: ToolState = { mode: "off", features: [], waiting: [], missing: [] };
const at = (states: ToolStates, id: string): ToolState => states.get(id) ?? OFF;

const missingFrom = (a: readonly string[], b: readonly string[]): string[] =>
  a.filter((key) => !b.includes(key));

function changeOf(
  module: string,
  before: ToolState,
  after: ToolState,
  volume?: string,
): PreviewLine | undefined {
  const place = volume === undefined ? {} : { volume };
  if (before.mode === "off" && after.mode === "off") return undefined;
  if (before.mode === "off")
    return { kind: "on", module, mode: after.mode, ...place };
  if (after.mode === "off")
    return { kind: "off", module, missing: after.missing, ...place };
  const added = missingFrom(after.features, before.features);
  const removed = missingFrom(before.features, after.features);
  if (before.mode !== after.mode)
    return {
      kind: "level",
      module,
      from: before.mode,
      to: after.mode,
      added,
      removed,
      ...place,
    };
  return added.length + removed.length > 0
    ? { kind: "features", module, added, removed, ...place }
    : undefined;
}

const same = (a: ToolState, b: ToolState): boolean =>
  a.mode === b.mode &&
  missingFrom(a.features, b.features).length === 0 &&
  missingFrom(b.features, a.features).length === 0;

export function previewLines(
  scope: ToolScope,
  edit: ToolEdit,
  result: Pick<CfgToolsChangeRes, "before" | "after" | "volumes">,
): Preview {
  const inVolume = isVolume(scope);
  const before = statesOf(result.before, inVolume);
  const after = statesOf(result.after, inVolume);
  // Hành trình viết có dòng riêng của cả Thư viện; công cụ theo cả Truyện không đổi theo Quyển.
  const ids = CATALOG.modules
    .map(({ id }) => id)
    .filter((id) => !inVolume || !isStoryWide(id));
  const waiting = missingFrom(
    ids.flatMap((id) => at(after, id).waiting),
    ids.flatMap((id) => at(before, id).waiting),
  );

  const changes = ids.flatMap(
    (id) => changeOf(id, at(before, id), at(after, id)) ?? [],
  );
  // Lõi chỉ trả Quyển có lựa chọn riêng.
  const volumeKeeps: PreviewLine[] = [];
  for (const { volume_id: volume, ...states } of result.volumes) {
    const was = statesOf(states.before, true);
    const now = statesOf(states.after, true);
    for (const id of ids) {
      if (isStoryWide(id) || id === JOURNEY) continue;
      const change = changeOf(id, at(was, id), at(now, id), volume);
      const apart = !same(at(now, id), at(after, id));
      // Quyển đổi y như Truyện thì dòng của Truyện đã nói.
      const told = same(at(was, id), at(before, id)) && !apart;
      if (change && !told) changes.push(change);
      else if (!change && apart)
        volumeKeeps.push({
          kind: "volume",
          module: id,
          mode: at(now, id).mode,
          volume,
        });
    }
  }

  // Đổi cách viết, gói: nêu công cụ mà bộ mới có nhưng vẫn tắt vì tác giả đã tắt mô-đun gốc.
  const blocked: PreviewLine[] =
    edit.kind === "base" || edit.kind === "packs"
      ? ids.flatMap((id) => {
          const { mode, missing } = at(after, id);
          return mode === "off" &&
            missing.length > 0 &&
            at(before, id).mode === "off"
            ? { kind: "blocked", module: id, missing }
            : [];
        })
      : [];

  if (changes.length === 0) return { unchanged: true, lines: blocked, waiting };

  // Tắt là ẩn, không xóa. Truyện mới thì chưa có dữ liệu để giữ.
  const hides = changes.some(
    (line) =>
      line.kind === "off" ||
      (line.kind === "level" && line.to === "basic") ||
      (line.kind === "features" && line.removed.length > 0),
  );
  const keeps: PreviewLine[] = [
    ...blocked,
    ...volumeKeeps,
    ...(isVolume(scope) ? [{ kind: "story" } as const] : []),
    ...(hides && scope !== NEW_STORY_SCOPE ? [{ kind: "data" } as const] : []),
  ];
  return { unchanged: false, lines: [...changes, ...keeps], waiting };
}
