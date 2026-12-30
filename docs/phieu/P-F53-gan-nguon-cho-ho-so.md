# P-F53 · Gắn nguồn cho hồ sơ và cho từng trường, ngay từ chữ đang bôi

- **Tạo lúc** 2026-12-30 07:55 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Soạn thảo.
- **Bản sửa của** Không có. Câu 7 của mô phỏng [#1347](https://github.com/nguyenvanhoang0/Lilikan/pull/1347): [P-K20](P-K20-nguon-cua-ho-so.md) có lệnh, [P-E47](P-E47-ten-wiki-trong-vung-viet.md) chỉ gắn khi tạo hồ sơ mới.

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K20](P-K20-nguon-cua-ho-so.md), [P-E47](P-E47-ten-wiki-trong-vung-viet.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F53`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-K20-nguon-cua-ho-so.md` | dòng 26–90 | 26–90 | 1.031 |
| 2 | `docs/phieu/P-E47-ten-wiki-trong-vung-viet.md` | dòng 24–67 | 24–67 | 457 |
| 3 | `app/src/lib/features/wiki-browse/WikiProfile.svelte` | dòng 72–280 | 72–280 | 540 |

## Mục tiêu

Bôi «lưỡi dao lấy mất ngón út», chuột phải › «Gắn làm nguồn…», chọn Hạnh, trường «Vóc dáng». Ở hồ sơ Hạnh, trường đó có «Nguồn: Chương 12, đoạn 8». Nay chỉ hồ sơ tạo mới từ chữ đang bôi mới có nguồn.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và chỉ bằng bàn phím | như Mục tiêu; con trỏ ở bài không đổi chỗ |
| 2 | Chọn cả hồ sơ thay vì một trường | nguồn của hồ sơ |
| 3 | Trường chưa có giá trị | không chọn được, nói vì sao; có lối ghi giá trị rồi gắn |
| 4 | Gỡ nguồn, Hoàn tác | về đúng, kể cả nguồn đang mất chỗ |
| 5 | Trùng đúng vùng chữ đã gắn | nói đã gắn, không thêm |
| 6 | Bản thảo ở Thư viện; Wiki tắt; kho chỉ đọc | không có lệnh; mờ kèm lý do |

## Phạm vi sửa

`app/src/lib/features/wiki-browse/`, `app/src/lib/editor/` (một mục ở menu), `app/src/app/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Dùng ba lệnh `wiki_citation_*` của P-K20. A15, A9 chưa vẽ: ghi Chỗ lệch.
- Xong phần nguồn thì bỏ dấu «chưa có» của `wiki.cite` ở `danh_muc_ma.toml` (phiếu cho phép), ghi phần tư liệu ngoài app là chưa có. Ba lệnh nguồn của P-K20 xét `wiki.prof`, vì màn không tắt riêng được `wiki.cite`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nguồn là sách, trang web.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Tự đoán nguồn.

## Bàn giao

Điền trước khi mở PR.
