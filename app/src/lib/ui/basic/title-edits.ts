// Các ô sửa tên đang mở, cho nơi sắp rời trang mà ô chưa mất focus (Ctrl+N, phiếu P-B59).
type Finish = () => Promise<boolean>;

const openEdits = new Set<Finish>();
let watcher: ((open: boolean) => void) | null = null;

// Báo khi ô đầu tiên mở và khi ô cuối cùng đóng, để vỏ app chỉ chờ lúc có ô đang mở (phiếu P-F25).
export function watchTitleEdits(watch: (open: boolean) => void): () => void {
  watcher = watch;
  return () => {
    if (watcher === watch) watcher = null;
  };
}

// Ghi một ô vừa mở; trả hàm gỡ khi ô đóng.
export function trackTitleEdit(finish: Finish): () => void {
  openEdits.add(finish);
  if (openEdits.size === 1) watcher?.(true);
  return () => {
    if (openEdits.delete(finish) && openEdits.size === 0) watcher?.(false);
  };
}

// Lưu xong mọi tên đang sửa. `false` là có tên chưa lưu được: ô còn mở, giữ chữ và hiện lỗi.
export async function finishTitleEdits(): Promise<boolean> {
  for (const finish of [...openEdits]) {
    if (!(await finish())) return false;
  }
  return true;
}
