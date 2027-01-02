// Chỗ tác giả đang xem trong danh sách kết quả (phiếu P-F39, ca 14). Trang Tìm kiếm bị gỡ mỗi khi mở một kết quả, nên
// nhớ ở mô-đun; chỉ trong lần mở app, và kho khác thì coi như chưa nhớ gì.
export interface SeenPlace {
  readonly vault: string | null;
  // Câu tìm, phạm vi, cách khớp, cấp và thứ tự của danh sách.
  readonly list: string;
  // Khóa các dòng theo thứ tự lúc rời, để khi dòng đang chọn không còn thì tới dòng gần nhất.
  readonly keys: readonly string[];
  readonly selected: string;
  readonly segment: number;
}

let seen: SeenPlace | null = null;

export function keepPlace(place: SeenPlace | null): void {
  seen = place;
}

export function keptPlace(vault: string | null, list: string) {
  return seen?.vault === vault && seen.list === list ? seen : null;
}

// Dòng đang chọn, không còn thì dòng gần nhất còn lại; cách đều thì dòng đứng sau, vì nó vừa lên thế chỗ.
export function nearestKey(
  { keys, selected }: Pick<SeenPlace, "keys" | "selected">,
  now: readonly string[],
): string | null {
  if (now.includes(selected)) return selected;
  const at = keys.indexOf(selected);
  if (at < 0) return null;
  for (let step = 1; step < keys.length; step += 1)
    for (const key of [keys[at + step], keys[at - step]])
      if (key !== undefined && now.includes(key)) return key;
  return null;
}
