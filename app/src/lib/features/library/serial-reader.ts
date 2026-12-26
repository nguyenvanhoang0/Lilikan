// Đọc ảnh lần lượt cho một danh sách nhiều ảnh (phiếu P-B58): ảnh gốc tới 20 MiB nên mỗi lúc chỉ một lượt đọc.
export type ReadImage = (
  assetId: string,
  mime: string | undefined,
  // Đã hủy trước lượt của mình thì không gọi lệnh đọc.
  signal: AbortSignal,
) => Promise<Blob>;

export function serialReader(read: ReadImage): ReadImage {
  let last: Promise<unknown> = Promise.resolve();
  return (assetId, mime, signal) => {
    const turn = last.then(() => {
      signal.throwIfAborted();
      return read(assetId, mime, signal);
    });
    last = turn.catch(() => undefined);
    return turn;
  };
}
