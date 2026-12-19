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
#   python3 tools/check_phieu_doc.py --fix         cập nhật cột Dòng, Chữ, dòng tổng và bảng phiếu trong README
#   python3 tools/check_phieu_doc.py --print P-B18 in đúng các phần cần đọc của một phiếu
#   python3 tools/check_phieu_doc.py --print-step duyet-1
#                                                  in đúng các phần quy trình của một bước
#                                                  (docs/quy-trinh/muc-luc-doc-theo-buoc.md)
#   python3 tools/check_phieu_doc.py --status      trạng thái các phiếu chưa xong và phiếu nhận được ngay
#   python3 tools/check_phieu_doc.py --gate bat-dau P-B18 [số PR]
#                                                  kiểm điều kiện vào bước trước khi đọc gì khác;
#                                                  mã thoát 2 là DỪNG
import re
import subprocess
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
        return open_acceptance(file.name, text)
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


def open_acceptance(name: str, text: str) -> list[str]:
    # Phiếu `xong`: ô Nghiệm thu chưa tick phải có lý do ngay dưới ô (dòng thụt đầu), phieu-viec.md
    # Trạng thái. Ô Người kiểm của chủ dự án được miễn (AI không tick, phien-code.md §1). Rà 16/12.
    body = section_text(text, "## Nghiệm thu")
    lines = body.splitlines()
    errors = []
    for i, line in enumerate(lines):
        if not line.startswith("- [ ]") or "Người kiểm" in line:
            continue
        below = lines[i + 1] if i + 1 < len(lines) else ""
        if not below.startswith("  "):
            errors.append(f"{name}: phiếu `xong` còn ô Nghiệm thu chưa tick và không có lý do ngay dưới: {line[:70]}")
    return errors


# Điều kiện vào từng bước: kiểm trước khi đọc tài liệu (quyết định 08/12). Phần kiểm được trong repo do
# công cụ làm; phần cần GitHub (PR nháp, review mới, đã gộp) in thành lệnh để người làm chạy.
GATE_STATUS = {
    "bat-dau": ["san_sang"],
    # Mô phỏng (mo-phong-phieu.md): điều kiện duy nhất là chưa ai làm, phiếu chờ phụ thuộc vẫn mô phỏng được.
    "mo-phong": ["san_sang", "cho"],
    "tiep-tuc": ["dang_lam", "cho_duyet"],
    "duyet-ke-hoach": ["dang_lam"],
    "duyet-1": ["cho_duyet"],
    "duyet-2": ["cho_duyet"],
    "sua-gop-y": ["cho_duyet"],
    "sua-loi": ["xong"],
    "dong-phieu": ["cho_duyet"],
}
# Các bước của PR: trạng thái của phiếu nằm ở nhánh PR, nên cổng phải chạy trên nhánh đó.
PR_BRANCH_STEPS = {"tiep-tuc", "duyet-ke-hoach", "duyet-1", "duyet-2", "sua-gop-y"}
# Bản sửa sau khi gộp (phien-code.md §7, quyết định 15/12): phiếu gốc giữ `xong` nên PR sửa không có trạng thái
# `cho_duyet`. Cổng duyệt nhận `xong` khi nhánh đang checkout là lam/<mã>-sua-….
FIX_AFTER_MERGE_STEPS = {"duyet-1", "duyet-2", "sua-gop-y"}


def current_branch() -> str:
    try:
        out = subprocess.run(["git", "rev-parse", "--abbrev-ref", "HEAD"], capture_output=True, text=True, check=False)
    except OSError:
        return ""
    return out.stdout.strip() if out.returncode == 0 else ""
