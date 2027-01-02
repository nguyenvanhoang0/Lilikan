// Danh mục lệnh của Bảng lệnh (phiếu P-B83): bảng «Danh mục lệnh» và bản thử của A24, năm bố cục của L3 §7.
import { SYMBOLS } from "../../editor/format-items";
import type { FeatureView } from "../../shell/registry";

export interface PaletteCommand {
  // Duy nhất trong danh mục; phiếu nối lệnh tra theo mã này.
  code: string;
  labelKey: string;
  // Khóa tên màn chèn vào `labelKey`, chỉ có ở lệnh «Mở <tên màn>».
  viewTitleKey?: string;
  // Khóa tên khác cũng tìm ra lệnh, không hiện trên dòng (phiếu P-F70).
  aliasKey?: string;
  // Menu nguồn: hiện cạnh tên và cũng dùng để tìm.
  menuKey: string;
  // Phím đã có. Nhãn để đọc, không phải nơi gắn phím.
  shortcut?: string;
  // Lệnh đổi dữ liệu của kho: mờ khi kho chỉ đọc.
  writes: boolean;
  // `pane` (mặc định) ghi vào khung đang sửa của tab, dù focus ở khung khác, như nút định dạng; `focus` ghi vào đúng
  // khung có focus, như Ctrl+H; `vault` chỉ cần kho ghi được.
  writeScope?: "pane" | "focus" | "vault";
  // Mã `[feature]` của danh_muc_ma.toml (một hoặc nhiều); tắt một mã bất kỳ thì lệnh không hiện.
  // `null` là lệnh luôn có.
  feature: string | readonly string[] | null;
}

type Entry = readonly [name: string, options?: Partial<Options>];
type Options = Omit<PaletteCommand, "code">;

function menu(
  name: string,
  defaults: Partial<Options>,
  entries: readonly Entry[],
): PaletteCommand[] {
  return entries.map(([command, options]) => ({
    code: `${name}.${command}`,
    labelKey: `command_palette.command.${name}.${command}`,
    menuKey: `command_palette.menu.${name}`,
    writes: false,
    feature: null,
    ...defaults,
    ...options,
  }));
}

const EDITING = { writes: true, feature: "ed.core" };

// Tên ASCII của ký hiệu lấy từ khóa chữ của nó, vì ký hiệu không làm mã được.
const SYMBOL_KEY = "studio.format.symbol_";
export const SYMBOL_COMMANDS = SYMBOLS.map(([symbol, labelKey]) => ({
  symbol,
  name: `symbol.${labelKey.slice(SYMBOL_KEY.length)}`,
}));

const openView = (viewTitleKey: string) => ({
  labelKey: "command_palette.command.open_view",
  viewTitleKey,
});

const VIEWS_MENU = "command_palette.menu.views";
const SETTINGS_MENU = "shell.nav.settings";

// Trang của vỏ, không có trong sổ đăng ký màn (phiếu P-F70).
export const PLACES = [
  { name: "library", titleKey: "shell.nav.library", menuKey: VIEWS_MENU },
  { name: "search", titleKey: "shell.nav.search", menuKey: VIEWS_MENU },
  { name: "settings", titleKey: "shell.nav.settings", menuKey: VIEWS_MENU },
  {
    name: "shortcuts",
    titleKey: "settings_general.group.keys",
    menuKey: SETTINGS_MENU,
  },
  {
    name: "backup",
    titleKey: "settings.backup.tab",
    menuKey: SETTINGS_MENU,
  },
  { name: "help", titleKey: "shell.nav.help", menuKey: SETTINGS_MENU },
] as const;
export type PlaceName = (typeof PLACES)[number]["name"];

