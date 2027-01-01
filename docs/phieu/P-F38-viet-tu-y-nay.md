# P-F38 · «Viết từ ý này»: mở bản thảo mới có sẵn chữ của ý

- **Tạo lúc** 2026-12-30 04:50 (UTC+07:00)
- **Ảnh hưởng đến** Ý tưởng, Soạn thảo.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 22:00. Tách 30/12 từ [P-F12](P-F12-dung-y-cua-thu-vien-trong-truyen.md) theo mô phỏng [#1318](https://github.com/nguyenvanhoang0/Lilikan/pull/1318). TL sửa 30/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0530.md), mục 8, 11. TL sửa 31/12 theo mô phỏng [#1537](https://github.com/nguyenvanhoang0/Lilikan/pull/1537). TL chốt 31/12 theo mô phỏng vòng 2 [#1551](https://github.com/nguyenvanhoang0/Lilikan/pull/1551). TL sửa 31/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0430.md). TL sửa 31/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1930.md). TL sửa 1/1 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1330.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX, Hợp đồng · **Mô phỏng** #1551 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-F12](P-F12-dung-y-cua-thu-vien-trong-truyen.md) đã gộp #1364) ([P-G75](P-G75-nhap-co-y-tuong-vao-truyen-duoc.md) đã gộp #1752); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F38`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 617–673 | 617–673 | 261 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 145–185 | 145–185 | 110 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 64–139 | 64–139 | 299 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/body.rs` | dòng 20–72 | 20–72 | 211 |
| 5 | `crates/lilikan-core/src/modules/m01_idea/commands/sharing.rs` | dòng 110–157 | 110–157 | 178 |
| 6 | `app/src/app/DocPane.svelte` | dòng 580–684 | 580–684 | 386 |
| 7 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 90–110 | 90–110 | 99 |
| 8 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 495–560 | 495–560 | 179 |
| 9 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 615–720 | 615–720 | 198 |
| 10 | `app/src/lib/features/ideas/VaultSharing.svelte` | dòng 64–108 | 64–108 | 194 |
| 11 | `app/src/lib/features/ideas/VaultSharing.svelte` | dòng 178–213 | 178–213 | 67 |

## Mục tiêu

Mở ý «Hạnh giấu lá thư trong mái chèo», bấm «Viết từ ý này»: Soạn thảo mở một bản thảo mới có sẵn chữ của ý, con trỏ ở cuối, và ý ghi «Dự định dùng» ở bản thảo đó. Nay phải chép chữ, tạo nháp, dán, rồi gắn lại bằng tay.

## Bất biến

1. Tạo bản thảo, đổ chữ và ghi nơi dùng là **một** giao dịch: có đủ hoặc không có gì.
2. Ý gốc không đổi; sửa bản thảo không sửa ý.
3. Chữ đổ sẵn không tính là chữ gõ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Bấm khi đang lọc một Truyện; khi đang ở Thư viện hay «Tất cả» với ý chưa dùng ở Truyện nào | bản thảo trong Truyện đó; bản thảo ở nơi chứa của ý |
| 1b | Đang ở Thư viện hay «Tất cả», ý Dùng chung đang dùng ở từ một Truyện | hộp chọn nơi viết: Thư viện hoặc một trong các Truyện đó |
| 2 | Ý có tiêu đề; ý không có | tên bản thảo là tiêu đề; để trống tên, danh sách hiện dòng đầu như nay |
| 3 | Ý nhiều đoạn; ở bộ thử lõi có thêm Đậm, Nghiêng | giữ đoạn và định dạng (màn chưa có cách tạo định dạng trong ý) |
| 4 | Bấm lần hai | thêm một bản thảo mới; dòng nơi dùng sẵn có của ý ghi «Dự định dùng: 2» |
| 5 | Đang có bản thảo trống | không mở lại bản trống để đổ chữ vào |
| 6 | Mất phản hồi, gửi lại cùng `op_id`; ngắt sau khi tạo Doc, sau khi ghi nơi dùng | một bản thảo, một nơi dùng; hoặc không có gì |
| 7 | Kho chỉ đọc; ý đang Lưu trữ; tắt Ý tưởng ở nơi nhận; ý cũ chưa có tài liệu | mờ kèm lý do, cả ở ⋯; lõi trả `module.off`, `conflict.state` |
| 8 | Mở rồi gõ ngay, Telex | chữ vào cuối bài, không mất từ đầu |
| 9 | Hành trình viết sau đó | số tiếng gõ không gồm chữ đổ sẵn |
| 8b | Ý còn chữ chưa lưu, kể cả đang ghép Telex; lưu lỗi. Áp cho cả lượt sao chép ở ca 11 | lưu xong rồi mới tạo; lỗi thì không tạo, ở lại và báo như nay |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/`, `crates/lilikan-core/src/foundation/n3_editor/` (một hàm) và bộ thử; `src-tauri/src/idea.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh, phiếu cho phép); `app/src/lib/bridge/`, `app/src/lib/features/ideas/`, `app/src/app/DocPane.svelte`, `app/src/lib/workspace/` (yêu cầu đặt con trỏ một lần), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- Lệnh `idea_draft_create` nhận phạm vi đích: phạm vi của ý, hoặc một Truyện đang dùng ý; khác thì `input.invalid`; phần thân **không** tự thêm Truyện vào danh sách dùng chung như `attach_idea_use` nay làm. `Req` { `op_id`, `idea_id`, `scope_id` }, `Res` { `context_id`, `doc_id`, `use_id` }; kiểm `op_id` **trước** khi tạo hay ghi Doc, để gửi lại sau khi tác giả đã gõ vẫn ra kết quả cũ; cùng `op_id` mà khác ý hay nơi nhận thì `conflict.state`. N3 thêm một hàm: tạo Doc trắng rồi ghi nội dung **một lần** trong cùng giao dịch, loại `prose`: gọi `create_doc` rồi `write_doc`, ngôn ngữ mặc định theo nơi nhận. **Không** dùng `body.rs` (chỉ nhận `body`) và **không** tự sinh `op_id`: mã của Doc suy từ `op_id` của lệnh, nếu không ca 6 tạo hai bản thảo. Hàm cũ giữ nguyên. `attach_idea_use` tách phần thân để gộp được giao dịch; phần thân nhận trạng thái, ở đây `planned`, vì nay luôn ghi `reference`. Ca 6 kiểm cả trạng thái.
- Con trỏ ở cuối: một yêu cầu dùng một lần khi mở, giữ ở `app/src/lib/workspace/` theo { `context_id`, `doc_id` }; màn Ý tưởng ghi rồi mở địa chỉ, `DocPane` lấy ra, đặt con trỏ rồi bỏ; không ghi điểm Viết tiếp giả.
- Nút ở trang của ý và ở menu ⋯ **đầu cột chi tiết** của trang Ý tưởng, không thêm ⋯ vào từng hàng: khung danh sách chung chỉ có ⋯ ở trang đọc, và [P-E61](P-E61-duyet-nhanh-that.md) giữ nguyên menu này.
- Hộp ở ca 1b dùng lại `StoryDialog` của [P-F12](P-F12-dung-y-cua-thu-vien-trong-truyen.md); [P-F16](P-F16-ho-so-dung-chung-vao-truyen.md) đang dời hộp đó ra `ui/overlay/`: bên gộp sau lấy `main`.
- Đoạn ở bản thảo mới nhận ID đoạn **mới**: ý và bản thảo trùng ID đoạn thì phần gắn lại theo đoạn dán đoán sai.
- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nhiều ý vào một bản thảo; thẻ duyệt nhanh.

