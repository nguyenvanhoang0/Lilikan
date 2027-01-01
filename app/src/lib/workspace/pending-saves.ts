// Cổng lưu chung của cửa sổ (phiếu P-E60, P-F25): mỗi màn còn việc ghi đăng ký một hàm chờ. Đổi màn, đổi kho và
// đóng cửa sổ hỏi mọi hàm đang đăng ký trước khi đi tiếp.
//   - `done`: không còn gì chưa lưu;
//   - `blocked`: còn phần chưa lưu, phải ở lại;
//   - `ask`: không tự lưu được, hỏi tác giả có bỏ không. Màn tự lưu chỉ trả khi `closing` mà lần trước đã phải ở lại;
//     hộp nhập không tự lưu trả ngay lần đầu.
export type SaveOutcome = "done" | "blocked" | "ask";
// Việc đang làm. Đổi kho đi cùng đường lưu với đóng cửa sổ nên cũng là `closing`.
export type LeaveReason = "screen" | "vault" | "window";
export type SaveDrain = (
  closing: boolean,
  reason: LeaveReason,
) => Promise<SaveOutcome>;

interface PendingSave {
  readonly drain: SaveDrain;
  // Tác giả chọn bỏ mà app còn chạy: đóng hộp, quên chữ đang nhớ.
  readonly discard?: () => void;
}

const pending = new Set<PendingSave>();
// Các nơi trả `ask` ở lượt hỏi gần nhất.
let asked: readonly PendingSave[] = [];

export function registerPendingSave(
  drain: SaveDrain,
  { discard }: { readonly discard?: () => void } = {},
): () => void {
  const entry = { drain, discard };
  pending.add(entry);
  return () => {
    pending.delete(entry);
  };
}

// Trả ngay, để không màn nào đăng ký thì đổi màn trong cùng lượt.
export function hasPendingSaves(): boolean {
  return pending.size > 0;
}

// Gọi đủ mọi hàm, không dừng ở hàm lỗi đầu tiên. Một `blocked` thì ở lại; không thì một `ask` thì hỏi.
export async function sendPendingSaves(
  closing = false,
  reason: LeaveReason = closing ? "window" : "screen",
): Promise<SaveOutcome> {
  const entries = Array.from(pending);
  const outcomes = await Promise.all(
    entries.map(async ({ drain }): Promise<SaveOutcome> => {
      try {
        return await drain(closing, reason);
      } catch {
        // Không biết đã lưu chưa: khi đóng thì hỏi, để cửa sổ không bị giữ mãi.
        return closing ? "ask" : "blocked";
      }
    }),
  );
  asked = entries.filter((_, at) => outcomes[at] === "ask");
  if (outcomes.includes("blocked")) return "blocked";
  return asked.length > 0 ? "ask" : "done";
}

// Chụp phần bỏ của các nơi vừa trả `ask`. Nơi gọi chỉ chạy khi chắc chắn đi tiếp: phải ở lại thì chữ còn nguyên.
export function askedDiscards(): () => void {
  const entries = asked;
  return () => {
    for (const { discard } of entries) discard?.();
  };
}
