// Bảng nối mã lệnh của Bảng lệnh với việc làm trong Soạn thảo (phiếu P-B96). Mã không có ở đây thì app thật không
// hiện. Mỗi việc là đúng hàm mà nút hoặc phím đang gọi, nên hộp hỏi và cổng kết phiên giữ nguyên.
import type { FormatCommand } from "../../editor/format";
import type { FeatureView } from "../../shell/registry";
import type { LayoutId } from "../studio-tabs/layout";
import type { TabCommand } from "../studio-tabs/sources";
import {
  COMMANDS,
  PLACES,
  SYMBOL_COMMANDS,
  viewCommands,
  type PaletteCommand,
  type PlaceName,
} from "./commands";

export interface StudioActions {
  format(command: FormatCommand): void;
  findReplace(): void;
  tabs(command: TabCommand): void;
  focusMode(on: boolean): void;
  quickOpen(): void;
  quickIdea(): void;
  renameDocument(): void;
  copyDocument(format: "markdown" | "plain"): void;
  exportMarkdown(): void;
  openView(view: FeatureView): void;
  // Bộ công cụ của Truyện của khung vừa viết (phiếu P-E99).
  openToolset(): void;
  // Tab Hành trình viết, mở sẵn hộp «Mục tiêu viết…» (P-F51, HD-418).
  openGoal(): void;
  // Phiếu P-F70: trang của vỏ, cột Phiên bản và hai việc của cột Timeline.
  openPlace(place: PlaceName): void;
  openVersions(): void;
  planScene(): void;
  attachScene(): void;
}

// Lệnh có nút chỉ hiện ở một số tình huống thì cũng chỉ hiện ở các tình huống đó.
export interface StudioSituation {
  readonly canRename: boolean;
  readonly canCopy: boolean;
  readonly canExport: boolean;
  readonly canQuickIdea: boolean;
  readonly canMakeMain: boolean;
  readonly canSwap: boolean;
  // Tập trung và Bình thường: chỉ hiện lệnh đổi sang chế độ kia (P-E87).
  readonly canFocusMode: boolean;
  readonly inFocusMode: boolean;
  readonly hasStory: boolean;
  readonly canSetGoal: boolean;
  // Đang viết nháp rời: lệnh vẫn hiện nhưng mờ, kèm lý do (phiếu P-U13, ca 4b).
  readonly goalNeedsStory: boolean;
  // Cột đang có nút trên ray: công cụ đang tắt hay tác giả đã ẩn thì không có lệnh.
  readonly hasVersions: boolean;
  readonly hasScenes: boolean;
}

interface Wire {
  readonly run: (actions: StudioActions) => void;
  readonly needs?: keyof StudioSituation;
}

const format = (command: FormatCommand): Wire => ({
  run: (actions) => actions.format(command),
});
const tabs = (command: TabCommand, needs?: keyof StudioSituation): Wire => ({
  run: (actions) => actions.tabs(command),
  needs,
});
const layout = (id: LayoutId): Wire => tabs({ layout: id });

const WIRES: Readonly<Record<string, Wire>> = {
  "toolbar.undo": format({ type: "undo" }),
  "toolbar.redo": format({ type: "redo" }),
  "toolbar.bold": format({ type: "bold" }),
  "toolbar.italic": format({ type: "italic" }),
  "paragraph.body": format({ type: "style", level: null }),
  "paragraph.heading_1": format({ type: "style", level: 2 }),
  "paragraph.heading_2": format({ type: "style", level: 3 }),
  "insert.scene_break": format({ type: "sceneBreak" }),
  ...Object.fromEntries(
    SYMBOL_COMMANDS.map(({ name, symbol }) => [
      `insert.${name}`,
      format({ type: "symbol", symbol }),
    ]),
  ),
  "more.find_replace": { run: (actions) => actions.findReplace() },
  "writing_mode.focus_1": {
    run: (actions) => actions.focusMode(true),
    needs: "canFocusMode",
  },
  "writing_mode.normal": {
    run: (actions) => actions.focusMode(false),
    needs: "inFocusMode",
  },
  "layout.one": layout("one"),
  "layout.two_columns": layout("col2"),
  "layout.three_columns": layout("col3"),
  "layout.main_and_two": layout("main2"),
  "layout.two_over_one": layout("top2"),
  "layout.next": tabs("next_layout"),
  "tab.new_editor": tabs("new_tab"),
  "tab.close": tabs("close_tab"),
  "tab.rename": tabs("rename_tab"),
  "side_frame.make_main": tabs("make_main", "canMakeMain"),
  "side_frame.swap": tabs("swap", "canSwap"),
  "document.quick_open": { run: (actions) => actions.quickOpen() },
  "document.quick_idea": {
    run: (actions) => actions.quickIdea(),
    needs: "canQuickIdea",
  },
  "document.rename": {
    run: (actions) => actions.renameDocument(),
    needs: "canRename",
  },
  "document.copy_markdown": {
    run: (actions) => actions.copyDocument("markdown"),
    needs: "canCopy",
  },
  "document.copy_plain": {
    run: (actions) => actions.copyDocument("plain"),
    needs: "canCopy",
  },
  "document.export_markdown": {
    run: (actions) => actions.exportMarkdown(),
    needs: "canExport",
  },
  "story.toolset": {
    run: (actions) => actions.openToolset(),
    needs: "hasStory",
  },
  "story.goal": {
    run: (actions) => actions.openGoal(),
    needs: "canSetGoal",
  },
  "document.versions": {
    run: (actions) => actions.openVersions(),
    needs: "hasVersions",
  },
  "timeline.plan_scene": {
    run: (actions) => actions.planScene(),
    needs: "hasScenes",
  },
  "timeline.attach_scene": {
    run: (actions) => actions.attachScene(),
    needs: "hasScenes",
  },
  ...Object.fromEntries(
    PLACES.map(({ name }): [string, Wire] => [
      `place.${name}`,
      { run: (actions) => actions.openPlace(name) },
    ]),
  ),
};

export const WIRED_CODES: readonly string[] = Object.keys(WIRES);

export function studioCommands(
  views: readonly FeatureView[],
  situation: StudioSituation,
): PaletteCommand[] {
  const wired = COMMANDS.flatMap((command) => {
    const { code } = command;
    const wire = Object.hasOwn(WIRES, code) ? WIRES[code] : undefined;
    if (!wire) return [];
    if (!wire.needs || situation[wire.needs]) return [command];
    return wire.needs === "canSetGoal" && situation.goalNeedsStory
      ? [{ ...command, storyOnly: true }]
      : [];
  });
  return [
    ...wired,
    ...viewCommands(views.filter(({ needsParams }) => !needsParams)),
  ];
}

export function runStudioCommand(
  code: string,
  views: readonly FeatureView[],
  actions: StudioActions,
): void {
  const view = views.find(({ id }) => `views.${id}` === code);
  if (view) actions.openView(view);
  else if (Object.hasOwn(WIRES, code)) WIRES[code].run(actions);
}
