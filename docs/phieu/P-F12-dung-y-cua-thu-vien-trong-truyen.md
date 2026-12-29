# P-F12 · Ý ở Thư viện đưa vào Truyện được, và gắn được vào nháp rời

- **Tạo lúc** 2026-12-29 21:50 (UTC+07:00)
- **Ảnh hưởng đến** trang Ý tưởng.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2112-y-tuong.md), MD-26, MD-27. Lõi đã đủ `share_idea`, `unshare_idea`, `copy_idea`, chưa có lệnh nào. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 2.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E06](P-E06-noi-dung-va-the-y-tuong.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F12`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/copy.rs` | dòng 1–118 | 1–118 | 389 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 275–310 | 275–310 | 106 |
| 3 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 667–768 | 667–768 | 231 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 578–620 | 578–620 | 909 |
| 5 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 112–126 | 112–126 | 48 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 609–665 | 609–665 | 229 |
| 7 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 372–376 | 372–376 | 63 |

## Mục tiêu

Tác giả ghi 40 ý ở Thư viện rồi mới tạo «Mùa gió chướng». Mở một ý, chọn «Dùng trong Truyện…»: ý hiện trong Truyện, vẫn một bản. «Sao chép để dùng riêng…» thì Truyện có bản của nó, giữ thẻ và ghi nguồn. Gắn một câu thoại vào hai nháp rời cũng được.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Dùng trong Truyện, kể cả Truyện chưa có Chương | hiện ở Ý tưởng của Truyện, có nhãn «Dùng chung»; sửa ở đâu cũng là một bản |
| 2 | Thôi dùng trong Truyện | mất ở Truyện, ý và các nơi dùng đã ghi còn |
| 3 | Sao chép để dùng riêng | bản mới trong Truyện, có thẻ, có «Sao chép từ…»; sửa bản này không đổi bản kia |
| 4 | Ý đã dùng ở Truyện đó; ý đang Lưu trữ | mục mờ kèm lý do |
| 5 | Gắn nơi dùng cho ý Thư viện | danh sách có «Bản thảo ở Thư viện» lên đầu, tìm được theo tên và dòng đầu |
| 6 | Đánh dấu đã dùng ở nháp A, dự định ở nháp B | hai nơi dùng riêng |
| 7 | Mất phản hồi, gửi lại cùng `op_id` | một bản sao, một quan hệ |
| 8 | Kho chỉ đọc; Ý tưởng tắt ở Truyện đích | mờ kèm lý do; `module.off` có câu |
| 8b | Tìm ở Ý tưởng của Truyện theo tiêu đề, thẻ, chữ trong thân của ý Dùng chung | ra ý đó, có nhãn; ý Thư viện mà Truyện không dùng thì không ra |

## Phạm vi sửa

`src-tauri/src/ideas.rs` (hoặc tệp lệnh Ý tưởng hiện có) và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh, phiếu cho phép); `app/src/lib/bridge/`, `app/src/lib/features/ideas/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. `crates/lilikan-core/src/modules/m01_idea/search.rs`. Ngoài ra Phần 1 không đổi lõi, trừ khi thiếu biên nhận `op_id`: nêu ở PR.

## Hợp đồng

- Ô tìm của Truyện nay chỉ tìm ý do Truyện sở hữu (`scoped_hits`, `m01_idea/search.rs`), nên ý Dùng chung có trong danh sách mà gõ tên thì biến mất. Phiếu này được sửa tệp đó: tìm thêm ở ngữ cảnh Thư viện, chỉ giữ ý Truyện đang dùng.
- Ba lệnh `idea_share`, `idea_unshare`, `idea_copy`, gọi thẳng ca dùng sẵn có.
- Danh sách nháp đọc bằng `lib_draft_list`. Hộp chọn Truyện dùng lại hộp của trang Ý tưởng.
- [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md) cũng sửa hộp gắn nơi dùng: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đặt ý theo Quyển; chọn nhiều ý để viết một lượt.

## Phần 2 · «Viết từ ý này» (chủ dự án chốt 29/12 22:00)

Mở ý «Hạnh giấu lá thư trong mái chèo», bấm «Viết từ ý này»: Soạn thảo mở một bản thảo mới có sẵn chữ của ý, con trỏ ở cuối, và ý ghi «Dự định dùng» ở bản thảo đó. Nay phải chép chữ, tạo nháp, dán, rồi gắn lại bằng tay.

| # | Tình huống | Được |
|---|---|---|
| 9 | Ý của Truyện | bản thảo trong Truyện đó; ý ở Thư viện thì bản thảo độc lập ở Thư viện |
| 10 | Ý có tiêu đề; ý không có | tên bản thảo là tiêu đề; để trống tên, danh sách hiện dòng đầu như nay |
| 11 | Ý nhiều đoạn, có Đậm, Nghiêng | giữ đoạn và định dạng; ý gốc không đổi, sửa bản thảo không sửa ý |
| 12 | Bấm lần hai | thêm một bản thảo mới; trang ý nêu ý đang dùng ở mấy bản thảo |
| 13 | Đang có bản thảo trống | không mở lại bản trống để đổ chữ vào |
| 14 | Mất phản hồi, gửi lại cùng `op_id`; lỗi giữa chừng | một bản thảo, một nơi dùng; hoặc không có gì |
| 15 | Kho chỉ đọc; ý đang Lưu trữ | mờ kèm lý do |
| 16 | Hành trình viết | chữ đổ sẵn không tính là chữ gõ |

- Một lệnh mới `idea_draft_create`: M1 gọi ca dùng của N3 để tạo Doc **kèm nội dung đầu** rồi ghi nơi dùng `planned`, cùng một giao dịch. N3 nay chỉ tạo Doc trắng: thêm một hàm nhận nội dung, giữ hàm cũ nguyên.
- Nút nằm ở trang của ý và ở menu ⋯ của ý trong danh sách; không thêm vào thẻ duyệt.
- Phạm vi thêm: `crates/lilikan-core/src/modules/m01_idea/`, `crates/lilikan-core/src/foundation/n3_editor/` (một hàm) và bộ thử; `lenh_nen_v0.toml` (thêm một dòng, phiếu cho phép); `app/src/app/` (mở bản thảo vừa tạo).
- Nghiệm thu thêm: ca 9 đến 16; ca 14 ngắt sau khi tạo Doc và sau khi ghi nơi dùng.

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
