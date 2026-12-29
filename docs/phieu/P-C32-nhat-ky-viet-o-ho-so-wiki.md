# P-C32 · Nhật ký viết ghi riêng chữ gõ ở hồ sơ Wiki, Sản lượng đọc được hai cách

- **Tạo lúc** 2026-12-29 07:20 (UTC+07:00)
- **Ảnh hưởng đến** Sản lượng của Hành trình viết; bài viết ở hồ sơ ([P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md), [P-E53](P-E53-viet-bai-o-muc-ho-so.md)).
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 07:07: «mục 6 có thể có hai cách xem, xem sản lượng truyện thuần và xem cả khi thêm wiki». TL sửa theo mô phỏng [#1106](https://github.com/nguyenvanhoang0/Lilikan/pull/1106). [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0930.md), mục 10.

- **Làn** C · **Bước** Đợt 3 (7D) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N6), Schema · **Mô phỏng** #1106 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-K07](P-K07-bai-viet-cua-muc-wiki.md) đã gộp #1113) ([P-M95](P-M95-so-tieng-theo-ngay.md) đã gộp #1125); **Mở khóa** [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md), [P-E34](P-E34-noi-san-luong.md)

## Mục lục đọc

**13 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C32`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 60–75 | 60–75 | 83 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 134–150 | 134–150 | 88 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 505–616 | 505–616 | 384 |
| 4 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/storage.rs` | dòng 147–262 | 147–262 | 318 |
| 5 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/storage.rs` | dòng 343–387 | 343–387 | 173 |
| 6 | `src-tauri/src/journal.rs` | dòng 205–285 | 205–285 | 375 |
| 7 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 52–67 | 52–67 | 76 |
| 8 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 303–335 | 303–335 | 140 |
| 9 | `docs/phat-trien/sqlite/journal/nen/0005_n6_tong_phien_theo_pham_vi.sql` | dòng 1–13 | 1–13 | 102 |
| 10 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/storage.rs` | dòng 22–72 | 22–72 | 269 |
| 11 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/storage.rs` | dòng 264–320 | 264–320 | 163 |
| 12 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 304–406 | 304–406 | 313 |
| 13 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 165–180 | 165–180 | 29 |

## Mục tiêu

Sáng nay tác giả gõ 1.000 tiếng ở Chương 12 trong 40 phút, rồi 300 tiếng ở hồ sơ Ông Sáu trong 15 phút. Sản lượng «Truyện»: 1.000 tiếng, 40 phút. Sản lượng «Truyện và Wiki»: 1.300 tiếng, 55 phút. Mục tiêu viết vẫn chỉ thấy 1.000.

## Bất biến

1. **Số cũ không đổi nghĩa.** Mọi bảng và câu đọc đang có vẫn chỉ gồm chữ của bản văn. Phần Wiki ghi ở **bảng mới**, không thêm hàng vào bảng cũ, nên chỗ nào chưa biết tới Wiki thì vẫn đúng.
2. **Phút không lẫn sang nhau.** Rời Chương 12 sang hồ sơ thì quãng của Chương khép như khi đổi Doc; phút ở hồ sơ không cộng vào Chương vừa rời, và ngược lại. Đúng cả khi không có tín hiệu đổi Doc: hai khung cạnh nhau không gửi tín hiệu đó.
3. **Mục tiêu viết, danh sách Phiên, Tiến độ** chỉ đọc phần Truyện, cả hai cách xem.
4. **Hồ sơ của Truyện tính cho Truyện đó và cho cả Thư viện. Hồ sơ Dùng chung chỉ tính cho cả Thư viện,** dù mở từ Truyện nào.
5. **Tắt ghi được tôn trọng:** hồ sơ của Truyện theo cờ của Truyện, hồ sơ Dùng chung theo cờ của Thư viện.
6. **Ghi một lần:** gửi lại cùng `op_id` hay cùng lô không cộng hai lần.
7. **Phút ở hồ sơ ghi khi khép phiên sử dụng,** như phiên viết: đang mở phiên thì có tiếng, chưa có phút. **Phiên đang mở không phải là thiếu căn cứ:** phần Wiki chưa cộng, tổng vẫn có số; chỉ hàng `NULL` do dừng ngang mới làm trống.
8. **Viết hồ sơ xen giữa không cắt phiên viết:** Chương 40 phút, hồ sơ một giờ, Chương 10 phút vẫn là một phiên viết 50 phút, kết thúc ở lượt sửa Chương cuối. Luật rảnh của N6 không đổi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, qua bộ ghi thật | như Mục tiêu |
| 2 | Chương giây 0, hồ sơ giây 10 và 20, Chương giây 30, không có tín hiệu đổi Doc | hồ sơ 10 giây, Chương 0, không phải 30 |
| 3 | Chỉ viết ở hồ sơ, không mở bản văn | Truyện 0 tiếng; Truyện và Wiki có số; không sinh phiên viết nào trong danh sách Phiên |
| 4 | Hồ sơ Dùng chung mở từ Truyện A | Truyện A không đổi ở cả hai cách; cả Thư viện có số ở cách gồm Wiki |
| 5 | Dán 500 tiếng vào hồ sơ | không tính tiếng |
| 6 | Viết ở hồ sơ qua nửa đêm | chia đúng hai ngày |
| 7 | Tắt ghi của Truyện, viết ở hồ sơ của Truyện; ở hồ sơ Dùng chung | không ghi; có ghi |
| 8 | Dừng ngang giữa lúc viết ở hồ sơ, mở lại | tiếng đã ghi còn; phút thiếu căn cứ thì trống, không phải 0 |
| 9 | Lô ghi lỗi rồi thử lại; gửi lại cùng `op_id` | không cộng hai lần |
| 10 | Nhật ký cũ, chưa có bảng mới | hai cách xem bằng nhau |
| 11 | Đọc phạm vi Quyển, Bản thảo độc lập với cách gồm Wiki | `input.invalid`, vì hồ sơ không thuộc hai phạm vi đó |
| 12 | Chương 40 phút, hồ sơ một giờ, Chương 10 phút | một phiên viết 50 phút; hồ sơ 60 phút |
| 13 | Sửa nội dung một ý tưởng (hồi quy) | không vào phần Wiki |
| 14 | Viết Chương 12 bốn mươi phút, rồi đang viết ở hồ sơ, đọc số phút hôm nay | 40 phút, không trống |

## Phạm vi sửa

`docs/phat-trien/sqlite/journal/nen/` (một migration mới, sau [P-C31](P-C31-muc-tieu-chi-tinh-chu-go.md); không làm song song) kèm `so_chu_so_huu.toml`, `du_lieu_mau/journal.sql`, dòng về migration nhật ký ở `docs/phat-trien/sqlite/README.md`; hằng `JOURNAL_MIGRATION_COUNT` ở `n1_vault/storage/tests.rs`; kiểu TS sinh lại; `n6_framework/session_recorder/` và bộ thử; `n3_editor/mod.rs` chỉ để `DocScope` trả thêm cờ «bài của hồ sơ»; `m08_journey/` chỉ để `output_by_day` nhận cách xem; `src-tauri/src/journal.rs`, `journal/worker.rs`, `journey.rs` và bộ thử (ngoài làn C, phiếu cho phép).

## Hợp đồng

- Tách ở `Edit`, **không** thêm biến thể vào `Scope`: bảng cũ chỉ nhận ba phạm vi, lọt vào là hỏng cả lô. Phần Wiki mang Truyện hoặc trống (Dùng chung).
- `DocScope` trả cờ «bài của hồ sơ» đọc theo **chủ** của Doc; chỉ xét loại `body` thì trùng nội dung ý tưởng.
- Hai bảng mới, chủ N6: `act_wiki_counts`, số tiếng theo lô, giữ `txn_kind`, `doc_id`, khóa lô như `act_counts`; `act_wiki_day_totals`, thời lượng theo ngày. Phục hồi sau dừng ngang (`close_interrupted_sessions` nay bỏ qua phiên sử dụng) phải ghi `NULL` cho ngày có tiếng Wiki. Gắn vào **phiên sử dụng**, không vào phiên viết, để danh sách Phiên không đổi. Không lưu quãng chi tiết của hồ sơ.
- `Journey::output_by_day` nhận `include_wiki`. Đúng thì `words`, `minutes` cộng thêm phần Wiki, kèm riêng `wiki_words`, `wiki_minutes` để màn nói rõ. `sessions` là số phiên viết Truyện ở **cả hai** cách. Phút thiếu căn cứ ở một bên thì tổng trống, như luật của P-M95.
- Lệnh `jour_output_get` thêm trường `include_wiki`, mặc định sai.
- Sao lưu nhật ký chép cả tệp nên không cần codec.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06; 366 ngày.
- **Ngoài miền:** mục tiêu riêng cho Wiki; chữ ghi ở ý tưởng, ghi chú, trường của hồ sơ (lưu theo lệnh, không qua trình soạn); tính lại chữ viết trước khi có phiếu này.

## Tiến độ

- [x] Kế hoạch: viết mã ngay theo `lam-tu-dong.md` mục 4, bảng ca ở thân PR
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt, đỏ trước khi sửa; phần `op_id` của ca 9 và ca 10 là hồi quy.
- [x] Bộ thử của bộ ghi phiên, M8 sẵn có đạt, không sửa kỳ vọng.
- [x] Số câu SQL của `output_by_day` không tăng theo số ngày khi bật cách gồm Wiki.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1236 đã duyệt Đạt.

## Không làm

Giao diện ([P-E34](P-E34-noi-san-luong.md)).

## Bàn giao

- **Đã đọc** 13/13 mục phiếu, 12/12 bước bắt đầu, 1/1 Rust, báo cáo mô phỏng #1106. Ngoài mục lục: phần còn lại của `session_recorder/`, `m08_journey/output.rs`, `journal/worker.rs` (đều là chỗ sửa hoặc bên gọi), `m02_wiki/section/body.rs` (chủ của bài).
- **Đã xong** Migration `0007` thêm `act_wiki_counts`, `act_wiki_day_totals`. Bộ ghi tách ở `Edit.place` (`EditPlace::Text`, `EditPlace::Wiki`). `DocScope.is_wiki_body` đọc theo chủ của Doc. `output_by_day` nhận `OutputQuery` có `include_wiki`; `jour_output_get` nhận `include_wiki`, trả thêm `wiki_words`, `wiki_minutes`.
- **Điều cần biết khi dùng (P-E34)** Vắng `include_wiki` thì kết quả y như cũ, không có hai trường Wiki. Có mà thiếu căn cứ phút thì vắng `wiki_minutes`, còn 0 là chưa viết hoặc phiên chưa khép. Quyển và bản thảo độc lập trả `input.invalid`, trường `include_wiki`.
- **Phiên sử dụng dài hơn 4 giờ được**, nên hai bảng mới có chỉ mục theo ngày và Sản lượng đọc thẳng theo ngày, không đi từ phiên gần đó như bảng của bản văn.
- **Kiểm** 24 ca mới (8 ở N6, 13 ở M8, 3 qua adapter) và một đoạn thêm ở ca IPC của Sản lượng. Cài 19 lỗi, bật từng lỗi: lỗi nào cũng đỏ đúng ca (bảng ở PR). Bộ kiểm đầy đủ đạt trên Linux; ba ca `p_c13_…` về chỉ mục chỉ đọc đỏ khi chạy bằng root, đạt bằng người dùng thường.
- **Bộ thử cũ** chỉ đổi cách gọi (`place`, `OutputQuery`), không đổi kỳ vọng. Số bảng nhật ký ở `n1_vault/storage/tests.rs` tăng hai.
- **Còn mở** Màn ở P-E34. Chưa chạy trên Windows, chờ CI.
- **Tiêu hao** Một phiên tự động, không đo được % hạn mức.

**Câu hỏi cho TL**

1. **Ca 14** ghi 40 phút khi đang viết ở hồ sơ. Bất biến 8 giữ phiên viết mở, mà phiên mở thì chưa có phút (luật của P-M95). Vậy chuyển **liền** từ Chương sang hồ sơ thì phút là 0 cho tới khi khép, không phải 40; không trống. Ca 14 được kiểm khi phiên viết đã khép trước. Muốn thấy 40 ngay thì phải ghi phút của phiên đang mở, là đổi luật chung của hai cách xem. Giữ như vậy không?
2. N3 đọc thẳng `wiki_sections`, `wiki_profiles` để biết chủ của Doc, vì phiếu đặt cờ ở `DocScope`. Chỉ đọc, như N1 đang đọc `tr_sources` khi sao lưu. Chấp nhận không?
3. `mo_ta` của `jour_output_get` ở `lenh_nen_v0.toml` chưa nhắc `include_wiki`; tệp này ngoài phạm vi phiếu.

**Đóng phiếu (TL, 30/12):** PR #1236 đã gộp vào `main` qua PR ghép #1263. TL trả lời: câu 1 giữ như mã, phút tính khi khép phiên; câu 2 chấp nhận N3 đọc `wiki_sections`, `wiki_profiles` để đặt cờ; câu 3 đã thêm `include_wiki` vào mô tả lệnh ở [#1263](https://github.com/nguyenvanhoang0/Lilikan/pull/1263).
