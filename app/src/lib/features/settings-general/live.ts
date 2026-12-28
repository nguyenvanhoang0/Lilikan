import { newOpId, type WritingCommands } from "../../bridge/commands";
import {
  applyScrollbar,
  DEFAULT_SCROLLBAR,
  DEFAULT_THEME,
  SCROLLBARS,
  THEMES,
} from "../../ui/token/appearance";
import { applyTheme } from "./theme";
import { PAGE_SIZES, type AppearanceValues } from "./settings";

const CACHE = "lilikan.appearance";
const keys = {
  theme: "ui.theme",
  scrollbar: "ui.scrollbar",
  pageSize: "lib.page_size",
} as const;
type Field = keyof typeof keys;
const fields = Object.keys(keys) as Field[];
function parse(theme: unknown, scrollbar: unknown, pageSize: unknown) {
  return {
    theme: THEMES.find((v) => v === theme) ?? DEFAULT_THEME,
    scrollbar: SCROLLBARS.find((v) => v === scrollbar) ?? DEFAULT_SCROLLBAR,
    pageSize: PAGE_SIZES.find((v) => Number(v) === pageSize) ?? ("24" as const),
  };
}
export function startupAppearance() {
  try {
    const copy = JSON.parse(localStorage.getItem(CACHE) ?? "null") as Record<
      string,
      unknown
    > | null;
    return parse(copy?.theme, copy?.scrollbar, null);
  } catch {
    return parse(null, null, null);
  }
}
function cache({ theme, scrollbar }: AppearanceValues) {
  try {
    localStorage.setItem(CACHE, JSON.stringify({ theme, scrollbar }));
  } catch {
    // Bản chép chỉ phục vụ khung hình đầu tiên.
  }
}
export function liveSettings(
  commands: WritingCommands,
  defaults: AppearanceValues,
  render: (next: AppearanceValues) => void,
  report: () => void,
) {
  let saved = defaults;
  let current = defaults;
  let pending = Promise.resolve();
  const latest = new Map<Field, string>();
  function display(next: AppearanceValues) {
    current = next;
    applyTheme(next.theme);
    applyScrollbar(next.scrollbar);
    render(next);
  }
  async function load() {
    const copy = startupAppearance();
    const [theme, scrollbar, size] = await Promise.all(
      fields.map(async (field) => {
        try {
          return (
            await commands.cfgLocalGet({ key: keys[field], target: null })
          ).value;
        } catch {
          return field === "pageSize" ? null : copy[field];
        }
      }),
    );
    saved = { ...defaults, ...parse(theme, scrollbar, size) };
    display(saved);
    cache(saved);
  }
  function change(next: AppearanceValues) {
    const changed = fields.filter((field) => next[field] !== current[field]);
    display(next);
    for (const field of changed) {
      const op_id = newOpId();
      latest.set(field, op_id);
      const request = {
        op_id,
        key: keys[field],
        target: null,
        value: field === "pageSize" ? Number(next.pageSize) : next[field],
      };
      pending = pending.then(async () => {
        try {
          try {
            await commands.cfgLocalSet(request);
          } catch (error) {
            if ((error as { code?: string })?.code !== "op.timeout")
              throw error;
            await commands.cfgLocalSet(request);
          }
          // Lượt cũ thành công vẫn là mốc trả về khi lượt sau thất bại.
          saved = { ...saved, [field]: next[field] };
          cache(saved);
        } catch {
          if (latest.get(field) !== op_id) return;
          display({ ...current, [field]: saved[field] });
          report();
        }
      });
    }
  }
  return { change, load, drain: () => pending };
}
