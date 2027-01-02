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
  // Mép trên lớp nổi không được vượt, khi khác `margin`: dải khung của cửa sổ nằm ở đó (HD-464).
  readonly topEdge?: number;
  // Khung ngang phải nằm trong, khi hẹp hơn cửa sổ: hộp đang chứa neo (phiếu P-F42, hàng 6c).
  readonly within?: { readonly left: number; readonly right: number };
  // Có thì đặt phía trên neo trước, miễn không vượt lên khỏi mép này (px trong cửa sổ).
  readonly aboveFrom?: number;
}

// Neo dưới nút, canh mép trái (A11 §1: menu đổ xuống "Neo dưới nút").
// Dưới không đủ chỗ mà trên rộng hơn thì lật lên trên; sát mép phải thì canh theo mép phải của neo,
// vẫn tràn thì kẹp vào lề cửa sổ. Bất biến: khung trả về luôn nằm trong lề cửa sổ.
export function placeFloating(
  anchor: Box,
  floating: Size,
  viewport: Size,
  { gap, margin, topEdge = margin, within, aboveFrom }: PlacementOptions,
): Placement {
  const anchorBottom = anchor.top + anchor.height;
  const spaceBelow = Math.max(0, viewport.height - anchorBottom - gap - margin);
  const spaceAbove = Math.max(0, anchor.top - gap - topEdge);
  const fitsAbove =
    aboveFrom !== undefined &&
    anchor.top - gap - floating.height >= Math.max(aboveFrom, topEdge);
  const side: Side =
    !fitsAbove && (floating.height <= spaceBelow || spaceBelow >= spaceAbove)
      ? "below"
      : "above";
  // Neo có thể đã ra ngoài cửa sổ (cuộn khi lớp nổi đang mở): chỗ trống tính từ neo khi đó vượt
  // cửa sổ, nên giới hạn chiều cao và kẹp `top` để lớp nổi luôn nằm trong lề (hồi quy B07-3).
  const innerHeight = Math.max(0, viewport.height - topEdge - margin);
  const maxHeight = Math.min(
    side === "below" ? spaceBelow : spaceAbove,
    innerHeight,
  );
  const height = Math.min(floating.height, maxHeight);
  const preferredTop =
    side === "below" ? anchorBottom + gap : anchor.top - gap - height;
  const top = Math.min(
    Math.max(preferredTop, topEdge),
    viewport.height - margin - height,
  );

  const leftLimit = Math.max(margin, within?.left ?? margin);
  const rightLimit = Math.min(
    viewport.width - margin,
    within?.right ?? Infinity,
  );
  const maxWidth = Math.max(0, rightLimit - leftLimit);
  const width = Math.min(floating.width, maxWidth);
  let left = anchor.left;
  if (left + width > rightLimit) left = anchor.left + anchor.width - width;
  left = Math.min(Math.max(left, leftLimit), rightLimit - width);

  return { top, left, side, maxHeight, maxWidth };
}

// Khung neo của một điểm (menu ngữ cảnh mở tại con trỏ).
export function pointBox(x: number, y: number): Box {
  return { top: y, left: x, width: 0, height: 0 };
}
