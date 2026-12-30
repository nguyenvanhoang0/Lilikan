// Chữ sẽ lưu của một ô ghi ý; ô chỉ có khoảng trắng thì không có gì để lưu.
export function ideaText(value: string): string | undefined {
  return value.trim() || undefined;
}
