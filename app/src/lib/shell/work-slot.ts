// Việc nền mà ô ở góc dưới đang nói tới (phiếu P-F42, Phần 2 hàng 2c): sao lưu, phục hồi, nối lại kho, xuất, nhập.
// Ở vỏ vì các tính năng không import nhau.
export interface SlotWork {
  // Câu trên ô, đã có tên việc.
  readonly label: string;
  // `pending`: xong mà còn phần cần tác giả xem, hoặc chưa đọc được tiến độ.
  readonly state: "pending" | "running" | "failed" | "up_to_date";
  // Thứ tự bắt đầu, từ `nextWorkOrder`.
  readonly order: number;
  // Chữ mời bấm; trống khi bấm ô chỉ mở lại thẻ tại chỗ.
  readonly action?: string;
  readonly open: () => void;
}

let order = 0;

// Số thứ tự cho một việc vừa bắt đầu. Không dùng giờ: hai việc có thể bắt đầu trong cùng một mili giây.
export function nextWorkOrder(): number {
  order += 1;
  return order;
}

// Việc ô phải nói: việc đang lỗi trước, rồi việc bắt đầu sau.
export function topWork(works: readonly (SlotWork | null)[]): SlotWork | null {
  return works.reduce((top, work) => {
    if (work === null || top === null) return work ?? top;
    const failed = Number(work.state === "failed");
    const topFailed = Number(top.state === "failed");
    return failed > topFailed ||
      (failed === topFailed && work.order > top.order)
      ? work
      : top;
  }, null);
}