# Số PR đến từ prompt hay lời giao, có thể sai (11/12: prompt P-A21 ghi #148, PR TL đã tạo phiếu, thay vì #155).
# Mọi bước PR kiểm danh tính PR trước khi đọc gì khác.
PR_IDENTITY_CHECK = (
    "Đúng PR của phiếu {id}: gh pr view {pr} --json number,title,headRefName,state,author "
    "(nhánh phải là lam/{id}-… hoặc nhánh tài khoản làm {id}, tiêu đề có mã {id}, state OPEN; "
    "lệch thì DỪNG, báo chủ dự án số PR đúng, không duyệt PR khác)"
)
# Khai báo trước khi làm (quyết định 19/12 của chủ dự án, phien-code.md §1, duyet-pr.md §1): mọi bước mở hoặc
# cập nhật PR ngay sau cổng, để TL không sửa phiếu đang có người làm.
GATE_REMOTE = {
    "bat-dau": [
        "Chưa ai nhận {id}: gh pr list --state open --search \"{id} in:title\" --json number,title,author,headRefName (có PR của tài khoản khác thì DỪNG, báo chủ dự án; PR của bạn thì dùng bước tiep-tuc; PR tiêu đề bắt đầu \"[Mô phỏng]\" không tính là nhận, mo-phong-phieu.md §1)",
        "Đạt hết thì KHAI BÁO NHẬN NGAY, trước khi đọc tài liệu hay viết mã: nhánh lam/{id}-…, commit đầu đổi phiếu sang dang_lam và ghi tài khoản ở Nhận, đẩy nhánh, mở PR nháp tiêu đề \"{id} · …\" (phien-code.md §1)",
    ],
    "mo-phong": [
        "Điều kiện duy nhất là chưa ai làm {id}: gh pr list --state open --search \"{id} in:title\" (có PR nào, kể cả mô phỏng, thì DỪNG). Không cần dựng môi trường; chạy bộ thử là tùy chọn",
        "Đây không phải nhận phiếu: không đổi tệp phiếu, không sửa mã; PR nháp \"[Mô phỏng] {id} · …\" trên nhánh mo-phong/{id}, chỉ commit docs/mo-phong/{id}.md (mo-phong-phieu.md)",
    ],
    "tiep-tuc": [
        "Có PR nháp hoặc nhánh lam/{id}-… của phiên trước: gh pr list --head lam/{id} --state open --json number,isDraft",
        "Khai báo trước khi sửa: bình luận \"Tiếp tục phiên · <tài khoản>\" lên PR (phien-code.md §1)",
    ],
    "duyet-ke-hoach": [
        "Khai báo trước khi đọc: bình luận \"Đang duyệt kế hoạch · <tài khoản>\" lên PR {pr} (đã có dòng khai báo của tài khoản khác cho cùng vòng mà chưa có báo cáo thì DỪNG) (duyet-pr.md §1)",
        "PR nháp có bình luận kế hoạch, chưa có lượt duyệt kế hoạch nào: gh pr view {pr} --comments (đã có \"Xác nhận kế hoạch\" hoặc một lượt duyệt kế hoạch thì DỪNG: kế hoạch chỉ duyệt một lượt, phien-code.md §2)",
        "PR chưa có mã ngoài tệp phiếu: gh pr diff {pr} --name-only (có mã thì vẫn duyệt kế hoạch, ghi lại)",
    ],
    "duyet-1": [
        "Khai báo trước khi đọc: bình luận \"Đang duyệt vòng 1 · <tài khoản>\" lên PR {pr} (đã có dòng khai báo của tài khoản khác cho cùng vòng mà chưa có báo cáo thì DỪNG) (duyet-pr.md §1)",
        "PR không còn nháp: gh pr view {pr} --json isDraft (nháp thì DỪNG, duyet-pr.md §7; phiếu đã cho_duyet mà PR còn nháp thì báo chủ dự án hoặc TL số PR để chuyển sang sẵn sàng, không tự chuyển)",
        "CI đã chạy xong: gh pr checks {pr} (đang chạy thì chờ; đỏ vẫn duyệt, ghi Chặn)",
        "Chưa có báo cáo duyệt vòng 1 của bạn: gh pr view {pr} --comments (đã có thì dùng bước duyet-2)",
    ],
    "duyet-2": [
        "Khai báo trước khi đọc: bình luận \"Đang duyệt vòng N · <tài khoản>\" lên PR {pr} (đã có dòng khai báo của tài khoản khác cho cùng vòng mà chưa có báo cáo thì DỪNG) (duyet-pr.md §1)",
        "Có bản sửa mới sau commit đã duyệt: git diff --stat <commit đã duyệt>..origin/<nhánh PR> (rỗng thì DỪNG, không tính vòng)",
        "Vòng trước không ghi Dừng vá đang chờ chủ dự án chọn hướng (có thì DỪNG)",
    ],
    "sua-gop-y": [
        "Khai báo trước khi đọc: bình luận \"Đang sửa theo góp ý vòng N · <tài khoản>\" lên PR {pr} (phien-code.md §1)",
        "Có báo cáo duyệt kết luận Cần sửa, mới hơn commit sửa cuối của bạn: gh pr view {pr} --comments (không có thì DỪNG)",
        "Báo cáo không ghi Dừng vá, hoặc chủ dự án đã chọn hướng (chưa chọn thì DỪNG)",
    ],
    "sua-loi": ["Lỗi tái hiện được bằng các bước đã mô tả (không tái hiện được thì DỪNG, ghi lại đã thử gì)"],
    "dong-phieu": ["PR đã gộp: gh pr view {pr} --json state (khác MERGED thì DỪNG)"],
}
# Chế độ khung tạm (phien-code.md §1, quyết định 11/12, mở rộng cho mọi phiếu UI/UX ngày 13/12).
# Đặt False khi chủ dự án báo hết hiệu lực: khi đó phiếu UI/UX chỉ tài khoản Claude mở được canvas nhận.
KHUNG_TAM = True
UI_PATHS = ("app/src/app/", "app/src/lib/ui/", "app/src/lib/features/", "app/src/lib/editor/")


