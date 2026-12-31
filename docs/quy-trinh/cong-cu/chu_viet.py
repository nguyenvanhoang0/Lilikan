#!/usr/bin/env python3
"""Rà chữ tiếng Việt của app trước khi dịch (docs/quy-trinh/ra-soat-chu-viet.md). Không sửa mã hay vi.json.

    chu_viet.py danh-sach        # các mục, số câu; báo tệp chữ chưa thuộc mục nào
    chu_viet.py                  # chọn mục kế tiếp, in các câu cần xem
    chu_viet.py kiem <báo cáo>   # đủ câu, chép đúng câu, giữ đủ {tham số} chưa
    chu_viet.py tong-hop         # đứng ở nhánh báo cáo: đọc ô Chốt vào so.md, dựng bản tổng hợp hôm nay

Chữ luôn đọc từ `origin/main` hoặc commit ghi trong báo cáo, không đọc tệp của nhánh đang đứng.
"""
import hashlib
import io
import json
import re
import subprocess
import sys
import tarfile
import tomllib
from datetime import datetime, timedelta, timezone
from pathlib import Path

BRANCH = "bao-cao-chu-viet"
PER_DAY = 4  # số mục mỗi ngày, tính từ bản tổng hợp 6:00; nhiều hơn thì chủ dự án duyệt không kịp
VN = timezone(timedelta(hours=7))
COMMON = "app/src/lib/i18n/vi.json"
CATALOG = "docs/phat-trien/sqlite/danh_muc_ma.toml"
CALENDARS = "crates/lilikan-core/src/modules/m05_cal/templates.json"
CODE_ROOTS = ("app/src", "app/index.html", "crates", "src-tauri")

# mã | tên | nguồn. Thứ tự là thứ tự rà: phần có trong bản beta trước.
# Nguồn: `#nhóm` trong vi.json chung, tên thư mục trong features/, hoặc một nguồn riêng ở `sentences`.
SECTIONS = [tuple(part.strip() for part in line.split("|")) for line in """
khung | Khung app, mở kho, thanh công cụ | #shell #module #workspace tool-rail
thu-vien | Thư viện | #library
viet-tiep | Viết tiếp | resume
soan-thao | Soạn thảo và tab | #studio studio-tabs
cau-truc | Truyện, Quyển, Chương | structure
tim-kiem | Tìm kiếm | #search
bang-lenh | Bảng lệnh | command-palette
nhap-xuat | Nhập, xuất | transfer
sao-luu | Sao lưu, kho, phục hồi | #backup #settings
cai-dat-chung | Cài đặt chung | settings-general
cai-dat-viet | Cài đặt soạn thảo | settings-writing
loi-su-co | Báo lỗi và sự cố | #loi #incident
dung-chung | Nút, hộp, thành phần dùng chung | #ui
wiki-xem | Wiki: danh sách, trang hồ sơ | wiki-browse
wiki-soan | Wiki: soạn hồ sơ | wiki-edit
wiki-dung | Wiki: nơi được dùng | wiki-usage
bo-cong-cu | Bộ công cụ | toolset
phien-ban | Phiên bản | versions
danh-muc | Tên công cụ, gói thể loại, mục và trường của Wiki | @danh-muc
bo-cai | Bộ cài Windows, chữ còn nằm trong mã | @bo-cai @ma
y-tuong | Ý tưởng | ideas idea-capture
luu-tru | Lưu trữ | archive
kiem-tra | Kiểm tra khi viết, Cần xử lý | writing-checks review-queue
timeline | Timeline và cảnh | timeline scene-forms
tien-do | Tiến độ | progress
hanh-trinh | Hành trình viết | journey
lich | Lịch, thời gian thế giới | calendar world-time @lich-mau
quan-he | Quan hệ | relations
du-kien | Dữ kiện theo mốc | facts-timeline
menh-de | Mệnh đề | propositions
ban-dich | Bản dịch, thuật ngữ | translation translation-terms
""".strip().splitlines()]
# Bảng của danh mục có tên hiện ra app; các bảng khác chỉ là mô tả cho người viết mã.
SHOWN_TABLES = ("feature", "kit_base", "kit_pack_group", "kit_pack", "wiki_type", "wiki_section", "wiki_field_suggestion",
                "tl_scene_type")

