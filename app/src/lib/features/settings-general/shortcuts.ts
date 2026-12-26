// Danh mục phím, đọc tổ hợp phím và luật gán (phiếu P-B77; nguồn: `KEYS` của bảng A0, thêm Làm lại).
export const COMMAND_GROUPS = [
  "write",
  "format",
  "navigate",
  "tools",
  "tabs",
] as const;
export type CommandGroup = (typeof COMMAND_GROUPS)[number];

export interface ShortcutCommand {
  readonly id: string;
  readonly group: CommandGroup;
  // Phím mặc định; rỗng là chưa gán.
  readonly keys: string;
  // Chỉ hiện, không đổi được: phím chuyển vùng và chuyển tab.
  readonly fixed?: true;
}

export const COMMANDS: readonly ShortcutCommand[] = [
  { id: "new_draft", group: "write", keys: "Ctrl+N" },
  { id: "save", group: "write", keys: "Ctrl+S" },
  { id: "undo", group: "write", keys: "Ctrl+Z" },
  { id: "redo", group: "write", keys: "Ctrl+Y" },
  { id: "focus_mode", group: "write", keys: "F11" },
  { id: "bold", group: "format", keys: "Ctrl+B" },
  { id: "italic", group: "format", keys: "Ctrl+I" },
  { id: "underline", group: "format", keys: "Ctrl+U" },
  { id: "link", group: "format", keys: "Ctrl+K" },
  { id: "clear_format", group: "format", keys: "" },
  { id: "find", group: "navigate", keys: "Ctrl+F" },
  { id: "replace", group: "navigate", keys: "Ctrl+H" },
  { id: "quick_open", group: "navigate", keys: "Ctrl+P" },
  { id: "next_region", group: "navigate", keys: "F6", fixed: true },
  { id: "settings", group: "navigate", keys: "Ctrl+," },
  { id: "search", group: "navigate", keys: "Ctrl+Shift+F" },
  { id: "previous_region", group: "navigate", keys: "Shift+F6", fixed: true },
  { id: "command_palette", group: "tools", keys: "Ctrl+Shift+P" },
  { id: "toggle_tools", group: "tools", keys: "Ctrl+Shift+L" },
  { id: "quick_idea", group: "tools", keys: "Ctrl+Shift+I" },
  { id: "note_selection", group: "tools", keys: "" },
  { id: "outline", group: "tools", keys: "Ctrl+Shift+O" },
  { id: "wiki_link", group: "tools", keys: "Ctrl+Shift+K" },
  { id: "new_tab", group: "tabs", keys: "Ctrl+T" },
  { id: "close_tab", group: "tabs", keys: "Ctrl+W" },
  { id: "next_tab", group: "tabs", keys: "Ctrl+Tab", fixed: true },
  { id: "nth_tab", group: "tabs", keys: "Ctrl+1…9", fixed: true },
  { id: "next_layout", group: "tabs", keys: "Ctrl+\\" },
  { id: "make_main", group: "tabs", keys: "Ctrl+Shift+M" },
  { id: "open_timeline", group: "tabs", keys: "" },
  { id: "take_edit", group: "tabs", keys: "Ctrl+Shift+E" },
];

// Mã lệnh → tổ hợp phím đang gán; rỗng là chưa gán.
export type Bindings = Readonly<Record<string, string>>;

export const DEFAULT_BINDINGS: Bindings = Object.fromEntries(
  COMMANDS.map(({ id, keys }) => [id, keys]),
);

export type KeyInput = Pick<
  KeyboardEvent,
  "key" | "code" | "ctrlKey" | "altKey" | "shiftKey" | "metaKey"
>;

const MODIFIERS = new Set([
  "Control",
  "Alt",
  "AltGraph",
  "Shift",
  "Meta",
  "CapsLock",
]);
const NAMED: Readonly<Record<string, string>> = {
  " ": "Space",
  Delete: "Del",
  Escape: "Esc",
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
};
// Shift đổi `key` của phím dấu câu («,» thành «<»), nên lấy tên theo vị trí phím.
const PUNCTUATION: Readonly<Record<string, string>> = {
  Backquote: "`",
  Backslash: "\\",
  BracketLeft: "[",
  BracketRight: "]",
  Comma: ",",
  Equal: "=",
  Minus: "-",
  Period: ".",
  Quote: "'",
  Semicolon: ";",
  Slash: "/",
};

