import { QUOTE_STYLES } from "../../editor/auto-pair";
import { SPELLCHECK_MODES } from "../../editor/typing-settings";
import { newOpId, type WritingCommands } from "../../bridge/commands";
import {
  applyEditorText,
  applyScrollbar,
  DEFAULT_EDITOR_FONT,
  DEFAULT_EDITOR_FONT_SIZE,
  DEFAULT_SCROLLBAR,
  DEFAULT_THEME,
  EDITOR_FONT_SIZES,
  EDITOR_FONTS,
  SCROLLBARS,
  THEMES,
} from "../../ui/token/appearance";
import { applyTheme } from "./theme";
import { TIMED_OUT, withDeadline } from "../../bridge/deadline";
import { toAppError } from "../../workspace/autosave";
import {
  DEFAULT_APPEARANCE,
  FRAME_GAPS,
  isChapterLength,
  PAGE_SIZES,
  readStatusItems,
  writeStatusItems,
  type AppearanceValues,
} from "./settings";

const CACHE = "lilikan.appearance";
const keys = {
  theme: "ui.theme",
  scrollbar: "ui.scrollbar",
  pageSize: "lib.page_size",
  statusItems: "ui.status_items",
  frameGap: "ui.frame_gap",
  font: "ed.font",
  fontSize: "ed.font_size",
  spellcheck: "ed.spellcheck",
  autoPair: "ed.auto_pair",
  quoteStyle: "ed.quote_style",
  chapterLength: "ed.chapter_length",
  restoreTabs: "ed.restore_tabs",
} as const;
type Field = keyof typeof keys;
const fields = Object.keys(keys) as Field[];
// Những gì khung hình đầu tiên cần để không nháy.
const CACHED = ["theme", "scrollbar", "font", "fontSize"] as const;
function parse({
  theme,
  scrollbar,
  pageSize,
  statusItems,
  frameGap,
  font,
  fontSize,
  spellcheck,
  autoPair,
  quoteStyle,
  chapterLength,
  restoreTabs,
}: Partial<Record<Field, unknown>>) {
  return {
    theme: THEMES.find((v) => v === theme) ?? DEFAULT_THEME,
    scrollbar: SCROLLBARS.find((v) => v === scrollbar) ?? DEFAULT_SCROLLBAR,
    pageSize:
      PAGE_SIZES.find((v) => Number(v) === pageSize) ??
      DEFAULT_APPEARANCE.pageSize,
    statusItems: readStatusItems(statusItems) ?? DEFAULT_APPEARANCE.statusItems,
    frameGap:
      FRAME_GAPS.find((v) => v === frameGap) ?? DEFAULT_APPEARANCE.frameGap,
    font: EDITOR_FONTS.find((v) => v === font) ?? DEFAULT_EDITOR_FONT,
    fontSize:
      EDITOR_FONT_SIZES.find((v) => v === fontSize) ?? DEFAULT_EDITOR_FONT_SIZE,
    spellcheck:
      SPELLCHECK_MODES.find((v) => v === spellcheck) ??
      DEFAULT_APPEARANCE.spellcheck,
    autoPair:
      typeof autoPair === "boolean" ? autoPair : DEFAULT_APPEARANCE.autoPair,
    quoteStyle:
      QUOTE_STYLES.find((v) => v === quoteStyle) ??
      DEFAULT_APPEARANCE.quoteStyle,
    chapterLength: isChapterLength(chapterLength)
      ? chapterLength
      : DEFAULT_APPEARANCE.chapterLength,
    restoreTabs:
      typeof restoreTabs === "boolean"
        ? restoreTabs
        : DEFAULT_APPEARANCE.restoreTabs,
  };
}
const stored = (field: Field, values: AppearanceValues) =>
  field === "pageSize"
    ? Number(values.pageSize)
    : field === "statusItems"
      ? writeStatusItems(values.statusItems)
      : values[field];
