// Lối vào thẳng hộp «Mục tiêu viết…» từ ⋯ của Chương và Bảng lệnh (HD-418): nơi gọi mở tab Hành trình viết của Truyện
// đang viết rồi đặt yêu cầu mang phạm vi; chỉ `DailyGoal` của đúng phạm vi nhận, khi đã đọc xong mục tiêu (P-U13).
// Cũng giữ mục «Mục tiêu hôm nay» của thanh trạng thái do vỏ cấp (P-F51, ca 6).
import type { StoryId } from "../../types/gen/StoryId";

// Như `JourGoalScope`, bớt Quyển: hộp chưa đặt mục tiêu cho Quyển.
export type GoalRequestScope = "all" | { readonly story: StoryId };

let asked = $state.raw<GoalRequestScope | null>(null);

const same = (a: GoalRequestScope, b: GoalRequestScope): boolean =>
  a === "all" || b === "all" ? a === b : a.story === b.story;

export const askForGoal = (scope: GoalRequestScope): void => {
  asked = scope;
};
export const goalAsked = (scope: GoalRequestScope): boolean =>
  asked !== null && same(asked, scope);
// Hết hiệu lực khi hộp đã mở, đọc lỗi hoặc tab đóng. Yêu cầu của phạm vi khác thì giữ nguyên.
export const goalAnswered = (scope: GoalRequestScope): void => {
  if (goalAsked(scope)) asked = null;
};

export interface GoalOnStatusBar {
  shown(): boolean;
  show(): void;
}

let statusBar: GoalOnStatusBar | undefined;

export const provideGoalOnStatusBar = (source: GoalOnStatusBar): void => {
  statusBar = source;
};
export const goalOnStatusBar = (): GoalOnStatusBar | undefined => statusBar;
