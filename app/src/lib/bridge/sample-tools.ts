// Bộ công cụ của cầu mẫu và bản mẫu (phiếu P-E04): phép tính của N6 chép gọn. App thật luôn lấy kết quả từ lõi.
// Bộ thử Rust và Node cùng đọc `docs/phat-trien/hop-dong/mau-cong-cu/cfg_tools_cases.json` để hai bên không lệch.
import type { AppliedKit } from "../types/gen/AppliedKit";
import type { CfgScopeGetRes } from "../types/gen/CfgScopeGetRes";
import type { CfgToolsChangeRes } from "../types/gen/CfgToolsChangeRes";
import type { ModuleLevel } from "../types/gen/ModuleLevel";
import type { OpId } from "../types/gen/OpId";
import type { ReceivedKit } from "../types/gen/ReceivedKit";
import type { ScopeTarget } from "../types/gen/ScopeTarget";
import type { StoryId } from "../types/gen/StoryId";
import { TOOL_CATALOG } from "../types/gen/tool-catalog";
import type { ToolsEdit } from "../types/gen/ToolsEdit";
import type { ToolsState } from "../types/gen/ToolsState";
import type { ToolsTarget } from "../types/gen/ToolsTarget";
import type { VolumeId } from "../types/gen/VolumeId";
import type { WritingCommands } from "./commands";

const RANK: Record<ModuleLevel, number> = { off: 0, basic: 1, adv: 2 };
const LIBRARY = "library";
const CATALOG_SOURCE = "catalog";
// Như `STORY_WIDE` và `JOURNEY` của lõi: bốn công cụ chạy theo cả Truyện, Hành trình viết theo cả Thư viện (P-F62).
const STORY_WIDE = ["m03_rel", "m05_cal", "m06_prop", "m07_moc"];
const JOURNEY = "m08_journey";
const JOURNEY_FEATURE = "jour.goal";
const PAIR_FEATURE = "lang.pair";
const LIBRARY_FEATURES = ["idea.quick", "idea.review", "wiki.prof", "tl.lin"];
export const LOOSE_DRAFTS = "lang.loose_drafts";

interface Module {
  readonly id: string;
  readonly requires: readonly string[];
  readonly features: readonly {
    readonly key: string;
    readonly level: "basic" | "adv";
  }[];
}
const MODULES: readonly Module[] = TOOL_CATALOG.modules;
const KITS: readonly {
  readonly key: string;
  readonly features: readonly string[];
}[] = [...TOOL_CATALOG.bases, ...TOOL_CATALOG.packs];

// Dòng tác giả ghim và bộ đang áp tại một phạm vi.
interface Rows {
  modules: Record<string, ModuleLevel>;
  features: Record<string, boolean>;
  kit: AppliedKit | null;
  // Mục tự chỉnh nằm trong bộ đang áp.
  manual?: Record<string, boolean>;
}

// Lựa chọn còn hiệu lực khi đi từ phạm vi trên xuống.
interface Choices {
  modules: Record<string, { level: ModuleLevel; source: string }>;
  features: Record<string, boolean>;
}

interface Turn {
  op_id: string;
  scope: string;
  before: Rows;
  after: Rows;
  undo_of: string | null;
  // Lượt ở Truyện đã đổi Hành trình viết của Thư viện sang giá trị này.
  journey?: boolean;
}

type KitContent = Pick<AppliedKit, "base" | "packs" | "features">;

export interface SampleToolsState {
  rows: Record<string, Rows>;
  // Mặc định Thư viện mà Truyện nhận lúc tạo. Truyện của bộ mẫu không có mục thì theo bộ mặc định của danh mục.
  received: Record<string, Choices>;
  // Tên bộ Truyện đã nhận; `null` là không khớp cách viết nào. Không có mục thì là bộ mặc định của danh mục.
  receivedKits?: Record<string, KitContent | null>;
  // «Dịch bản thảo ngoài Truyện». Chưa có thì theo gói Dịch ở mặc định cho Truyện mới, như kho cũ.
  looseDrafts?: boolean;
  turns: Turn[];
}

export const emptyTools = (): SampleToolsState => ({
  rows: {},
  received: {},
  turns: [],
});

