// Công cụ đang bật ở một phạm vi, đọc từ kết quả của lõi (phiếu P-B84, P-E04). Không tính lại ở giao diện:
// màn chỉ đổi dạng dữ liệu của `cfg_tools_get`, `cfg_tools_change` sang dạng để vẽ.
import type { AppliedKit } from "../../types/gen/AppliedKit";
import type { CfgToolsGetRes } from "../../types/gen/CfgToolsGetRes";
import type { StoryId } from "../../types/gen/StoryId";
import type { ToolsEdit } from "../../types/gen/ToolsEdit";
import type { ToolsState } from "../../types/gen/ToolsState";
import type { ToolsTarget } from "../../types/gen/ToolsTarget";
import type { VolumeId } from "../../types/gen/VolumeId";
import { CATALOG, type ToolModule } from "./catalog";

export type Level = "basic" | "adv";
export type Mode = "off" | Level;

export const STORY_SCOPE = "story";
export const NEW_STORY_SCOPE = "new-story";
// Hai phạm vi trên, hoặc mã Quyển.
export type ToolScope = string;

export interface ToolState {
  readonly mode: Mode;
  readonly features: readonly string[];
  // Mô-đun gốc còn thiếu. Mô-đun đang tắt thì đây là lý do nó tắt theo.
  readonly missing: readonly string[];
}

export type ToolStates = ReadonlyMap<string, ToolState>;

// Cách viết và gói đang chọn ở màn. `base` trống khi Truyện còn theo mặc định lúc tạo.
export interface KitChoice {
  readonly base: string | null;
  readonly packs: readonly string[];
}

export type ToolEdit =
  | { readonly kind: "switch"; readonly module: string; readonly on: boolean }
  | { readonly kind: "level"; readonly module: string; readonly level: Level }
  | { readonly kind: "reset"; readonly module: string }
  | { readonly kind: "base"; readonly base: string }
  | { readonly kind: "packs"; readonly packs: readonly string[] };

export const isVolume = (scope: ToolScope): boolean =>
  scope !== STORY_SCOPE && scope !== NEW_STORY_SCOPE;

export const hasAdvanced = (module: ToolModule): boolean =>
  module.features.some(({ level }) => level === "adv");

export function targetOf(
  scope: ToolScope,
  storyId: StoryId | null,
): ToolsTarget {
  if (scope === NEW_STORY_SCOPE || storyId === null) return { kind: "library" };
  return scope === STORY_SCOPE
    ? { kind: "story", id: storyId }
    : { kind: "volume", id: scope as VolumeId };
}

// Lõi chỉ có một thao tác «bộ», nên đổi cách viết giữ các gói và đổi gói giữ cách viết.
export function coreEdit(edit: ToolEdit, kit: KitChoice): ToolsEdit {
  switch (edit.kind) {
    case "base":
      return { kind: "kit", base: edit.base, packs: [...kit.packs] };
    case "packs":
      return {
        kind: "kit",
        base: kit.base ?? CATALOG.newStoryBase,
        packs: [...edit.packs],
      };
    default:
      return edit;
  }
}

// «Mặc định cho Truyện mới» chưa áp bộ nào thì theo bộ mặc định của danh mục; Truyện thì chưa có cách viết.
export const kitAt = (scope: ToolScope, kit: AppliedKit | null): KitChoice =>
  kit ?? {
    base: scope === NEW_STORY_SCOPE ? CATALOG.newStoryBase : null,
    packs: [],
  };

function statesFrom(
  isOn: (feature: string) => boolean,
  blocked: ToolsState["missing_dependencies"],
): ToolStates {
  const states = new Map<string, ToolState>();
  // `CATALOG` để mô-đun gốc đứng trước mô-đun cần nó, nên một lượt là đủ.
  for (const { id, requires, features } of CATALOG.modules) {
    const on = features.filter(({ key }) => isOn(key));
    let mode: Mode = "off";
    if (on.length > 0)
      mode = on.some(({ level }) => level === "adv") ? "adv" : "basic";
    states.set(id, {
      mode,
      features: on.map(({ key }) => key),
      // Ở Quyển, kết quả đọc không nêu mô-đun gốc thiếu của mô-đun còn bật; danh mục đủ để biết.
      missing:
        mode === "off"
          ? (blocked[id] ?? [])
          : requires.filter((root) => states.get(root)?.mode === "off"),
    });
  }
  return states;
}

export const statesOf = (state: ToolsState): ToolStates =>
  statesFrom((key) => state.features[key] === true, state.missing_dependencies);

export const readStates = ({ configuration }: CfgToolsGetRes): ToolStates =>
  statesFrom(
    (key) => configuration.features[key]?.value === true,
    configuration.missing_dependencies,
  );
