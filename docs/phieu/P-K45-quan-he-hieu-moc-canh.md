# P-K45 · Quan hệ hiểu mốc ở giữa Chương: bậc, nơi ở, người giữ đồ tính đúng khi ghi từ một cảnh (lõi)

- **Tạo lúc** 2027-01-02 04:36 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, Hệ bậc và kỹ năng, Nơi chốn, hộp Chia Chương.
- **Bản sửa của** Không có. [đối chiếu mục đích 2/1 4:22](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0422-quan-he.md), MD-397, MD-398, MD-399; [kiểm định mã nguồn 2/1 3:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0348.md), mục 1, 2.

- **Làn** D · **Bước** Đợt 4 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-E38](P-E38-noi-man-quan-he.md), [P-F24](P-F24-nhap-he-bac-va-ky-nang.md), [P-F37](P-F37-giao-do-va-hang-chu-giu-o-luoi.md)

## Mục lục đọc

**6 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K45`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/direct/transfer.rs` | dòng 225–330 | 225–330 | 326 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct/coverage.rs` | dòng 1–46 | 1–46 | 276 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 100–175 | 100–175 | 314 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/places.rs` | dòng 80–140 | 80–140 | 246 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/ranks/read.rs` | dòng 40–110 | 40–110 | 404 |
| 6 | `crates/lilikan-core/src/modules/m03_rel/text_move.rs` | dòng 20–60 | 20–60 | 173 |

## Mục tiêu

Hạnh đột phá Trúc Cơ ở cảnh cuối Chương 31, rời Bến Gió đi Kinh thành ở cảnh hai Chương 9. Hỏi tại Chương 31 thì Hạnh ở Trúc Cơ. Hỏi Bến Gió ở Chương 30 thì không còn Hạnh.

## Bất biến

1. Hỏi tại một **Chương** là tính tới **hết** Chương đó; hỏi tại một **cảnh** là tính tới cảnh đó. Một luật cho bậc, kỹ năng, quan hệ, nơi chốn.
2. Không bao giờ để hai người cùng giữ một món, một người ở hai nơi mà không báo. Chưa chắc thì từ chối hoặc nói chưa rõ, không tự chọn.
3. Timeline bật hay tắt không đổi dữ liệu, và cùng một thao tác không ra hai kết quả chắc chắn khác nhau.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Lên bậc, học kỹ năng ở cảnh hai của Chương; hỏi tại chính Chương đó, tại cảnh một, tại Chương sau | — | đã lên; chưa; đã lên. Nay hỏi tại Chương ra bậc cũ |
| 2 | Hai lần lên bậc trong cùng một Chương | — | tại Chương: lần sau cùng |
| 3 | Hạnh ở Bến Gió từ Chương 1; thêm Kinh thành từ **một cảnh** của Chương 9 | — | từ chối như khi thêm từ Chương 9: kiểm «tối đa một» coi biên ở cảnh như ở Chương chứa cảnh đó. Áp cho «đang ở», «đang giữ», «sở hữu» |
| 4 | Đã kết thúc Bến Gió ở Chương 8, Kinh thành từ một cảnh Chương 9; cây nơi chốn ở Chương 3, 9, 30 | — | Bến Gió; Kinh thành; Kinh thành, đều chắc chắn |
| 5 | Cha Hạnh giữ Lá thư tới hết Chương 8, Ông Sáu từ một cảnh ở Chương 12; chuyển cho Chú Ba từ Chương 5, Timeline **bật** | — | dừng ở Chương 11, như nay |
| 6 | Như ca 5, Timeline **tắt** | — | `uncertain_span`: có lần giữ của bất kỳ ai mà chưa xếp được chỗ thì từ chối, kể cả khi đã biết người đang giữ. Nay Chú Ba giữ chồng lên Ông Sáu, không báo |
| 7 | Cảnh dự kiến chưa có bản văn | — | chưa rõ, như nay |
| 8 | Kho chưa có Chương nào, đã ghi bậc cho 30 người với mốc «chưa biết từ khi nào» | — | `rel_rank_holders_get` để trống mốc: trả đủ người, nghĩa là «trước Chương đầu». `rel_skill_learners_get` của [P-G89](P-G89-ba-cho-nho-timeline-quan-he.md) cũng vậy; lệnh đó chưa có thì bên gộp sau thêm |
| 9 | Số ở lượt xem trước khi chia Chương: có quan hệ đã gỡ, mệnh đề ở Lưu trữ | — | không đếm; lượt chia vẫn dời cả mục đó như nay |
| 10 | Kho cũ đã lỡ có hai nơi cùng lúc vì ca 3 | — | mở được, đọc ra đủ hai nơi, không tự sửa; sửa một trong hai thì được |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` (`direct/`, `ranks/`, `skills/`, `commands/read_models.rs`, `text_move.rs`), `crates/lilikan-core/src/modules/m06_prop/text_move.rs` (chỉ câu đếm), và bộ thử; `src-tauri/src/relation.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mốc không bắt buộc, mô tả; phiếu cho phép); `app/src/lib/bridge/` (cầu mẫu của hai lệnh, nếu có); tệp sinh. Không migration, không lệnh mới, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Một phép tính khoảng dùng chung (`direct/coverage.rs`, kèm mạch kể) cho quan hệ, gia đình, nơi chốn, người giữ; không viết phép thứ hai.
- **Ca 1** thay câu «Chương là đơn vị đầu tiên của nó» ở Bất biến 1 của [P-M54](P-M54-thang-cap-bac.md); ca 19 của phiếu đó vẫn ra Kim Đan.
- [P-G89](P-G89-ba-cho-nho-timeline-quan-he.md), [P-G83](P-G83-qua-doi-thi-con-ho-hang.md) sửa cùng `direct/`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-05; 3.000 Chương, 500 hồ sơ.
- **Ngoài miền:** nhiều nhánh truyện; tự sửa dữ liệu cũ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4, 6, 8 đỏ trước khi sửa; ca 5, 6 chạy cả khi Timeline bật và tắt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn Quan hệ (P-E38), màn Hệ bậc (P-F24).

## Bàn giao

Điền trước khi mở PR.