interface Host {
  readonly state: SampleToolsState;
  readonly persist: () => void;
  readonly readOnly: boolean;
  readonly fail: typeof import("./sample-commands").fail;
  // Truyện chứa Quyển. Truyện, Quyển không có thì từ chối `notfound.object`.
  readonly storyOf: (target: ToolsTarget) => StoryId | null;
  readonly volumesOf: (story: StoryId) => readonly VolumeId[];
  // Hành trình viết khi tác giả chưa chọn: bản mẫu mở sẵn để xem được màn.
  readonly journey?: boolean;
}

const noRows = (): Rows => ({ modules: {}, features: {}, kit: null });
const noChoices = (): Choices => ({ modules: {}, features: {} });
const without = <T>(
  entries: Record<string, T>,
  keys: readonly string[],
): Record<string, T> =>
  Object.fromEntries(
    Object.entries(entries).filter(([key]) => !keys.includes(key)),
  );
// Trả các khóa này về giá trị cũ, khóa khác giữ nguyên.
const restored = <T>(
  entries: Record<string, T>,
  old: Record<string, T>,
  keys: readonly string[],
): Record<string, T> => ({
  ...without(entries, keys),
  ...Object.fromEntries(
    Object.entries(old).filter(([key]) => keys.includes(key)),
  ),
});
const moduleOf = (id: string): Module | undefined =>
  MODULES.find((module) => module.id === id);
const keysAt = (id: string, level: "basic" | "adv"): string[] =>
  (moduleOf(id)?.features ?? [])
    .filter((feature) => feature.level === level)
    .map(({ key }) => key);
// Lượt áp giữ danh sách tính năng của bộ lúc đó; lượt cũ thì đọc theo danh mục.
const kitFeatures = (kit: {
  base: string;
  packs: readonly string[];
  features?: readonly string[] | null;
}): string[] =>
  kit.features
    ? [...kit.features]
    : [
        ...new Set(
          KITS.filter(
            ({ key }) => key === kit.base || kit.packs.includes(key),
          ).flatMap(({ features }) => features),
        ),
      ].toSorted();
const suggestedBy = ({ kit, manual }: Rows): ReadonlyMap<string, boolean> =>
  new Map([
    ...(kit ? kitFeatures(kit) : []).map((key) => [key, true] as const),
    ...Object.entries(manual ?? {}),
  ]);
const ownerOf = (key: string): string | undefined =>
  MODULES.find(({ features }) => features.some((found) => found.key === key))
    ?.id;

// Một lớp của phép giải: ghim của tác giả thắng gợi ý của bộ; ghim Tắt chặn cả mô-đun cần nó.
function settle(
  choices: Choices,
  rows: Pick<Rows, "modules" | "features">,
  suggested: ReadonlyMap<string, boolean>,
  source: string,
): ToolsState {
  for (const [id, level] of Object.entries(rows.modules))
    choices.modules[id] = { level, source };
  for (const { id, features } of MODULES)
    for (const { key, level } of features) {
      const raised = RANK[rows.modules[id] ?? "off"] >= RANK[level];
      const local = rows.features[key] ?? (raised ? true : suggested.get(key));
      if (local === undefined) continue;
      choices.features[key] = local;
      const above = choices.modules[id];
      if (local && above?.level === "off" && above.source !== source)
        choices.modules = without(choices.modules, [id]);
    }

  const blocked = new Set(
    Object.keys(choices.modules).filter(
      (id) => choices.modules[id]?.level === "off",
    ),
  );
  const chosen = (module: Module): ModuleLevel => {
    let level = choices.modules[module.id]?.level ?? "off";
    if (blocked.has(module.id) && level === "off") return level;
    for (const feature of module.features)
      if (choices.features[feature.key] && RANK[feature.level] > RANK[level])
        level = feature.level;
    return level;
  };
  const levels = new Map(MODULES.map((module) => [module.id, chosen(module)]));
  for (let size = -1; size !== blocked.size;) {
    size = blocked.size;
    for (const { id, requires } of MODULES)
      if (requires.some((root) => blocked.has(root))) blocked.add(id);
  }
  const missing: Record<string, string[]> = {};
  for (const { id, requires, features } of MODULES) {
    if (!blocked.has(id)) continue;
    const roots = requires.filter((root) => blocked.has(root));
    if (levels.get(id) !== "off" && roots.length > 0) missing[id] = roots;
    for (const { key } of features) choices.features[key] = false;
  }

  // Mức suy từ tính năng còn bật, như `state_at` của lõi.
  const state: ToolsState = {
    modules: {},
    features: {},
    missing_dependencies: missing,
  };
  for (const { id, features } of MODULES) {
    let level: ModuleLevel = "off";
    for (const feature of features) {
      const on = choices.features[feature.key] ?? false;
      state.features[feature.key] = on;
      if (on && RANK[feature.level] > RANK[level]) level = feature.level;
    }
    state.modules[id] = level;
  }
  return state;
}

