#!/usr/bin/env python3
# Kiểm và in "Mục lục đọc" của phiếu việc (docs/quy-trinh/phieu-viec.md, mục Mục lục đọc).
#
# Mỗi phiếu chưa `xong` có bảng "## Mục lục đọc": mỗi dòng chỉ đích danh một phần của một tệp.
# Cột Mục nhận các dạng:
#   toàn tệp
#   <tiêu đề>                         cả mục, tới tiêu đề kế cùng cấp hoặc cao hơn
#   <tiêu đề> › khối <chữ đậm đầu>     đoạn bắt đầu bằng **<chữ đậm đầu>** trong mục, tới đoạn đậm kế
#   <tiêu đề> › dòng <mã>              dòng bảng có ô <mã> trong mục
#   dòng <a>–<b>                       khoảng dòng cố định (chỉ dùng cho tệp mã, không có tiêu đề)
#
# Cách dùng:
#   python3 tools/check_phieu_doc.py               kiểm mọi phiếu chưa xong (CI chạy lệnh này); mục không
#                                                  tìm thấy là lỗi, cột Dòng, Chữ lệch chỉ cảnh báo
#   python3 tools/check_phieu_doc.py --fix         cập nhật cột Dòng, Chữ và dòng tổng theo tệp hiện tại
#   python3 tools/check_phieu_doc.py --print P-B18 in đúng các phần cần đọc của một phiếu
#   python3 tools/check_phieu_doc.py --print-step duyet-1
#                                                  in đúng các phần quy trình của một bước
#                                                  (docs/quy-trinh/muc-luc-doc-theo-buoc.md)
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PHIEU_DIR = ROOT / "docs" / "phieu"
SECTION = "## Mục lục đọc"
HEADING = re.compile(r"^(#{1,6})\s+(.*?)\s*$")
STATUS = re.compile(r"\*\*Trạng thái\*\*\s+([a-z_]+)")
SUMMARY = re.compile(r"^\*\*(\d+) mục · khoảng ([\d.]+) chữ\.\*\*")
SEP = " › "
STEPS = ROOT / "docs" / "quy-trinh" / "muc-luc-doc-theo-buoc.md"
STEP = re.compile(r"^## ([a-z0-9-]+) · ")


class RefError(Exception):
    pass


def heading_text(raw: str) -> str:
    # Bỏ neo HTML và dấu nhấn để so tiêu đề bằng chữ người đọc thấy.
    text = re.sub(r"<[^>]+>", "", raw)
    text = re.sub(r"\{#[^}]+\}", "", text)
    return text.replace("**", "").replace("`", "").strip()


def heading_lines(lines: list[str]) -> dict[int, re.Match]:
    # Tiêu đề Markdown ngoài khối mã ``` (khối mã có thể chứa mẫu có dòng bắt đầu bằng #).
    found = {}
    fenced = False
    for i, line in enumerate(lines):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        m = None if fenced else HEADING.match(line)
        if m:
            found[i] = m
    return found


def find_section(lines: list[str], title: str) -> tuple[int, int]:
    heads = heading_lines(lines)
    hits = []
    for i, m in heads.items():
        if heading_text(m.group(2)) == title:
            hits.append((i, len(m.group(1))))
    if not hits:
        raise RefError(f"heading not found: {title!r}")
    if len(hits) > 1:
        raise RefError(f"heading is not unique: {title!r}")
    start, level = hits[0]
    end = len(lines)
    for j in sorted(heads):
        if j > start and len(heads[j].group(1)) <= level:
            end = j
            break
    return start, end