VIETNAMESE = re.compile("[ăâđêôơưàảãáạằẳẵắặầẩẫấậèẻẽéẹềểễếệìỉĩíịòỏõóọồổỗốộờởỡớợùủũúụừửữứựỳỷỹýỵ]", re.I)
# Bộ thử, dữ liệu mẫu, tệp sinh ra, bảng chữ để đọc bản thảo và tìm kiếm: không phải chữ hiện cho tác giả.
NOT_SHOWN = re.compile(
    r"(^|/)(\w*tests?|samples?|demo|gen|benches|manuscript)/|sample|catalog|\.test\.|tests?\.rs$|/build\.rs$"
    r"|n5_search/|fold-vi|calendar/templates", re.I)
DEV_TEXT = re.compile(r"^(SELECT|INSERT|UPDATE|DELETE) |P-[A-Z]\d")  # câu SQL, lời giải thích có mã phiếu
REPORT = re.compile(r"(\d{4}-\d\d-\d\d)/(\d{4})-(.+)\.md$")
BLOCK = re.compile(
    r"^### `(?P<key>.+?)`\n- Nay: «(?P<now>.*)»\n- Nhãn: .*\n- Gợi ý: (?P<hint>.*)\n- Chốt:(?P<final>.*)$", re.M)
LEDGER = re.compile(r"^- `(.+?)` · nay «(.*)» · chốt «(.*)» · (\d{4}-\d\d-\d\d)$", re.M)
WHOLE = "Chốt phần còn lại:"


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True)


def read_files(ref, paths):
    """Nội dung mọi tệp dưới các đường dẫn, ở đúng commit `ref`."""
    result = subprocess.run(["git", "archive", ref, "--", *paths], capture_output=True)
    if result.returncode:
        sys.exit(f"Không đọc được {ref}: {result.stderr.decode().strip()}")
    with tarfile.open(fileobj=io.BytesIO(result.stdout)) as tar:
        return {m.name: tar.extractfile(m).read().decode("utf-8", "ignore") for m in tar if m.isfile()}


def walk(value, path=""):
    if isinstance(value, dict):
        for key, child in value.items():
            yield from walk(child, f"{path}.{key}" if path else key)
    elif isinstance(value, list):
        for index, child in enumerate(value):
            yield from walk(child, f"{path}[{index}]")
    elif isinstance(value, str):
        yield path, value


def in_code(path, text):
    """Câu viết thẳng trong mã. Khóa kèm dấu vân tay của câu nên không đổi khi dòng dời chỗ."""
    text = re.sub(r"<!--.*?-->|/\*.*?\*/", "", text, flags=re.S)
    if path.endswith(".rs"):
        text = text.split("#[cfg(test)]")[0]
    for line in text.splitlines():
        line = re.sub(r"(^|\s)(//|;|#(?!\{)).*$", "", line)
        for match in re.findall(r"\"([^\"]*)\"|'([^']*)'|`([^`]*)`|>([^<{]*)<", line):
            found = "".join(match).strip()
            if len(found) > 1 and VIETNAMESE.search(found) and not DEV_TEXT.search(found):
                yield f"{path}#{hashlib.sha1(found.encode()).hexdigest()[:8]}", found


def sentences(section, ref):
    """Khóa -> câu của một mục."""
    pairs = []
    for source in section[2].split():
        if source == "@danh-muc":
            data = tomllib.loads(read_files(ref, [CATALOG])[CATALOG])
            pairs += walk({table: data[table] for table in SHOWN_TABLES})
        elif source == "@lich-mau":
            names = {}
            for key, text in walk(json.loads(read_files(ref, [CALENDARS])[CALENDARS])):
                names.setdefault(text, f"templates.json#{key}")
            pairs += [(key, text) for text, key in names.items()]
        elif source == "@bo-cai":
            path = "src-tauri/windows/Vietnamese.nsh"
            pairs += in_code(path, read_files(ref, [path])[path])
        elif source == "@ma":
            for path, text in read_files(ref, CODE_ROOTS).items():
                if path.endswith((".svelte", ".ts", ".rs", ".html")) and not NOT_SHOWN.search(path):
                    pairs += in_code(path, text)
        elif source.startswith("#"):
            pairs += [(k, t) for k, t in walk(json.loads(read_files(ref, [COMMON])[COMMON])) if k.split(".")[0] == source[1:]]
        else:
            path = f"app/src/lib/features/{source}/vi.json"
            pairs += walk(json.loads(read_files(ref, [path])[path]))
    plain = "@" not in section[2]
    return {key: text.replace("\n", "\\n") for key, text in pairs if plain or VIETNAMESE.search(text)}