MARKS = re.compile(r"\*\*Dấu\*\*\s+([^·\n]+)")
PLACEHOLDER = "(TL điền"
TIER = re.compile(r"\*\*Hạng\*\*\s+([^·\n]+)")
# Hạng → (tự kiểm tới, vòng 1 duyệt ở, vòng dự kiến, giới hạn). Nguồn: duyet-pr.md §7, Hạng phiếu.
TIERS = {
    "TL": ("L1", "L2", 1, 2),
    "Thẳng": ("L2", "L3", 1, 2),
    "Thường": ("L2", "L3", 2, 3),
    "Cơ chế": ("L3", "L4", 2, 3),
    "Đầu nhóm": ("L3", "L4", 3, 4),
}


def tier_of(text: str) -> str:
    m = TIER.search(text)
    return m.group(1).strip() if m else ""


def marks_of(text: str) -> list[str]:
    # "Cơ chế (N1, N4), UI/UX" → ["Cơ chế", "UI/UX"]; mã nhóm trong ngoặc đọc bằng groups_of.
    m = MARKS.search(text)
    if not m:
        return []
    plain = re.sub(r"\([^)]*\)", "", m.group(1))
    return [x.strip() for x in plain.split(",") if x.strip()]


def groups_of(text: str) -> list[str]:
    m = MARKS.search(text)
    return re.findall(r"N\d+", m.group(1)) if m else []


def section_text(text: str, heading: str) -> str:
    if heading not in text:
        return ""
    return text.split(heading, 1)[1].split("\n## ", 1)[0]


def mechanism_gaps(text: str) -> list[str]:
    # Phiếu Cơ chế (thời gian, thứ tự, ngắt, gửi lại, IPC) phải đủ ba mục trước khi giao.
    gaps = []
    for heading in ("## Bất biến", "## Bảng ca"):
        body = section_text(text, heading)
        if not body.strip():
            gaps.append(f"thiếu mục `{heading.removeprefix('## ')}`")
        elif PLACEHOLDER in body:
            gaps.append(f"mục `{heading.removeprefix('## ')}` còn chỗ TL chưa điền")
    if "Ngoài miền" not in section_text(text, "## Miền hỗ trợ"):
        gaps.append("thiếu dòng Ngoài miền trong `Miền hỗ trợ`")
    return gaps


def phieu_file(code: str) -> Path | None:
    files = sorted(PHIEU_DIR.glob(f"{code}-*.md"))
    return files[0] if len(files) == 1 else None


def prerequisites(text: str) -> list[str]:
    for line in text.splitlines():
        if "**Cần có trước**" in line:
            head = line.split("**Mở khóa**")[0]
            return list(dict.fromkeys(re.findall(r"P-[A-Z]\d{2}", head)))
    return []


