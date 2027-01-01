# P-F89 · Viết ở khung phụ rồi đưa bản thảo vào Truyện: gõ tiếp được, không mất chữ

- **Tạo lúc** 2026-12-31 14:50 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. [kiểm định mã nguồn 31/12 13:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1348.md), mục 1 và 3. Lỗi có từ #1608 (P-F63): ⋯ nay làm trên bài đang viết, còn `App.svelte` vẫn coi «đang viết» là bài ở địa chỉ. TL sửa 31/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1530.md). TL sửa 1/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1730.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Mô phỏng** miễn (chủ dự án 31/12 22:03) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)
- **Gấp** (1/1): đưa bản thảo vào Truyện lúc đang viết thì mất chữ; phải xong trước beta.

## Mục lục đọc

**2 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F89`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/App.svelte` | dòng 880–1010 | 880–1010 | 629 |
| 2 | `app/src/app/StudioPage.svelte` | dòng 1480–1530 | 1480–1530 | 358 |

## Mục tiêu

Khung Chính là Chương 12, khung phụ là bản thảo «Ý mở đầu» ở Thư viện, đang gõ dở. Chọn ⋯ › «Đưa vào Truyện…»: bản thảo vào Truyện, khung phụ vẫn mở đúng bài, con trỏ còn đó, gõ tiếp được ngay. Nay khung phụ đứng ở «đang tải»; nếu lúc đó còn chữ chưa lưu được thì phần chữ ấy mất.

## Bất biến

1. Không lượt dời nào chạy khi phiên viết của đúng bài đó chưa khép và chữ chưa lưu xong; lưu lỗi thì không dời, chữ còn nguyên.
2. «Bài đang viết» chỉ có một nơi trả lời, cả `App.svelte` lẫn Soạn thảo đọc ở đó.
3. Khung Chính, địa chỉ, điểm Viết tiếp không đổi khi thao tác ở khung phụ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu; chữ gõ trước và sau lượt dời đều trong kho |
| 1b | Tự lưu đang lỗi khi bấm | không dời; báo đúng lý do; chữ còn, «Thử lại» chạy được |
| 2 | «Tạo Chương từ bản thảo…» ở khung phụ, bản thảo của Thư viện | dời vào Truyện rồi **vẫn hỏi** tạo Chương |
| 3 | Mọi lệnh **đang có** trong ⋯ làm trên bài: sao chép, xuất, đưa vào Truyện, tạo Chương, ghi ý | chạy trên đúng bài ở khung đang ghi; mỗi lệnh một ca ở khung phụ |
| 5 | Bài ở khung phụ cũng mở ở một tab khác | cả hai nơi hiện đúng ngữ cảnh mới |
| 6 | Đóng khung phụ ngay sau khi bấm dời | lượt dời xong, không báo lỗi |
| 7 | Mở một Chương 20.000 tiếng | không còn lượt dựng Markdown lúc mở bài: hai mã Truyện, Chương lấy từ `places`, cờ Lưu trữ và **vai của Doc** từ `lib_doc_place_get`; Xuất chỉ bật khi là Doc chính (đứng ở bản dịch thì mờ, như P-G52 ca 10); Markdown chỉ dựng khi bấm Sao chép. Ghi số đo |

## Phạm vi sửa

`app/src/app/` (`App.svelte`, `StudioPage.svelte`, và tệp `.svelte.ts` mới cho phần dời bản thảo), `app/src/lib/features/library/draft-moves.ts`, `app/src/lib/bridge/`, `app/tests/`; `crates/lilikan-core/src/foundation/n2_library/`, `src-tauri/src/library.rs` và dòng `lib_doc_place_get` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm cờ Lưu trữ và vai của Doc, phiếu cho phép); tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Ca 1, 1b làm trước.
- Phần dời bản thảo tách khỏi `App.svelte` sang tệp riêng có bộ thử; không viết lại phần khác của hai tệp lớn.
- [P-F77](P-F77-don-sau-dot-1500.md) hàng 8l cũng thêm trường vào `lib_doc_place_get`; [P-F05](P-F05-menu-tai-lieu-du-lenh.md), [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md) cũng sửa ⋯: bên gộp sau lấy `main`.
- [P-G52](P-G52-xuat-dung-ban-dang-hien.md) đổi đường Xuất: ca 7 không đổi lệnh ở lõi.
- Hoàn tác lượt dời là việc của [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md): phần dời tách ra ở đây phải gọi lại được từ đó.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; hai và ba khung; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** kéo thả bản thảo giữa hai khung.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 1b, 2 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình của ⋯.

## Bàn giao

Điền trước khi mở PR.
