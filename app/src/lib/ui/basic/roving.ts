// Dời vị trí theo phím trong một dãy mục có focus lần lượt (danh sách có chọn, tab; phiếu P-B06).
// Trả chỉ số mới, hoặc null khi phím không thuộc cách di chuyển của dãy.

export type Orientation = "horizontal" | "vertical";

export function nextIndex(
  key: string,
  current: number,
  count: number,
  orientation: Orientation,
): number | null {
  if (count === 0) return null;
  const back = orientation === "vertical" ? "ArrowUp" : "ArrowLeft";
  const forward = orientation === "vertical" ? "ArrowDown" : "ArrowRight";
  // Mũi tên đi vòng ở hai đầu, như tab và danh sách của Windows.
  if (key === back) return (current - 1 + count) % count;
  if (key === forward) return (current + 1) % count;
  if (key === "Home") return 0;
  if (key === "End") return count - 1;
  return null;
}
