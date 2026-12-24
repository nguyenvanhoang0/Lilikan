// Cấu hình bộ công cụ và cách tính công cụ nào đang bật (phiếu P-B84; A10 §3). Mọi hàm là hàm thuần.
// Thứ tự tính: cách viết, rồi gói, rồi mục tự chỉnh, cuối cùng mô-đun nào thiếu mô-đun gốc thì tắt.

export type Level = "basic" | "adv";
export type Mode = "off" | Level;

export interface ToolFeature {
  readonly key: string;
  readonly level: Level;
  readonly name: string;
}

export interface ToolModule {
  readonly id: string;
  // Mô-đun gốc phải bật cùng.
  readonly requires: readonly string[];
  readonly features: readonly ToolFeature[];
}

export interface Kit {
  readonly key: string;
  readonly name: string;
  readonly features: readonly string[];
}

export interface Pack extends Kit {
  readonly group: string;
}

export interface Catalog {
  // Mô-đun gốc đứng trước mô-đun cần nó: `resolve` dựa vào thứ tự này để dò mọi tầng trong một lượt.
  readonly modules: readonly ToolModule[];
  readonly bases: readonly Kit[];
  readonly packs: readonly Pack[];
  readonly packGroups: readonly {
    readonly key: string;
    readonly name: string;
  }[];
}

// Mục tác giả đã bấm: các tính năng bật của mô-đun lúc bấm, rỗng là tắt. Mục bật hay tắt kéo theo không nằm ở đây.
export type OwnTools = Readonly<Record<string, readonly string[]>>;

export interface KitConfig {
  readonly base: string;
  readonly packs: readonly string[];
  readonly own: OwnTools;
}

export interface ToolsetSettings {
  readonly story: KitConfig;
  // Quyển chỉ giữ mục đổi riêng.
  readonly volumes: Readonly<Record<string, OwnTools>>;
  readonly newStory: KitConfig;
}

export const STORY_SCOPE = "story";
export const NEW_STORY_SCOPE = "new-story";
// Hai phạm vi trên, hoặc mã Quyển.
export type ToolScope = string;

export interface ToolState {
  readonly mode: Mode;
  readonly features: readonly string[];
  // Mô-đun gốc đang tắt, khi chính nó làm mô-đun này tắt theo.
  readonly blockedBy: readonly string[];
}

export type ToolStates = ReadonlyMap<string, ToolState>;

export type ToolEdit =
  | { readonly kind: "switch"; readonly module: string; readonly on: boolean }
  | { readonly kind: "level"; readonly module: string; readonly level: Level }
  | { readonly kind: "reset"; readonly module: string }
  | { readonly kind: "base"; readonly base: string }
  | { readonly kind: "packs"; readonly packs: readonly string[] };

export const isVolume = (scope: ToolScope): boolean =>
  scope !== STORY_SCOPE && scope !== NEW_STORY_SCOPE;

const keysAt = (module: ToolModule, level: Level): string[] =>
  module.features
    .filter((feature) => feature.level === level)
    .map(({ key }) => key);

export const hasAdvanced = (module: ToolModule): boolean =>
  keysAt(module, "adv").length > 0;

function modeOf(module: ToolModule, features: readonly string[]): Mode {
  if (features.length === 0) return "off";
  return keysAt(module, "adv").some((key) => features.includes(key))
    ? "adv"
    : "basic";
}

// `start` là tính năng trước khi xét phụ thuộc. `own` là mục riêng của phạm vi đang tính; `chosen` gồm cả mục của
// Truyện khi tính cho Quyển. `inherited` là kết quả của Truyện.
function settle(
  catalog: Catalog,
  start: (module: ToolModule) => readonly string[],
  own: OwnTools,
  chosen: OwnTools,
  inherited?: ToolStates,
): ToolStates {
  const features = new Map(
    catalog.modules.map((module) => [
      module.id,
      own[module.id] ?? start(module),
    ]),
  );
  const isOn = (id: string) => (features.get(id)?.length ?? 0) > 0;

  // Mục tác giả bật kéo theo mô-đun gốc, trừ khi tác giả cũng đã tắt mô-đun gốc đó.
  const wanted = new Set(Object.keys(own).filter(isOn));
  for (const module of catalog.modules.toReversed())
    if (wanted.has(module.id))
      for (const root of module.requires)
        if (!isOn(root) && !(root in chosen)) {
          const target = catalog.modules.find(({ id }) => id === root);
          features.set(root, target ? keysAt(target, "basic") : []);
          wanted.add(root);
        }

  const states = new Map<string, ToolState>();
  for (const module of catalog.modules) {
    // Mục đã tắt theo ở Truyện thì Quyển nhận cả lý do, chừng nào mô-đun gốc còn tắt.
    const needed = isOn(module.id)
      ? module.requires
      : module.id in own
        ? []
        : (inherited?.get(module.id)?.blockedBy ?? []);
    const missing = needed.filter((root) => !isOn(root));
    if (missing.length > 0) features.set(module.id, []);
    const active = features.get(module.id) ?? [];
    states.set(module.id, {
      mode: modeOf(module, active),
      features: active,
      blockedBy: missing,
    });
  }
  return states;
}

