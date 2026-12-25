// Các dòng của hộp xem trước (phiếu P-B84; A22 mục 1): hiệu của hai lần tính, trước và sau thay đổi.
import {
  applyEdit,
  isVolume,
  NEW_STORY_SCOPE,
  ownTools,
  statesOf,
  STORY_SCOPE,
  type Catalog,
  type Mode,
  type ToolEdit,
  type ToolScope,
  type ToolsetSettings,
  type ToolState,
  type ToolStates,
} from "./toolset";

export type PreviewLine =
  | { kind: "on"; module: string; mode: Mode; volume?: string }
  | {
      kind: "off";
      module: string;
      blockedBy: readonly string[];
      // Tác giả không tắt nó: nó chỉ bật kéo theo, nay không còn công cụ nào cần.
      unneeded: boolean;
      volume?: string;
    }
  | { kind: "level"; module: string; from: Mode; to: Mode; volume?: string }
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
      blockedBy: readonly string[];
      volume?: undefined;
    }
  | { kind: "volume"; module: string; mode: Mode; volume: string }
  | { kind: "story" }
  | { kind: "data"; wiki: boolean };

export interface Preview {
  readonly next: ToolsetSettings;
  // Không hàng nào đổi: vẫn áp được, để ghi nhận gói hoặc bỏ dấu tự chỉnh.
  readonly unchanged: boolean;
  readonly lines: readonly PreviewLine[];
}

const OFF: ToolState = { mode: "off", features: [], blockedBy: [] };
const at = (states: ToolStates, id: string): ToolState => states.get(id) ?? OFF;

const missingFrom = (a: readonly string[], b: readonly string[]): string[] =>
  a.filter((key) => !b.includes(key));

function changeOf(
  module: string,
  before: ToolState,
  after: ToolState,
  unneeded: boolean,
  volume?: string,
): PreviewLine | undefined {
  const place = volume === undefined ? {} : { volume };
  if (before.mode === "off" && after.mode === "off") return undefined;
  if (before.mode === "off")
    return { kind: "on", module, mode: after.mode, ...place };
  if (after.mode === "off")
    return {
      kind: "off",
      module,
      blockedBy: after.blockedBy,
      unneeded: unneeded && after.blockedBy.length === 0,
      ...place,
    };
  if (before.mode !== after.mode)
    return {
      kind: "level",
      module,
      from: before.mode,
      to: after.mode,
      ...place,
    };
  const added = missingFrom(after.features, before.features);
  const removed = missingFrom(before.features, after.features);
  return added.length + removed.length > 0
    ? { kind: "features", module, added, removed, ...place }
    : undefined;
}

const same = (a: ToolState, b: ToolState): boolean =>
  a.mode === b.mode &&
  missingFrom(a.features, b.features).length === 0 &&
  missingFrom(b.features, a.features).length === 0;

export function previewEdit(
  catalog: Catalog,
  settings: ToolsetSettings,
  scope: ToolScope,
  edit: ToolEdit,
): Preview {
  const next = applyEdit(catalog, settings, scope, edit);
  const before = statesOf(catalog, settings, scope);
  const after = statesOf(catalog, next, scope);
  const ids = catalog.modules.map(({ id }) => id);

  // Bấm một mô-đun mà mô-đun khác tắt theo. Đổi cách viết hay gói thì công cụ tắt vì bộ mới không có nó.
  const follows = (id: string) => "module" in edit && edit.module !== id;

  const changes = ids.flatMap(
    (id) => changeOf(id, at(before, id), at(after, id), follows(id)) ?? [],
  );
  const volumeKeeps: PreviewLine[] = [];
  if (scope === STORY_SCOPE)
    for (const volume of Object.keys(settings.volumes)) {
      const own = ownTools(settings, volume);
      if (Object.keys(own).length === 0) continue;
      const was = statesOf(catalog, settings, volume);
      const now = statesOf(catalog, next, volume);
      for (const id of ids) {
        const change = changeOf(
          id,
          at(was, id),
          at(now, id),
          follows(id),
          volume,
        );
        const storyChanged = !same(at(before, id), at(after, id));
        // Quyển đổi y như Truyện thì dòng của Truyện đã nói.
        const told =
          same(at(was, id), at(before, id)) && same(at(now, id), at(after, id));
        if (change && !told) changes.push(change);
        else if (!change && (id in own || storyChanged))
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
          const { blockedBy } = at(after, id);
          return blockedBy.length > 0 && at(before, id).mode === "off"
            ? { kind: "blocked", module: id, blockedBy }
            : [];
        })
      : [];

  if (changes.length === 0) return { next, unchanged: true, lines: blocked };

  // Tắt là ẩn, không xóa. Truyện mới thì chưa có dữ liệu để giữ.
  const hides = changes.filter(
    (line) =>
      line.kind === "off" ||
      (line.kind === "level" && line.to === "basic") ||
      (line.kind === "features" && line.removed.length > 0),
  );
  const keeps: PreviewLine[] = [
    ...blocked,
    ...volumeKeeps,
    ...(isVolume(scope) ? [{ kind: "story" } as const] : []),
    ...(hides.length > 0 && scope !== NEW_STORY_SCOPE
      ? [
          {
            kind: "data",
            wiki: hides.some(
              (line) => line.kind === "off" && line.module === "m02_wiki",
            ),
          } as const,
        ]
      : []),
  ];
  return { next, unchanged: false, lines: [...changes, ...keeps] };
}
