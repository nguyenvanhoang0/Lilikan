// Các thao tác hệ điều hành của màn Chưa mở kho. Việc mở kho vẫn dùng cầu nối WritingCommands.
import { invoke, isTauri } from "@tauri-apps/api/core";

export function pickVaultFolder(): Promise<string | null> {
  return isTauri() ? invoke("vault_folder_pick") : Promise.resolve(null);
}

export function showVaultFolder(
  folder: string,
  parent: boolean,
): Promise<void> {
  return isTauri()
    ? invoke("vault_folder_show", { req: { vault_folder: folder, parent } })
    : Promise.resolve();
}
