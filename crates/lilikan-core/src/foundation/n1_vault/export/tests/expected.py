"""Tính đáp án độc lập, hoặc kiểm tệp Rust sinh bằng bộ đọc CommonMark.

python3 expected.py > expected.json
python3 expected.py --verify THU_MUC
"""

import json
import sys
from pathlib import Path


def file_bytes(title, *blocks):
    return ("\n\n".join((f"# {title}", *blocks)) + "\n").encode("utf-8")


def expected():
    return {
        "plain": file_bytes("Ra khơi", "Ren trả kiếm."),
        "marks": file_bytes("Ra khơi", "**Ren** trả *kiếm* ***thành***"),
        "marks_adjacent": file_bytes(
            "Ra khơi", "A*B*<!---->***C***<!---->**D**", "x<!---->**(b)**<!---->z"
        ),
        "break": file_bytes("Ra khơi", "dòng một" + "\\\n" + "dòng hai"),
        "scene": file_bytes("Ra khơi", "trước", "* * *", "sau"),
        "heading": file_bytes("Ra khơi", "## Cảnh đầu", "### Cảnh sau"),
        "escape": file_bytes(
            "Ra khơi",
            r"2\*3 = 6\_ #1 - a",
            r"\# đầu" + "\\\n" + r"1\. mục \\ \[\] \<\> " + "\\" + chr(96) + " 👩‍💻",
        ),
        "unicode": file_bytes("Ra khơi", "a\u0302\u0301 | ấ 👩‍💻\u00a0X\u202fY\u2007Z"),
        "001-Gặp lại.md": file_bytes("Gặp lại", "a\u0302\u0301 | ấ 👩‍💻\u00a0X\u202fY\u2007Z"),
        "002-Chương 2 Ra khơi.md": file_bytes("Chương 2: Ra khơi?", "Ren trả kiếm."),
        "003-Gặp lại.md": file_bytes("Gặp lại", "trước", "* * *", "sau"),
    }


def verify(directory):
    import commonmark

    for name, data in expected().items():
        assert (directory / name).read_bytes() == data, name
    written = (directory / "escape").read_bytes().decode("utf-8")
    walker = commonmark.Parser().parse(written).walker()
    paragraphs = []
    for node, entering in walker:
        if node.t == "paragraph" and entering:
            paragraphs.append("")
        elif node.t == "text" and entering and node.parent.t == "paragraph":
            paragraphs[-1] += node.literal
        elif node.t == "linebreak" and entering:
            paragraphs[-1] += "\n"
    assert paragraphs == ["2*3 = 6_ #1 - a", "# đầu\n1. mục \\ [] <> " + chr(96) + " 👩‍💻"]
    marked = (directory / "marks_adjacent").read_bytes().decode("utf-8")
    actual = commonmark.commonmark(marked)
    assert actual == (
        "<h1>Ra khơi</h1>\n"
        "<p>A<em>B</em><!----><em><strong>C</strong></em><!----><strong>D</strong></p>\n"
        "<p>x<!----><strong>(b)</strong><!---->z</p>\n"
    )



if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--verify":
        verify(Path(sys.argv[2]))
    else:
        print(json.dumps({key: value.decode("utf-8") for key, value in expected().items()}, ensure_ascii=False, indent=2))