function baseKey({ key, code }: KeyInput): string | null {
  if (MODIFIERS.has(key) || key === "Dead" || key === "Unidentified")
    return null;
  const digit = /^(Digit|Numpad)(\d)$/.exec(code);
  if (digit) return digit[1] === "Digit" ? digit[2] : `Num${digit[2]}`;
  if (/^[a-z]$/i.test(key)) return key.toUpperCase();
  // AltGr có thể đổi chữ thành ký hiệu; vẫn báo đúng phím đã nhấn.
  const letter = /^Key([A-Z])$/.exec(code);
  if (letter) return letter[1];
  return PUNCTUATION[code] ?? NAMED[key] ?? key;
}

// Tổ hợp dạng «Ctrl+Shift+F»; `null` khi mới nhấn phím bổ trợ.
export function chordOf(event: KeyInput): string | null {
  const base = baseKey(event);
  if (base === null) return null;
  return [
    event.metaKey && "Win",
    event.ctrlKey && "Ctrl",
    event.altKey && "Alt",
    event.shiftKey && "Shift",
    base,
  ]
    .filter(Boolean)
    .join("+");
}

export type Refusal = "system" | "altgr" | "input_method" | "typing" | "fixed";
export type Warning = "menu" | "input_method_digit";

function refusal(chord: string): Refusal | null {
  if (
    chord.startsWith("Win+") ||
    chord === "Alt+F4" ||
    chord === "Ctrl+Alt+Del"
  )
    return "system";
  if (chord.startsWith("Ctrl+Alt+")) return "altgr";
  if (chord === "Ctrl+Space" || chord.startsWith("Alt+Shift+"))
    return "input_method";
  if (!/^(Ctrl|Alt)\+/.test(chord) && !/^(Shift\+)?F\d+$/.test(chord))
    return "typing";
  return null;
}

export function warningOf(chord: string): Warning | null {
  if (/^Alt\+[A-Z]$/.test(chord)) return "menu";
  if (/^Ctrl\+Shift\+\d$/.test(chord)) return "input_method_digit";
  return null;
}

// Lệnh cố định giữ nhiều tổ hợp hơn chữ đang hiện: Ctrl+1…9 là chín phím, Ctrl+Tab đi kèm chiều ngược.
function fixedOwner(chord: string): string | null {
  if (/^Ctrl\+[1-9]$/.test(chord)) return "nth_tab";
  if (/^Ctrl\+(Shift\+)?Tab$/.test(chord)) return "next_tab";
  return (
    COMMANDS.find(({ fixed, keys }) => fixed && keys === chord)?.id ?? null
  );
}

export type Verdict =
  | { readonly refused: Refusal; readonly owner: string | null }
  | {
      readonly refused: null;
      // Lệnh khác đang giữ phím này; gán thì lệnh đó mất phím.
      readonly owner: string | null;
      readonly warning: Warning | null;
    };

export function judge(id: string, chord: string, bindings: Bindings): Verdict {
  const fixed = fixedOwner(chord);
  if (fixed) return { refused: "fixed", owner: fixed };
  const refused = refusal(chord);
  if (refused) return { refused, owner: null };
  const owner =
    COMMANDS.find((other) => other.id !== id && bindings[other.id] === chord)
      ?.id ?? null;
  return { refused: null, owner, warning: warningOf(chord) };
}

// Mỗi phím thuộc tối đa một lệnh. `chord` rỗng là bỏ phím.
export function assignKey(
  bindings: Bindings,
  id: string,
  chord: string,
): Bindings {
  return Object.fromEntries(
    Object.entries(bindings).map(([other, keys]) => {
      if (other === id) return [other, chord];
      return [other, chord !== "" && keys === chord ? "" : keys];
    }),
  );
}

// Bộ lọc «Cần chú ý» của bảng P10b: phím chưa gán hoặc dễ trùng.
export const needsAttention = (chord: string): boolean =>
  chord === "" || warningOf(chord) !== null;
