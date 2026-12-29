"""Dựng lại mau-sac.css, phong.css, phong-nhung.css và bảng tương phản. Chạy từ gốc kho: python3 docs/web/tai-nguyen/dung.py"""
import base64
import re
from pathlib import Path

HERE = Path(__file__).parent
TOKENS = Path("app/src/lib/ui/token/tokens.css")
NAMES = ["bg", "paper", "text", "text-muted", "line", "accent", "on-accent", "warm", "selected", "error", "error-bg"]
CONTROL = {"sang": "#77857d", "giay_am": "#7a8274", "nga": "#7a887d", "dong_co": "#76857b", "dark": "#8c9c92"}
LABEL = {"sang": "Sáng", "giay_am": "Giấy ấm", "nga": "Ngà", "dong_co": "Đồng cỏ", "dark": "Tối"}


def themes():
    css = re.sub(r"/\*.*?\*/", "", TOKENS.read_text(encoding="utf-8"), flags=re.S)
    css = css.split("@media (prefers-color-scheme: dark)")[0]
    out = {name: {} for name in CONTROL}
    for selector, body in re.findall(r"([^{}]+)\{([^{}]*)\}", css):
        if "[data-kieu]" not in selector:
            continue
        for theme in out:
            if f'data-chu-de="{theme}"' in selector:
                out[theme].update(re.findall(r"--color-([\w-]+):\s*([^;]+);", body))
    for theme, values in out.items():
        missing = [n for n in NAMES if n not in values]
        assert not missing, (theme, missing)
        values["control-line"] = CONTROL[theme]
    return out


def block(values, dark, pad="  "):
    lines = [f"{pad}color-scheme: {'dark' if dark else 'light'};"]
    lines += [f"{pad}--color-{n}: {values[n]};" for n in [*NAMES, "control-line"]]
    return "\n".join(lines)


def luminance(hex_color):
    c = [int(hex_color[i : i + 2], 16) / 255 for i in (1, 3, 5)]
    c = [v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4 for v in c]
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]


def ratio(a, b):
    x, y = sorted((luminance(a), luminance(b)), reverse=True)
    return (x + 0.05) / (y + 0.05)


FACES = [
    ("Source Serif 4", "200 900", "normal", "source-serif-4-{}-wght-normal.woff2", True),
    ("Source Serif 4", "200 900", "italic", "source-serif-4-{}-wght-italic.woff2", False),
    ("Be Vietnam Pro", "400", "normal", "be-vietnam-pro-{}-400-normal.woff2", True),
    ("Be Vietnam Pro", "600", "normal", "be-vietnam-pro-{}-600-normal.woff2", True),
]
# Dấu tổ hợp nằm ở bộ vietnamese để chữ dạng NFD cũng dùng đúng phông (như app/src/lib/ui/token/fonts.css).
RANGE = {
    "vietnamese": "U+0102-0103, U+0110-0111, U+0128-0129, U+0168-0169, U+01A0-01A1, U+01AF-01B0, U+0300-0301, "
    "U+0303-0304, U+0306, U+0308-0309, U+031B, U+0323, U+1EA0-1EF9, U+20AB",
    "latin": "U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+2000-206F, U+20AC, U+2122, "
    "U+2191, U+2193, U+2212, U+2215, U+FEFF, U+FFFD",
}


def fonts(embed):
    out = []
    for family, weight, style, pattern, keep in FACES:
        if embed and not keep:
            continue
        for subset, span in RANGE.items():
            name = pattern.format(subset)
            if embed:
                data = base64.b64encode((HERE / "phong" / name).read_bytes()).decode()
                url = f"data:font/woff2;base64,{data}"
            else:
                url = f"./phong/{name}"
            out.append(
                f'@font-face {{\n  font-family: "{family}";\n  font-style: {style};\n  font-weight: {weight};\n'
                f'  font-display: swap;\n  src: url("{url}") format("woff2");\n  unicode-range: {span};\n}}\n'
            )
    return "\n".join(out)


def main():
    all_themes = themes()
    parts = ["/* Sinh bằng dung.py từ app/src/lib/ui/token/tokens.css. Không sửa tay. */"]
    parts.append(":root {\n" + block(all_themes["sang"], False) + "\n}")
    parts.append("@media (prefers-color-scheme: dark) {\n  :root {\n" + block(all_themes["dark"], True, "    ") + "\n  }\n}")
    for theme, values in all_themes.items():
        parts.append(f':root[data-chu-de="{theme}"] {{\n' + block(values, theme == "dark") + "\n}")
    (HERE / "mau-sac.css").write_text("\n\n".join(parts) + "\n", encoding="utf-8")
    (HERE / "phong.css").write_text(fonts(False), encoding="utf-8")
    (HERE / "phong-nhung.css").write_text(fonts(True), encoding="utf-8")
    print("| Chủ đề | " + " | ".join(["Chữ / nền", "Chữ phụ / nền", "Chữ phụ / đang chọn", "Nhấn / nền", "Chữ trên nút nhấn", "Màu ấm / nền", "Màu ấm / đang chọn"]) + " |")
    print("|---" * 8 + "|")
    for theme, v in all_themes.items():
        pairs = [("text", "bg"), ("text-muted", "bg"), ("text-muted", "selected"), ("accent", "bg"), ("on-accent", "accent"), ("warm", "bg"), ("warm", "selected")]
        print(f"| {LABEL[theme]} | " + " | ".join(f"{ratio(v[a], v[b]):.1f}".replace(".", ",") for a, b in pairs) + " |")


main()