export function startupAppearance() {
  try {
    const copy = JSON.parse(localStorage.getItem(CACHE) ?? "null") as Record<
      string,
      unknown
    > | null;
    return parse(
      Object.fromEntries(CACHED.map((field) => [field, copy?.[field]])),
    );
  } catch {
    return parse({});
  }
}
function cache(values: AppearanceValues) {
  try {
    localStorage.setItem(CACHE, JSON.stringify(values, [...CACHED]));
  } catch {
    // Bản chép chỉ phục vụ khung hình đầu tiên.
  }
}
export function liveSettings(
  commands: WritingCommands,
  defaults: AppearanceValues,
  render: (next: AppearanceValues) => void,
  // `retry` đặt lại đúng lựa chọn vừa hỏng; vắng khi lỗi ở lượt đọc lúc mở kho.
  report: (operation: "read" | "write", retry?: () => void) => void,
  // Kho chỉ đọc: Liền khung vẫn đổi được trong lần mở này, không ghi và không báo lỗi (P-F10).
  readOnly: () => boolean = () => false,
) {
  let saved = defaults;
  let current = defaults;
  let pending = Promise.resolve();
  const latest = new Map<Field, string>();
  // Mỗi lượt mở kho một số: nút Thử lại của kho trước không được ghi vào kho sau.
  let opening = 0;
  function display(next: AppearanceValues) {
    current = next;
    applyTheme(next.theme);
    applyScrollbar(next.scrollbar);
    applyEditorText(next.font, next.fontSize);
    render(next);
  }
  // Chỉ dùng bản chép để tô khung đầu. Mốc trả về phải thuộc kho hiện tại.
  const unread = new Set<Field>();
  function remember() {
    if (!CACHED.some((field) => unread.has(field))) cache(saved);
  }
  async function read(field: Field) {
    try {
      const response = await withDeadline(
        commands.cfgLocalGet({ key: keys[field], target: null }),
      );
      if (response !== TIMED_OUT) return response.value;
    } catch {
      // Không phân biệt giá trị lạ với lỗi bằng null: null là giá trị JSON hợp lệ.
    }
    return undefined;
  }
  async function load() {
    unread.clear();
    opening += 1;
    let failed = false;
    const values = await Promise.all(
      fields.map(async (field) => {
        const value = await read(field);
        if (value !== undefined) return value;
        failed = true;
        const recovered = await read(field);
        if (recovered === undefined) unread.add(field);
        return recovered;
      }),
    );
    saved = {
      ...defaults,
      ...parse(
        Object.fromEntries(fields.map((field, at) => [field, values[at]])),
      ),
    };
    display(saved);
    remember();
    if (failed) report("read");
  }
  async function recover(field: Field) {
    const value = await read(field);
    if (value === undefined) return false;
    const restored = parse({ [field]: value })[field];
    saved = { ...saved, [field]: restored };
    unread.delete(field);
    remember();
    return true;
  }
  // Cầu IPC ánh xạ lỗi vận chuyển sang internal.bug. Lỗi xác định như đầy đĩa
  // phải trả về ngay cả khi mã lỗi cho phép người dùng thử lại.
  async function send(request: Parameters<WritingCommands["cfgLocalSet"]>[0]) {
    try {
      return (await withDeadline(commands.cfgLocalSet(request))) !== TIMED_OUT;
    } catch (error) {
      const { code } = toAppError(error);
      if (code === "op.timeout" || code === "internal.bug") return false;
      throw error;
    }
  }
  function change(next: AppearanceValues) {
    const changed = fields.filter((field) => next[field] !== current[field]);
    display(next);
    for (const field of changed) {
      if (field === "frameGap" && readOnly()) continue;
      const op_id = newOpId();
      latest.set(field, op_id);
      const request = {
        op_id,
        key: keys[field],
        target: null,
        value: stored(field, next),
      };
      pending = pending.then(async () => {
        function rollback(operation: "read" | "write") {
          if (latest.get(field) !== op_id) return;
          display({
            ...current,
            [field]: unread.has(field) ? defaults[field] : saved[field],
          });
          const attempt = opening;
          report(operation, () => {
            if (attempt === opening && latest.get(field) === op_id)
              change({ ...current, [field]: next[field] });
          });
        }
        if (unread.has(field) && !(await recover(field))) {
          rollback("read");
          return;
        }
        let uncertain = false;
        try {
          // MHT-06: gửi lại ngay trong hàng với cùng yêu cầu và cùng op_id.
          uncertain = !(await send(request));
          if (!uncertain || (await send(request))) {
            // Thành công của lượt cũ vẫn là mốc trả về cho lượt sau.
            saved = { ...saved, [field]: next[field] };
            remember();
            return;
          }
        } catch {
          // Lỗi xác định ở lần gửi lại không cho biết lần đầu đã ghi hay chưa.
        }
        if (uncertain) {
          unread.add(field);
          await recover(field);
        }
        rollback("write");
      });
    }
  }
  return { change, load, drain: () => pending };
}