export function resolve(
  catalog: Catalog,
  { base, packs, own }: KitConfig,
  volumeOwn?: OwnTools,
): ToolStates {
  const kit = new Set(
    [
      ...catalog.bases.filter(({ key }) => key === base),
      ...catalog.packs.filter(({ key }) => packs.includes(key)),
    ].flatMap(({ features }) => features),
  );
  const story = settle(
    catalog,
    ({ features }) =>
      features.map(({ key }) => key).filter((key) => kit.has(key)),
    own,
    own,
  );
  if (!volumeOwn) return story;
  // Quyển kế thừa kết quả của Truyện, gồm cả mô-đun gốc bật kéo theo; chỉ mục Quyển tự đổi mới khác.
  return settle(
    catalog,
    ({ id }) => story.get(id)?.features ?? [],
    volumeOwn,
    { ...own, ...volumeOwn },
    story,
  );
}

const configOf = (settings: ToolsetSettings, scope: ToolScope): KitConfig =>
  scope === NEW_STORY_SCOPE ? settings.newStory : settings.story;

// Mục đổi riêng của đúng phạm vi này.
export const ownTools = (
  settings: ToolsetSettings,
  scope: ToolScope,
): OwnTools =>
  isVolume(scope)
    ? (settings.volumes[scope] ?? {})
    : configOf(settings, scope).own;

export const kitOf = (settings: ToolsetSettings, scope: ToolScope): KitConfig =>
  configOf(settings, scope);

export const statesOf = (
  catalog: Catalog,
  settings: ToolsetSettings,
  scope: ToolScope,
): ToolStates =>
  resolve(
    catalog,
    configOf(settings, scope),
    isVolume(scope) ? settings.volumes[scope] : undefined,
  );

function withConfig(
  settings: ToolsetSettings,
  scope: ToolScope,
  change: Partial<KitConfig>,
): ToolsetSettings {
  const next = { ...configOf(settings, scope), ...change };
  return scope === NEW_STORY_SCOPE
    ? { ...settings, newStory: next }
    : { ...settings, story: next };
}

const withOwn = (
  settings: ToolsetSettings,
  scope: ToolScope,
  own: OwnTools,
): ToolsetSettings =>
  isVolume(scope)
    ? { ...settings, volumes: { ...settings.volumes, [scope]: own } }
    : withConfig(settings, scope, { own });

const without = (own: OwnTools, ids: readonly string[]): OwnTools =>
  Object.fromEntries(Object.entries(own).filter(([id]) => !ids.includes(id)));

// Tính năng của mô-đun sau khi bấm công tắc hoặc nút mức.
function chosenFeatures(
  module: ToolModule,
  current: readonly string[],
  mode: Mode,
): readonly string[] {
  if (mode === "off") return [];
  const basic = keysAt(module, "basic");
  const advanced = keysAt(module, "adv");
  if (mode === "adv") return [...new Set([...current, ...advanced])];
  // Có gói chỉ bật tính năng Nâng cao của mô-đun; về Cơ bản mà không còn gì thì bật đủ phần Cơ bản.
  const kept = current.filter((key) => !advanced.includes(key));
  return kept.length > 0 ? kept : basic;
}

export function applyEdit(
  catalog: Catalog,
  settings: ToolsetSettings,
  scope: ToolScope,
  edit: ToolEdit,
): ToolsetSettings {
  if (edit.kind === "base")
    return withConfig(settings, scope, { base: edit.base });
  if (edit.kind === "packs")
    return withConfig(settings, scope, { packs: edit.packs });

  const own = ownTools(settings, scope);
  if (edit.kind === "reset")
    return withOwn(settings, scope, without(own, [edit.module]));

  const module = catalog.modules.find(({ id }) => id === edit.module);
  if (!module) return settings;
  const states = statesOf(catalog, settings, scope);
  const mode =
    edit.kind === "level" ? edit.level : edit.on ? ("basic" as const) : "off";
  const features = chosenFeatures(
    module,
    states.get(module.id)?.features ?? [],
    mode,
  );
  if (mode === "off")
    return withOwn(settings, scope, { ...own, [module.id]: features });

  // Bật thì mô-đun gốc phải bật theo: bỏ mục «tắt» của tác giả ở mô-đun gốc.
  const off = module.requires.filter((id) => states.get(id)?.mode === "off");
  const next = withOwn(settings, scope, {
    ...without(own, off),
    [module.id]: features,
  });
  // Ở Quyển, mô-đun gốc có thể còn bị tắt ở Truyện: Quyển phải bật riêng.
  const after = statesOf(catalog, next, scope);
  const still = catalog.modules.filter(
    ({ id }) => off.includes(id) && after.get(id)?.mode === "off",
  );
  return withOwn(settings, scope, {
    ...ownTools(next, scope),
    ...Object.fromEntries(
      still.map((root) => [root.id, keysAt(root, "basic")]),
    ),
  });
}
