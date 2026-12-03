#!/usr/bin/env python3
"""Chuyển các bảng canvas (docs/thiet-ke/bang/*.dc.html) thành văn bản Markdown ở docs/thiet-ke/van-ban/.

Dùng: python3 tools/thiet_ke_sang_van_ban.py
Lấy chữ hiển thị (bỏ style, script, chuỗi mẫu {{...}}); tiêu đề h1–h4 thành #; mỗi hàng bảng (<tr> hoặc role="row" với
role="cell") thành một hàng Markdown có cột. Không lấy được: trạng thái chỉ sinh ra khi chạy (dữ liệu trong script) và hình vẽ SVG.
"""
import glob, html, os, re
from html.parser import HTMLParser

GOC = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'docs', 'thiet-ke')
KHOI = {'p', 'div', 'li', 'section', 'header', 'footer', 'figcaption', 'dt', 'dd', 'label', 'button', 'summary', 'br', 'tr', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6'}


class Doc(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.out, self.buf, self.bo_qua, self.hang, self.o, self.trong_bang = [], [], 0, None, None, 0
        self.tieu_de = None

    def xa(self):
        t = re.sub(r'\s+', ' ', ''.join(self.buf)).strip()
        self.buf = []
        if t and '{{' not in t:
            if self.tieu_de:
                self.out.append('#' * self.tieu_de + ' ' + t)
            else:
                self.out.append(t)

    VAI = {'row': 'tr', 'cell': 'td', 'gridcell': 'td', 'columnheader': 'th', 'rowheader': 'th', 'table': 'table', 'grid': 'table'}
    RONG = {'br', 'img', 'input', 'hr', 'meta', 'link', 'source', 'wbr', 'path', 'circle', 'rect', 'line'}

    def handle_starttag(self, tag, a):
        if not hasattr(self, 'ngan'):
            self.ngan = []
        thuc = self.VAI.get(dict(a).get('role', ''), tag)
        if tag not in self.RONG:
            self.ngan.append(thuc)
        tag = thuc
        if tag in ('style', 'script', 'svg'):
            self.bo_qua += 1
            return
        if self.bo_qua:
            return
        if tag == 'table':
            self.xa(); self.trong_bang += 1; self.out.append('')
        elif tag == 'tr' and self.trong_bang:
            self.hang = []
        elif tag in ('td', 'th') and self.hang is not None:
            self.o = []
        elif self.o is None and tag in KHOI:
            self.xa()
            if tag in ('h1', 'h2', 'h3', 'h4'):
                self.tieu_de = int(tag[1]) + 1

    def handle_endtag(self, tag):
        if tag in self.RONG:
            return
        if getattr(self, 'ngan', None):
            tag = self.ngan.pop()
        if tag in ('style', 'script', 'svg'):
            self.bo_qua = max(0, self.bo_qua - 1)
            return
        if self.bo_qua:
            return
        if tag in ('td', 'th') and self.o is not None:
            self.hang.append(re.sub(r'\s+', ' ', ''.join(self.o)).strip().replace('|', '\\|'))
            self.o = None
        elif tag == 'tr' and self.hang is not None:
            if any(c and '{{' not in c for c in self.hang):
                self.out.append('| ' + ' | '.join(self.hang) + ' |')
            self.hang = None
        elif tag == 'table':
            self.trong_bang -= 1; self.out.append('')
        elif self.o is None and tag in KHOI:
            self.xa(); self.tieu_de = None

    def handle_data(self, d):
        if self.bo_qua:
            return
        (self.o if self.o is not None else self.buf).append(d)


def chuyen(path):
    p = Doc()
    p.feed(open(path, encoding='utf-8').read())
    p.xa()
    dong, truoc = [], None
    for l in p.out:
        if l != truoc:
            dong.append(l)
        truoc = l
    # thêm dòng phân cách sau hàng đầu của mỗi bảng
    kq, dau_bang = [], True
    for l in dong:
        if l.startswith('| '):
            kq.append(l)
            if dau_bang:
                kq.append('|' + '---|' * (l.count(' | ') + 1))
                dau_bang = False
        else:
            dau_bang = True
            kq.append(l)
    return '\n'.join(kq)


if __name__ == '__main__':
    for f in sorted(glob.glob(os.path.join(GOC, 'bang', '*.dc.html'))):
        ten = os.path.basename(f).replace('.dc.html', '')
        open(os.path.join(GOC, 'van-ban', ten + '.md'), 'w', encoding='utf-8').write(
            f'<!-- Sinh từ bang/{ten}.dc.html bằng tools/thiet_ke_sang_van_ban.py; không sửa tay -->\n\n' + chuyen(f) + '\n')
    print('xong')