## Phần 2 · «Sao chép để dùng riêng…» cho cả ý của Truyện

Ý ghi trong «Bến cũ» hóa ra hợp với Truyện khác. Nay mục «Sao chép để dùng riêng…» chỉ có ở ý Dùng chung, nên phải chép chữ bằng tay (MD-196).

| # | Tình huống | Được |
|---|---|---|
| 10 | ⋯ của ý thuộc một Truyện | có «Sao chép để dùng riêng…»; hộp có «Thư viện» đứng đầu, rồi các Truyện khác; Truyện đang chứa ý không có trong danh sách |
| 11 | Sao chép vào Thư viện, vào Truyện khác | một ý mới ở đó, ý cũ còn nguyên; thông báo «Đã sao chép ý vào …» như ý Dùng chung hôm nay, chưa có Hoàn tác: không cần thì Lưu trữ ý mới |
| 12 | Kho chỉ có một Truyện | vẫn chép được vào Thư viện: danh sách đích truyền riêng cho lượt sao chép, không dùng danh sách Truyện của màn |
| 13 | ⋯ của ý thuộc một Truyện | không có «Dùng trong Truyện…»; câu gợi ý ghi «Nơi nhận có bản riêng…», không ghi «Truyện có bản riêng…» |

Dùng đúng lệnh sao chép sẵn có, không sửa lõi. `VaultSharing.svelte` nay chỉ vẽ mục này cho ý Dùng chung và hỏi công cụ như một Truyện: Thư viện thì hỏi theo phạm vi Thư viện.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca, qua lệnh thật ở ca 1, 6.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1895 đã duyệt Đạt.

