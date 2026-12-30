// Vùng ngoài các khung mà F6 của Soạn thảo đi qua (phiếu P-F03; T2, L3 §10).
export interface FocusRegion {
  // `null` khi vùng không có trên màn.
  readonly root: () => HTMLElement | null | undefined;
  // Chỗ nhận focus; không có thì F6 bỏ qua vùng.
  readonly stop: (root: HTMLElement) => HTMLElement | null | undefined;
}
