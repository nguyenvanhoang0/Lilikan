// Bộ công cụ của cầu mẫu và bản mẫu (phiếu P-E04): phép tính của N6 chép gọn. App thật luôn lấy kết quả từ lõi.
// Bộ thử Rust và Node cùng đọc `docs/phat-trien/hop-dong/mau-cong-cu/cfg_tools_cases.json` để hai bên không lệch.
import type { AppliedKit } from "../types/gen/AppliedKit";
import type { CfgScopeGetRes } from "../types/gen/CfgScopeGetRes";
import type { CfgToolsChangeRes } from "../types/gen/CfgToolsChangeRes";
import type { ModuleLevel } from "../types/gen/ModuleLevel";
import type { OpId } from "../types/gen/OpId";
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
}

export interface SampleToolsState {
  rows: Record<string, Rows>;
  // Mặc định Thư viện mà Truyện nhận lúc tạo. Truyện của bộ mẫu không có mục thì theo bộ mặc định của danh mục.
  received: Record<string, Choices>;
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
const kitFeatures = (kit: { base: string; packs: readonly string[] }) =>
  new Set(
    KITS.filter(
      ({ key }) => key === kit.base || kit.packs.includes(key),
    ).flatMap(({ features }) => features),
  );

// Một lớp của phép giải: ghim của tác giả thắng gợi ý của bộ; ghim Tắt chặn cả mô-đun cần nó.
function settle(
  choices: Choices,
  rows: Pick<Rows, "modules" | "features">,
  suggested: ReadonlySet<string>,
  source: string,
): ToolsState {
  for (const [id, level] of Object.entries(rows.modules))
    choices.modules[id] = { level, source };
  for (const { id, features } of MODULES)
    for (const { key, level } of features) {
      const raised = RANK[rows.modules[id] ?? "off"] >= RANK[level];
      const local =
        rows.features[key] ?? (raised || suggested.has(key) ? true : undefined);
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

// Mô-đun gốc không còn tính năng nào trong khi mô-đun cần nó đang bật.
const openRoots = (state: ToolsState): Record<string, string[]> =>
  Object.fromEntries(
    MODULES.filter(({ id }) => isOn(state, id))
      .map(({ id, requires }) => [
        id,
        requires.filter((root) => !isOn(state, root)),
      ])
      .filter(([, roots]) => (roots ?? []).length > 0),
  ) as Record<string, string[]>;

function pinned(rows: Rows, id: string, chosen: ReadonlySet<string>): Rows {
  const all = [...keysAt(id, "basic"), ...keysAt(id, "adv")];
  const adv = keysAt(id, "adv").some((key) => chosen.has(key));
  return {
    ...rows,
    modules: { ...rows.modules, [id]: adv ? "adv" : "basic" },
    features: {
      ...without(rows.features, all),
      ...Object.fromEntries(
        all.filter((key) => !chosen.has(key)).map((key) => [key, false]),
      ),
    },
  };
}

const basicOf = (rows: Rows, id: string): Rows => ({
  ...rows,
  modules: { ...rows.modules, [id]: "basic" },
  features: without(rows.features, keysAt(id, "basic")),
});

function edited(
  rows: Rows,
  edit: ToolsEdit,
  opId: OpId,
  stateOf: (rows: Rows) => ToolsState,
): Rows {
  let next = rows;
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
  const choose = (id: string, chosen: ReadonlySet<string>): void => {
    next = pinned(next, id, chosen);
    enableRoots(id);
  };
  const state = stateOf(rows);
  switch (edit.kind) {
    case "switch":
      if (edit.on === isOn(state, edit.module)) break;
      if (edit.on) choose(edit.module, new Set(keysAt(edit.module, "basic")));
      else
        next = { ...rows, modules: { ...rows.modules, [edit.module]: "off" } };
      break;
    case "level": {
      const [basic, adv] = [
        keysAt(edit.module, "basic"),
        keysAt(edit.module, "adv"),
      ];
      const current = [...basic, ...adv].filter((key) => state.features[key]);
      let chosen =
        edit.level === "basic"
          ? current.filter((key) => basic.includes(key))
          : current;
      if (chosen.length === 0) chosen = basic;
      if (edit.level === "adv") chosen = [...new Set([...chosen, ...adv])];
      if (chosen.join() !== current.join())
        choose(edit.module, new Set(chosen));
      break;
    }
    case "reset":
      next = {
        ...rows,
        modules: without(rows.modules, [edit.module]),
        features: without(rows.features, [
          ...keysAt(edit.module, "basic"),
          ...keysAt(edit.module, "adv"),
        ]),
      };
      break;
    case "kit":
      next = {
        ...rows,
        kit: { apply_id: opId, base: edit.base, packs: edit.packs },
      };
  }
  // Ghi bù mô-đun gốc còn thiếu; mỗi vòng bật ít nhất một.
  for (;;) {
    const root = Object.values(openRoots(stateOf(next))).flat()[0];
    if (root === undefined) return next;
    next = basicOf(next, root);
  }
}

const sameKit = (a: AppliedKit | null, b: AppliedKit | null): boolean =>
  a?.base === b?.base && a?.packs.join() === b?.packs.join();

// Các dòng khác nhau giữa hai bản, để biết lượt sau có chạm lượt trước không.
function changedRows(before: Rows, after: Rows): string[] {
  const keys = (field: "modules" | "features") =>
    [
      ...new Set([...Object.keys(before[field]), ...Object.keys(after[field])]),
    ].filter((key) => before[field][key] !== after[field][key]);
  return [
    ...keys("modules"),
    ...keys("features"),
    ...(sameKit(before.kit, after.kit) ? [] : ["kit"]),
  ];
}

export function sampleTools({
  state,
  persist,
  readOnly,
  fail,
  storyOf,
  volumesOf,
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
        features.some(({ key }) => rows.features[key] !== undefined),
    ).map(({ id }) => id);

  function library(rows: Rows): { choices: Choices; state: ToolsState } {
    const choices = noChoices();
    const kit = rows.kit ?? { base: TOOL_CATALOG.newStoryBase, packs: [] };
    settle(choices, noRows(), kitFeatures(kit), CATALOG_SOURCE);
    return { choices, state: settle(choices, rows, new Set(), LIBRARY) };
  }

  // Công cụ tại một phạm vi; `draft` là bản dòng đang thử của một phạm vi trên đường đó.
  function resolve(
    target: ToolsTarget,
    draft?: { scope: string; rows: Rows },
  ): ToolsState {
    const at = (scope: string) =>
      draft?.scope === scope ? draft.rows : rowsOf(scope);
    const story = storyOf(target);
    if (story === null) return library(at(LIBRARY)).state;
    const own = at(story);
    const choices = own.kit
      ? noChoices()
      : structuredClone(state.received[story] ?? library(noRows()).choices);
    const result = settle(
      choices,
      own,
      own.kit ? kitFeatures(own.kit) : new Set(),
      story,
    );
    if (target.kind !== "volume") return result;
    return settle(choices, at(target.id), new Set(), target.id);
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
  ): CfgToolsChangeRes {
    const scope = scopeOf(target);
    const read = (at: ToolsTarget, rows: Rows): ToolsState => {
      const found = resolve(at, { scope, rows });
      return {
        ...found,
        missing_dependencies: {
          ...found.missing_dependencies,
          ...openRoots(found),
        },
      };
    };
    return {
      before: read(target, before),
      after: read(target, after),
      volumes: ownVolumes(target).map((volume_id) => {
        const volume = { kind: "volume", id: volume_id } as const;
        return {
          volume_id,
          before: read(volume, before),
          after: read(volume, after),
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
    const rows = rowsOf(scope);
    const next = (edit: ToolsEdit) =>
      edited(rows, edit, op_id, (draft) =>
        resolve(target, { scope, rows: draft }),
      );
    if (action.kind === "preview")
      return outcome(target, rows, next(action.edit));

    if (readOnly) fail("vault.read_only");
    const done = state.turns.find((turn) => turn.op_id === op_id);
    if (done) return outcome(target, done.before, done.after);
    const write = (after: Rows, undo_of: string | null): CfgToolsChangeRes => {
      state.turns.push({ op_id, scope, before: rows, after, undo_of });
      state.rows[scope] = after;
      persist();
      return outcome(target, rows, after);
    };
    if (action.kind === "apply") {
      if (seen !== stamp(target)) fail("conflict.stale");
      return write(next(action.edit), null);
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
    if (
      later.some((other) =>
        changedRows(other.before, other.after).some((key) =>
          touched.includes(key),
        ),
      )
    )
      fail("conflict.state");
    const back: Rows = {
      modules: restored(rows.modules, turn.before.modules, touched),
      features: restored(rows.features, turn.before.features, touched),
      kit: touched.includes("kit") ? turn.before.kit : rows.kit,
    };
    return write(back, turn.op_id);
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
        own_modules: ownModules(rows),
        stamp: stamp(target),
      };
    },
    change,
    // Truyện tạo mới, hay Truyện trống được dùng lại, nhận mặc định đang có của Thư viện.
    receive(story: StoryId): void {
      state.received[story] = library(rowsOf(LIBRARY)).choices;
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
