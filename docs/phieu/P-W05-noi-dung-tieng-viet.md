# P-W05 · Nội dung tiếng Việt cho mọi trang của đợt 1

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** trang web Lilikan ([quy tắc web](../web/README.md)).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web. TL sửa 29/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 5.

- **Làn** W · **Bước** Web đợt 1 (1a) · **Cỡ** M · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-W07](P-W07-trang-chu.md), [P-W09](P-W09-trang-tinh-nang-va-hoi-dap.md), [P-W10](P-W10-trang-tai-va-huong-dan.md), [P-W11](P-W11-trang-du-lieu-lien-he-giay-phep.md)

## Mục lục đọc

**5 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-W05`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/web/README.md` | dòng 9–11 | 9–11 | 95 |
| 2 | `docs/web/README.md` | dòng 37–41 | 37–41 | 172 |
| 3 | `docs/web/README.md` | dòng 72–86 | 72–86 | 191 |
| 4 | `docs/hien-hanh/Lilikan-00-Muc-luc-va-dinh-huong.md` | dòng 1–30 | 1–30 | 672 |
| 5 | `docs/hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md` | dòng 126–150 | 126–150 | 728 |

## Mục tiêu

Mở một thư mục là có đủ chữ cho mọi trang, đọc lên nghe như người viết truyện nói với người viết truyện, và mỗi lời giới thiệu chỉ được tới đúng chỗ trong app đang làm được việc đó.

## Phạm vi sửa

`docs/web/noi-dung/` ở kho `Lilikan`, mỗi trang một tệp Markdown, và `doi-chieu.md`. Không sửa gì khác.

## Hợp đồng

- Tệp: `trang-chu`, `tinh-nang`, `hoi-dap`, `tai`, `cai-dat`, `bat-dau-viet`, `du-lieu-cua-ban`, `lien-he`, `giay-phep`.
- Bắt đầu từ `docs/web/tai-nguyen/tinh-nang.md`, chạy app kiểm lại từng dòng; dòng nào sai thì nêu ở Câu hỏi cho TL.
- `doi-chieu.md`: bảng «câu trên web · tính năng · phiếu đã gộp hoặc tệp mã · Làm được / Đang làm». Câu nào không có dòng ở bảng thì không được dùng.
- Trang chủ có ba phương án cho câu mở đầu và câu dẫn, để chủ dự án chọn. Lời hứa giữ nguyên.
- Hỏi đáp: 12–15 câu mà tác giả thật sẽ hỏi: có cần mạng không, truyện lưu ở đâu, mất máy thì sao, chuyển từ Word thế nào, có dùng AI không, có mất phí không. Điều chưa quyết thì ghi «Chưa quyết định», không đoán.
- `cai-dat` chỉ gồm yêu cầu máy và câu «Hướng dẫn cài sẽ có cùng bản thử»: chưa có bộ cài nên các bước cài viết sau [P-C29](P-C29-dong-goi-cai-dat-windows.md).
- `bat-dau-viet` viết đủ, từ lúc app đã mở: mở lần đầu, viết Chương đầu, sao lưu, phục hồi; theo đúng chữ trên nút của app (`app/src/lib/i18n/vi.json`).
- Mỗi trang có tiêu đề và mô tả ngắn cho máy tìm kiếm.

## Miền hỗ trợ

- Trong miền: tiếng Việt; đọc trên điện thoại.
- **Ngoài miền:** bản tiếng Anh; bài đăng mạng xã hội; điều khoản pháp lý cuối cùng.

## Tiến độ

- [ ] Dàn ý hoặc ca đỏ
- [ ] Phần chính
- [ ] Tự kiểm, Bàn giao ở thân PR

## Nghiệm thu

- [ ] Mọi câu nêu tính năng có dòng trong `doi-chieu.md`; người duyệt mở ngẫu nhiên mười dòng đều đúng.
- [ ] Không có số liệu, nhận xét người dùng, lời hứa ngày.
- [ ] Tên nút, tên màn khớp `vi.json`.
- [ ] Trang chủ dưới 350 chữ, trang khác dưới 900 chữ.
- [ ] Kho `Lilikan`: mọi `tools/check_*.py` đạt; PR chỉ chạm `docs/web/`.
- [ ] **Người kiểm:** chủ dự án đọc và chọn câu mở đầu.

## Không làm

Dàn trang; dịch.

## Bàn giao

Điền trước khi mở PR.
