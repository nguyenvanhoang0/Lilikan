import { invoke, isTauri } from "@tauri-apps/api/core";

// Lệnh vault_status dùng wrapper sinh từ hợp đồng (tools/gen_ts.py); bộ xác thực AppError theo MHT-03 nằm ở đó.
export { vaultStatus } from "./gen/commands";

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
