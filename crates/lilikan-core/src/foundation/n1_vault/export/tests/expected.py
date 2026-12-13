"""Tính đáp án độc lập, hoặc kiểm tệp Rust sinh bằng bộ đọc CommonMark.

python3 expected.py > expected.json
python3 expected.py --verify THU_MUC
python3 expected.py --test

Hai chế độ kiểm dùng gói Python commonmark==0.9.1 và lệnh pandoc.
--test chạy Cargo, đọc tệp sinh ra và dọn thư mục tạm.
"""

import json
import os
import subprocess
import sys
import tempfile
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
        "review_breaks": file_bytes(
            "Chương 2: Ra khơi?",
            "## Đầu<br>Sau", "### <br>Giữa<br>", "<br>Trước<br><br>Sau",
            "<br><!---->", r"\<br\>", "Dòng cuối<br>",
        ),
        "review_nfd": file_bytes(
            "Chương 2: Ra khơi?", "a\u0302\u0301<!---->*!*", "*!*<!---->a\u0302\u0301",
            "ấ<!---->*!*<!---->a\u0302\u0301", "。*!*。",
        ),
        "review_emoji": file_bytes(
            "Chương 2: Ra khơi?",
            "a<!---->*👩‍💻*", "*👩‍💻*<!---->a", "👩‍💻<!---->*!*", "*!*<!---->👩‍💻",
            "a *👩‍💻* a",
        ),
        "review_whitespace": file_bytes(
            "Chương 2: Ra khơi?", "&#9;Ren trả kiếm.&#32;&#32;",
            "&#32;&#32;&#32;&#32;a\u0302\u0301&#32;&#32;" + "\\\n" + "&#32;&#32;B&#9;",
            "&#32;&#9;&#32;", r"\&#32; x  y",
        ),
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

    verify_review(directory, commonmark)
    verify_emoji(directory, commonmark)


def verify_review(directory, commonmark):
    def markdown(case):
        return (directory / case).read_bytes().decode("utf-8")

    chapter_title = "<h1>Chương 2: Ra khơi?</h1>\n"
    assert commonmark.commonmark(markdown("review_breaks")) == chapter_title + (
        "<h2>Đầu<br>Sau</h2>\n"
        "<h3><br>Giữa<br></h3>\n"
        "<p><br>Trước<br><br>Sau</p>\n"
        "<p><br><!----></p>\n"
        "<p>&lt;br&gt;</p>\n"
        "<p>Dòng cuối<br></p>\n"
    )
    nfd = "a\u0302\u0301"
    expected_emphasis = (
        f"<p>{nfd}<em>!</em></p>\n"
        f"<p><em>!</em>{nfd}</p>\n"
        f"<p>ấ<em>!</em>{nfd}</p>\n"
        "<p>。<em>!</em>。</p>\n"
    )
    marked = commonmark.Parser().parse(markdown("review_nfd"))
    for safe, ignored in ((False, "<!---->"), (True, "<!-- raw HTML omitted -->")):
        html = commonmark.HtmlRenderer({"safe": safe}).render(marked)
        assert html.replace(ignored, "") == chapter_title + expected_emphasis

    assert commonmark.commonmark(markdown("review_whitespace")) == chapter_title + (
        "<p>\tRen trả kiếm.  </p>\n"
        f"<p>    {nfd}  <br />\n  B\t</p>\n"
        "<p> \t </p>\n"
        "<p>&amp;#32; x  y</p>\n"
    )


def verify_emoji(directory, commonmark):
    source = (directory / "review_emoji").read_bytes().decode("utf-8")
    pandoc = subprocess.run(
        ["pandoc", "-f", "commonmark", "-t", "html"],
        input=source,
        encoding="utf-8",
        capture_output=True,
        check=True,
    )
    expected_html = (
        "<h1>Chương 2: Ra khơi?</h1>\n"
        "<p>a<em>👩‍💻</em></p>\n"
        "<p><em>👩‍💻</em>a</p>\n"
        "<p>👩‍💻<em>!</em></p>\n"
        "<p><em>!</em>👩‍💻</p>\n"
        "<p>a <em>👩‍💻</em> a</p>\n"
    )
    readings = (("Python CommonMark", commonmark.commonmark(source)), ("Pandoc", pandoc.stdout))
    for reader, html in readings:
        assert html.replace("<!---->", "") == expected_html, (reader, html)


def run():
    crate = Path(__file__).resolve().parents[5]
    with tempfile.TemporaryDirectory(prefix="lilikan-export-") as directory:
        subprocess.run(
            ["cargo", "test", "-p", "lilikan-core", "n1_vault::export::", "--lib"],
            cwd=crate,
            env={**os.environ, "LILIKAN_EXPORT_TEST_FIXTURES": directory},
            check=True,
        )
        verify(Path(directory))
        print("Các tệp xuất khớp đáp án byte. Ca emoji đọc đúng bằng cả hai bộ đọc CommonMark.")



if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--verify":
        verify(Path(sys.argv[2]))
    elif sys.argv[1:] == ["--test"]:
        run()
    else:
        print(json.dumps({key: value.decode("utf-8") for key, value in expected().items()}, ensure_ascii=False, indent=2))
