// Các ô sửa tên đang mở, cho nơi sắp rời trang mà ô chưa mất focus (Ctrl+N, phiếu P-B59).
type Finish = () => Promise<boolean>;

const openEdits = new Set<Finish>();

// Ghi một ô vừa mở; trả hàm gỡ khi ô đóng.
export function trackTitleEdit(finish: Finish): () => void {
  openEdits.add(finish);
  return () => {
    openEdits.delete(finish);
  };
}

// Lưu xong mọi tên đang sửa. `false` là có tên chưa lưu được: ô còn mở, giữ chữ và hiện lỗi.
export async function finishTitleEdits(): Promise<boolean> {
  for (const finish of [...openEdits]) {
    if (!(await finish())) return false;
  }
  return true;
}
