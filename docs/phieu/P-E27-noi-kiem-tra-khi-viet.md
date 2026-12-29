# P-E27 · Kiểm tra trong lúc viết chạy trên bản văn thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** cột Kiểm tra của Soạn thảo.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0930.md), mục 4. [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 2 (TL 29/12). TL sửa 29/12 23:55 theo [đối chiếu mục đích 23:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2315-ten-trong-ban-van.md), MD-39, và [đối chiếu giao diện 23:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2311-viet-tiep.md), HD-72.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B98](P-B98-kiem-tra-trong-luc-viet.md), [P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md) đã gộp) ([P-A78](P-A78-luu-dieu-da-bo-qua-khi-kiem-tra.md) đã gộp #1123) ([P-B48](P-B48-noi-timeline-canh.md) đã gộp #1137); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E27`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/writing-checks/WritingChecks.svelte` | dòng 1–90 | 1–90 | 324 |
| 2 | `app/src/lib/features/writing-checks/live-text.ts` | dòng 1–40 | 1–40 | 201 |
| 3 | `app/src/lib/features/writing-checks/check-book.ts` | dòng 1–60 | 1–60 | 225 |
| 4 | `app/src/lib/features/writing-checks/wiki.ts` | dòng 1–40 | 1–40 | 165 |
| 5 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 96–112 | 96–112 | 67 |
| 6 | `app/src/lib/features/writing-checks/names.ts` | dòng 1–90 | 1–90 | 431 |

## Mục tiêu

Tác giả gõ Chương 12, cột Kiểm tra báo từ «bỗng» lặp năm lần trong 100 tiếng. Bấm dòng đó, chữ được tô, con trỏ ở lại cột. Bấm Bỏ qua, mở lại app vẫn không báo lại chỗ đó.

## Phạm vi sửa

`app/src/lib/features/writing-checks/`, chỗ gắn cột ở `features/tool-rail/`, `app/src/lib/bridge/`, `app/tests/writing-checks.spec.js`, `app/src/app/StudioStatus.svelte` (nối mục Số tiếng). Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Nguồn chữ là bản văn của khung đang sửa, tính sau khi ngừng gõ; không chặn gõ. Ngưỡng theo ngôn ngữ của Doc từ `PARAMS.kiem_tra`, như [P-B98](P-B98-kiem-tra-trong-luc-viet.md): chưa có cấu hình ngưỡng theo Truyện.
- Tên Wiki đọc qua `wiki_profile_list` **tới hết trang** (mặc định 50, tối đa 500 mỗi trang), giữ lại, đọc lại khi hồ sơ đổi; Wiki tắt thì ẩn nhóm đó. **Tên có chữ hoa chỉ khớp chữ viết hoa**, trừ tiếng đầu của tên từ hai tiếng («ông Sáu» vẫn khớp), như [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md); chỗ viết thường là từ thường khi tìm từ lặp. Nay `names.ts` đếm «ngày mai» là Mai. Số ghi «8 chỗ khớp tên», không ghi «Hạnh × 8». Nút «Mở» hồ sơ mở trang của [P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md).
- Kho chỉ đọc: «Bỏ qua» và «Gắn» mờ, cùng câu giải thích (chốt 28/12 08:12).
- «Gắn» tên vào hồ sơ cần lệnh liên kết tên ([P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md)); chưa có thì không hiện nút.
- Điều đã bỏ qua đọc, ghi qua lệnh của [P-A78](P-A78-luu-dieu-da-bo-qua-khi-kiem-tra.md), thay phần giữ trong bộ nhớ của `CheckBook`. «Bỏ qua», «Báo lại» chỉ báo xong **sau khi lệnh trả về**, lỗi thì chỗ đó hiện lại kèm Thử lại; thứ tự và mục ẩn vẫn là thiết lập máy.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Chương 20.000 tiếng.
- **Ngoài miền:** kiểm tra cả Truyện; gợi ý bằng AI.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Truyện 600 hồ sơ: tên của hồ sơ thứ 600 vào Từ khóa Wiki, không bị báo là từ lặp. Bỏ qua khi `db.busy`: có báo lỗi, mở lại app vẫn đúng.
- [ ] Hồ sơ «Mai», «Ông Sáu» (tên khác «Sáu»): «Sáng mai… Mai kia… Ngày mai, mai mốt…» cho 1 chỗ và «mai» vẫn bị báo lặp; «Sáu giờ sáng, sáu chiếc ghe» chỉ còn chỗ viết hoa. Ca đỏ trước ở `checks.test.js`.
- [ ] «Số tiếng» trên thanh trạng thái mở cột Kiểm tra.
- [ ] Đi hết Mục tiêu, đang ghép Telex không nháy kết quả.
- [ ] Chuyển khung, chuyển Chương: kết quả theo đúng Doc.
- [ ] 20.000 tiếng: gõ không trễ thấy rõ; ghi số đo.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Luật kiểm tra mới; sửa chữ thay tác giả.

## Bàn giao

Điền trước khi mở PR.
