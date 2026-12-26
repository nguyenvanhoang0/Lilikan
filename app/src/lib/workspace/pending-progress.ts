// Một màn Tiến độ trên cửa sổ. Không đổi kho hay gỡ màn trước khi gửi xong.
type Drain = (closing: boolean) => Promise<boolean>;
let active: Drain | undefined;
export function registerPendingProgress(drain: Drain) {
  active = drain;
  return () => {
    if (active === drain) active = undefined;
  };
}
export function sendPendingProgress(closing = false) {
  return active?.(closing) ?? Promise.resolve(true);
}
