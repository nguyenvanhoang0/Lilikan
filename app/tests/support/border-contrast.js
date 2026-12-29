// Tương phản viền nút với nền liền kề (phiếu P-E55). Vẽ chồng nền, nền nút rồi viền lên canvas để phần trong suốt
// được trộn thật: đọc thẳng màu viền trong suốt 15–16 % thì ra khoảng 9:1 dù mắt chỉ thấy 1,3:1.

/**
 * @param {import("@playwright/test").Locator} button
 * @param {string[]} surfaces biểu thức màu CSS của các nền đục mà nút có thể đứng trên
 * @returns {Promise<Record<string, number>>} tỷ lệ thấp hơn trong hai phía ngoài và trong của viền
 */
export function borderContrast(button, surfaces) {
  return button.evaluate((element, expressions) => {
    const canvas = document.createElement("canvas");
    const pixels = canvas.getContext("2d", { willReadFrequently: true });
    const resolve = (expression) => {
      const probe = document.createElement("span");
      probe.style.color = expression;
      document.body.append(probe);
      const color = getComputedStyle(probe).color;
      probe.remove();
      return color;
    };
    const luminance = (layers) => {
      pixels.clearRect(0, 0, 1, 1);
      for (const color of layers) {
        pixels.fillStyle = color;
        pixels.fillRect(0, 0, 1, 1);
      }
      const [red, green, blue, alpha] = pixels.getImageData(0, 0, 1, 1).data;
      if (alpha !== 255) throw new Error("Surface must be opaque");
      const [r, g, b] = [red, green, blue].map((value) => {
        const channel = value / 255;
        return channel <= 0.04045
          ? channel / 12.92
          : ((channel + 0.055) / 1.055) ** 2.4;
      });
      return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    };
    const ratio = (a, b) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
    const { backgroundColor, borderTopColor } = getComputedStyle(element);
    return Object.fromEntries(
      expressions.map((expression) => {
        const surface = resolve(expression);
        const border = luminance([surface, backgroundColor, borderTopColor]);
        return [
          expression,
          Math.min(
            ratio(border, luminance([surface])),
            ratio(border, luminance([surface, backgroundColor])),
          ),
        ];
      }),
    );
  }, surfaces);
}

/** Ba nền của Nghiệm thu P-E55: trang, hộp, dải cảnh báo. */
export const SURFACES = [
  "var(--color-bg)",
  "var(--color-paper)",
  "var(--color-warning-bg)",
];

/** Sáu chủ đề; Theo hệ thống đo cả sáng lẫn tối. */
export const THEMES = [
  { theme: "sys", colorScheme: "light" },
  { theme: "sys", colorScheme: "dark" },
  { theme: "sang", colorScheme: "dark" },
  { theme: "giay_am", colorScheme: "light" },
  { theme: "nga", colorScheme: "light" },
  { theme: "dong_co", colorScheme: "light" },
  { theme: "dark", colorScheme: "light" },
];
