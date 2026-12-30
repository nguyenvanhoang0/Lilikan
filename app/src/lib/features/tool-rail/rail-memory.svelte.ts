// Chỗ nhớ của ray công cụ trong một lần mở app (phiếu P-F14): rời Soạn thảo rồi quay lại vẫn còn cột đang mở, bề rộng
// và nút đã ẩn. Lưu theo máy là việc của P-E68.
import { SvelteMap } from "svelte/reactivity";
import type { AppCommands } from "../../bridge/app-commands";
import { COLUMN_DEFAULT, DEFAULT_ARRANGEMENT } from "./rail";

export class RailMemory {
  arrangement = $state.raw(DEFAULT_ARRANGEMENT);
  width = $state(COLUMN_DEFAULT);
  // Bảng đang mở của từng tab.
  readonly opened = new SvelteMap<string, string>();
  // Công cụ mở gần nhất, để phím thu / giãn mở lại đúng bảng.
  lastId: string | undefined;
}

const sessions = new WeakMap<
  object,
  { readonly folder: string | null; readonly memory: RailMemory }
>();

// Đổi kho thì bỏ: ID tab thuộc không gian làm việc của kho cũ.
export function railMemory(
  commands: Pick<AppCommands, "vaultFolder">,
): RailMemory {
  const folder = commands.vaultFolder();
  let current = sessions.get(commands);
  if (current?.folder !== folder) {
    current = { folder, memory: new RailMemory() };
    sessions.set(commands, current);
  }
  return current.memory;
}
