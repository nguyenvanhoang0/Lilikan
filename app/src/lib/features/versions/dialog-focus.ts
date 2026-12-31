// Hộp mở với focus ở nút đã chọn thay vì nút × (phiếu P-F69). `Dialog` đặt focus lúc mở, nên chờ một khung hình rồi mới
// dời. Trả hàm hủy cho `$effect`.
export function focusOnOpen(holder: () => HTMLElement | undefined): () => void {
  const frame = globalThis.requestAnimationFrame(() =>
    holder()?.querySelector("button")?.focus(),
  );
  return () => globalThis.cancelAnimationFrame(frame);
}
