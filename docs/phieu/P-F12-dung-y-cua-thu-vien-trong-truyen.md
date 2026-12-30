# P-F12 · Ý ở Thư viện đưa vào Truyện được, và gắn được vào nháp rời

- **Tạo lúc** 2026-12-29 21:50 (UTC+07:00)
- **Ảnh hưởng đến** trang Ý tưởng.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2112-y-tuong.md), MD-26, MD-27. Lõi đã đủ `share_idea`, `unshare_idea`, `copy_idea`, chưa có lệnh nào. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 2. TL sửa và tách 30/12 theo mô phỏng [#1318](https://github.com/nguyenvanhoang0/Lilikan/pull/1318): «Viết từ ý này» sang P-F38. TL chốt 30/12 theo mô phỏng vòng 2 [#1338](https://github.com/nguyenvanhoang0/Lilikan/pull/1338).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Mô phỏng** #1338 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-E06](P-E06-noi-dung-va-the-y-tuong.md) đã gộp); **Mở khóa** [P-F38](P-F38-viet-tu-y-nay.md)

## Mục lục đọc

**13 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F12`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/copy.rs` | dòng 1–118 | 1–118 | 389 |
| 2 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 667–768 | 667–768 | 231 |
| 3 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 578–620 | 578–620 | 909 |
| 4 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 112–126 | 112–126 | 48 |
| 5 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 372–376 | 372–376 | 63 |
| 6 | `crates/lilikan-core/src/modules/m01_idea/search.rs` | dòng 184–255 | 184–255 | 231 |
| 7 | `crates/lilikan-core/src/modules/m01_idea/commands.rs` | dòng 44–59 | 44–59 | 69 |
| 8 | `crates/lilikan-core/src/modules/m01_idea/commands.rs` | dòng 248–268 | 248–268 | 58 |
| 9 | `app/src/lib/features/ideas/use-targets.ts` | dòng 102–131 | 102–131 | 89 |
| 10 | `app/src/lib/features/ideas/AttachDialog.svelte` | dòng 1–90 | 1–90 | 411 |
| 11 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 578–622 | 578–622 | 80 |
| 12 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 62–137 | 62–137 | 283 |
| 13 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 275–310 | 275–310 | 106 |

## Mục tiêu

Tác giả ghi 40 ý ở Thư viện rồi mới tạo «Mùa gió chướng». Mở một ý, chọn «Dùng trong Truyện…»: ý hiện trong Truyện, vẫn một bản. «Sao chép để dùng riêng…» thì Truyện có bản của nó, giữ thẻ và ghi nguồn. Gắn một câu thoại vào hai nháp rời cũng được.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Dùng trong Truyện, kể cả Truyện chưa có Chương | hiện ở Ý tưởng của Truyện, có nhãn «Dùng chung»; sửa ở đâu cũng là một bản |
| 2 | Thôi dùng trong Truyện | mất ở Truyện, ý và các nơi dùng đã ghi còn; ý còn gắn ở Truyện đó thì hộp nói «Ý còn gắn ở 2 chỗ trong Truyện này.», vẫn cho thôi, có Hoàn tác; gắn thêm vào chỗ khác của Truyện, hay lấy lại nơi dùng, thì ý hiện lại trong Truyện và màn báo một câu (lõi làm vậy từ P-M61, giữ) |
| 3 | Sao chép để dùng riêng | bản mới trong Truyện, có thẻ, có «Sao chép từ…»; sửa bản này không đổi bản kia |
| 4 | Ý đã dùng ở Truyện đó; ý đang Lưu trữ | mục mờ kèm lý do |
| 5 | Gắn nơi dùng cho ý Thư viện | danh sách có «Bản thảo ở Thư viện» lên đầu, tìm được theo tên **và** theo dòng đầu, kể cả nháp có tên |
| 6 | Đánh dấu đã dùng ở nháp A, dự định ở nháp B | hai nơi dùng riêng |
| 7 | Mất phản hồi, gửi lại cùng `op_id` | một bản sao, một quan hệ |
| 8 | Kho chỉ đọc; Ý tưởng tắt ở Truyện đích | mờ kèm lý do; `module.off` có câu |
| 8b | Tìm ở Ý tưởng của Truyện theo tiêu đề, thẻ, chữ trong thân của ý Dùng chung | ra ý đó, có nhãn, kể cả khi Ý tưởng tắt ở Thư viện mà bật ở Truyện; ý Thư viện mà Truyện không dùng thì không ra |

## Phạm vi sửa

`src-tauri/src/idea.rs`, `main.rs` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh, phiếu cho phép); `app/src/lib/bridge/`, `app/src/lib/features/ideas/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. `crates/lilikan-core/src/modules/m01_idea/` (`copy.rs`, `commands.rs`, `search.rs`) và bộ thử, đúng ba chỗ ở Hợp đồng.

## Hợp đồng

- Ô tìm của Truyện nay chỉ tìm ý do Truyện sở hữu (`scoped_hits`, `m01_idea/search.rs`), nên ý Dùng chung có trong danh sách mà gõ tên thì biến mất. Phiếu này được sửa tệp đó: tìm thêm ở ngữ cảnh Thư viện, chỉ giữ ý Truyện đang dùng.
- Ba lệnh `idea_share`, `idea_unshare`, `idea_copy`, gọi ca dùng sẵn có. `share_idea` nay không xét công cụ ở Truyện đích (mô phỏng: tắt mà vẫn ghi): thêm phép kiểm, trả `module.off` như `copy_idea`.
- `idea_get` trả thêm `copied_from` (ID, tên ý nguồn, lấy như danh sách: tiêu đề, trống thì dòng đầu; tên trống **chỉ** khi nguồn đã mất; đọc bằng `list_provenance`, chỉ xét dấu loại `copy`) và `used_in` (ID, tên các Truyện đang dùng, đọc bằng `list_using_scopes`, bỏ Truyện ở Lưu trữ). `idea_get` phải mở bằng `read_transaction`.
- `idea_share`, `idea_unshare` có `op_id` theo quy ước nhưng không lưu, vì gửi lại cho cùng kết quả; `idea_copy` dùng `op_id` làm ID bản mới.
- Câu tìm ý theo **thân** bài cũng lọc theo phạm vi sở hữu (`search.rs`, khoảng dòng 231): quên câu này thì ca 8b vẫn ra 0. Danh sách không cần hai trường này.
- Danh sách nháp đọc bằng `lib_draft_list`. Hộp chọn Truyện là một hộp nhỏ mới ở `features/ideas/`, dùng cho cả «Dùng trong Truyện…» và «Sao chép để dùng riêng…».
- Nên nhận sau khi [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md) (#1313) gộp: phiếu đó đang sửa cùng hộp gắn.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** «Viết từ ý này» ([P-F38](P-F38-viet-tu-y-nay.md)); đặt ý theo Quyển; chọn nhiều ý để viết một lượt.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 5 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách tìm ý (Phần 2 của [P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md)).

## Bàn giao

Điền trước khi mở PR.
