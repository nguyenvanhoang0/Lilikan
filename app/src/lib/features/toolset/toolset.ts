// Công cụ đang bật ở một phạm vi, đọc từ kết quả của lõi (phiếu P-B84, P-E04). Không tính lại ở giao diện:
// màn chỉ đổi dạng dữ liệu của `cfg_tools_get`, `cfg_tools_change` sang dạng để vẽ.
import type { AppliedKit } from "../../types/gen/AppliedKit";
import type { CfgToolsGetRes } from "../../types/gen/CfgToolsGetRes";
import type { StoryId } from "../../types/gen/StoryId";
import type { ToolsEdit } from "../../types/gen/ToolsEdit";
import type { ToolsState } from "../../types/gen/ToolsState";
import type { ToolsTarget } from "../../types/gen/ToolsTarget";
import type { VolumeId } from "../../types/gen/VolumeId";
import { CATALOG, isMissing, kitContent, type ToolModule } from "./catalog";

export type Level = "basic" | "adv";
export type Mode = "off" | Level;

export const STORY_SCOPE = "story";
export const NEW_STORY_SCOPE = "new-story";
// Hai phạm vi trên, hoặc mã Quyển.
export type ToolScope = string;

export interface ToolState {
  // Chỉ tính tính năng bản này đã có.
  readonly mode: Mode;
  readonly features: readonly string[];
  // Đã chọn trước mà bản này chưa có; phiếu sau làm xong thì chạy.
  readonly waiting: readonly string[];
  // Mô-đun gốc còn thiếu. Mô-đun đang tắt thì đây là lý do nó tắt theo.
  readonly missing: readonly string[];
}

export type ToolStates = ReadonlyMap<string, ToolState>;

// Cách viết và gói đang chọn ở màn. `base` trống khi bộ Truyện nhận lúc tạo không khớp cách viết nào.
export interface KitChoice {
  readonly base: string | null;
  readonly packs: readonly string[];
  // Còn theo mặc định lúc tạo Truyện, chưa áp bộ nào.
  readonly received: boolean;
  // Bộ đã áp có nội dung khác danh mục của bản đang chạy: áp lại thì nhận phần mới.
  readonly outdated: boolean;
}

export type ToolEdit =
  | { readonly kind: "switch"; readonly module: string; readonly on: boolean }
  | { readonly kind: "level"; readonly module: string; readonly level: Level }
  | { readonly kind: "reset"; readonly module: string }
  | { readonly kind: "base"; readonly base: string }
  | { readonly kind: "packs"; readonly packs: readonly string[] };

export const isVolume = (scope: ToolScope): boolean =>
  scope !== STORY_SCOPE && scope !== NEW_STORY_SCOPE;

// `waiting`: có phần Nâng cao nhưng bản này chưa có phần nào.
export function advancedPart({
  features,
}: ToolModule): "ready" | "waiting" | "none" {
  const adv = features.filter(({ level }) => level === "adv");
  if (adv.length === 0) return "none";
  return adv.some(({ missing }) => !missing) ? "ready" : "waiting";
}

export function targetOf(
  scope: ToolScope,
  storyId: StoryId | null,
): ToolsTarget {
  if (scope === NEW_STORY_SCOPE || storyId === null) return { kind: "library" };
  return scope === STORY_SCOPE
    ? { kind: "story", id: storyId }
    : { kind: "volume", id: scope as VolumeId };
}

// Lõi chỉ có một thao tác «bộ», nên đổi cách viết giữ các gói và đổi gói giữ cách viết. Truyện chưa áp bộ nào thì
// thêm gói giữ nguyên phần đang có; bộ không tên thì chỉ còn phần đang có đó, trên «Tự chọn từ đầu».
// `journey`: bật luôn Hành trình viết cho cả Thư viện.
export function coreEdit(
  edit: ToolEdit,
  kit: KitChoice,
  journey = false,
): ToolsEdit {
  const more = journey ? { library_journey: true } : {};
  switch (edit.kind) {
    case "base":
      return { kind: "kit", base: edit.base, packs: [...kit.packs], ...more };
    case "packs":
      return {
        kind: "kit",
        base: kit.base ?? "none",
        packs: [...edit.packs],
        ...(kit.received ? { keep_received: true } : {}),
        ...more,
      };
    default:
      return edit;
  }
}

function isOutdated({ base, packs, features }: AppliedKit): boolean {
  if (features === null) return false;
  const now = kitContent(base, packs);
  return now.size !== features.length || features.some((key) => !now.has(key));
}

// Chưa áp bộ nào: «Mặc định cho Truyện mới» theo bộ mặc định của danh mục, Truyện theo bộ đã nhận lúc tạo.
export function kitAt(
  scope: ToolScope,
  tools: Pick<CfgToolsGetRes, "kit" | "received"> | null,
): KitChoice {
  if (tools?.kit)
    return {
      base: tools.kit.base,
      packs: tools.kit.packs,
      received: false,
      outdated: isOutdated(tools.kit),
    };
  const received = scope !== NEW_STORY_SCOPE;
  return {
    base: received ? (tools?.received?.base ?? null) : CATALOG.newStoryBase,
    packs: tools?.received?.packs ?? [],
    received,
    outdated: false,
  };
}

function statesFrom(
  isOn: (feature: string) => boolean,
  blocked: ToolsState["missing_dependencies"],
  inVolume = false,
): ToolStates {
  const states = new Map<string, ToolState>();
  // `CATALOG` để mô-đun gốc đứng trước mô-đun cần nó, nên một lượt là đủ.
  for (const { id, requires, features } of CATALOG.modules) {
    const chosen = features.filter(({ key }) => isOn(key));
    const on = chosen.filter(({ missing }) => !missing);
    let mode: Mode = "off";
    if (on.length > 0)
      mode = on.some(({ level }) => level === "adv") ? "adv" : "basic";
    states.set(id, {
      mode,
      features: on.map(({ key }) => key),
      waiting: chosen.map(({ key }) => key).filter(isMissing),
      // Ở Quyển, công cụ cần mô-đun khác đều theo cả Truyện, nên thiếu gì là theo lõi báo ở Truyện.
      missing:
        mode === "off" || inVolume
          ? (blocked[id] ?? [])
          : requires.filter((root) => states.get(root)?.mode === "off"),
    });
  }
  return states;
}

export const statesOf = (state: ToolsState, inVolume = false): ToolStates =>
  statesFrom(
    (key) => state.features[key] === true,
    state.missing_dependencies,
    inVolume,
  );

export const readStates = (
  { configuration }: CfgToolsGetRes,
  inVolume = false,
): ToolStates =>
  statesFrom(
    (key) => configuration.features[key]?.value === true,
    configuration.missing_dependencies,
    inVolume,
  );
