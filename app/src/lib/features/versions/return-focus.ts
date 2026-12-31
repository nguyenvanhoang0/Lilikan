// Hàng đã mở trang so sánh hay khung mốc (phiếu P-B82; A24 mục 9 «Đóng về hàng»). Vỏ dựng lại màn khi quay về, nên phải nhớ ở mức
// mô-đun.
export interface OpenedRow {
  readonly versionId: string;
  // Nút «Mở ở khung Phụ», «So sánh», hoặc mã của mốc trong «Các mốc».
  readonly command: string;
}

// Nút đã mở, ở cột đang thấy; `undefined` khi cột đã đóng hoặc nút không còn bấm được.
export function openerButton(
  page: Document,
  { versionId, command }: OpenedRow,
): HTMLElement | undefined {
  return Array.from(
    page.querySelectorAll<HTMLButtonElement>(
      `[data-version="${versionId}"] [data-command="${command}"] button`,
    ),
  ).find((button) => !button.disabled && button.checkVisibility());
}

let opened: OpenedRow | undefined;
let comparing = false;

export function rememberRow(row: OpenedRow): void {
  opened = row;
}

// Trang so sánh báo lúc dựng và lúc gỡ. Vỏ dựng màn mới trước khi gỡ màn cũ, nên cột đọc được hàng đúng khi vừa
// từ trang so sánh về; đi nơi khác rồi mới mở lại cột thì không giành focus.
export function setComparing(value: boolean): void {
  comparing = value;
}

export function takeReturnRow(): OpenedRow | undefined {
  return comparing ? opened : undefined;
}
