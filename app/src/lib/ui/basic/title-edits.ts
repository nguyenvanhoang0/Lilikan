// Các ô sửa tên đang mở, cho nơi sắp rời trang mà ô chưa mất focus (Ctrl+N, phiếu P-B59; đổi màn, đóng cửa sổ, P-F25).
type Finish = () => Promise<boolean>;

const openEdits = new Set<Finish>();
// Vỏ app nghe lúc ô đầu mở và ô cuối đóng.
let opened: (() => () => void) | null = null;
let closed: (() => void) | null = null;

function report(): void {
  if (openEdits.size > 0) closed ??= opened?.() ?? null;
  else {
    closed?.();
    closed = null;
  }
}

// Ghi một ô vừa mở; trả hàm gỡ khi ô đóng.
export function trackTitleEdit(finish: Finish): () => void {
  openEdits.add(finish);
  report();
  return () => {
    openEdits.delete(finish);
    report();
  };
}

// `onopen` chạy khi có ô đầu tiên mở, hàm nó trả chạy khi ô cuối cùng đóng. Mỗi cửa sổ một nơi nghe.
export function watchTitleEdits(onopen: () => () => void): () => void {
  opened = onopen;
  report();
  return () => {
    if (opened !== onopen) return;
    opened = null;
    closed?.();
    closed = null;
  };
}

// Lưu xong mọi tên đang sửa. `false` là có tên chưa lưu được: ô còn mở, giữ chữ và hiện lỗi.
export async function finishTitleEdits(): Promise<boolean> {
  for (const finish of [...openEdits]) {
    if (!(await finish())) return false;
  }
  return true;
}