def find_block(lines: list[str], start: int, end: int, prefix: str) -> tuple[int, int]:
    # Khối là đoạn mở đầu bằng chữ đậm, hoặc gạch đầu dòng mở đầu bằng chữ đậm (kèm các dòng con).
    markers = ("**" + prefix, "- **" + prefix)
    hits = [i for i in range(start, end) if lines[i].lstrip().startswith(markers)]
    if len(hits) != 1:
        raise RefError(f"block {prefix!r}: {len(hits)} matches")
    first = hits[0]
    heads = heading_lines(lines)
    indent = len(lines[first]) - len(lines[first].lstrip())
    bullet = lines[first].lstrip().startswith("- ")
    last = end
    for j in range(first + 1, end):
        line = lines[j]
        if j in heads:
            last = j
            break
        if bullet:
            if line.strip() and len(line) - len(line.lstrip()) <= indent:
                last = j
                break
        elif line.startswith("**") and lines[j - 1].strip() == "":
            last = j
            break
    while last > first + 1 and lines[last - 1].strip() == "":
        last -= 1
    return first, last


def find_row(lines: list[str], start: int, end: int, code: str) -> tuple[int, int]:
    cell = re.compile(r"\|\s*(\*\*)?`?" + re.escape(code) + r"`?(\*\*)?\s*\|")
    hits = [i for i in range(start, end) if lines[i].startswith("|") and cell.search(lines[i])]
    if len(hits) != 1:
        raise RefError(f"row {code!r}: {len(hits)} matches")
    return hits[0], hits[0] + 1


def resolve(path: str, target: str) -> tuple[int, int, list[str]]:
    file = ROOT / path
    if not file.is_file():
        raise RefError(f"file not found: {path}")
    lines = file.read_text(encoding="utf-8").splitlines()
    target = target.strip()
    if target == "toàn tệp":
        return 0, len(lines), lines
    fixed = re.fullmatch(r"dòng (\d+)[–-](\d+)", target)
    if fixed:
        a, b = int(fixed.group(1)), int(fixed.group(2))
        if not 1 <= a <= b <= len(lines):
            raise RefError(f"line range out of file: {target}")
        return a - 1, b, lines
    title, _, rest = target.partition(SEP)
    start, end = find_section(lines, title.strip())
    if not rest:
        return start, end, lines
    kind, _, value = rest.partition(" ")
    if kind == "khối":
        first, last = find_block(lines, start, end, value.strip())
    elif kind == "dòng":
        first, last = find_row(lines, start, end, value.strip())
    else:
        raise RefError(f"unknown part kind: {kind!r}")
    return first, last, lines


def word_count(lines: list[str]) -> int:
    return sum(len(line.split()) for line in lines)


def fmt(n: int) -> str:
    return f"{n:,}".replace(",", ".")