def params(text):
    return sorted(re.findall(r"\{[^{}]*\}", text))


def fetch():
    git("fetch", "-q", "origin", "main")
    git("fetch", "-q", "origin", f"+refs/heads/{BRANCH}:refs/remotes/origin/{BRANCH}")


def read_ledger(text):
    return {key: (now, final, day) for key, now, final, day in LEDGER.findall(text)}


def waiting(section, ref):
    """Câu của mục mà chủ dự án chưa chốt, hoặc đã đổi từ lúc chốt."""
    done = read_ledger(git("show", f"origin/{BRANCH}:{BRANCH}/so.md").stdout)
    return {key: text for key, text in sentences(section, ref).items() if text not in done.get(key, ())[:2]}


def list_sections():
    fetch()
    total = 0
    for section in SECTIONS:
        count = len(sentences(section, "origin/main"))
        total += count
        print(f"{section[0]} | {section[1]} | {count} câu")
    print(f"Tổng {len(SECTIONS)} mục, {total} câu")
    known = {source for section in SECTIONS for source in section[2].split()}
    files = git("ls-tree", "-r", "--name-only", "origin/main", "app/src/lib/features/").stdout.split()
    present = {m[1] for path in files if (m := re.search(r"features/([^/]+)/vi\.json$", path)) and m[1] != "demo"}
    present |= {"#" + key.split(".")[0] for key in json.loads(read_files("origin/main", [COMMON])[COMMON])} - {"#catalog"}
    print("Chưa thuộc mục nào:", ", ".join(sorted(present - known)) or "không có")


def choose():
    fetch()
    codes = [section[0] for section in SECTIONS]
    paths = git("ls-tree", "-r", "--name-only", f"origin/{BRANCH}", f"{BRANCH}/").stdout.split()
    done = sorted((datetime.strptime(m[1] + m[2], "%Y-%m-%d%H%M").replace(tzinfo=VN), m[3])
                  for path in paths if (m := REPORT.search(path)) and m[3] in codes)
    now = datetime.now(VN)
    morning = (now - timedelta(hours=6)).replace(hour=6, minute=0, second=0, microsecond=0)
    if sum(when >= morning for when, _ in done) >= PER_DAY:
        print(f"Không có mục nào cần rà: đã đủ {PER_DAY} mục cho bản tổng hợp kế")
        return
    recent = {code for when, code in done if now - when < timedelta(hours=24)}
    start = codes.index(done[-1][1]) + 1 if done else 0
    sha = git("rev-parse", "origin/main").stdout.strip()
    for section in SECTIONS[start:] + SECTIONS[:start]:
        left = {} if section[0] in recent else waiting(section, sha)
        if left:
            print(f"CHỌN {section[0]} · {section[1]} · {len(left)} câu cần xem · main {sha}")
            for key, text in left.items():
                print(json.dumps({"khoa": key, "nay": text}, ensure_ascii=False))
            return
    print("Không có mục nào cần rà: mọi câu đã chốt hoặc vừa rà trong 24 giờ")


def check(path):
    name, text = REPORT.search(Path(path).as_posix()), Path(path).read_text(encoding="utf-8")
    section = next((s for s in SECTIONS if name and s[0] == name[3]), None)
    sha = re.search(r"^- \*\*Main\*\* `?([0-9a-f]{40})", text, re.M)
    if not section or not sha:
        sys.exit("Cần tên tệp YYYY-MM-DD/HHMM-<mã mục>.md và dòng Main đủ 40 ký tự")
    every = sentences(section, sha[1])
    errors, seen = [], set()
    for block in BLOCK.finditer(text):
        key, now, hint = block["key"], block["now"], block["hint"].strip()
        seen.add(key)
        if every.get(key) != now:
            errors.append(f"{key}: khóa lạ hoặc câu Nay chép sai")
        if hint != "giữ" and not re.fullmatch(r"«.+»", hint):
            errors.append(f"{key}: Gợi ý phải là giữ hoặc «câu»")
        elif hint != "giữ" and params(hint) != params(now):
            errors.append(f"{key}: gợi ý lệch {{tham số}}")
        if block["final"].strip():
            errors.append(f"{key}: ô Chốt để trống, chỉ chủ dự án điền")
    errors += [f"{key}: thiếu trong báo cáo" for key in waiting(section, sha[1]) if key not in seen]
    print("\n".join(errors) or f"Đạt {len(seen)} câu")
    sys.exit(bool(errors))


