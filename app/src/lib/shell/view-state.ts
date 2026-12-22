// Tình huống của một màn, chọn bằng `?state=` để xem và thử từng trạng thái (phiếu P-B62).
export const VIEW_STATES = [
  "normal",
  "first",
  "loading",
  "read_only",
  "busy",
  "locked",
  "off",
  "many",
  "no_match",
] as const;

export type ViewState = (typeof VIEW_STATES)[number];

export function viewState(params: URLSearchParams): ViewState {
  const value = params.get("state");
  return VIEW_STATES.find((state) => state === value) ?? "normal";
}

// Chép tham số với tình huống khác, giữ các tham số còn lại.
export function withViewState(
  params: URLSearchParams,
  state: string,
): URLSearchParams {
  const next = new URLSearchParams(params);
  if (state === "normal") next.delete("state");
  else next.set("state", state);
  return next;
}