STATUSES = {"cho", "san_sang", "dang_lam", "cho_duyet", "xong", "bi_chan"}


def gate_table_errors() -> list[str]:
    # Bảng điều kiện phải khớp bảng bước ở muc-luc-doc-theo-buoc.md: mỗi bước một danh sách trạng thái hợp lệ.
    # Chặn lỗi 09/12: khóa `duyet-ke-hoach` bị lặp làm trạng thái bị đè bằng câu lệnh gh, bước luôn DỪNG.
    errors = []
    for step, allowed in GATE_STATUS.items():
        bad = [value for value in allowed if value not in STATUSES]
        if bad:
            errors.append(f"GATE_STATUS[{step}]: not a ticket status: {bad[0][:60]}")
    table = STEPS.read_text(encoding="utf-8")
    for step, status in re.findall(r"^\| `([a-z-]+)` \| Phiếu `([a-z_]+)`", table, re.MULTILINE):
        if step in GATE_STATUS and status not in GATE_STATUS[step]:
            errors.append(f"GATE_STATUS[{step}] lacks `{status}` from {STEPS.name}")
    return errors


def gate(step: str, code: str, pr: str) -> int:
    if step not in GATE_STATUS and step not in ("ghi-tra-loi", "viet-phieu"):
        print(f"step has no gate: {step} (có: {', '.join(GATE_STATUS)})", file=sys.stderr)
        return 1
    file = phieu_file(code)
    stops = []
    passed = []
    notes = []
    if file is None:
        print(f"DỪNG · không có tệp phiếu {code}")
        return 2
    text = file.read_text(encoding="utf-8")
    status = status_of(text)
    allowed = GATE_STATUS.get(step)
    fix_branch = bool(
        step in FIX_AFTER_MERGE_STEPS
        and status == "xong"
        and re.match(rf"^lam/{re.escape(code)}-sua-", current_branch())
    )
    if fix_branch:
        passed.append(f"trạng thái `xong` và nhánh `{current_branch()}`: PR sửa sau khi gộp (phien-code.md §7)")
    elif allowed and status not in allowed:
        message = f"trạng thái {code} là `{status}`, bước {step} cần `{' hoặc '.join(allowed)}`"
        if step in PR_BRANCH_STEPS:
            # Trạng thái dang_lam, cho_duyet được đổi trong PR; trên main phiếu vẫn là san_sang.
            message += f" (bước này chạy trên nhánh của PR, không phải main: gh pr checkout <số PR>, rồi chạy lại)"
            if step in FIX_AFTER_MERGE_STEPS:
                message += "; PR sửa sau khi gộp có nhánh lam/<mã>-sua-… và phiếu gốc còn `xong`"
        stops.append(message)
    elif allowed:
        passed.append(f"trạng thái `{status}`")
    if step == "bat-dau":
        for dep in prerequisites(text):
            dep_file = phieu_file(dep)
            dep_status = status_of(dep_file.read_text(encoding="utf-8")) if dep_file else "không có tệp"
            if dep_status != "xong":
                stops.append(f"phiếu cần có trước {dep} đang `{dep_status}`")
            else:
                passed.append(f"phiếu cần có trước {dep} đã `xong`")
        if "Cần chốt trước `san_sang`" in text:
            stops.append("phiếu còn dòng **Cần chốt trước `san_sang`** (chủ dự án chưa chốt)")
        else:
            passed.append("không còn dòng Cần chốt")
        if parse_table(text) is None:
            stops.append("phiếu chưa có mục Mục lục đọc (báo người viết phiếu)")
        else:
            passed.append("có Mục lục đọc")
        marks = marks_of(text)
        tier = tier_of(text)
        if tier not in TIERS:
            stops.append(f"phiếu thiếu Hạng hợp lệ ({', '.join(TIERS)}), phieu-viec.md Hạng phiếu")
        elif "Cơ chế" in marks and tier not in ("Cơ chế", "Đầu nhóm"):
            stops.append(f"phiếu có dấu Cơ chế nhưng Hạng là `{tier}` (cần Cơ chế hoặc Đầu nhóm)")
        else:
            passed.append(f"Hạng `{tier}`")
        scope = section_text(text, "## Phạm vi sửa")
        # Phiếu chạm đường dẫn giao diện nhưng TL ghi "Không phải phiếu UI/UX" (chỉ đọc khóa chữ có sẵn,
        # chỉ nối hành vi) thì tài khoản nào cũng nhận (phien-code.md §1, quyết định 09/12).
        not_ui = "**Không phải phiếu UI/UX**" in text and "UI/UX" not in marks
        design = "**Dấu** UI/UX (thiết kế trên canvas)" in text
        if design:
            # Phiếu thiết kế trên canvas (thiet-ke-man.md, quyết định 16/12): mọi tài khoản vẽ mẫu, Claude 1 tổng hợp.
            notes.append("phiếu thiết kế trên canvas (docs/quy-trinh/thiet-ke-man.md): tài khoản nào cũng nhận và vẽ mẫu (bảng riêng, HTML tĩnh, đặc tả + lát cắt); Claude 1 tổng hợp và chốt ở P-T21. Đọc mục lục bước `thiet-ke` (--print-step thiet-ke), KHÔNG đọc bước bat-dau. Không mở cả bảng canvas lớn, không sửa A0 (thiet-ke-man.md §8.3)")
        elif not not_ui and ("UI/UX" in marks or any(path in scope for path in UI_PATHS)):
            if "**Khung tạm.**" in text:
                # Chế độ khung tạm (phien-code.md §1, quyết định 11/12): tài khoản nào cũng nhận.
                notes.append("phiếu UI/UX có dòng Khung tạm (phien-code.md §1): tài khoản nào cũng nhận; dựng từ bản sao docs/thiet-ke, nghiệm thu bằng ca đo hình học, ghi phần hình vào nợ hình; dựng cấu trúc giống bản sao thiết kế nhất có thể, ghi chỗ lệch vào Bàn giao")
            elif KHUNG_TAM:
                # Không dòng Khung tạm vẫn nhận được khi chế độ khung tạm đang hiệu lực (sửa 13/12).
                notes.append("phiếu UI/UX, chế độ khung tạm đang hiệu lực (phien-code.md §1): tài khoản nào cũng nhận, KHÔNG dừng vì không mở được canvas; dựng từ bản sao docs/thiet-ke/bang/*.dc.html theo các bảng phiếu nêu, ghi phần hình vào nợ hình, ghi chỗ lệch vào Bàn giao; không xác định được bảng nào thì dừng phần hình và hỏi TL")
            else:
                notes.append("phiếu UI/UX: chỉ nhận nếu bạn là tài khoản Claude mở được canvas gốc (phien-code.md §1); không mở được thì DỪNG")
        if "Cơ chế" in marks:
            missing = mechanism_gaps(text)
            for gap in missing:
                stops.append(f"phiếu Cơ chế {gap} (phieu-viec.md, Phiếu Cơ chế)")
            if not groups_of(text):
                stops.append("phiếu Cơ chế chưa ghi mã nhóm ca biên, ví dụ `Cơ chế (N0, N3)` (docs/phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md)")
            if not missing:
                passed.append("phiếu Cơ chế có Bất biến, Bảng ca, Miền hỗ trợ ghi cả ngoài miền")
                notes.append("phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch (bất biến → ca đỏ) theo phien-code.md §2, chờ xác nhận rồi mới viết mã")
    tier = tier_of(text)
    if step in ("duyet-1", "duyet-2", "sua-gop-y") and tier in TIERS:
        own, review, expected, limit = TIERS[tier]
        notes.append(
            f"Hạng `{tier}`: người làm tự kiểm tới {own}; vòng 1 duyệt ở {review}, từ vòng 2 giữ độ sâu đó; "
            f"dự kiến {expected} vòng, giới hạn {limit} (duyet-pr.md §7). Vòng hiện tại vượt giới hạn mà còn Chặn: DỪNG, dừng vá"
        )
    elif step in ("duyet-1", "duyet-2", "sua-gop-y"):
        notes.append("phiếu chưa có Hạng: dùng hạng Thường (vòng 1 ở L3, giới hạn 3) và ghi \"Hạng nên là …\" trong báo cáo")
    print(f"# Điều kiện bước {step} · {code}\n")
    for item in passed:
        print(f"ĐẠT · {item}")
    for stop in stops:
        print(f"DỪNG · {stop}")
    for note in notes:
        print(f"TỰ XÁC NHẬN · {note}")
    if step in PR_BRANCH_STEPS:
        print(f"KIỂM TRÊN GITHUB · {PR_IDENTITY_CHECK.format(id=code, pr=pr or '<số PR>')}")
    for check in GATE_REMOTE.get(step, []):
        print(f"KIỂM TRÊN GITHUB · {check.format(id=code, pr=pr or '<số PR>')}")
    if stops:
        print("\nKết luận: DỪNG. Không đọc tài liệu, không dựng môi trường; báo lý do cho chủ dự án.")
        return 2
    if GATE_REMOTE.get(step) or notes:
        print("\nKết luận: trong repo đạt. Kiểm nốt các dòng KIỂM TRÊN GITHUB, TỰ XÁC NHẬN; đạt hết mới đọc mục lục.")
    else:
        print("\nKết luận: ĐI TIẾP. Đọc mục lục của bước và của phiếu.")
    return 0


