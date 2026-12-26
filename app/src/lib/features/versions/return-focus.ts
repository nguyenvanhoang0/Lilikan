// Hàng đã mở trang so sánh (phiếu P-B82; A24 mục 9 «Đóng về hàng»). Vỏ dựng lại màn khi quay về, nên phải nhớ ở mức
// mô-đun.
export interface OpenedRow {
  readonly versionId: string;
  readonly command: "open" | "compare";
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
