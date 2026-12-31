# P-G75 · Nháp đã ghi ý vẫn đưa được vào Truyện, và ý theo bài khi thành Chương

- **Tạo lúc** 2027-01-01 00:25 (UTC+07:00)
- **Ảnh hưởng đến** Ghi ý, đưa bản thảo vào Truyện, cột Ý tưởng ở Soạn thảo.
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 23:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2318-y-tuong.md), MD-304 (mức đỏ), MD-305, MD-306. Phần [P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md) để lại 22/12, chưa phiếu nào nhận. TL đã đối chiếu `doc_references.rs`, `draft_move.rs`, `draft_moves.rs`, `place.ts`. TL sửa 1/1 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0030.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, M1), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-F38](P-F38-viet-tu-y-nay.md), [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**6 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G75`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/draft_move.rs` | dòng 1–215 | 1–215 | 772 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/draft_moves.rs` | dòng 370–470 | 370–470 | 383 |
| 3 | `crates/lilikan-core/src/contracts/doc_references.rs` | dòng 72–118 | 72–118 | 243 |
| 4 | `crates/lilikan-core/src/modules/m01_idea/placement.rs` | dòng 85–161 | 85–161 | 272 |
| 5 | `src-tauri/src/module_hooks.rs` | dòng 1–60 | 1–60 | 190 |
| 6 | `app/src/lib/features/idea-capture/place.ts` | dòng 1–51 | 1–51 | 211 |

## Mục tiêu

Viết ba tháng trong một nháp rời, dọc đường ghi mười ý. Quyết định đây là Chương 1 của truyện mới: đưa vào Truyện được ngay, mở cột Ý tưởng thấy đủ mười ý. Nay app báo «Bản thảo còn gắn với Ý tưởng nên chưa dời được. Gỡ phần đó trước rồi thử lại.»; gỡ hết ý vẫn bị từ chối, vì phép kiểm đếm cả lượt đã gỡ.

## Bất biến

1. Không ý nào, lượt dùng nào mất hay nhân đôi vì lượt dời; lịch sử dùng, kể cả lượt đã gỡ, đi theo bài.
2. Dời bài và dời lượt dùng nằm trong một giao dịch; Hoàn tác trả lại đủ, kể cả việc Truyện nhận dùng chung ý.
3. Dữ liệu của mô-đun khác thì từ chối như nay.
4. Không ghi lại ngày giờ, trạng thái của ý.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu, dời một bài | — | bài vào Truyện; mười ý còn gắn; Truyện dùng chung các ý của Thư viện đó, như lúc gắn tay |
| 2 | Ý đã gỡ khỏi nháp; ý ở Lưu trữ còn đang gắn, sau đó lấy ra | — | dời được, lịch sử còn; ý lấy ra thì Truyện thấy |
| 3 | Dời 35 nháp một lượt, ba nháp có ý | — | cả lượt chạy |
| 4 | Hoàn tác lượt dời; sau khi dời đã gắn thêm một ý **của Thư viện** | — | về như trước; ý gắn thêm đi theo bài |
| 4b | Như vậy nhưng ý gắn thêm là ý **của Truyện** (ghi ngay trong Soạn thảo) | — | từ chối, nêu tên: «Bản thảo đang gắn ý «lá thư» của Truyện. Gỡ ý đó rồi hoàn tác.» Lượt đã gỡ thì không chặn, ở lại lịch sử của Truyện |
| 4c | Ý vừa được dùng chung nhờ lượt dời, nay đã gắn vào Chương 3; Hoàn tác | — | bài về Thư viện; Truyện vẫn dùng chung ý đó |
| 5 | Truyện nhận đã dùng chung sẵn một ý trong đó | — | không thêm dòng; Hoàn tác không thôi dùng chung |
| 6 | Gửi lại cùng `op_id`; ngắt giữa hai lượt ghi | trước khi chốt | một kết quả; không dời nửa chừng |
| 7 | Ý gắn vào **đoạn** của nháp | — | neo vẫn trỏ đúng đoạn |
| 8 | Tắt Ý tưởng ở Truyện nhận hoặc ở Thư viện | — | vẫn dời được, dữ liệu còn, bật lại thì thấy |
| 9 | Nháp còn gắn mô-đun khác, ví dụ cảnh ở Timeline | — | từ chối như nay, câu báo nêu đúng mô-đun, không nêu Ý tưởng |
| 10 | Bản thảo trong Truyện có sáu ý, bấm «Tạo Chương», mở cột (MD-305) | — | thấy sáu ý, nơi dùng ghi «Chương 7». Nay cột trống |
| 11 | Sau ca 10, gắn lại một ý vào Chương; Hoàn tác «Tạo Chương» | — | nhận lượt đang có, không thành hai nơi dùng; ý vẫn ở bản thảo |
| 12 | Ý gắn vào cảnh «Hạnh tìm thấy lá thư», cảnh có đoạn ở Chương 1; mở Chương 1 (MD-306) | — | cột «Gắn với bản thảo này» có ý đó, dòng phụ «ở cảnh «Hạnh tìm thấy lá thư»». Timeline tắt thì không hiện dòng này |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (điểm nối khi dời bản thảo), `crates/lilikan-core/src/modules/m01_idea/`, `crates/lilikan-core/src/contracts/` (nếu cần cho ca 12) và bộ thử; `src-tauri/src/module_hooks.rs`, `library.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả, phiếu cho phép); `app/src/lib/features/idea-capture/`, `app/src/lib/bridge/` (bộ lệnh mẫu phải từ chối và cho dời như lõi), `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- N2 mở một điểm nối cho lượt dời bản thảo, cùng khuôn `VolumeLifecycleHook`; M1 đăng ký ở `module_hooks.rs`, tự đổi `context_id` của lượt dùng và tự cho Truyện dùng chung. N2 không ghi bảng của M1. Mô-đun đã đăng ký điểm nối thì không còn nằm trong danh sách từ chối.
- **Dùng chung:** ghi cho mọi ý **còn đang gắn**, kể cả ý ở Lưu trữ (`add_shared_ref` nay từ chối ý ở Lưu trữ, cần một lối riêng cho lượt dời). Ý chỉ còn lượt đã gỡ thì không thêm. Hoàn tác chỉ thôi dùng chung khi chính lượt này đã thêm **và** Truyện không còn nơi dùng nào khác.
- Ca 7: lõi chưa có lệnh gắn theo đoạn; bộ thử dựng sẵn dòng có neo, không thêm lệnh.
- Ca 10: lọc theo một Chương thì tính cả ý gắn vào Doc chính của Chương đó. Chỉ đổi cách đọc, không ghi lại dòng nào, để Hoàn tác «Tạo Chương» của [P-G44](P-G44-sao-chep-ban-thao-hoan-tac-tao-chuong.md) không vướng.
- [P-G02](P-G02-tim-y-bang-vai-tu-roi.md) (#1688) đang sửa hàm lọc ý; [P-G44](P-G44-sao-chep-ban-thao-hoan-tac-tao-chuong.md) sửa lượt tạo Chương: bên gộp sau lấy `main`.
- Dấu «Ý đã để dành» ở ⋯ của cảnh trên Timeline: để phiếu Timeline sau. A25, A26 chưa vẽ ca 12: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06.
- **Ngoài miền:** dời dữ liệu của mô-đun khác theo bản thảo; dời bài giữa hai Truyện; theo dõi gieo và thu hoạch.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3, 10, 12 đỏ trước khi sửa; ca 1 qua lệnh thật.
- [ ] Bộ thử của P-A52, P-A97, P-A88 đạt; ca nào đổi kỳ vọng thì kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách gắn ý.

## Bàn giao

Điền trước khi mở PR.
