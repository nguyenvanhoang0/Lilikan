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


SITE = "https://lilikan.vn"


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
        "mark_nesting": file_bytes(
            "Ra khơi",
            f"<u>gió</u> ~~chướng~~ [trang]({SITE})",
            f"[<u>~~***đủ***~~</u>]({SITE})",
            f"[xem **trang** này]({SITE})",
            "<u>A<!---->*(b)*<!---->c</u>",
            "a<!---->~~(b)~~<!---->c",
            "a ~~b~~ c",
            f"[<u>một</u>]({SITE})" + "\\\n" + f"[<u>hai</u>]({SITE})",
            "[a](https://a.vn)[b](https://b.vn)",
            f"!<!---->[a]({SITE})",
            "~~**a**~~<!---->b",
            "a~<!---->~~b~~",
            "Ký: <u>   </u>.",
        ),
        "mark_literals": file_bytes(
            "Ra khơi",
            r"\~\~x\~\~ \<u\>y\</u\> \[a\](https://a.vn) ~5",
            r"\~\~\~ a",
        ),
        "link_addresses": file_bytes(
            "Ra khơi",
            f"[{chr(92)}[a{chr(92)}](b)]({SITE})",
            "[gió](<https://vi.wikipedia.org/wiki/Gió_(thơ)>)",
            "[a](https://a.vn/?a=1&amp;copy;=2&b=3)",
            r"[a](https://a.vn/x\\y)",
            r"[a](<https://a.vn/a b\<c\>>)",
            "[a](mailto:lan@a.vn)",
            "[a](HTTPS://A.vn)",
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
    verify_marks(directory)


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


def verify_marks(directory):
    def html(case):
        result = subprocess.run(
            ["pandoc", "-f", "commonmark+strikeout", "-t", "html", "--wrap=preserve"],
            input=(directory / case).read_bytes().decode("utf-8"),
            encoding="utf-8",
            capture_output=True,
            check=True,
        )
        return result.stdout.replace("<!---->", "").splitlines()

    def link(label, address=SITE):
        return f'<a href="{address}">{label}</a>'

    assert html("mark_nesting") == [
        "<h1>Ra khơi</h1>",
        f"<p><u>gió</u> <del>chướng</del> {link('trang')}</p>",
        f"<p>{link('<u><del><em><strong>đủ</strong></em></del></u>')}</p>",
        f"<p>{link('xem <strong>trang</strong> này')}</p>",
        "<p><u>A<em>(b)</em>c</u></p>",
        "<p>a<del>(b)</del>c</p>",
        "<p>a <del>b</del> c</p>",
        f"<p>{link('<u>một</u>')}<br />",
        f"{link('<u>hai</u>')}</p>",
        f"<p>{link('a', 'https://a.vn')}{link('b', 'https://b.vn')}</p>",
        f"<p>!{link('a')}</p>",
        "<p><del><strong>a</strong></del>b</p>",
        "<p>a~<del>b</del></p>",
        "<p>Ký: <u> </u>.</p>",
    ]
    assert html("mark_literals") == [
        "<h1>Ra khơi</h1>",
        "<p>~~x~~ &lt;u&gt;y&lt;/u&gt; [a](https://a.vn) ~5</p>",
        "<p>~~~ a</p>",
    ]
    assert html("link_addresses") == [
        "<h1>Ra khơi</h1>",
        f"<p>{link('[a](b)')}</p>",
        f"<p>{link('gió', 'https://vi.wikipedia.org/wiki/Gió_(thơ)')}</p>",
        f"<p>{link('a', 'https://a.vn/?a=1&amp;copy;=2&amp;b=3')}</p>",
        f"<p>{link('a', 'https://a.vn/x' + chr(92) + 'y')}</p>",
        f"<p>{link('a', 'https://a.vn/a b&lt;c&gt;')}</p>",
        f"<p>{link('a', 'mailto:lan@a.vn')}</p>",
        f"<p>{link('a', 'HTTPS://A.vn')}</p>",
    ]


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
