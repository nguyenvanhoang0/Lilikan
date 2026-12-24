// Nhớ và trả lại vùng chọn của trang giấy, giữ cả chiều bôi: bôi ngược thì Shift+mũi tên vẫn kéo đúng đầu cũ.

export interface SavedSelection {
  // `Range` tự dời theo khi chữ trong trang đổi, nên lưu nó thay vì lưu thẳng nút và vị trí.
  range: Range;
  backward: boolean;
}

export function saveSelection(
  selection: Selection | null | undefined,
): SavedSelection | undefined {
  if (!selection?.rangeCount) return undefined;
  const range = selection.getRangeAt(0).cloneRange();
  const backward =
    selection.anchorNode !== range.startContainer ||
    selection.anchorOffset !== range.startOffset;
  return { range, backward };
}

export function restoreSelection(
  selection: Selection | null | undefined,
  { range, backward }: SavedSelection,
): void {
  const { startContainer, startOffset, endContainer, endOffset } = range;
  if (backward)
    selection?.setBaseAndExtent(
      endContainer,
      endOffset,
      startContainer,
      startOffset,
    );
  else
    selection?.setBaseAndExtent(
      startContainer,
      startOffset,
      endContainer,
      endOffset,
    );
}
