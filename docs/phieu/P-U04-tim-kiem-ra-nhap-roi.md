# P-U04 · Tìm kiếm ra cả nháp rời, nói là Chương mấy, và nhớ nơi đã chọn

- **Tạo lúc** 2027-01-02 09:56 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm, người thử bản beta.
- **Bản sửa của** Không có. [đối chiếu mục đích 2/1 9:22](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0922-tim-kiem.md), MD-417 đến MD-419.

- **Làn** C · **Bước** Đợt 5 (trước beta) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**6 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U04`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n5_search/matches.rs` | dòng 150–212 | 150–212 | 267 |
| 2 | `crates/lilikan-core/src/foundation/n5_search/matches.rs` | dòng 308–350 | 308–350 | 236 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 118–145 | 118–145 | 113 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/tests/projectors/sources.rs` | dòng 255–300 | 255–300 | 162 |
| 5 | `app/src/lib/features/search/results.ts` | dòng 90–175 | 90–175 | 297 |
| 6 | `app/src/lib/features/search/scopes.ts` | dòng 1–41 | 1–41 | 195 |

- **Gấp** (TL 2/1): nháp viết ở lần mở app đầu tiên tìm không ra, mà màn nói đã tìm đủ.

## Mục tiêu

Lần đầu mở app, bấm «Tạo nháp», viết sáu cảnh rời. Tìm «đò lật»: ra đúng nháp có câu đó. Nay ra «Không có đoạn hay hồ sơ nào khớp», cạnh câu «Chỉ mục đã cập nhật», nên tác giả tin cảnh đó đã mất.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Nháp rời ở Thư viện; nháp nằm thẳng trong Truyện, ngoài Quyển; nháp trong Quyển; nháp rời đã «Dời vào Truyện…» | cả bốn ra, tìm theo chữ và theo tên; đếm là bản thảo |
| 2 | Chỉ lọc «Bản thảo»; chỉ lọc «Chương»; một Truyện nhiều Chương ít nháp và ngược lại | đúng loại, đúng số; ca 1 vẫn đủ. Danh sách lọc trước (`matches.rs`, `doc_placements`) cũng phải sửa |
| 3 | Nháp ở Lưu trữ; Doc của Ý tưởng, Wiki | không thành bản thảo; như nay |
| 4 | Mở nháp từ kết quả | đúng bài, đúng đoạn |
| 5 | Kho đã có từ trước | ra ngay, không phải dựng lại chỉ mục |
| 6 | Chương chưa đặt tên khớp; Chương có tên (MD-418) | mọi chỗ nêu Chương (dòng kết quả, dòng khớp tên, Xem nhanh, dải mật độ, «Chỉ Chương này») ghi như nút quay lại: «Chương 41 · Chương chưa đặt tên», «Chương 44 · Bến thứ 44». Nay dòng trống trơn |
| 7 | Đang ở một nháp rời, chọn «Thư viện · Bản thảo độc lập», về bài, mở lại Tìm kiếm (MD-419) | vẫn là Thư viện, tới khi chọn khác hoặc đóng app; chưa chọn lần nào thì là nháp đang mở, như nay |
| 8 | Phạm vi «Nháp», bài không thuộc Truyện nào, không có kết quả | nút «Tìm trong mọi bản thảo độc lập»; không có «Tìm trong cả Truyện», vì nút đó nhảy sang một Truyện không liên quan |
| 9 | Kho cỡ lớn | thời gian tìm không tăng quá 10%; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` và bộ thử; `app/src/lib/features/search/`, `app/src/app/App.svelte` (ca 7), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration, không lệnh mới.

## Hợp đồng

- Là bản thảo khi bài là `prose` và không thuộc Chương nào, **cùng luật với danh sách bản thảo** (`n2_library/drafts.rs`); không đòi có hàng ở `doc_placements`.
- Ca thử tạo nháp bằng `ed_doc_create`. Ca mẫu cũ tự thêm hàng vị trí nên che mất lỗi: sửa ca đó.
- Làm **hai commit**: lõi (ca 1 đến 5, 9) rồi màn (ca 6 đến 8).
- [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md) (#1924) đang sửa cùng chỗ nhớ nơi tìm và nút ở màn trống; [P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md) sửa `matches.rs`; [P-G99](P-G99-tim-kiem-khop-ten-khong-che-ket-qua.md) sửa dòng kết quả: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; 3.000 Chương, 500 nháp.
- **Ngoài miền:** tìm trong mọi Truyện cùng lúc; tìm trong Lưu trữ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa, trên kho tạo bằng lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** tạo nháp rời rồi tìm lại trên Windows.

## Không làm

Đếm đủ và tải trang kế ([P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md)).

## Bàn giao

Điền trước khi mở PR.