# Bảng phiếu trong docs/phieu/README.md sinh từ dòng đầu các tệp phiếu (quyết định 08/12): PR của phiếu
# chỉ đổi trạng thái trong tệp phiếu, không sửa README, nên các PR song song không xung đột ở đây.
README = PHIEU_DIR / "README.md"
TABLE_START = "<!-- bang-phieu: sinh bằng `python3 tools/check_phieu_doc.py --fix`, không sửa tay -->"
TABLE_END = "<!-- het-bang-phieu -->"
TITLE = re.compile(r"^# (P-[A-Z]\d{2}) · (.+?)\s*$")
FIELD = r"\*\*{}\*\*\s+([^·\n]+)"
HANDOFF_LIMIT = 400


def header(file: Path) -> dict:
    text = file.read_text(encoding="utf-8")
    first = text.splitlines()[0] if text else ""
    m = TITLE.match(first)

    def field(name: str) -> str:
        found = re.search(FIELD.format(name), text)
        return found.group(1).strip() if found else ""

    return {
        "code": m.group(1) if m else file.stem[:5],
        "title": m.group(2) if m else "",
        "file": file.name,
        "lane": field("Làn"),
        "step": field("Bước"),
        "size": field("Cỡ"),
        "marks": marks_of(text),
        "status": status_of(text),
        "taker": field("Nhận"),
        "deps": prerequisites(text),
        "open_decision": "Cần chốt trước `san_sang`" in text,
        "text": text,
    }