const isOn = (state: ToolsState, id: string): boolean =>
  (state.modules[id] ?? "off") !== "off";

// Mô-đun gốc không còn tính năng nào trong khi mô-đun cần nó đang bật. Công cụ theo cả Truyện không cần gốc ở Quyển.
const openRoots = (
  state: ToolsState,
  kind: ToolsTarget["kind"],
): Record<string, string[]> =>
  Object.fromEntries(
    MODULES.filter(
      ({ id }) =>
        isOn(state, id) && !(kind === "volume" && STORY_WIDE.includes(id)),
    )
      .map(({ id, requires }) => [
        id,
        requires.filter((root) => !isOn(state, root)),
      ])
      .filter(([, roots]) => (roots ?? []).length > 0),
  ) as Record<string, string[]>;

const basicOf = (rows: Rows, id: string): Rows => ({
  ...rows,
  modules: { ...rows.modules, [id]: "basic" },
  features: without(rows.features, keysAt(id, "basic")),
});

// Kết quả giải tại một phạm vi, kèm các tính năng có nguồn đặt thẳng là tắt.
interface Resolved {
  readonly state: ToolsState;
  readonly turnedOff: readonly string[];
}

function edited(
  rows: Rows,
  edit: Exclude<ToolsEdit, { kind: "kit" }>,
  kind: ToolsTarget["kind"],
  resolved: (rows: Rows) => Resolved,
): Rows {
  let next = rows;
  const stateOf = (at: Rows): ToolsState => resolved(at).state;
  const enableRoots = (id: string): void => {
    for (const root of moduleOf(id)?.requires ?? []) {
      if (!isOn(stateOf(next), root)) {
        // Bỏ dấu tắt ở đích trước; phạm vi trên còn tắt thì mới ghim bật ở đích.
        if (next.modules[root] === "off")
          next = { ...next, modules: without(next.modules, [root]) };
        if (!isOn(stateOf(next), root)) next = basicOf(next, root);
      }
      enableRoots(root);
    }
  };
  // Phần không chọn mà đang bật thì có dòng tắt riêng; phần chưa nguồn nào bật thì không, để gói sau vẫn bật được.
  const choose = (
    id: string,
    chosen: readonly string[],
    current: readonly string[],
  ): void => {
    const adv = keysAt(id, "adv").some((key) => chosen.includes(key));
    next = {
      ...next,
      modules: { ...next.modules, [id]: adv ? "adv" : "basic" },
      features: without(next.features, chosen),
    };
    enableRoots(id);
    const { features } = stateOf(next);
    const off = [...keysAt(id, "basic"), ...keysAt(id, "adv")].filter(
      (key) =>
        !chosen.includes(key) && (current.includes(key) || features[key]),
    );
    next = {
      ...next,
      features: {
        ...next.features,
        ...Object.fromEntries(off.map((key) => [key, false])),
      },
    };
  };
  const { state, turnedOff } = resolved(rows);
  const [basic, adv] = [
    keysAt(edit.module, "basic"),
    keysAt(edit.module, "adv"),
  ];
  switch (edit.kind) {
    case "switch":
      if (edit.on === isOn(state, edit.module)) break;
      if (edit.on) choose(edit.module, basic, []);
      else
        next = { ...rows, modules: { ...rows.modules, [edit.module]: "off" } };
      break;
    case "level": {
      const current = [...basic, ...adv].filter((key) => state.features[key]);
      let chosen =
        edit.level === "basic"
          ? current.filter((key) => basic.includes(key))
          : current;
      if (chosen.length === 0) chosen = basic;
      if (edit.level === "adv")
        chosen = [...basic, ...adv].filter(
          (key) =>
            chosen.includes(key) ||
            adv.includes(key) ||
            !turnedOff.includes(key),
        );
      if (chosen.join() !== current.join())
        choose(edit.module, chosen, current);
      break;
    }
    case "reset":
      next = {
        ...rows,
        modules: without(rows.modules, [edit.module]),
        features: without(rows.features, [...basic, ...adv]),
        manual: without(rows.manual ?? {}, [...basic, ...adv]),
      };
  }
  return withRoots(next, kind, stateOf);
}