## Không làm

Dùng chung và sao chép ý Dùng chung ([P-F12](P-F12-dung-y-cua-thu-vien-trong-truyen.md)).

## Bàn giao

- **Đã đọc 11/11.** Đọc thêm: `uses.rs`, `copy.rs`, `m01_idea/mod.rs`, `n3_editor/mod.rs` (phần tạo và ghi Doc), `idea-editor.svelte.ts`, `VaultUses.svelte`, hai cầu mẫu `sample-ideas.ts`, `sample-commands.ts` (chỗ nối lệnh và dựng ca).
- **Đã xong:** lệnh `idea_draft_create`; N3 thêm `create_filled_draft`; nút «Viết từ ý này» và ⋯ ở đầu cột chi tiết; con trỏ ở cuối qua `workspace/caret-request.ts`; Phần 2.
- **Kiểm:** ô Bảng ca → bộ thử, kết quả và các lượt cố ý làm hỏng mã: thân PR. Lõi và cầu mẫu chạy cùng `app/tests/fixtures/p-f38/draft-steps.json`.
- **Chỗ lệch bản sao:** A26 chưa vẽ nút, hộp chọn nơi viết và ⋯ ở cột chi tiết; dựng theo phiếu. Nút đặt ngay dưới ô nội dung. Nợ hình: `docs/phat-trien/no-hinh/P-F38.md`.
- **Chọn cách hẹp:**
  - Ý tưởng tắt ở nơi chứa ý thì lõi cũng trả `module.off`, như mọi lượt ghi nơi dùng.
  - Tiêu đề ý có tab hay xuống dòng thì tên bản thảo thay bằng dấu cách.
  - Mất phản hồi, sửa ý rồi bấm lại là lượt mới: bản thảo mang chữ mới, lượt trước có thể đã để lại một bản.
  - ⋯ của ý Dùng chung có thêm «Dùng trong Truyện…».
- **Sửa kèm:** cột chi tiết dài thì ô Vòng đời bị ép thấp; nay giữ đủ chiều cao.
- **Câu hỏi cho TL:** không có.
- **Còn mở:** ô Người kiểm.
- **Tiêu hao:** một phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 2/1):** PR #1895 đã gộp vào `main` qua PR ghép #1949. Viết từ ý: nháp mới có sẵn ý bên cạnh.
