#!/usr/bin/env python3
"""Kiểm bộ truy vấn tìm mẫu P-D04: tính lại toàn bộ đáp án bằng bo_dau.py phiên bản 2.

Chỉ dùng thư viện chuẩn và bo_dau.py, không đọc mã Rust. Đáp án tính từ kho_mau.json
trên bản sao truy vấn đã bỏ `ket_qua_mong_doi`; chỉ sau khi tính xong mới đọc đáp án ghi sẵn để so.

Quy tắc khớp (17 §6.8, P-C12, query.rs dạng cụm FTS5):
  - Truy vấn có dấu (co_dau) khớp khóa giu_dau, không phân biệt hoa thường; truy vấn không dấu
    khớp khóa bo_dau. Hai phía tách từ như unicode61: ký tự chữ (L*, N*, Co) nối thành từ,
    dấu kết hợp Mn đi theo ký tự đứng trước, mọi ký tự khác là ranh giới.
  - Cụm từ phải nằm liền trong một đoạn. Mỗi đoạn trúng cho một kết quả, offset là vị trí
    UTF-16 của lượt khớp đầu tiên trên đoạn gốc (byte gốc, có thể NFD).
  - Chỉ tìm Doc có ngữ cảnh và revision đã lập chỉ mục khớp với bản chính đã lưu.
    Truy vấn không có token trả danh sách rỗng.
  - Thứ tự: khi tìm không dấu, đoạn khớp cả khóa có dấu đứng trước; rồi theo vị trí trong kho
    (Truyện, Chương, Doc, đoạn theo thứ tự tệp).
"""

import copy
import json
import sys
import tomllib
import unicodedata
from pathlib import Path

HERE = Path(__file__).resolve().parent
SQLITE_DIR = HERE.parent / "sqlite"
sys.path.insert(0, str(SQLITE_DIR))
import bo_dau  # noqa: E402

FIXTURES = HERE / "mau-tim"
CORPUS_FILE = FIXTURES / "kho_mau.json"
QUERIES_FILE = FIXTURES / "truy_van_mau.json"
with (SQLITE_DIR / "tham_so_mac_dinh.toml").open("rb") as stream:
    ANALYZER_VERSION = tomllib.load(stream)["tim"]["phien_ban_bo_phan_tich"]["gia_tri"]

# Nhóm ca của bảng ca P-C12; mỗi nhóm cần ít nhất MIN_PER_CASE truy vấn (P-D04 Nội dung 4).
C12_CASES = ("1", "2", "3", "4", "5", "6", "7a", "7b", "8", "9", "10")
MIN_PER_CASE = 2
SCOPE_KINDS = {"kho", "truyen", "doc"}
STATES = {"hien_hanh", "truoc_doi", "truoc_luu", "sau_lap_chi_muc"}
# Chữ có dấu chồng (mũ hoặc trăng cộng thanh) theo bộ P-D05.
STACKED = set("ấầẩẫậắằẳẵặếềểễệốồổỗộẤẦẨẪẬẮẰẲẴẶẾỀỂỄỆỐỒỔỖỘ")
ZWJ = "‍"


def utf16_len(text):
    return len(text.encode("utf-16-le")) // 2


def units(text):
    """Tách chuỗi gốc thành (offset UTF-16, ký tự gốc + các dấu Mn theo sau)."""
    out, offset = [], 0
    for ch in text:
        if out and unicodedata.category(ch) == "Mn":
            out[-1][1] += ch
        else:
            out.append([offset, ch])
        offset += utf16_len(ch)
    return out


def is_word_unit(unit):
    # unicode61 mặc định coi L*, N*, Co là ký tự của từ; Mn đứng riêng không tạo từ.
    category = unicodedata.category(unicodedata.normalize("NFC", unit)[0])
    return category[0] in "LN" or category == "Co"


def tokens(text, key):
    """Trả danh sách (offset UTF-16 trên chuỗi gốc, khóa của từ)."""
    out, start, word = [], None, ""
    for offset, unit in units(text) + [[utf16_len(text), " "]]:
        if is_word_unit(unit):
            if start is None:
                start = offset
            word += unit
        elif start is not None:
            out.append((start, key(word)))
            start, word = None, ""
    return out


def key_accented(word):
    # Cột body: NFC và quy cách đặt dấu, unicode61 remove_diacritics 0 chỉ gập hoa thường.
    return bo_dau.giu_dau(word).lower()


def key_folded(word):
    return bo_dau.bo_dau(word)


