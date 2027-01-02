# P-F53 · Gắn nguồn cho hồ sơ và cho từng trường, ngay từ chữ đang bôi

- **Tạo lúc** 2026-12-30 07:55 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Soạn thảo.
- **Bản sửa của** Không có. Câu 7 của mô phỏng [#1347](https://github.com/nguyenvanhoang0/Lilikan/pull/1347): [P-K20](P-K20-nguon-cua-ho-so.md) có lệnh, [P-E47](P-E47-ten-wiki-trong-vung-viet.md) chỉ gắn khi tạo hồ sơ mới. TL sửa 31/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0730.md). Phần màn của ca 2b ở P-K20 (#1584) chuyển sang đây 31/12. TL sửa 1/1 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1830.md).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E47](P-E47-ten-wiki-trong-vung-viet.md) ([P-K20](P-K20-nguon-cua-ho-so.md) đã gộp #1584); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F53`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-K20-nguon-cua-ho-so.md` | dòng 26–90 | 26–90 | 1.060 |
| 2 | `docs/phieu/P-E47-ten-wiki-trong-vung-viet.md` | dòng 34–79 | 34–79 | 940 |
| 3 | `app/src/lib/features/wiki-browse/WikiProfile.svelte` | dòng 90–352 | 90–352 | 676 |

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
| 5b | Mở sửa hồ sơ, xóa hết ô «Tuổi» đang có nguồn rồi gõ lại trong cùng một lượt sửa | nguồn còn, vì lưu một lượt; bỏ trống ô rồi lưu mới mất nguồn, có Hoàn tác (ca 2b của P-K20) |
| 5c | «Sao chép» hồ sơ sang Truyện khác, nguồn trỏ Chương của Truyện cũ | nguồn không đi theo; hộp «Đã sao chép» ghi «3 nguồn ở lại hồ sơ gốc» (câu của P-K20, TL 31/12) |
| 6 | Bản thảo ở Thư viện; Wiki tắt; kho chỉ đọc | không có lệnh; mờ kèm lý do |

## Phạm vi sửa

`app/src/lib/features/wiki-browse/`, `app/src/lib/editor/` (một mục ở menu), `app/src/app/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Dùng ba lệnh `wiki_citation_*` của P-K20. A15, A9 chưa vẽ: ghi Chỗ lệch.
- Xong phần nguồn thì bỏ dấu «chưa có» của `wiki.cite` ở `danh_muc_ma.toml` (phiếu cho phép), ghi phần tư liệu ngoài app là chưa có. Ba lệnh nguồn của P-K20 xét `wiki.prof`, vì màn không tắt riêng được `wiki.cite`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nguồn là sách, trang web.

## Phần 2 · Nguồn của dữ kiện theo Chương

Làm khi [P-K23](P-K23-nguon-cua-du-kien.md) và [P-E44](P-E44-noi-wiki-x-timeline.md) đã gộp; chưa thì nộp Phần 1 trước, Phần 2 ở PR sau.

| # | Tình huống | Được |
|---|---|---|
| 7 | «Gắn làm nguồn…», chọn Hạnh, dữ kiện «cụt hai ngón, từ Chương 12» | gắn được như trường của hồ sơ |
| 8 | Khung Tại mốc của Wiki × Timeline | «Nguồn · Chương 12, đoạn 8», bấm thì mở đúng đoạn, có lối về; «Gỡ nguồn» và «Vẫn đúng» có Hoàn tác, dấu «giá trị đã đổi» về như trước ([P-K23](P-K23-nguon-cua-du-kien.md) ca 4b) |
| 9 | Đoạn nguồn đã đổi; giá trị đã đổi sau khi gắn | nói đúng từng điều, kèm giữ hoặc gỡ |
| 10 | Dữ kiện có hai nguồn | liệt kê cả hai |

- Dùng lệnh nguồn của P-K23, không dùng `wiki_citation_*`. Phạm vi thêm `app/src/lib/features/facts-timeline/`.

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