def answer(written, block):
    """Câu chủ dự án chọn; None khi chưa điền."""
    written = written.strip()
    word = written.casefold().rstrip(".")
    if word == "giữ" or (word == "gợi ý" and block["hint"].strip() == "giữ"):
        return block["now"]
    if word == "gợi ý":
        return block["hint"].strip()[1:-1]
    return written.removeprefix("«").removesuffix("»") or None


def digest():
    root, now = Path(BRANCH), datetime.now(VN)
    if not root.is_dir():
        sys.exit("Chưa có báo cáo nào")
    today, ledger = f"{now:%Y-%m-%d}", root / "so.md"
    done = read_ledger(ledger.read_text(encoding="utf-8")) if ledger.exists() else {}
    earlier, wrong = sorted(root.glob("tong-hop/*.md")), []
    for path in earlier:
        for part in re.split(r"^(?=## )", path.read_text(encoding="utf-8"), flags=re.M):
            whole = re.search(rf"^{WHOLE}(.*)$", part, re.M)
            for block in BLOCK.finditer(part):
                final = answer(block["final"], block) or (whole and answer(whole[1], block))
                if final and params(final) != params(block["now"]):
                    wrong.append(f"- `{block['key']}` ({path.stem}): câu chốt «{final}» phải giữ đủ {' '.join(params(block['now'])) or 'phần không có tham số'}")
                elif final and done.get(block["key"], ())[:2] != (block["now"], final):
                    done[block["key"]] = (block["now"], final, today)
    ledger.write_text("# Câu đã chốt\n\nLệnh `chu_viet.py tong-hop` ghi tệp này; không sửa tay.\n\n" + "".join(
        f"- `{key}` · nay «{old}» · chốt «{final}» · {day}\n" for key, (old, final, day) in sorted(done.items())), encoding="utf-8")
    target = root / "tong-hop" / f"{today}.md"
    gathered = {name for path in earlier for name in re.findall(r"^Báo cáo: `(.+?)`$", path.read_text(encoding="utf-8"), re.M)}
    names = {section[0]: section[1] for section in SECTIONS}
    new = sorted(p for p in root.glob("*/*.md") if (m := REPORT.search(p.as_posix())) and m[3] in names
                 and p.relative_to(root).with_suffix("").as_posix() not in gathered)
    if target.exists() or not (new or wrong):
        print(f"Không dựng bản mới ({'đã có bản hôm nay' if target.exists() else 'không có báo cáo mới'}); so.md: {len(done)} câu")
        return
    parts, count, changed = [], 0, 0
    for path in new:
        blocks = [b for b in BLOCK.finditer(path.read_text(encoding="utf-8")) if b["now"] not in done.get(b["key"], ())[:2]]
        blocks.sort(key=lambda b: b["hint"].strip() == "giữ")
        hints = sum(b["hint"].strip() != "giữ" for b in blocks)
        count, changed = count + len(blocks), changed + hints
        parts.append("\n\n".join([
            f"## {names[REPORT.search(path.as_posix())[3]]}",
            f"Báo cáo: `{path.relative_to(root).with_suffix('').as_posix()}`\n{len(blocks)} câu, {hints} có gợi ý sửa.",
            WHOLE, *(b[0] for b in blocks)]))
    head = [f"# Chữ tiếng Việt chờ duyệt · {now:%d/%m/%Y}",
            f"{len(new)} mục, {count} câu, {changed} câu có gợi ý sửa. Đã chốt tới nay: {len(done)} câu.",
            "Ghi sau `- Chốt:` của từng câu: `giữ`, `gợi ý`, hoặc câu mới của bạn; để trống là chưa duyệt. Phần `{…}` phải giữ nguyên.\n"
            f"Duyệt cả mục: ghi `giữ` hoặc `gợi ý` sau «{WHOLE}»; câu nào đã ghi riêng thì theo câu đó."]
    if wrong:
        head.append("## Câu chốt cần xem lại\n\n" + "\n".join(wrong))
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("\n\n".join(head + parts) + "\n", encoding="utf-8")
    print(f"Đã dựng {target}: {len(new)} mục, {count} câu, {changed} có gợi ý; so.md: {len(done)} câu; cần xem lại: {len(wrong)}")


if __name__ == "__main__":
    match sys.argv[1:]:
        case []:
            choose()
        case ["danh-sach"]:
            list_sections()
        case ["kiem", report]:
            check(report)
        case ["tong-hop"]:
            digest()
        case _:
            sys.exit(__doc__)