def first_match(paragraph, query_words, key):
    words = tokens(paragraph, key)
    n = len(query_words)
    for i in range(len(words) - n + 1):
        if [w for _, w in words[i : i + n]] == query_words:
            return words[i][0]
    return None


def index_docs(corpus):
    """Liệt kê Doc theo vị trí trong kho cùng Truyện chứa nó."""
    docs = []
    for si, story in enumerate(corpus["truyen"]):
        for ci, chapter in enumerate(story["chuong"]):
            for di, doc in enumerate(chapter["doc"]):
                docs.append(((si, ci, di), story["id"], doc))
    return docs


def story_of(story_id, doc, state):
    moved = doc.get("da_doi")
    if not moved:
        return story_id
    if state == "truoc_doi":
        return moved["tu"]
    # Thiếu ngữ cảnh khớp trong chỉ mục: loại Doc khỏi mọi phạm vi (P-C12 ca 7a).
    return story_id if moved["chi_muc_bat_kip"] else None


def in_scope(scope, story_id, doc_id):
    kind = scope["loai"]
    if kind == "kho":
        return True
    if kind == "doc":
        return doc_id == scope["id"]
    return story_id == scope["id"]


def indexed_paragraphs(doc, state):
    # Hai khóa chỉ hai revision, kể cả khi các đoạn của chúng có cùng nội dung.
    saved_revision = "doan"
    if "ban_cho_chi_muc" in doc and state != "truoc_luu":
        saved_revision = "ban_cho_chi_muc"
    indexed_revision = saved_revision if state == "sau_lap_chi_muc" else "doan"
    return doc[indexed_revision] if indexed_revision == saved_revision else ()


def compute(query, docs):
    text = query["truy_van"]
    scope = query["pham_vi"]
    state = scope.get("trang_thai", "hien_hanh")
    accented = bo_dau.co_dau(text)
    key = key_accented if accented else key_folded
    query_words = [w for _, w in tokens(text, key)]
    if not query_words:
        return []
    accented_words = [w for _, w in tokens(text, key_accented)]
    hits = []
    for position, story_id, doc in docs:
        current_story = story_of(story_id, doc, state)
        if current_story is None or not in_scope(scope, current_story, doc["id"]):
            continue
        for pi, paragraph in enumerate(indexed_paragraphs(doc, state)):
            offset = first_match(paragraph, query_words, key)
            if offset is None:
                continue
            tier = 0 if accented or first_match(paragraph, accented_words, key_accented) is not None else 1
            hits.append(((tier, *position, pi), {"doc_id": doc["id"], "doan": pi, "offset_utf16": offset}))
    hits.sort(key=lambda item: item[0])
    return [hit for _, hit in hits]


def require(cond, message, errors):
    if not cond:
        errors.append(message)


def validate_corpus(corpus, errors):
    require(corpus.get("phien_ban_bo_phan_tich") == bo_dau.PHIEN_BAN == ANALYZER_VERSION,
            "analyzer version must match bo_dau.py and tham_so_mac_dinh.toml", errors)
    seen, story_ids = set(), [s["id"] for s in corpus["truyen"]]
    require(len(story_ids) == 3, f"expected 3 stories, got {len(story_ids)}", errors)
    paragraphs = []
    flags = {"moved": False, "two_branches": False}
    for story in corpus["truyen"]:
        for item in [story] + story["chuong"] + [d for c in story["chuong"] for d in c["doc"]]:
            require(item["id"] not in seen, f"duplicate id {item['id']}", errors)
            seen.add(item["id"])
        for chapter in story["chuong"]:
            require(chapter["doc"], f"chapter {chapter['id']} has no doc", errors)
            for doc in chapter["doc"]:
                require(doc["doan"] and all(isinstance(p, str) and p for p in doc["doan"]),
                        f"doc {doc['id']} needs non-empty paragraphs", errors)
                paragraphs += doc["doan"]
                moved = doc.get("da_doi")
                if moved:
                    flags["moved"] = True
                    require(moved["tu"] in story_ids and moved["tu"] != story["id"],
                            f"doc {doc['id']} must move from another story", errors)
                    require(isinstance(moved.get("chi_muc_bat_kip"), bool),
                            f"doc {doc['id']} needs chi_muc_bat_kip", errors)
                if doc.get("nhanh_cu"):
                    flags["two_branches"] = True
                composing = doc.get("dang_soan")
                if composing:
                    require(0 <= composing["doan"] < len(doc["doan"]),
                            f"doc {doc['id']} composing paragraph out of range", errors)
    # Kho phải có đủ các loại chữ P-D04 Nội dung 1 yêu cầu.
    joined = "\n".join(paragraphs)
    features = {
        "NFC with accents": any(p == unicodedata.normalize("NFC", p) and bo_dau.co_dau(p) for p in paragraphs),
        "NFD": any(p != unicodedata.normalize("NFC", p) for p in paragraphs),
        "unaccented": any(not bo_dau.co_dau(p) for p in paragraphs),
        "stacked marks": any(c in STACKED for c in unicodedata.normalize("NFC", joined)),
        "emoji ZWJ": ZWJ in joined,
        "moved doc": flags["moved"],
        "two-branch doc": flags["two_branches"],
    }
    for name, present in features.items():
        require(present, f"corpus lacks {name}", errors)


