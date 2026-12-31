// Cổng lưu chung của cửa sổ (phiếu P-E60): mỗi màn còn việc ghi đăng ký một hàm chờ. Đổi màn, đổi kho và đóng cửa
// sổ hỏi mọi hàm đang đăng ký trước khi đi tiếp.
//   - `done`: không còn gì chưa lưu;
//   - `blocked`: còn phần chưa lưu, phải ở lại;
//   - `ask`: hỏi tác giả có bỏ không. Màn tự lưu chỉ trả khi đóng mà lần trước đã phải ở lại; hộp nhập không tự lưu
//     trả ngay lần đầu, ở mọi lượt rời (P-F25).
export type SaveOutcome = "done" | "blocked" | "ask";
// `switching`: sắp mở kho khác, `closing` lúc đó là `false`. Chỉ nơi nhớ chữ theo kho cần phân biệt với đổi màn.
export type SaveDrain = (
  closing: boolean,
  switching: boolean,
) => Promise<SaveOutcome>;

interface Entry {
  readonly drain: SaveDrain;
  readonly discard: (() => void) | undefined;
  asked: boolean;
}

const drains = new Set<Entry>();

// `discard`: tác giả chọn bỏ mà app còn chạy (đổi màn, đổi kho).
export function registerPendingSave(
  drain: SaveDrain,
  { discard }: { discard?: () => void } = {},
): () => void {
  const entry: Entry = { drain, discard, asked: false };
  drains.add(entry);
  return () => {
    drains.delete(entry);
  };
}

// Trả ngay, để không màn nào đăng ký thì đổi màn trong cùng lượt.
export function hasPendingSaves(): boolean {
  return drains.size > 0;
}

export function sendPendingSaves(closing = false): Promise<SaveOutcome> {
  return askDrains(closing, false);
}

// Trước khi mở kho khác.
export function sendSavesBeforeSwitch(): Promise<SaveOutcome> {
  return askDrains(false, true);
}

// Bỏ đúng những phần vừa phải hỏi; phần đã lưu xong hay còn nhớ trong phiên thì giữ.
export function discardAskedSaves(): void {
  for (const entry of [...drains]) {
    if (!entry.asked) continue;
    entry.asked = false;
    entry.discard?.();
  }
}

// Gọi đủ mọi hàm, không dừng ở hàm lỗi đầu tiên. Một `blocked` thì ở lại; không thì một `ask` thì hỏi.
async function askDrains(
  closing: boolean,
  switching: boolean,
): Promise<SaveOutcome> {
  const outcomes = await Promise.all(
    Array.from(drains, async (entry): Promise<SaveOutcome> => {
      let outcome: SaveOutcome;
      try {
        outcome = await entry.drain(closing, switching);
      } catch {
        // Không biết đã lưu chưa: khi đóng thì hỏi, để cửa sổ không bị giữ mãi.
        outcome = closing ? "ask" : "blocked";
      }
      entry.asked = outcome === "ask";
      return outcome;
    }),
  );
  if (outcomes.includes("blocked")) return "blocked";
  return outcomes.includes("ask") ? "ask" : "done";
}