def all_headers() -> list[dict]:
    heads = [header(f) for f in PHIEU_DIR.glob("P-*.md")]
    return sorted(heads, key=lambda h: (h["code"][2], int(h["code"][3:])))


def readme_table(heads: list[dict]) -> str:
    rows = ["| Phiếu | Kết quả | Làn | Bước | Cỡ | Hạng | Dấu | Cần có trước |", "|---|---|---|---|---|---|---|---|"]
    for h in heads:
        deps = ", ".join(h["deps"]) or "—"
        found = MARKS.search(h["text"])
        marks = found.group(1).strip() if found else "—"
        rows.append(f"| [{h['code']}]({h['file']}) | {h['title']} | {h['lane']} | {h['step']} | {h['size']} | {tier_of(h['text']) or '—'} | {marks} | {deps} |")
    return "\n".join(rows)


def process_readme(fix: bool) -> list[str]:
    text = README.read_text(encoding="utf-8")
    if TABLE_START not in text or TABLE_END not in text:
        return ["README.md: missing generated table markers"]
    before, rest = text.split(TABLE_START, 1)
    _, after = rest.split(TABLE_END, 1)
    new = f"{before}{TABLE_START}\n\n{readme_table(all_headers())}\n\n{TABLE_END}{after}"
    if new == text:
        return []
    if fix:
        README.write_text(new, encoding="utf-8")
        return []
    return ["README.md: phiếu table is stale, run with --fix"]


