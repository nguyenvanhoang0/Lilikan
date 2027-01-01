import { getContext, setContext } from "svelte";
import type { WritingCommands } from "../../bridge/commands";
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import type { VaultFolderBackup } from "../../types/gen/VaultFolderBackup";
import type { VaultFolderGeneration } from "../../types/gen/VaultFolderGeneration";
import type { VaultWorkspaceCheckRes } from "../../types/gen/VaultWorkspaceCheckRes";
import { ERROR_CODE } from "../../types/gen/codes";

type Damaged = Extract<VaultWorkspaceCheckRes, { state: "damaged" }>;

// Lượt phục hồi thay đúng một kho hỏng.
export interface ReplaceTarget {
  folder: string;
  generations: readonly VaultFolderGeneration[];
  // Tên Chương đang đọc lỗi khi kho vẫn mở được; rỗng khi cả kho không mở được.
  chapter: string | null;
  // Bản làm việc không còn trên máy: không có bản cũ nào để cất.
  lost: boolean;
}

// Mã lõi trả khi SQLite không đọc được; chính các mã này cũng có khi tệp chỉ bị giữ, nên phải kiểm thêm.
const SUSPECT = new Set<string>([
  ERROR_CODE["io.unreadable"],
  ERROR_CODE["db.integrity"],
]);

export function mayBeDamaged(error: unknown): boolean {
  return isAppError(error) && SUSPECT.has(error.code);
}

// Vì sao nơi vừa tìm không dùng được cho kho này.
function problemOf(backup: VaultFolderBackup, otherVault: boolean): string {
  if (backup.kind === "library" && otherVault)
    return t("shell.vault.damaged.other_vault");
  if (backup.kind === "stories_only")
    return t("shell.vault.damaged.stories_only");
  if (backup.kind === "unreadable") return t("shell.vault.damaged.unreadable");
  return t("shell.vault.damaged.none");
}

/**
 * Kho có bản làm việc hỏng (phiếu P-G11): hỏi lõi có hỏng thật không, tìm bản sao lưu của đúng kho đó, rồi
 * mở hộp phục hồi. Màn không mở được kho và khung Chương đọc lỗi dùng chung một lượt.
 */
export class VaultDamage {
  // Kết quả của lượt kiểm gần nhất; rỗng khi chưa kiểm xong hoặc kho lành.
  state = $state<"busy" | "damaged" | null>(null);
  problem = $state<string | null>(null);
  target = $state.raw<ReplaceTarget | null>(null);
  #found = $state.raw<Damaged | null>(null);
  #seq = 0;

  constructor(
    private readonly check: WritingCommands["vaultWorkspaceCheck"],
    private readonly pick: () => Promise<string | null>,
  ) {}

  reset() {
    this.#seq += 1;
    this.state = null;
    this.problem = null;
    this.target = null;
    this.#found = null;
  }

  // Kiểm kho ở `folder`, hoặc kho đang mở khi bỏ trống. Lượt kiểm lỗi thì giữ màn lỗi như chưa kiểm.
  async inspect(folder: string | null) {
    this.reset();
    const seq = this.#seq;
    try {
      const found = await this.check({
        vault_folder: folder,
        backup_folder: null,
      });
      if (seq !== this.#seq || found.state === "ok") return;
      this.state = found.state;
      this.#found = found.state === "damaged" ? found : null;
    } catch {
      // Không kiểm được thì không mời phục hồi: chỉ kết quả «hỏng» mới mở đường này.
    }
  }

  // Mở hộp phục hồi với bản đã tìm thấy; chưa thấy thì hỏi nơi có bản sao lưu.
  async restore(chapter: string | null) {
    const found = this.#found;
    if (found === null) return;
    if (found.backup.kind === "library" && !found.other_vault)
      this.#ask(found, chapter);
    else await this.choose(chapter);
  }

  // Tìm ở nơi tác giả chỉ. Hủy hộp chọn thì không đổi gì.
  async choose(chapter: string | null) {
    const vault = this.#found;
    if (vault === null) return;
    const seq = this.#seq;
    const folder = await this.pick();
    if (folder === null || seq !== this.#seq) return;
    const found = await this.check({
      vault_folder: vault.vault_folder,
      backup_folder: folder,
    });
    if (seq !== this.#seq) return;
    if (found.state !== "damaged") {
      this.state = found.state === "busy" ? "busy" : null;
      this.#found = null;
      this.target = null;
    } else if (found.backup.kind === "library" && !found.other_vault) {
      this.#ask(found, chapter);
    } else {
      this.target = null;
      this.problem = problemOf(found.backup, found.other_vault);
    }
  }

  #ask(found: Damaged, chapter: string | null) {
    if (found.backup.kind !== "library") return;
    this.problem = null;
    this.target = {
      folder: found.vault_folder,
      generations: found.backup.generations,
      chapter,
      lost: found.workspace_lost,
    };
  }
}

const VAULT_DAMAGE = Symbol();

export const provideVaultDamage = (damage: VaultDamage) =>
  setContext(VAULT_DAMAGE, damage);

export const vaultDamage = () =>
  getContext<VaultDamage | undefined>(VAULT_DAMAGE);
