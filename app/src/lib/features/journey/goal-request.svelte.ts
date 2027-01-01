// Lối vào thẳng hộp «Mục tiêu viết…» từ ⋯ của Chương và Bảng lệnh (HD-418): nơi gọi mở tab Hành trình viết rồi đặt yêu
// cầu, `DailyGoal` nhận khi đã đọc xong mục tiêu. Cũng giữ mục «Mục tiêu hôm nay» của thanh trạng thái do vỏ cấp (P-F51, ca 6).
let asked = $state(false);

export const askForGoal = (): void => {
  asked = true;
};
export const goalAsked = (): boolean => asked;
export const goalAnswered = (): void => {
  asked = false;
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