def handoff_warnings() -> None:
    for h in all_headers():
        if h["status"] == "xong":
            continue
        words = len(section_text(h["text"], "## Bàn giao").split())
        if words > HANDOFF_LIMIT:
            print(f"warning: {h['file']}: Bàn giao {words} chữ, quá {HANDOFF_LIMIT} (phieu-viec.md, Bàn giao gọn)")


def print_status() -> int:
    heads = all_headers()
    by_code = {h["code"]: h for h in heads}
    done = sum(1 for h in heads if h["status"] == "xong")
    print(f"# Trạng thái phiếu: {done}/{len(heads)} xong\n")
    print("| Phiếu | Trạng thái | Nhận | Còn chờ |")
    print("|---|---|---|---|")
    ready = []
    for h in heads:
        if h["status"] == "xong":
            continue
        waiting = [d for d in h["deps"] if by_code.get(d, {}).get("status") != "xong"]
        if h["open_decision"]:
            waiting.append("Cần chốt")
        if h["status"] == "san_sang" and not waiting:
            ready.append(h["code"])
        print(f"| {h['code']} · {h['title']} | {h['status']} | {h['taker'] or '—'} | {', '.join(waiting) or '—'} |")
    print(f"\nNhận được ngay: {', '.join(ready) or 'không có'}")
    return 0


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


# Mô phỏng tự động (mo-phong-phieu.md §5, chủ dự án 19/12 14:46): mỗi giờ một lượt, thay phiên nhóm làn
# A-B (giờ chẵn, UTC+07:00) và C-D (giờ lẻ); trong nhóm lấy theo số phiếu tăng dần. Phiếu đã có dòng
# "Đã mô phỏng: #" do TL ghi khi xử lý báo cáo thì bỏ qua; TL xóa dòng đó khi muốn mô phỏng lại.
SIM_MARK = "Đã mô phỏng: #"
SIM_GROUPS = {"AB": ("A", "B"), "CD": ("C", "D")}


def sim_candidates(group: str) -> list[dict]:
    lanes = SIM_GROUPS[group]
    picked = []
    for h in all_headers():
        lane = h["lane"].split()[0] if h["lane"] else ""
        if lane not in lanes or h["status"] not in ("san_sang", "cho"):
            continue
        if tier_of(h["text"]) == "TL" or SIM_MARK in h["text"]:
            continue
        picked.append(h)
    return sorted(picked, key=lambda h: (int(h["code"][3:]), h["code"][2]))


def print_sim_pick(args: list[str]) -> int:
    import datetime

    hour = (datetime.datetime.now(datetime.timezone.utc) + datetime.timedelta(hours=7)).hour
    group = args[0].upper() if args else ("AB" if hour % 2 == 0 else "CD")
    if group not in SIM_GROUPS:
        print(f"unknown group: {group[:10]} (AB or CD)")
        return 2
    found = sim_candidates(group)
    print(f"Nhóm {group} · {len(found)} phiếu chưa mô phỏng, theo số tăng dần (lấy 2–3 phiếu đầu chưa có PR mở):")
    for h in found[:8]:
        print(f"{h['code']} · {h['status']} · Làn {h['lane']} · {h['title']}")
    if not found:
        print("Không còn phiếu nào trong nhóm này: kết thúc lượt, không mở PR.")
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
    if args[:1] == ["--mo-phong-chon"] and len(args) <= 2:
        return print_sim_pick(args[1:])
    if args == ["--status"]:
        return print_status()
    if args[:1] == ["--gate"] and len(args) in (3, 4):
        return gate(args[1], args[2], args[3] if len(args) == 4 else "")
    fix = args == ["--fix"]
    errors = gate_table_errors()
    passed = 0
    for file in [STEPS, *sorted(PHIEU_DIR.glob("P-*.md"))]:
        found = process(file, fix)
        errors += found
        passed += 0 if found else 1
    errors += process_readme(fix)
    handoff_warnings()
    for error in errors:
        print(error)
    print(f"Đạt {passed} · Lỗi {len(errors)}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
