#!/usr/bin/env python3
"""Chuyển các bảng canvas (docs/thiet-ke/bang/*.dc.html) thành văn bản Markdown ở docs/thiet-ke/van-ban/.

Dùng: python3 tools/design_to_text.py
Lấy chữ hiển thị (bỏ style, script, chuỗi mẫu {{...}}); tiêu đề h1–h4 thành #; mỗi hàng bảng (<tr> hoặc role="row" với
role="cell") thành một hàng Markdown có cột. Không lấy được: trạng thái chỉ sinh ra khi chạy (dữ liệu trong script) và hình vẽ SVG (trừ logo, ghi là «(logo)»).
"""
import glob, os, re
from html.parser import HTMLParser

DESIGN_DIR = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'docs', 'thiet-ke')
BLOCK_TAGS = {'p', 'div', 'li', 'section', 'header', 'footer', 'figcaption', 'dt', 'dd', 'label', 'button', 'summary', 'br', 'tr', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6'}


class BoardParser(HTMLParser):
    # Vai ARIA được đọc như thẻ bảng thật, để lưới div có role="row"/"cell" cũng ra bảng Markdown.
    ROLE_TAGS = {'row': 'tr', 'cell': 'td', 'gridcell': 'td', 'columnheader': 'th', 'rowheader': 'th', 'table': 'table', 'grid': 'table'}
    VOID_TAGS = {'br', 'img', 'input', 'hr', 'meta', 'link', 'source', 'wbr', 'path', 'circle', 'rect', 'line'}

    # Logo Lilikan (A29): hai bản vẽ, nhận theo đầu nét gáy sách thứ nhất. Ghi «(logo)» để biết chỗ đó có logo.
    LOGO_PATHS = ('M10 9h6a2 2', 'M1 2h2v12H1Z')

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.out, self.buf, self.skip, self.row, self.cell, self.table_depth = [], [], 0, None, None, 0
        self.heading = None
        self.stack = []

    def flush(self):
        text = re.sub(r'\s+', ' ', ''.join(self.buf)).strip()
        self.buf = []
        if text and '{{' not in text:
            self.out.append('#' * self.heading + ' ' + text if self.heading else text)

    def handle_starttag(self, tag, attrs):
        real = self.ROLE_TAGS.get(dict(attrs).get('role', ''), tag)
        if tag not in self.VOID_TAGS:
            self.stack.append(real)
        tag = real
        if tag in ('style', 'script', 'svg'):
            self.skip += 1
            return
        if self.skip:
            if tag == 'path' and (dict(attrs).get('d') or '').startswith(self.LOGO_PATHS):
                (self.cell if self.cell is not None else self.buf).append('(logo)')
            return
        if tag == 'table':
            self.flush(); self.table_depth += 1; self.out.append('')
        elif tag == 'tr' and self.table_depth:
            self.row = []
        elif tag in ('td', 'th') and self.row is not None:
            self.cell = []
        elif self.cell is None and tag in BLOCK_TAGS:
            self.flush()
            if tag in ('h1', 'h2', 'h3', 'h4'):
                self.heading = int(tag[1]) + 1

    def handle_endtag(self, tag):
        if tag in self.VOID_TAGS:
            return
        if self.stack:
            tag = self.stack.pop()
        if tag in ('style', 'script', 'svg'):
            self.skip = max(0, self.skip - 1)
            return
        if self.skip:
            return
        if tag in ('td', 'th') and self.cell is not None:
            self.row.append(re.sub(r'\s+', ' ', ''.join(self.cell)).strip().replace('|', '\\|'))
            self.cell = None
        elif tag == 'tr' and self.row is not None:
            if any(c and '{{' not in c for c in self.row):
                self.out.append('| ' + ' | '.join(self.row) + ' |')
            self.row = None
        elif tag == 'table':
            self.table_depth -= 1; self.out.append('')
        elif self.cell is None and tag in BLOCK_TAGS:
            self.flush(); self.heading = None

    def handle_data(self, data):
        if self.skip:
            return
        (self.cell if self.cell is not None else self.buf).append(data)


def convert(path):
    parser = BoardParser()
    parser.feed(open(path, encoding='utf-8').read())
    parser.flush()
    lines, prev = [], None
    for line in parser.out:
        if line != prev:
            lines.append(line)
        prev = line
    # Thêm dòng phân cách sau hàng đầu của mỗi bảng.
    result, first_row = [], True
    for line in lines:
        if line.startswith('| '):
            result.append(line)
            if first_row:
                result.append('|' + '---|' * (line.count(' | ') + 1))
                first_row = False
        else:
            first_row = True
            result.append(line)
    return '\n'.join(result)


if __name__ == '__main__':
    for f in sorted(glob.glob(os.path.join(DESIGN_DIR, 'bang', '*.dc.html'))):
        name = os.path.basename(f).replace('.dc.html', '')
        open(os.path.join(DESIGN_DIR, 'van-ban', name + '.md'), 'w', encoding='utf-8').write(
            f'<!-- Sinh từ bang/{name}.dc.html bằng tools/design_to_text.py; không sửa tay -->\n\n' + convert(f) + '\n')
    print('xong')
