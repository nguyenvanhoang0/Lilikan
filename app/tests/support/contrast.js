// Tương phản WCAG giữa hai màu `rgb()`/`rgba()` mà trình duyệt đã tính.

// Màu có thể trong suốt, đặt lên nền đặc `[r, g, b]`.
export function composite(color, background) {
  const [r, g, b, alpha = 1] = color.match(/[\d.]+/g).map(Number);
  return [r, g, b].map(
    (channel, index) => channel * alpha + background[index] * (1 - alpha),
  );
}

// `background` là nền đặc `[r, g, b]`.
export function contrast(color, background) {
  const luminance = (rgb) =>
    rgb
      .map((channel) => {
        const value = channel / 255;
        return value <= 0.04045
          ? value / 12.92
          : ((value + 0.055) / 1.055) ** 2.4;
      })
      .reduce(
        (sum, value, index) => sum + value * [0.2126, 0.7152, 0.0722][index],
        0,
      );
  const foreground = luminance(composite(color, background));
  const base = luminance(background);
  return (
    (Math.max(foreground, base) + 0.05) / (Math.min(foreground, base) + 0.05)
  );
}