// Ghi bù mô-đun gốc còn thiếu; mỗi vòng bật ít nhất một.
function withRoots(
  rows: Rows,
  kind: ToolsTarget["kind"],
  stateOf: (rows: Rows) => ToolsState,
): Rows {
  for (let next = rows; ;) {
    const root = Object.values(openRoots(stateOf(next), kind)).flat()[0];
    if (root === undefined) return next;
    next = basicOf(next, root);
  }
}

const sameKit = (a: AppliedKit | null, b: AppliedKit | null): boolean =>
  a?.base === b?.base &&
  a?.packs.toSorted().join() === b?.packs.toSorted().join() &&
  (a && kitFeatures(a).join()) === (b && kitFeatures(b).join());

// Các dòng khác nhau giữa hai bản, để biết lượt sau có chạm lượt trước không.
function changedRows(before: Rows, after: Rows): string[] {
  const keys = (field: "modules" | "features") =>
    [
      ...new Set([...Object.keys(before[field]), ...Object.keys(after[field])]),
    ].filter((key) => before[field][key] !== after[field][key]);
  return [
    ...keys("modules"),
    ...keys("features"),
    ...(sameKit(before.kit, after.kit) &&
    JSON.stringify(before.manual ?? {}) === JSON.stringify(after.manual ?? {})
      ? []
      : ["kit"]),
  ];
}

const receivedName = (kit: KitContent | null): ReceivedKit => ({
  base: kit?.base ?? null,
  packs: [...(kit?.packs ?? [])],
});

