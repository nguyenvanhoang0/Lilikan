import messages from "../lib/i18n/vi.json";

// Tra chữ cho màn hình thử trước khi P-B02 cung cấp hạ tầng i18n.
export function t(key: keyof typeof messages): string {
  return messages[key];
}
