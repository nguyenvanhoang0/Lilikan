import { invoke } from "@tauri-apps/api/core";
import type { AppError } from "../types/gen/AppError";

type VaultStatusReq = { path?: string };

export type VaultStatusRes = {
  folder_exists: boolean;
  read_only: boolean;
  last_backup_utc_ms: number | null;
};

function isAppError(error: unknown): error is AppError {
  if (error === null || typeof error !== "object") return false;

  const { code, retry, detail, fields } = error as Partial<AppError>;
  return (
    typeof code === "string" &&
    typeof retry === "boolean" &&
    (detail === null || typeof detail === "string") &&
    (fields === null ||
      (Array.isArray(fields) &&
        fields.every(
          (field) =>
            field !== null &&
            typeof field === "object" &&
            typeof field.field === "string" &&
            typeof field.reason_key === "string",
        )))
  );
}

export async function vaultStatus(
  req: VaultStatusReq,
): Promise<VaultStatusRes> {
  try {
    return await invoke<VaultStatusRes>("vault_status", { req });
  } catch (error) {
    if (isAppError(error)) throw error;

    // eslint-disable-next-line @typescript-eslint/only-throw-error -- Hợp đồng IPC dùng bản ghi AppError.
    throw {
      code: "internal.bug",
      retry: false,
      detail:
        error instanceof Error
          ? error.message
          : typeof error === "string"
            ? error
            : null,
      fields: null,
    } satisfies AppError;
  }
}
