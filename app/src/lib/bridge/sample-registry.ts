// Sổ kho của cầu mẫu khi sổ thật vừa bị mất, hay khi hai bản làm việc cùng trỏ một thư mục (phiếu P-C47).
// `?backup-registry=rebuilt|partial|unreadable|shared`.
import type { VaultOpenReq } from "../types/gen/VaultOpenReq";
import type { VaultRegistryItem } from "../types/gen/VaultRegistryItem";

export const REGISTRY_STATES = [
  "rebuilt",
  "partial",
  "unreadable",
  "shared",
] as const;
export type SampleRegistryState = (typeof REGISTRY_STATES)[number];

const MAIN = "D:\\Viết\\Kho Lilikan";
const OTHER = "D:\\Viết\\Kho cũ";

function vault(
  folder: string,
  edited: number,
  chapters: number,
  workspace: string | null = null,
): VaultRegistryItem {
  return {
    vault_folder: folder,
    last_opened_utc_ms: null,
    folder_exists: true,
    is_current: false,
    copy_of: null,
    primary_folder: null,
    last_written_utc_ms: null,
    workspace,
    last_modified_utc_ms: edited,
    chapter_count: chapters,
  };
}

export function sampleRegistry(state: SampleRegistryState) {
  const day = 86_400_000;
  const edited = new Date(2026, 11, 30, 21, 15).getTime();
  let vaults: VaultRegistryItem[] = {
    rebuilt: [vault(MAIN, edited, 112), vault(OTHER, edited - 90 * day, 30)],
    partial: [vault(MAIN, edited, 112)],
    unreadable: [],
    shared: [
      vault(MAIN, edited, 112, "00000000-0000-4000-8000-0000000000b1"),
      vault(MAIN, edited - day, 110, "00000000-0000-4000-8000-0000000000b2"),
    ],
  }[state];
  let rebuilt = true;
  return {
    list: () => ({
      vaults: [...vaults],
      rebuilt,
      unreadable_count: state === "partial" || state === "unreadable" ? 1 : 0,
    }),
    readable: () => vaults.length > 0,
    // Còn chờ tác giả chọn: lượt tự mở lúc khởi động không đoán.
    waiting: () => rebuilt,
    // Chọn được một kho thì sổ lành lại, hai số chỉ đọc lúc dựng lại không còn.
    open({
      vault_folder,
      workspace,
    }: Pick<VaultOpenReq, "vault_folder" | "workspace">): boolean {
      const chosen = vaults.find(
        (item) =>
          item.vault_folder === vault_folder &&
          (workspace === undefined || item.workspace === workspace),
      );
      if (chosen === undefined) return false;
      rebuilt = false;
      vaults = vaults.map((item) => ({
        ...item,
        is_current: item === chosen,
        last_opened_utc_ms:
          item === chosen ? Date.now() : item.last_opened_utc_ms,
        last_modified_utc_ms: null,
        chapter_count: null,
      }));
      return true;
    },
  };
}
