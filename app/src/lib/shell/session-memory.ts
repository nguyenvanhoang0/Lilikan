// Dữ liệu màn đã đọc, giữ trong phiên để về lại là hiện ngay (phiếu P-E79). Mọi màn dùng chung chỗ này: khóa theo
// kho và theo màn, đổi kho thì bỏ hết. Không giữ nội dung Doc hay ô đang gõ dở.
import type { AppCommands } from "../bridge/app-commands";

type Folder = ReturnType<AppCommands["vaultFolder"]>;

interface Session {
  readonly folder: Folder;
  readonly slots: Map<string, unknown>;
  readonly closers: (() => void)[];
}

const sessions = new WeakMap<AppCommands, Session>();

// `key` gồm tên màn và tham số làm nội dung khác nhau, ví dụ mã Truyện. `onclose` trả lại thứ phải thu hồi bằng tay.
export function vaultMemory<T>(
  commands: AppCommands,
  key: string,
  create: (folder: Folder, onclose: (close: () => void) => void) => T,
): T {
  const folder = commands.vaultFolder();
  let session = sessions.get(commands);
  if (!session || session.folder !== folder) {
    session?.closers.forEach((close) => close());
    session = { folder, slots: new Map(), closers: [] };
    sessions.set(commands, session);
  }
  const { slots, closers } = session;
  if (!slots.has(key))
    slots.set(
      key,
      create(folder, (close) => closers.push(close)),
    );
  return slots.get(key) as T;
}

export interface Remembered<T> {
  readonly folder: Folder;
  data: T | null;
}

// Bản đọc gần nhất của một màn; `null` khi chưa đọc lần nào trong phiên.
export const remembered = <T>(
  commands: AppCommands,
  key: string,
): Remembered<T> =>
  vaultMemory<Remembered<T>>(commands, key, (folder) => ({
    folder,
    data: null,
  }));
