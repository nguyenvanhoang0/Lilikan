# P-G61 · Tiến độ biết Chương nào đã sửa sau khi đăng, sau khi sẵn sàng; đặt nhãn nhiều Chương một lượt (lõi và lệnh)

- **Tạo lúc** 2026-12-31 09:50 (UTC+07:00)
- **Ảnh hưởng đến** Tiến độ, trang Quyển.
- **Bản sửa của** Không có. [Đối chiếu mục đích 31/12 9:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0912-tien-do-dang.md), MD-250, MD-251, MD-252. TL sửa 31/12 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1030.md). TL sửa 31/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1230.md). TL sửa 1/1 theo mô phỏng [#1709](https://github.com/nguyenvanhoang0/Lilikan/pull/1709). TL sửa 1/1 theo mô phỏng [#1722](https://github.com/nguyenvanhoang0/Lilikan/pull/1722). Hàng 11, 12 từ [đối chiếu mục đích 1/1 10:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1010-tien-do-dang.md). TL sửa 1/1 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1130.md).

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng · **Mô phỏng** #1722 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-G64](P-G64-nhieu-noi-dang-cung-luc.md)

## Mục lục đọc

**8 mục · khoảng 3.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G61`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m09_pub/progress.rs` | dòng 1–161 | 1–161 | 545 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/snapshot.rs` | dòng 28–135 | 28–135 | 488 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/snapshot.rs` | dòng 240–423 | 240–423 | 679 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/chapter_stages.rs` | dòng 1–151 | 1–151 | 484 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/progress_commands.rs` | dòng 1–195 | 1–195 | 641 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 560–590 | 560–590 | 122 |
| 7 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 55–80 | 55–80 | 66 |
| 8 | `crates/lilikan-core/src/modules/m09_pub/batch.rs` | dòng 1–120 | 1–120 | 430 |

## Mục tiêu

Sửa năm Chương đã đăng, rải từ Chương 3 đến 41: lượt đọc Tiến độ trả đúng năm Chương đó là «đã sửa sau khi đăng». Hoàn tác một câu về đúng như bản đã đăng thì Chương đó hết dấu. Đặt «Đã biên tập» cho 16 Chương bằng một lệnh, Hoàn tác trả đúng 16 nhãn cũ.

## Bất biến

1. So **theo nội dung**, không theo giờ hay số lần lưu; bản đem so là bản **đang viết**, không phải bản chính.
2. Hai cờ chỉ để báo: không đổi nhãn, số trong kho, không mở việc. Không biết thì nói không biết, không trả «chưa sửa».
3. Đặt nhãn nhiều Chương là một giao dịch: một Chương không đổi được thì không Chương nào đổi, trừ khi bên gọi đã bỏ nó ra.
4. Không giữ bản sao nào của chữ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Đã đăng v1, đang viết v2 khác v1 | «đã sửa sau khi đăng»; đã có lần đăng v2 thì so với lần gần nhất ở cùng nơi đăng |
| 3 | Lần đăng chưa gắn bản nào; bản đã đăng bị xóa, hay nội dung của nó không còn | cờ là «chưa biết», khác với «chưa sửa» |
| 4 | Xác nhận sẵn sàng rồi viết thêm trong cùng buổi | cờ «đã sửa sau khi xác nhận» đúng; trả kèm giờ lưu và tên của bản đã xác nhận |
| 5 | Chỉ đổi tên Chương, thêm ghi chú; chỉ đổi định dạng (in đậm) | không là sửa chữ; là đã sửa |
| 6 | Hai nơi đăng, một nơi đã có bản mới | cờ theo từng cặp Chương và nơi đăng |
| 7 | Đặt nhãn cho Chương trống, Chương ở Lưu trữ, Chương của Truyện khác | Chương trống chỉ bị chặn với «Xong nháp», «Đã biên tập»; «Dự kiến», «Đang viết» thì được, như lệnh một Chương. Lệnh xem trước trả lý do từng Chương; lệnh ghi từ chối cả lượt nếu còn trong danh sách |
| 7b | Đặt nhãn cho Chương đã đăng | được; dấu «Đã đăng» giữ nguyên |
| 8 | Đặt «Đã biên tập» cho cả lượt, đổi Chương 7 sang «Đang viết», rồi Hoàn tác lượt | `conflict.state`, nêu Chương 7: có nhãn nào đặt sau lượt này, dù khác loại, thì không hoàn tác. Nhãn đặt sau mà chính nó đã được hoàn tác thì không cản |
| 9 | Gửi lại cùng `op_id`, cùng và khác danh sách; kho chỉ đọc | một kết quả; `conflict.state`; `vault.read_only` |
| 9b | Kho cũ chưa có cột mới; sao lưu, phục hồi, nhập gói sau một lượt nhiều Chương | nâng cấp đúng; nhãn và mã lượt còn đủ |
| 10 | 3.000 Chương, 2.000 lần đăng | thời gian đọc không quá 1,2 lần nay; số câu SQL không theo số Chương |
| 11 | Đăng lại 30 Chương đã sửa (MD-349) | `pub_record_add_many` nhận thêm cờ «bản cập nhật»: loại lần đăng vẫn là `publish`, không phải `republish`; chỉ nhận Chương **đã có** lần đăng ở nơi đó, Chương chưa đăng thì trả như lý do bị bỏ. Vắng cờ thì như nay |
| 12 | Hỏi các lần lưu của Chương vừa nhập, đã sửa ngay trong tối nhập (MD-350) | mốc `import` (bộ thử tự dựng, không chờ [P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md)) luôn có trong kết quả, kèm dấu để màn ghi «Nhập từ …»; nay bị buổi viết sau đó che mất |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/`, `crates/lilikan-core/src/foundation/n2_library/` (nhãn tiến độ) và bộ thử; `src-tauri/src/` (ba lệnh); `crates/lilikan-core/src/foundation/n4_versions/session_saves.rs` (ca 12); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `pub_story_progress_get`, `pub_record_add_many`, ba lệnh ở Hợp đồng, phiếu cho phép); `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Một migration của N2 ở `docs/phat-trien/sqlite/workspace/nen/` (số kế trong khoảng của N2, phiếu cho phép) thêm `batch_id` vào `work_progress`, và cột đó trong phần gói (`n1_vault/package/snapshot.rs`, `import/records.rs`). `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (một khóa). P-F71 (#1570) sửa cùng các tệp tiến độ, đang vào `main` ở #1680: bắt đầu sau đó.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `pub_story_progress_get` trả thêm `chapter_targets`: mỗi phần tử một cặp { `chapter_id`, `target_id` (trống khi `lib.pub` tắt), `edited_after_published`, `edited_after_ready`, `ready_saved_utc_ms?`, `ready_version_no?`, `ready_version_label?` }; mỗi cờ ba giá trị `yes`, `no`, `unknown`. So bằng `content_key` sẵn có. Đừng dùng `latest_main_writes`: hàm đó theo bản chính.
- `lib_progress_confirm_many_preview` { `context_id`, `chapter_ids`, `stage_code` }: lý do từng Chương không đổi được; chỉ đọc.
- Nhãn gắn vào mốc mới nhất của bản **đang viết**, như lệnh một Chương và A26. Cả lượt mang một `batch_id`, theo cách P-G22 đã làm với `pub_records`; `structure_ops` không nhận loại lượt mới.
- `lib_progress_confirm_many` { `op_id`, `context_id`, `chapter_ids`, `stage_code` } và `lib_progress_confirm_many_undo` { `target_op_id` }, cùng luật với lệnh một Chương: hoàn tác lần hai trả kết quả đã hoàn tác, nên không cần `op_id`, theo tiền lệ `lib_progress_undo`. Gửi lại lệnh ghi với `op_id` của lượt đã hoàn tác: cùng danh sách thì trả kết quả cũ, không ghi lại; khác danh sách thì `conflict.state`. Chỉ nhận `planned`, `writing`, `draft_done`, `edited`; nhãn khác thì `input.invalid`.
- Trần 300 là khóa mới ở `[thu_vien]` của `tham_so_mac_dinh.toml`, cạnh `ban_thao_doi_moi_luot`. Ngôn ngữ của nhãn lấy theo Doc chính của từng Chương, không có thì theo Truyện.
- `batch_id` trống thì **không ghi khóa đó** vào gói, để bản app cũ còn đọc được; theo cách `m09_pub/codec.rs` đã làm.
- Màn ở [P-F57](P-F57-ghi-lan-dang-dung-ban.md) và [P-E91](P-E91-sap-lai-trang-quyen.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** xác nhận sẵn sàng đăng nhiều Chương; xóa một đoạn rồi gõ lại đúng chữ cũ (đoạn có mã mới nên vẫn báo đã sửa); so với chữ trên trang web.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 4 đỏ trước khi sửa.
- [x] Bộ thử của P-G22, P-M50, P-B88 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1848 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

- **Đã đọc** 8/8. Đọc thêm: `progress.rs` của N2, `marks.rs`, `records.rs`, `summary.rs` của M9 và `reconcile.rs` của N1, vì phiếu sửa hoặc phải nối đúng vào đó.
- **Đã xong:** `pub_story_progress_get` trả `chapter_targets` và dấu `imported` ở `saves`; `pub_record_add_many` nhận `is_update`; ba lệnh `lib_progress_confirm_many_preview`, `_many`, `_many_undo`; migration `0022_n2_luot_dat_nhan.sql`; cầu mẫu có đủ các lệnh và trường này cho [P-F57](P-F57-ghi-lan-dang-dung-ban.md), [P-E91](P-E91-sap-lai-trang-quyen.md).
- **Ca mới:** bảng «ô Bảng ca → bộ thử» ở thân PR. 13 ca đỏ trên mã cũ, ca 7b là hồi quy; ca của ba lệnh mới không chạy được trên mã cũ vì chưa có lệnh.
- **Ngoài Phạm vi sửa:** `n1_vault/import/reconcile.rs` thêm một dòng đổi mã lượt khi nhập thành bản sao, nếu không Hoàn tác ở bản gốc sẽ kéo theo bản sao. `du_lieu_mau/workspace.sql` và `story_copy.rs` chèn hàng theo vị trí cột nên phải sửa theo cột mới. `import/records.rs` không phải sửa: nó đọc cột từ lược đồ. `StoryProgress.svelte` thêm một dòng `chapter_targets: []` cho khung trống, không đổi hiển thị.
- **Migration:** số 0022 vì 0021 đang ở #1823. Hai tệp không chạm chung bảng nên chạy thứ tự nào cũng được.
- **Số đo** (máy thử, bản chưa tối ưu, 3.000 Chương, 3.000 lần đăng, 45.000 bản lưu): đọc trang 6,8 đến 7,0 giây trước, 7,0 đến 7,1 giây sau. Đặt nhãn 300 Chương 65 ms, hoàn tác 85 ms.

**Câu hỏi cho TL** (đã chọn cách hẹp nhất):

1. Sau lượt đặt nhãn mà xác nhận Sẵn sàng đăng hoặc ghi lần đăng thì có cản Hoàn tác lượt không? Đang chọn: không, chỉ bốn mức viết cản, vì hai mốc đăng là dấu riêng.
2. Chương chưa đăng, đã gỡ, hoặc chưa xác nhận sẵn sàng thì cờ tương ứng là `no`. Chương không có lần đăng còn hiệu lực lẫn mốc sẵn sàng thì không có phần tử nào. Có cần giá trị riêng không?
3. Lý do vướng là `empty`, `archived`, `missing`, `newer_stage`, đặt theo cách `lib_drafts_move` đã làm.

**Tiêu hao:** một phiên; không đo được hạn mức.

**Đóng phiếu (TL, 2/1):** PR #1848 đã gộp vào `main` qua PR ghép #1902. Chương đã đăng rồi sửa tiếp thì có dấu. Hai mục Nên sửa sang P-C50.
