// Lệnh cho màn đăng ký ở `features/*/register.ts` (phiếu P-B97). `FeatureViewProps` không có lệnh, nên vỏ đặt một
// lần ở ngữ cảnh; màn không nhận lệnh qua `params` và không import cầu trực tiếp.
import { getContext, setContext } from "svelte";
import type { AppError } from "../types/gen/AppError";
import type { WritingCommands } from "./commands";
import type { ScopeFeatures } from "./scope-features";
import { watchStoryTerms, type StoryTerms } from "./story-terms";

// Câu và một bước tiếp cho một lỗi, theo bảng lỗi B4.
export interface ErrorAdvice {
  readonly message: string;
  readonly action: "close" | "choose" | "retry" | "review";
  readonly label: string;
}

export interface AppCommands extends WritingCommands {
  readonly navigate: (route: import("../../app/router").Route) => void;
  // Hộp chọn thư mục của hệ điều hành; `null` là tác giả bấm Hủy.
  readonly pickFolder: () => Promise<string | null>;
  readonly backupError: (error: AppError) => ErrorAdvice;
  // Kho đang mở. Trạng thái sống lâu hơn một màn phải bỏ đi khi giá trị này đổi.
  readonly vaultFolder: () => string | null;
  // Kho hiện tại mở ở chế độ chỉ đọc (`vault_status.read_only`).
  readonly readOnly: () => boolean;
  // Bộ đọc tính năng hiệu lực có nhớ theo phạm vi; bỏ khi đổi kho hoặc gặp `module.off`.
  readonly features: ScopeFeatures;
  // Bảng thuật ngữ của từng Truyện, có nhớ; bỏ sau mỗi lượt ghi làm bảng đổi (phiếu P-F76).
  readonly storyTerms: StoryTerms;
}

const APP_COMMANDS = Symbol("app-commands");

// Trả lại đúng bộ lệnh các màn sẽ nhận, để vỏ tìm được phiên xuất, nhập của chúng (phiếu P-F42).
export function provideCommands(
  commands: Omit<AppCommands, "storyTerms">,
): AppCommands {
  const { writes, storyTerms } = watchStoryTerms(
    commands,
    commands.vaultFolder,
  );
  return setContext<AppCommands>(APP_COMMANDS, {
    ...commands,
    ...writes,
    storyTerms,
  });
}

export function appCommands(): AppCommands {
  const commands = getContext<AppCommands | undefined>(APP_COMMANDS);
  if (commands === undefined)
    throw new Error("appCommands() needs provideCommands() in a parent.");
  return commands;
}
