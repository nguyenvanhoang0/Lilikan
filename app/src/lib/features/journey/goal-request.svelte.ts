// Lối vào thẳng hộp «Mục tiêu viết…» từ ⋯ của Chương và Bảng lệnh (HD-418): nơi gọi mở tab Hành trình viết của Truyện
// đang viết rồi đặt yêu cầu mang mã Truyện đó; chỉ `DailyGoal` của đúng Truyện nhận, khi đã đọc xong mục tiêu (P-U13).
// Cũng giữ mục «Mục tiêu hôm nay» của thanh trạng thái do vỏ cấp (P-F51, ca 6).
import type { StoryId } from "../../types/gen/StoryId";

let asked = $state<StoryId | null>(null);

export const askForGoal = (story: StoryId): void => {
  asked = story;
};
export const goalAsked = (story: StoryId): boolean => asked === story;
// Hết hiệu lực khi hộp đã mở, đọc lỗi hoặc tab đóng. Yêu cầu của Truyện khác thì giữ nguyên.
export const goalAnswered = (story: StoryId): void => {
  if (asked === story) asked = null;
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
