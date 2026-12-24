"""Bộ thử cho phần kiểm phiếu sẵn sàng của tools/check_phieu_doc.py.

Chạy: python3 -m unittest tools/test_check_phieu_doc.py
"""

import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import check_phieu_doc as doc  # noqa: E402

TICKET = """# P-Z01 · Thử

- **Làn** A · **Bước** Đợt 3 · **Cỡ** S · **Hạng** {tier} · **Dấu** Cơ chế (N0) · **Trạng thái** {status} · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**0 mục · khoảng 0 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|

## Bất biến

1. Một điều.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | A | B |

## Miền hỗ trợ

MHT-02. {outside}
"""


class ReadyTickets(unittest.TestCase):
    def errors(self, **fields):
        values = {"tier": "Cơ chế", "status": "san_sang", "outside": "Ngoài miền: không có."} | fields
        with tempfile.TemporaryDirectory() as folder:
            pathlib.Path(folder, "P-Z01-thu.md").write_text(TICKET.format(**values), encoding="utf-8")
            original, doc.PHIEU_DIR = doc.PHIEU_DIR, pathlib.Path(folder)
            try:
                return doc.ready_errors()
            finally:
                doc.PHIEU_DIR = original

    def test_ticket_that_passes_the_gate(self):
        self.assertEqual(self.errors(), [])

    def test_wrong_tier_and_missing_outside_scope_are_errors(self):
        found = self.errors(tier="Thường", outside="")
        self.assertEqual(len(found), 2, found)
        self.assertTrue(all(line.startswith("P-Z01-thu.md: san_sang nhưng cổng bat-dau DỪNG") for line in found))

    def test_waiting_ticket_is_not_checked(self):
        self.assertEqual(self.errors(status="cho", tier="Thường"), [])


if __name__ == "__main__":
    unittest.main()
