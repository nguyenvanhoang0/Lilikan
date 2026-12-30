// Cổng lưu chung của cửa sổ (phiếu P-E60): mỗi màn còn việc ghi đăng ký một hàm chờ. Đổi màn, đổi kho và đóng cửa
// sổ hỏi mọi hàm đang đăng ký trước khi đi tiếp.
//   - `done`: không còn gì chưa lưu;
//   - `blocked`: còn phần chưa lưu, phải ở lại;
//   - `ask`: lần đóng trước đã phải ở lại mà vẫn chưa lưu được, hỏi tác giả có bỏ không. Chỉ trả khi `closing`.
export type SaveOutcome = "done" | "blocked" | "ask";
export type SaveDrain = (closing: boolean) => Promise<SaveOutcome>;

const drains = new Set<{ readonly drain: SaveDrain }>();

export function registerPendingSave(drain: SaveDrain): () => void {
  const entry = { drain };
  drains.add(entry);
  return () => {
    drains.delete(entry);
  };
}

// Trả ngay, để không màn nào đăng ký thì đổi màn trong cùng lượt.
export function hasPendingSaves(): boolean {
  return drains.size > 0;
}

// Gọi đủ mọi hàm, không dừng ở hàm lỗi đầu tiên. Một `blocked` thì ở lại; không thì một `ask` thì hỏi.
export async function sendPendingSaves(closing = false): Promise<SaveOutcome> {
  const outcomes = await Promise.all(
    Array.from(drains, async ({ drain }): Promise<SaveOutcome> => {
      try {
        return await drain(closing);
      } catch {
        // Không biết đã lưu chưa: khi đóng thì hỏi, để cửa sổ không bị giữ mãi.
        return closing ? "ask" : "blocked";
      }
    }),
  );
  if (outcomes.includes("blocked")) return "blocked";
  return outcomes.includes("ask") ? "ask" : "done";
}