def validate_queries(queries, corpus, errors):
    ids, per_case = set(), {case: set() for case in C12_CASES}
    doc_ids = {d["id"] for _, _, d in index_docs(corpus)}
    story_ids = {s["id"] for s in corpus["truyen"]}
    titles = [s["ten"] for s in corpus["truyen"]]
    titles += [c["ten"] for s in corpus["truyen"] for c in s["chuong"]]
    titles += [d["ten"] for _, _, d in index_docs(corpus)]
    for q in queries:
        qid = q.get("id")
        require(qid and qid not in ids, f"bad or duplicate query id {qid}", errors)
        ids.add(qid)
        for field in ("truy_van", "pham_vi", "ket_qua_mong_doi", "ghi_chu", "ca_c12"):
            require(field in q, f"{qid}: missing {field}", errors)
        scope = q.get("pham_vi", {})
        require(scope.get("loai") in SCOPE_KINDS, f"{qid}: bad scope kind", errors)
        require(scope.get("trang_thai", "hien_hanh") in STATES, f"{qid}: bad scope state", errors)
        if scope.get("loai") == "truyen":
            require(scope.get("id") in story_ids, f"{qid}: unknown story", errors)
        if scope.get("loai") == "doc":
            require(scope.get("id") in doc_ids, f"{qid}: unknown doc", errors)
        for case in q.get("ca_c12", []):
            if case in per_case:
                per_case[case].add(qid)
            else:
                errors.append(f"{qid}: unknown C12 case {case}")
        # Tiêu đề không được trúng truy vấn nào, để bộ thử nạp cả tiêu đề vẫn dùng đúng đáp án.
        text = q.get("truy_van", "")
        key = key_accented if bo_dau.co_dau(text) else key_folded
        words = [w for _, w in tokens(text, key)]
        for title in titles:
            if words and first_match(title, words, key) is not None:
                errors.append(f"{qid}: query also matches title {title!r}")
    for case, query_ids in per_case.items():
        count = len(query_ids)
        require(count >= MIN_PER_CASE, f"C12 case {case} has {count} distinct queries, needs {MIN_PER_CASE}", errors)
    negatives = [q["id"] for q in queries if q.get("ket_qua_mong_doi") == []]
    require(negatives, "no intentional zero-result query", errors)


def main():
    corpus = json.loads(CORPUS_FILE.read_text(encoding="utf-8"))
    queries = json.loads(QUERIES_FILE.read_text(encoding="utf-8"))["cac_truy_van"]
    errors = []
    validate_corpus(corpus, errors)
    docs = index_docs(corpus)
    # Tính trên bản sao đã bỏ đáp án ghi sẵn, rồi mới so.
    blind = copy.deepcopy(queries)
    for q in blind:
        q.pop("ket_qua_mong_doi", None)
    computed = {q["id"]: compute(q, docs) for q in blind}
    validate_queries(queries, corpus, errors)
    for q in queries:
        got = computed[q["id"]]
        if got != q.get("ket_qua_mong_doi"):
            errors.append(
                f"{q['id']}: expected {json.dumps(q.get('ket_qua_mong_doi'), ensure_ascii=False)}"
                f" computed {json.dumps(got, ensure_ascii=False)}"
            )
    if errors:
        print("Search fixtures failed:")
        for message in errors:
            print("  -", message)
        return 1
    hits = sum(len(v) for v in computed.values())
    empty = sum(1 for v in computed.values() if not v)
    print(f"Search fixtures passed: {len(queries)} queries, {hits} hits, {empty} zero-result queries, "
          f"{len(docs)} docs, analyzer version {ANALYZER_VERSION}.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
