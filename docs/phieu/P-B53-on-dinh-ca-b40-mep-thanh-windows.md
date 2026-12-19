# P-B53 · Ca B40 mép thanh không đỏ chập chờn trên Windows

- **Tạo lúc** 2026-12-19 09:05 (UTC+07:00)
- **Ảnh hưởng đến** job Giao diện (windows-latest) của mọi PR; [P-B40](P-B40-mau-thanh-theo-chu-de.md) (đã xong).
- **Bản sửa của** [P-B40](P-B40-mau-thanh-theo-chu-de.md). Chủ dự án đồng ý 19/12 09:00. Ca `B40 places the {top,bottom} rail line against the page edge` (`app/tests/rail-theme.spec.js:326`) đỏ trên Windows ở #389 (hai lượt, 6211 so với 6219), #380, #402 (6269 so với 6261), lệch đúng 8 px. Không PR nào trong số đó sửa phần thanh; chạy lại thường xanh.

- **Làn** B · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** gỡ quy tắc tạm B40 ở `duyet-pr.md` §1

## Mục lục đọc

**2 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B53`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/tests/rail-theme.spec.js` | dòng 300–360 | 300–360 | 224 |
| 2 | `docs/quy-trinh/duyet-pr.md` | 1. Máy kiểm | 9–17 | 526 |

## Mục tiêu

Chạy job Giao diện (windows-latest) 30 lượt liền trên cùng commit: ca B40 mép thanh xanh cả 30. Hiện mép thanh và vùng kề lệch 8 px một số lượt, đúng bằng một độ rộng có thể là thanh cuộn hoặc phần đệm chưa ổn định lúc đo.

## Phạm vi sửa

`app/tests/rail-theme.spec.js`; mã thanh ở `app/src/` chỉ khi bằng chứng cho thấy lỗi bố cục thật (ghi lý do trong PR, và khi đó lỗi là của sản phẩm, phải có ca tái hiện ổn định).

## Hợp đồng

- Bằng chứng trước: ghi `boundingBox` của thanh, vùng kề, `scrollbarGutter`, `clientWidth`/`clientHeight` của trang ở lượt đỏ và lượt xanh; nêu nguyên nhân 8 px trong Bàn giao.
- Không nới `toBeCloseTo` quá 1 chữ số thập phân; không bỏ qua ca. Đo sau khi bố cục ổn định (chờ theo điều kiện, không `waitForTimeout` cố định).
- Xong phiếu thì TL gỡ phần B40 của quy tắc tạm `duyet-pr.md` §1.

## Miền hỗ trợ

MHT-01.

## Tiến độ

- [ ] Bằng chứng lượt đỏ và lượt xanh
- [ ] Sửa theo bằng chứng
- [ ] 30 lượt Windows liền xanh, Bàn giao

## Nghiệm thu

- [ ] Nguyên nhân 8 px nêu trong Bàn giao, kèm số đo.
- [ ] 30 lượt job Giao diện Windows liền xanh ở ca B40.
- [ ] `pnpm` lint, check, test và bốn lệnh kiểm ở `AGENTS.md` đạt.

## Không làm

Đổi màu, token thanh; các ca B40 khác đang ổn định.

## Bàn giao
