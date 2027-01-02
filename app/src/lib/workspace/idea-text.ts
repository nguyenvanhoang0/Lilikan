// Chữ sẽ lưu của một ô ghi ý; ô chỉ có khoảng trắng thì không có gì để lưu.
export function ideaText(value: string): string | undefined {
  return value.trim() || undefined;
}

// Tên hiện và phần chữ còn lại của một ý: chưa đặt tên thì lấy dòng đầu có chữ làm tên.
export function ideaLines({ title, body }: { title: string; body: string }): {
  title: string;
  rest: string;
} {
  if (title) return { title, rest: body.trim() };
  const { first, rest } = firstAndRest(body);
  return { title: first, rest };
}

// Dòng đầu có chữ, và các dòng sau nó.
export function firstAndRest(text: string): { first: string; rest: string } {
  const [first = "", ...rest] = text.trimStart().split("\n");
  return { first: first.trimEnd(), rest: rest.join("\n").trim() };
}
