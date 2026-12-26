// Danh mục lệnh của Bảng lệnh (phiếu P-B83): bảng «Danh mục lệnh» và bản thử của A24, năm bố cục của L3 §7.
import type { FeatureView } from "../../shell/registry";

export interface PaletteCommand {
  // Duy nhất trong danh mục; phiếu nối lệnh tra theo mã này.
  code: string;
  labelKey: string;
  // Khóa tên màn chèn vào `labelKey`, chỉ có ở lệnh «Mở <tên màn>».
  viewTitleKey?: string;
  // Menu nguồn: hiện cạnh tên và cũng dùng để tìm.
  menuKey: string;
  // Phím đã có. Nhãn để đọc, không phải nơi gắn phím.
  shortcut?: string;
  // Lệnh đổi dữ liệu của kho: mờ khi kho chỉ đọc.
  writes: boolean;
  // Mã `[feature]` của danh_muc_ma.toml (một hoặc nhiều); tắt một mã bất kỳ thì lệnh không hiện.
  // `null` là lệnh luôn có.
  feature: string | readonly string[] | null;
}

type Entry = readonly [name: string, options?: Partial<Options>];
type Options = Pick<PaletteCommand, "shortcut" | "writes" | "feature">;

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

// Mọi lệnh ở đây là `mẫu`: chưa lệnh nào nối với màn thật, `onrun` chỉ nhận mã.
export const COMMANDS: readonly PaletteCommand[] = [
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
    ["find_replace", { shortcut: "Ctrl+H" }],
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
    ["symbol"],
  ]),
  ...menu("timeline", { writes: true, feature: "tl.lin" }, [
    ["plan_scene"],
    ["attach_scene"],
  ]),
  ...menu("wiki", { feature: "wiki.prof" }, [
    ["create_profile", { writes: true }],
    ["manage_tags"],
    ["show_all"],
  ]),
  ...menu("document", { feature: "ed.core" }, [
    ["quick_open", { shortcut: "Ctrl+P" }],
    ["rename", { shortcut: "F2", writes: true }],
    ["versions", { feature: "ver.core" }],
    ["language", { feature: "lang.pair" }],
    ["history", { feature: "ver.core" }],
    ["copy_all"],
    ["export_markdown"],
  ]),
  ...menu("tab", { feature: "ed.core" }, [
    ["new_editor", { shortcut: "Ctrl+T" }],
    ["close", { shortcut: "Ctrl+W" }],
    ["rename", { writes: true }],
    ["timeline", { feature: "tl.lin" }],
    ["wiki_timeline", { feature: ["wiki.prof", "tl.lin"] }],
    ["propositions", { feature: "wiki.prop" }],
    ["relations", { feature: "wiki.rel" }],
  ]),
  ...menu("side_frame", { feature: "ed.multi" }, [
    ["make_main", { shortcut: "Ctrl+Shift+M" }],
    ["swap"],
    ["detach"],
    ["return_to_tab"],
  ]),
  ...menu("help", {}, [["feature_library"]]),
];

// Mỗi màn đã đăng ký thành một lệnh «Mở <tên màn>». Nơi gọi chọn màn nào được đưa vào.
export function viewCommands(views: readonly FeatureView[]): PaletteCommand[] {
  return views.map(({ id, titleKey }) => ({
    code: `views.${id}`,
    labelKey: "command_palette.command.open_view",
    viewTitleKey: titleKey,
    menuKey: "command_palette.menu.views",
    writes: false,
    feature: null,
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