def parse_table(text: str, section: str = SECTION):
    # Trả (các dòng, chỉ số dòng tổng, danh sách (chỉ số dòng, tệp, mục)) của một bảng mục lục đọc.
    lines = text.splitlines()
    try:
        head = lines.index(section)
    except ValueError:
        return None
    summary = None
    rows = []
    for i in range(head + 1, len(lines)):
        line = lines[i]
        if HEADING.match(line):
            break
        if SUMMARY.match(line):
            summary = i
        if line.startswith("|") and not line.startswith("| #") and not line.startswith("|---"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if len(cells) != 5:
                raise RefError(f"line {i + 1}: table row needs 5 cells")
            rows.append((i, cells[1].strip("`"), cells[2]))
    return lines, summary, rows


def status_of(text: str) -> str:
    m = STATUS.search(text)
    return m.group(1) if m else ""


def refresh(text: str, section: str, label: str) -> tuple[str, list[str]]:
    # Tìm lại từng dòng của một bảng, trả văn bản đã điền cột Dòng, Chữ, dòng tổng và các lỗi.
    parsed = parse_table(text, section)
    if parsed is None:
        return text, [f"{label}: missing '{section}'"]
    lines, summary, rows = parsed
    errors = []
    total = 0
    for n, (i, path, target) in enumerate(rows, start=1):
        try:
            a, b, src = resolve(path, target)
        except RefError as error:
            errors.append(f"{label} row {n}: {error}")
            continue
        words = word_count(src[a:b])
        total += words
        lines[i] = f"| {n} | `{path}` | {target} | {a + 1}–{b} | {fmt(words)} |"
    if summary is None:
        errors.append(f"{label}: missing summary line '**N mục · khoảng X chữ.**'")
    else:
        m = SUMMARY.match(lines[summary])
        if m and int(m.group(1)) != len(rows):
            errors.append(f"{label}: summary says {m.group(1)} items, table has {len(rows)}")
        rounded = max(100, round(total, -2))
        rest = SUMMARY.sub("", lines[summary])
        lines[summary] = f"**{len(rows)} mục · khoảng {fmt(rounded)} chữ.**{rest}"
    return "\n".join(lines) + "\n", errors


def step_sections(text: str) -> list[str]:
    return [line for line in text.splitlines() if STEP.match(line)]


def process(file: Path, fix: bool) -> list[str]:
    text = file.read_text(encoding="utf-8")
    if file == STEPS:
        sections = step_sections(text)
        if not sections:
            return [f"{file.name}: no step sections"]
    elif status_of(text) == "xong":
        return []
    else:
        sections = [SECTION]
    errors = []
    new = text
    for section in sections:
        label = f"{file.name} {section.removeprefix('## ')}" if file == STEPS else file.name
        new, found = refresh(new, section, label)
        errors += found
    if fix and not errors:
        file.write_text(new, encoding="utf-8")
    elif not errors and new != text:
        # Cột Dòng, Chữ chỉ để tham khảo: `--print` luôn tìm lại theo tiêu đề, nên lệch chỉ cảnh báo.
        print(f"warning: {file.name}: line or word columns are stale, run with --fix")
    return errors


def print_rows(title: str, rows) -> None:
    print(f"# {title}: {len(rows)} mục\n")
    for n, (_, path, target) in enumerate(rows, start=1):
        a, b, src = resolve(path, target)
        print(f"===== [{n}/{len(rows)}] {path} · {target} · dòng {a + 1}–{b}")
        print("\n".join(src[a:b]))
        print()
    print(f"===== Hết {len(rows)} mục.")


def print_reading(code: str) -> int:
    files = sorted(PHIEU_DIR.glob(f"{code}-*.md"))
    if len(files) != 1:
        print(f"phiếu not found: {code}", file=sys.stderr)
        return 1
    parsed = parse_table(files[0].read_text(encoding="utf-8"))
    if parsed is None:
        print(f"{files[0].name}: missing '{SECTION}'", file=sys.stderr)
        return 1
    print_rows(f"{code} · Mục lục đọc", parsed[2])
    return 0


def print_step(step: str) -> int:
    text = STEPS.read_text(encoding="utf-8")
    match = [line for line in step_sections(text) if STEP.match(line).group(1) == step]
    if len(match) != 1:
        names = ", ".join(STEP.match(line).group(1) for line in step_sections(text))
        print(f"step not found: {step} (có: {names})", file=sys.stderr)
        return 1
    parsed = parse_table(text, match[0])
    if parsed is None:
        return 1
    print_rows(f"Bước {match[0].removeprefix('## ')} · Mục lục đọc", parsed[2])
    return 0


def main() -> int:
    # Bảng điều khiển Windows có thể không dùng UTF-8: in tiếng Việt không được lỗi.
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    args = sys.argv[1:]
    if args[:1] == ["--print"] and len(args) == 2:
        return print_reading(args[1])
    if args[:1] == ["--print-step"] and len(args) == 2:
        return print_step(args[1])
    fix = args == ["--fix"]
    errors = []
    passed = 0
    for file in [STEPS, *sorted(PHIEU_DIR.glob("P-*.md"))]:
        found = process(file, fix)
        errors += found
        passed += 0 if found else 1
    for error in errors:
        print(error)
    print(f"Đạt {passed} · Lỗi {len(errors)}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
