import { invoke } from "@tauri-apps/api/core";
import type { AppError } from "../types/gen/AppError";

type VaultStatusReq = { path?: string };

export type VaultStatusRes = {
  folder_exists: boolean;
  read_only: boolean;
  last_backup_utc_ms: number | null;
};

function laAppError(loi: unknown): loi is AppError {
  if (loi === null || typeof loi !== "object") return false;

  const { code, retry, detail, fields } = loi as Partial<AppError>;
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

export async function vault_status(req: VaultStatusReq): Promise<VaultStatusRes> {
  try {
    return await invoke<VaultStatusRes>("vault_status", { req });
  } catch (loi) {
    if (laAppError(loi)) throw loi;

    throw {
      code: "internal.bug",
      retry: false,
      detail: loi instanceof Error ? loi.message : typeof loi === "string" ? loi : null,
      fields: null,
    } satisfies AppError;
  }
}
