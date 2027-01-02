import type { AppError } from "../../types/gen/AppError";
import type { VaultRegistryItem } from "../../types/gen/VaultRegistryItem";

// Hai bản làm việc có thể cùng trỏ một thư mục kho (phiếu P-C47).
export const vaultKey = (item: VaultRegistryItem): string =>
  `${item.vault_folder}\n${item.workspace ?? ""}`;

// Nguồn của danh sách kho ở Cài đặt › Dữ liệu (phiếu P-G43). `App` giữ danh sách vì dải «Đây là bản sao» cùng đọc.
export interface VaultListSource {
  items: readonly VaultRegistryItem[];
  error: AppError | null;
  // Đang mở hoặc đang phục hồi một kho: không nhận lượt mở khác.
  busy: boolean;
  reload: () => void;
  // Lỗi mở hộp chọn thư mục của lượt `onother` gần nhất.
  pickError: unknown;
  // Mở hộp chọn thư mục rồi đi qua hộp hỏi của P-E71.
  onother: () => void;
}
