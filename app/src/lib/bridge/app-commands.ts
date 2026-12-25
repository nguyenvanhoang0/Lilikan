// Lệnh cho màn đăng ký ở `features/*/register.ts` (phiếu P-B97). `FeatureViewProps` không có lệnh, nên vỏ đặt một
// lần ở ngữ cảnh; màn không nhận lệnh qua `params` và không import cầu trực tiếp.
import { getContext, setContext } from "svelte";
import type { AppError } from "../types/gen/AppError";
import type { WritingCommands } from "./commands";

// Câu và một bước tiếp cho một lỗi, theo bảng lỗi B4.
export interface ErrorAdvice {
  readonly message: string;
  readonly action: "close" | "choose" | "retry" | "review";
  readonly label: string;
}

export interface AppCommands extends WritingCommands {
  // Hộp chọn thư mục của hệ điều hành; `null` là tác giả bấm Hủy.
  readonly pickFolder: () => Promise<string | null>;
  readonly backupError: (error: AppError) => ErrorAdvice;
  // Kho đang mở. Trạng thái sống lâu hơn một màn phải bỏ đi khi giá trị này đổi.
  readonly vaultFolder: () => string | null;
}

const APP_COMMANDS = Symbol("app-commands");

export const provideCommands = (commands: AppCommands) =>
  setContext(APP_COMMANDS, commands);

export function appCommands(): AppCommands {
  const commands = getContext<AppCommands | undefined>(APP_COMMANDS);
  if (commands === undefined)
    throw new Error("appCommands() needs provideCommands() in a parent.");
  return commands;
}