export function sampleTools({
  state,
  persist,
  readOnly,
  fail,
  storyOf,
  volumesOf,
  journey: journeyByDefault = false,
}: Host) {
  const isBlank = ({ modules, features, kit }: Rows): boolean =>
    kit === null && Object.keys({ ...modules, ...features }).length === 0;
  const scopeOf = (target: ToolsTarget): string =>
    target.kind === "library" ? LIBRARY : target.id;
  const rowsOf = (scope: string): Rows => state.rows[scope] ?? noRows();
  const ownModules = (rows: Rows): string[] =>
    MODULES.filter(
      ({ id, features }) =>
        rows.modules[id] !== undefined ||
        features.some(
          ({ key }) =>
            rows.features[key] !== undefined ||
            rows.manual?.[key] !== undefined,
        ),
    )
      .map(({ id }) => id)
      // Công tắc của Thư viện không phải một mục tự chỉnh.
      .filter((id) => id !== JOURNEY);

  // Một tính năng theo các dòng mặc định của Thư viện.
  function inDefaults(rows: Rows, id: string, key: string): boolean {
    const level = rows.modules[id];
    if (level === "off") return false;
    if (rows.features[key] !== undefined) return rows.features[key];
    if (level !== undefined) return true;
    return rows.kit !== null && kitFeatures(rows.kit).includes(key);
  }
  function journeyOn(rows = rowsOf(LIBRARY)): boolean {
    const chosen =
      rows.modules[JOURNEY] !== undefined ||
      rows.features[JOURNEY_FEATURE] !== undefined ||
      rows.kit !== null;
    return chosen
      ? inDefaults(rows, JOURNEY, JOURNEY_FEATURE)
      : journeyByDefault;
  }
  const looseDrafts = (): boolean =>
    state.looseDrafts ?? inDefaults(rowsOf(LIBRARY), "m10_tr", PAIR_FEATURE);
  const withJourney = (rows: Rows, on: boolean): Rows => ({
    ...rows,
    modules: { ...rows.modules, [JOURNEY]: on ? "basic" : "off" },
    features: without(rows.features, [JOURNEY_FEATURE]),
  });
  const setJourney = (found: ToolsState, on: boolean): ToolsState => ({
    ...found,
    modules: { ...found.modules, [JOURNEY]: on ? "basic" : "off" },
    features: { ...found.features, [JOURNEY_FEATURE]: on },
  });

  function library(rows: Rows): { choices: Choices; state: ToolsState } {
    const choices = noChoices();
    const kit = rows.kit ?? { base: TOOL_CATALOG.newStoryBase, packs: [] };
    const suggested = suggestedBy({
      ...rows,
      kit: { apply_id: "" as OpId, features: null, ...kit },
    });
    settle(choices, noRows(), suggested, CATALOG_SOURCE);
    return { choices, state: settle(choices, rows, new Map(), LIBRARY) };
  }

  interface RowsDraft {
    readonly scope: string;
    readonly rows: Rows;
    // Hành trình viết của Thư viện sau lượt đang thử.
    readonly journey?: boolean | undefined;
  }

  // Công cụ tại một phạm vi; `draft` là bản dòng đang thử của một phạm vi trên đường đó.
  function resolveAt(target: ToolsTarget, draft?: RowsDraft): Resolved {
    const at = (scope: string) =>
      draft?.scope === scope ? draft.rows : rowsOf(scope);
    const turnedOff = (choices: Choices, found: ToolsState) =>
      Object.keys(choices.features).filter(
        (key) =>
          choices.features[key] === false && isOn(found, ownerOf(key) ?? ""),
      );
    const story = storyOf(target);
    if (story === null) {
      const rows = at(LIBRARY);
      const { choices, state: found } = library(rows);
      return {
        state: setJourney(found, journeyOn(rows)),
        turnedOff: turnedOff(choices, found),
      };
    }
    const own = at(story);
    const choices = own.kit
      ? noChoices()
      : structuredClone(state.received[story] ?? library(noRows()).choices);
    let found = settle(choices, own, suggestedBy(own), story);
    if (target.kind === "volume") {
      const ofStory = found;
      found = settle(choices, at(target.id), new Map(), target.id);
      found = storyWide(found, ofStory);
    }
    return {
      state: setJourney(found, draft?.journey ?? journeyOn()),
      turnedOff: turnedOff(choices, found),
    };
  }
  const resolve = (target: ToolsTarget, draft?: RowsDraft): ToolsState =>
    resolveAt(target, draft).state;

  // Bốn công cụ theo cả Truyện: Quyển giữ nguyên kết quả của Truyện.
  function storyWide(volume: ToolsState, story: ToolsState): ToolsState {
    const features = MODULES.filter(({ id }) =>
      STORY_WIDE.includes(id),
    ).flatMap(({ features }) => features.map(({ key }) => key));
    return {
      modules: restored(volume.modules, story.modules, STORY_WIDE),
      features: restored(volume.features, story.features, features),
      missing_dependencies: restored(
        volume.missing_dependencies,
        story.missing_dependencies,
        STORY_WIDE,
      ),
    };
  }

  // Bộ Truyện đã nhận lúc tạo. `null`: không khớp cách viết nào.
  function receivedKit(story: StoryId): KitContent | null {
    const found = state.receivedKits?.[story];
    return found === undefined
      ? { base: TOOL_CATALOG.newStoryBase, packs: [], features: null }
      : found;
  }

  // Phần đã nhận mà bộ mới không cho đúng như vậy, để thêm gói thì giữ nguyên phần đang có.
  function receivedChoices(
    story: StoryId,
    kit: AppliedKit,
  ): Record<string, boolean> {
    const choices = state.received[story] ?? library(noRows()).choices;
    const named = receivedKit(story);
    const before = named ? kitFeatures(named) : [];
    const after = kitFeatures(kit);
    // Phần của gói tác giả vừa bỏ thì bỏ theo gói.
    const removed = TOOL_CATALOG.packs
      .filter(
        ({ key }) => named?.packs.includes(key) && !kit.packs.includes(key),
      )
      .flatMap(({ features }): string[] => [...features]);
    const kept: Record<string, boolean> = {};
    for (const { id, features } of MODULES)
      for (const { key, level } of features) {
        if (key === JOURNEY_FEATURE) continue;
        const moduleOff = choices.modules[id]?.level === "off";
        const value = choices.features[key];
        const off =
          moduleOff ||
          (value === false && (level === "basic" || before.includes(key)));
        if (value === true && !moduleOff) {
          if (!after.includes(key) && !removed.includes(key)) kept[key] = true;
        } else if (off && after.includes(key)) kept[key] = false;
      }
    return kept;
  }

  // Các dòng sau thao tác, kèm giá trị mới của Hành trình viết khi lượt ở Truyện bật nó cho cả Thư viện.
  function next(
    target: ToolsTarget,
    rows: Rows,
    edit: ToolsEdit,
    op_id: OpId,
  ): { rows: Rows; journey?: boolean } {
    const scope = scopeOf(target);
    const resolved = (draft: Rows) => resolveAt(target, { scope, rows: draft });
    if (edit.kind !== "kit") {
      if (
        (edit.module === JOURNEY && target.kind !== "library") ||
        (target.kind === "volume" && STORY_WIDE.includes(edit.module))
      )
        fail("input.invalid");
      return { rows: edited(rows, edit, target.kind, resolved) };
    }
    if (target.kind === "volume") fail("input.invalid");
    const kit: AppliedKit = {
      apply_id: op_id,
      base: edit.base,
      packs: edit.packs,
      features: kitFeatures({ base: edit.base, packs: edit.packs }),
    };
    const manual =
      rows.kit === null && edit.keep_received && target.kind === "story"
        ? receivedChoices(target.id, kit)
        : (rows.manual ?? {});
    let after: Rows = { ...rows, kit, manual };
    if (edit.library_journey && target.kind === "library")
      after = withJourney(after, true);
    after = withRoots(after, target.kind, (draft) => resolved(draft).state);
    return edit.library_journey && target.kind === "story" && !journeyOn()
      ? { rows: after, journey: true }
      : { rows: after };
  }

  const ownVolumes = (target: ToolsTarget): VolumeId[] =>
    target.kind === "story"
      ? volumesOf(target.id).filter((id) => ownModules(rowsOf(id)).length > 0)
      : [];

  // Dấu đủ để biết dòng nào quyết định kết quả đã đổi; lõi băm cùng các dòng này.
  function stamp(target: ToolsTarget): string {
    const story = storyOf(target);
    return JSON.stringify([
      rowsOf(scopeOf(target)),
      target.kind === "volume" && story ? rowsOf(story) : null,
      ownVolumes(target).map((id) => [id, rowsOf(id)]),
    ]);
  }

  function outcome(
    target: ToolsTarget,
    before: Rows,
    after: Rows,
    journey: { before?: boolean | undefined; after?: boolean | undefined } = {},
  ): CfgToolsChangeRes {
    const scope = scopeOf(target);
    const read = (at: ToolsTarget, rows: Rows, on?: boolean): ToolsState => {
      const found = resolve(at, { scope, rows, journey: on });
      return {
        ...found,
        missing_dependencies: {
          ...found.missing_dependencies,
          ...openRoots(found, at.kind),
        },
      };
    };
    return {
      before: read(target, before, journey.before),
      after: read(target, after, journey.after),
      volumes: ownVolumes(target).map((volume_id) => {
        const volume = { kind: "volume", id: volume_id } as const;
        return {
          volume_id,
          before: read(volume, before, journey.before),
          after: read(volume, after, journey.after),
        };
      }),
      stamp: stamp(target),
    };
  }

  function change(
    ...[{ op_id, target, stamp: seen, action }]: Parameters<
      WritingCommands["cfgToolsChange"]
    >
  ): CfgToolsChangeRes {
    storyOf(target);
    const scope = scopeOf(target);
    const own = rowsOf(scope);
    // Đổi mặc định lần đầu thì ghim Hành trình viết ở giá trị đang có, để bộ mới không kéo nó theo.
    const rows = scope === LIBRARY ? withJourney(own, journeyOn()) : own;
    const was = journeyOn();
    if (action.kind === "preview") {
      const after = next(target, rows, action.edit, op_id);
      return outcome(target, rows, after.rows, { after: after.journey });
    }

    if (readOnly) fail("vault.read_only");
    const done = state.turns.find((turn) => turn.op_id === op_id);
    if (done)
      return outcome(
        target,
        done.before,
        done.after,
        done.journey === undefined ? {} : { before: !done.journey },
      );
    const write = (
      after: Rows,
      undo_of: string | null,
      journey?: boolean,
    ): CfgToolsChangeRes => {
      if (scope === LIBRARY) state.looseDrafts ??= looseDrafts();
      state.turns.push({
        op_id,
        scope,
        before: rows,
        after,
        undo_of,
        ...(journey === undefined ? {} : { journey }),
      });
      state.rows[scope] = after;
      if (journey !== undefined)
        state.rows[LIBRARY] = withJourney(rowsOf(LIBRARY), journey);
      persist();
      return outcome(
        target,
        rows,
        after,
        journey === undefined ? {} : { before: was },
      );
    };
    if (action.kind === "apply") {
      if (seen !== stamp(target)) fail("conflict.stale");
      const after = next(target, rows, action.edit, op_id);
      return write(after.rows, null, after.journey);
    }

    const turns = state.turns.filter((turn) => turn.scope === scope);
    const index = turns.findIndex((turn) => turn.op_id === action.op_id);
    const turn = turns[index] ?? fail("notfound.object");
    const undone = new Set(turns.map(({ undo_of }) => undo_of));
    if (undone.has(turn.op_id)) return outcome(target, rows, rows);
    const touched = changedRows(turn.before, turn.after);
    // Lượt sau đã hoàn tác xong thì cả nó lẫn lượt hoàn tác nó không còn để lại thay đổi nào.
    const after = turns.slice(index + 1);
    const later = after.filter(
      ({ op_id, undo_of }) =>
        !undone.has(op_id) && !after.some((other) => other.op_id === undo_of),
    );
    const journeyMoved =
      turn.journey !== undefined &&
      state.turns
        .slice(state.turns.indexOf(turn) + 1)
        .some(
          (other) =>
            other.journey !== undefined ||
            (other.scope === LIBRARY &&
              changedRows(other.before, other.after).includes(JOURNEY)),
        );
    if (
      journeyMoved ||
      later.some((other) =>
        changedRows(other.before, other.after).some((key) =>
          touched.includes(key),
        ),
      )
    )
      fail("conflict.state");
    const kitBack = touched.includes("kit") ? turn.before : rows;
    const back: Rows = {
      modules: restored(rows.modules, turn.before.modules, touched),
      features: restored(rows.features, turn.before.features, touched),
      kit: kitBack.kit,
      manual: kitBack.manual ?? {},
    };
    return write(
      back,
      turn.op_id,
      turn.journey === undefined ? undefined : !turn.journey,
    );
  }

  return {
    get(target: ToolsTarget) {
      const { modules, features, missing_dependencies } = resolve(target);
      const rows = rowsOf(scopeOf(target));
      const source = { kind: "catalog" as const };
      const effective = <T>(entries: Record<string, T>) =>
        Object.fromEntries(
          Object.entries(entries).map(([key, value]) => [
            key,
            { value, source },
          ]),
        );
      return {
        configuration: {
          modules: effective(modules),
          features: effective(features),
          settings: {},
          rules: {},
          missing_dependencies,
        } satisfies CfgScopeGetRes,
        kit: rows.kit,
        received:
          target.kind === "story" && rows.kit === null
            ? receivedName(receivedKit(target.id))
            : null,
        own_modules: ownModules(rows),
        stamp: stamp(target),
      };
    },
    change,
    // Công cụ của chính Thư viện, tách khỏi mặc định cho Truyện mới: bốn tính năng luôn bật và hai công tắc riêng.
    library(): { features: Record<string, boolean>; looseDrafts: boolean } {
      const on = [
        ...LIBRARY_FEATURES,
        ...(journeyOn() ? [JOURNEY_FEATURE] : []),
        ...(looseDrafts() ? [PAIR_FEATURE] : []),
      ];
      return {
        features: Object.fromEntries(
          MODULES.flatMap(({ features }) =>
            features.map(({ key }) => [key, on.includes(key)]),
          ),
        ),
        looseDrafts: looseDrafts(),
      };
    },
    setLooseDrafts(on: boolean): void {
      state.looseDrafts = on;
      persist();
    },
    // Truyện tạo mới, hay Truyện trống được dùng lại, nhận mặc định đang có của Thư viện.
    receive(story: StoryId): void {
      const rows = rowsOf(LIBRARY);
      state.received[story] = library(rows).choices;
      const { base, packs } = rows.kit ?? {
        base: TOOL_CATALOG.newStoryBase,
        packs: [],
      };
      (state.receivedKits ??= {})[story] = {
        base,
        packs,
        features: kitFeatures(rows.kit ?? { base, packs }),
      };
      persist();
    },
    // Tác giả đã đổi công cụ ở Thư viện, hoặc ở Truyện hay Quyển này.
    touched(target: ScopeTarget): boolean {
      const scopes =
        target.kind === "library"
          ? [LIBRARY]
          : [target.id, storyOf(target) ?? LIBRARY];
      return scopes.some((scope) => !isBlank(rowsOf(scope)));
    },
  };
}
