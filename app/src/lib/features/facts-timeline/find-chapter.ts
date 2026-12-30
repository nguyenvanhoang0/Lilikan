// Tìm Chương từ chữ gõ ở ô «Tới Chương» (phiếu P-F68): số Chương, hoặc tên vì Chương ngoài Quyển có thể không có số.
import { foldVi } from "../../text/fold-vi";
import type { FactBoard } from "./facts";
import { chapterName } from "./labels";

// Trùng nhiều Chương thì ưu tiên Chương đang hiện trong `shown`, rồi theo thứ tự kể.
export function findChapter(
  board: FactBoard,
  query: string,
  shown: readonly number[],
): number | null {
  const wanted = foldVi(query.trim());
  if (!wanted) return null;
  const typedNo = /^(?:chuong\s+)?(\d+)$/.exec(wanted)?.[1];
  const names = board.chapters.map((chapter) => ({
    no: chapter.chapter_no,
    title: foldVi(chapter.title),
    full: foldVi(chapterName(chapter)),
  }));
  type Name = (typeof names)[number];
  const tests: ((name: Name) => boolean)[] = [
    ({ no }) => typedNo !== undefined && no === Number(typedNo),
    ({ title, full }) => title === wanted || full === wanted,
  ];
  // Gõ số mà không có Chương số đó thì báo không thấy, không nhảy tới một tên tình cờ chứa các chữ số ấy.
  if (typedNo === undefined)
    tests.push(
      ({ title }) => title.startsWith(wanted),
      ({ full }) => full.includes(wanted),
    );
  for (const matches of tests) {
    const found = names.flatMap((name, index) => (matches(name) ? index : []));
    const first = found.find((index) => shown.includes(index)) ?? found[0];
    if (first !== undefined) return first;
  }
  return null;
}
