import { invoke } from "@tauri-apps/api/core";
import type { AppError } from "../types/gen/AppError";
import { ERROR_CATALOG } from "../types/gen/error-catalog";
import type { VaultStatusReq } from "../types/gen/VaultStatusReq";
import type { VaultStatusRes } from "../types/gen/VaultStatusRes";

function isAppError(error: unknown): error is AppError {
  if (error === null || typeof error !== "object") return false;

  const { code, retry, detail, fields } = error as Partial<AppError>;
  return (
    typeof code === "string" &&
    Object.hasOwn(ERROR_CATALOG, code) &&
    retry === ERROR_CATALOG[code as keyof typeof ERROR_CATALOG].retry &&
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
      retry: ERROR_CATALOG["internal.bug"].retry,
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