// Danh mục đủ của bản thử. App thật chỉ hiện mã có việc làm (`studio-commands.ts`).
// «⋯ tài liệu» đứng đầu: gõ «tên» thì «Đổi tên» trước «Mũi tên →» (phiếu P-F70, HD-273).
export const COMMANDS: readonly PaletteCommand[] = [
  ...menu("document", { feature: "ed.core" }, [
    ["quick_open", { shortcut: "Ctrl+P" }],
    [
      "quick_idea",
      {
        shortcut: "Ctrl+Shift+I",
        writes: true,
        feature: "idea.quick",
      },
    ],
    ["rename", { shortcut: "F2", writes: true, writeScope: "vault" }],
    ["versions", { feature: "ver.core", aliasKey: "versions.compare.title" }],
    ["language", { feature: "lang.pair" }],
    ["history", { feature: "ver.core" }],
    ["copy_markdown", { labelKey: "studio.menu.copy_markdown" }],
    ["copy_plain", { labelKey: "studio.menu.copy_plain" }],
    ["export_markdown"],
  ]),
  ...menu("toolbar", EDITING, [
    ["link", { shortcut: "Ctrl+K" }],
    ["undo", { shortcut: "Ctrl+Z" }],
    ["redo", { shortcut: "Ctrl+Y" }],
    ["bold", { shortcut: "Ctrl+B" }],
    ["italic", { shortcut: "Ctrl+I" }],
    ["cut", { shortcut: "Ctrl+X" }],
  ]),
  ...menu("more", { feature: "ed.core" }, [
    ["outline", { shortcut: "Ctrl+Shift+O" }],
    ["find_replace", { shortcut: "Ctrl+H", writes: true, writeScope: "focus" }],
  ]),
  ...menu("format", EDITING, [["strike"], ["clear"]]),
  ...menu("view", { feature: "ed.core" }, [["page_display"]]),
  ...menu("writing_mode", { feature: "ed.core" }, [
    ["normal"],
    ["simple"],
    ["focus_1", { shortcut: "F11" }],
    ["focus_2"],
  ]),
  ...menu("layout", { feature: "ed.multi" }, [
    ["one", { feature: "ed.core" }],
    ["two_columns"],
    ["three_columns"],
    ["main_and_two"],
    ["two_over_one"],
    ["next", { shortcut: "Ctrl+\\" }],
  ]),
  ...menu("paragraph", EDITING, [
    ["body"],
    ["heading_1"],
    ["heading_2"],
    ["thought"],
    ["quote"],
    ["letter"],
    ["poem"],
  ]),
  ...menu("insert", EDITING, [
    ["table"],
    ["image"],
    ["wiki_reference", { feature: "wiki.prof" }],
    ["scene_break", { labelKey: "studio.format.scene_break" }],
    ...SYMBOL_COMMANDS.map(({ name }): Entry => [
      name,
      { menuKey: "command_palette.menu.symbol" },
    ]),
  ]),
  ...menu("timeline", { writes: true, feature: "tl.lin" }, [
    ["plan_scene", { writeScope: "vault" }],
    ["attach_scene", { writeScope: "focus" }],
  ]),
  ...menu("wiki", { feature: "wiki.prof" }, [
    ["create_profile", { writes: true }],
    ["manage_tags"],
    ["show_all"],
  ]),
  ...menu("tab", { feature: "ed.core" }, [
    ["new_editor", { shortcut: "Ctrl+T" }],
    ["close", { shortcut: "Ctrl+W" }],
    ["rename"],
    ["timeline", { feature: "tl.lin" }],
    ["wiki_timeline", { feature: ["wiki.prof", "tl.lin"] }],
    ["propositions", { feature: "wiki.prop" }],
    ["relations", { feature: "wiki.rel" }],
  ]),
  ...menu("side_frame", { feature: "ed.multi" }, [
    [
      "make_main",
      { shortcut: "Ctrl+Shift+M", writes: true, writeScope: "vault" },
    ],
    ["swap"],
    ["detach"],
    ["return_to_tab"],
  ]),
  ...menu("story", { menuKey: "command_palette.menu.views" }, [
    ["toolset"],
    [
      "goal",
      { labelKey: "journey.goal.open", writes: true, writeScope: "vault" },
    ],
  ]),
  ...PLACES.map(({ name, titleKey, menuKey }) => ({
    code: `place.${name}`,
    ...openView(titleKey),
    menuKey,
    writes: false,
    feature: null,
  })),
];

// Hai màn mà «Mở <tên màn>» khó tìm hoặc gần trùng lệnh khác (HD-278), và màn có menu nguồn riêng (A24 mục 6).
const VIEW_OVERRIDES: Readonly<
  Record<
    string,
    Partial<
      Pick<
        PaletteCommand,
        "labelKey" | "aliasKey" | "menuKey" | "writes" | "writeScope"
      >
    >
  >
> = {
  "feature-library": { menuKey: "command_palette.menu.help" },
  "wiki-new": {
    labelKey: "command_palette.command.wiki.create_profile",
    aliasKey: "command_palette.alias.wiki_new",
  },
  "export-markdown": {
    labelKey: "command_palette.command.story.export_markdown",
  },
  "import-manuscript": {
    labelKey: "transfer.manuscript.entry",
    writes: true,
    writeScope: "vault",
  },
};

// Mỗi màn đã đăng ký thành một lệnh «Mở <tên màn>». Nơi gọi chọn màn nào được đưa vào.
export function viewCommands(views: readonly FeatureView[]): PaletteCommand[] {
  return views.map(({ id, titleKey, feature }) => ({
    code: `views.${id}`,
    ...openView(titleKey),
    menuKey: VIEWS_MENU,
    writes: false,
    ...(Object.hasOwn(VIEW_OVERRIDES, id) ? VIEW_OVERRIDES[id] : {}),
    feature: feature ?? null,
  }));
}

export function availableCommands(
  commands: readonly PaletteCommand[],
  disabledFeatures: readonly string[],
): PaletteCommand[] {
  return commands.filter(({ feature }) => {
    if (feature === null) return true;
    const required = typeof feature === "string" ? [feature] : feature;
    return required.every((code) => !disabledFeatures.includes(code));
  });
}

export interface WriteAccess {
  readonly readOnlyVault: boolean;
  // Tab đang xem có khung sửa được.
  readonly paneEditable: boolean;
  // Khung sửa được đó là khung có focus.
  readonly focusEditable: boolean;
}

export type WriteBlock = "read_only" | "view_only";

// Vì sao lệnh mờ; `null` là chạy được. Kho chỉ đọc thì mọi khung đều chỉ xem, nên nó là lý do đứng trước.
export function writeBlock(
  { writes, writeScope = "pane" }: PaletteCommand,
  { readOnlyVault, paneEditable, focusEditable }: WriteAccess,
): WriteBlock | null {
  if (!writes) return null;
  if (readOnlyVault) return "read_only";
  const allowed = { pane: paneEditable, focus: focusEditable, vault: true };
  return allowed[writeScope] ? null : "view_only";
}
