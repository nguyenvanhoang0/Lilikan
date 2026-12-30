# P-F38 · «Viết từ ý này»: mở bản thảo mới có sẵn chữ của ý

- **Tạo lúc** 2026-12-30 04:50 (UTC+07:00)
- **Ảnh hưởng đến** Ý tưởng, Soạn thảo.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 22:00. Tách 30/12 từ [P-F12](P-F12-dung-y-cua-thu-vien-trong-truyen.md) theo mô phỏng [#1318](https://github.com/nguyenvanhoang0/Lilikan/pull/1318). TL sửa 30/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0530.md), mục 8, 11.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX, Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-F12](P-F12-dung-y-cua-thu-vien-trong-truyen.md) đã gộp #1364); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F38`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 142–184 | 142–184 | 112 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 73–137 | 73–137 | 209 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 609–665 | 609–665 | 229 |
| 4 | `app/src/app/DocPane.svelte` | dòng 622–659 | 622–659 | 130 |
| 5 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 522–723 | 522–723 | 433 |

## Mục tiêu

Mở ý «Hạnh giấu lá thư trong mái chèo», bấm «Viết từ ý này»: Soạn thảo mở một bản thảo mới có sẵn chữ của ý, con trỏ ở cuối, và ý ghi «Dự định dùng» ở bản thảo đó. Nay phải chép chữ, tạo nháp, dán, rồi gắn lại bằng tay.

## Bất biến

1. Tạo bản thảo, đổ chữ và ghi nơi dùng là **một** giao dịch: có đủ hoặc không có gì.
2. Ý gốc không đổi; sửa bản thảo không sửa ý.
3. Chữ đổ sẵn không tính là chữ gõ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Bấm ở trang Ý tưởng của Truyện, kể cả ý Dùng chung; bấm ở trang của Thư viện | bản thảo trong Truyện đang đứng; bản thảo độc lập ở Thư viện |
| 2 | Ý có tiêu đề; ý không có | tên bản thảo là tiêu đề; để trống tên, danh sách hiện dòng đầu như nay |
| 3 | Ý nhiều đoạn; ở bộ thử lõi có thêm Đậm, Nghiêng | giữ đoạn và định dạng (màn chưa có cách tạo định dạng trong ý) |
| 4 | Bấm lần hai | thêm một bản thảo mới; trang ý nêu ý đang dùng ở mấy bản thảo |
| 5 | Đang có bản thảo trống | không mở lại bản trống để đổ chữ vào |
| 6 | Mất phản hồi, gửi lại cùng `op_id`; ngắt sau khi tạo Doc, sau khi ghi nơi dùng | một bản thảo, một nơi dùng; hoặc không có gì |
| 7 | Kho chỉ đọc; ý đang Lưu trữ | mờ kèm lý do |
| 8 | Mở rồi gõ ngay, Telex | chữ vào cuối bài, không mất từ đầu |
| 9 | Hành trình viết sau đó | số tiếng gõ không gồm chữ đổ sẵn |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/`, `crates/lilikan-core/src/foundation/n3_editor/` (một hàm) và bộ thử; `src-tauri/src/idea.rs`, `main.rs`; `lenh_nen_v0.toml` (một lệnh, phiếu cho phép); `app/src/lib/bridge/`, `app/src/lib/features/ideas/`, `app/src/app/` (mở bản thảo vừa tạo), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- Lệnh `idea_draft_create` nhận phạm vi đích: phạm vi của ý, hoặc một Truyện đang dùng ý; khác thì `input.invalid`. N3 thêm một hàm: tạo Doc trắng rồi ghi nội dung **một lần** trong cùng giao dịch, theo khuôn `create_idea_body`; không đưa nội dung vào bước khởi tạo. Hàm cũ giữ nguyên. `attach_idea_use` tách phần thân để gộp được giao dịch; phần thân nhận trạng thái, ở đây `planned`, vì nay luôn ghi `reference`. Ca 6 kiểm cả trạng thái.
- Con trỏ ở cuối: một yêu cầu dùng một lần khi mở, `DocPane` đặt con trỏ rồi bỏ; không ghi điểm Viết tiếp giả.
- Nút ở trang của ý và ở menu ⋯ của ý trong danh sách. Danh sách chưa có ⋯: phiếu này thêm.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nhiều ý vào một bản thảo; thẻ duyệt nhanh.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, qua lệnh thật ở ca 1, 6.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Dùng chung, sao chép ý ([P-F12](P-F12-dung-y-cua-thu-vien-trong-truyen.md)).

## Bàn giao

Điền trước khi mở PR.
