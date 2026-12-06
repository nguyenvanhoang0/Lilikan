// Lớp đặt vị trí nổi dùng chung của dropdown và menu (phiếu P-B07).
// Hàm thuần: nhận khung neo, cỡ lớp nổi và cỡ cửa sổ, trả tọa độ `position: fixed`
// sao cho lớp nổi nằm trọn trong cửa sổ, kể cả cửa sổ hẹp 760 px.

export interface Box {
  readonly top: number;
  readonly left: number;
  readonly width: number;
  readonly height: number;
}

export interface Size {
  readonly width: number;
  readonly height: number;
}

export type Side = "below" | "above";

export interface Placement {
  readonly top: number;
  readonly left: number;
  readonly side: Side;
  // Lớp nổi cao hơn chỗ trống thì cuộn trong khung này thay vì tràn.
  readonly maxHeight: number;
  readonly maxWidth: number;
}

export interface PlacementOptions {
  // Khe giữa neo và lớp nổi.
  readonly gap: number;
  // Lề tối thiểu giữa lớp nổi và mép cửa sổ.
  readonly margin: number;
}

// Neo dưới nút, canh mép trái (A11 §1: menu đổ xuống "Neo dưới nút").
// Dưới không đủ chỗ mà trên rộng hơn thì lật lên trên; sát mép phải thì canh theo mép phải của neo,
// vẫn tràn thì kẹp vào lề cửa sổ.
export function placeFloating(
  anchor: Box,
  floating: Size,
  viewport: Size,
  { gap, margin }: PlacementOptions,
): Placement {
  const anchorBottom = anchor.top + anchor.height;
  const spaceBelow = Math.max(0, viewport.height - anchorBottom - gap - margin);
  const spaceAbove = Math.max(0, anchor.top - gap - margin);
  const side: Side =
    floating.height <= spaceBelow || spaceBelow >= spaceAbove
      ? "below"
      : "above";
  const maxHeight = side === "below" ? spaceBelow : spaceAbove;
  const height = Math.min(floating.height, maxHeight);
  const top = side === "below" ? anchorBottom + gap : anchor.top - gap - height;

  const maxWidth = Math.max(0, viewport.width - 2 * margin);
  const width = Math.min(floating.width, maxWidth);
  const rightLimit = viewport.width - margin;
  let left = anchor.left;
  if (left + width > rightLimit) left = anchor.left + anchor.width - width;
  left = Math.min(Math.max(left, margin), rightLimit - width);

  return { top, left, side, maxHeight, maxWidth };
}

// Khung neo của một điểm (menu ngữ cảnh mở tại con trỏ).
export function pointBox(x: number, y: number): Box {
  return { top: y, left: x, width: 0, height: 0 };
}
