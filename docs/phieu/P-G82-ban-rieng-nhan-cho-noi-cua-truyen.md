# P-G82 · Sao chép hồ sơ Dùng chung để chỉnh riêng: các tên đã nối trong Truyện chuyển sang bản riêng (lõi và lệnh)

- **Tạo lúc** 2027-01-01 07:45 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, tên trong bài, mọi hộp có «Sao chép để chỉnh riêng».
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 07:20, câu 47 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). MD-308.

- **Làn** D · **Bước** Đợt 4 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-F16](P-F16-ho-so-dung-chung-vao-truyen.md) đã gộp) ([P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md) đã gộp); **Mở khóa** [P-E38](P-E38-noi-man-quan-he.md)

## Mục lục đọc

**6 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G82`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/copy.rs` | dòng 66–215 | 66–215 | 565 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/scope.rs` | dòng 28–164 | 28–164 | 615 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/commands/sharing.rs` | dòng 80–185 | 80–185 | 397 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 82–130 | 82–130 | 222 |
| 5 | `docs/phat-trien/sqlite/workspace/m02_wiki/0006_tu_choi_lien_ket_khong_ho_so.sql` | dòng 1–33 | 1–33 | 193 |
| 6 | `docs/phieu/P-F16-ho-so-dung-chung-vao-truyen.md` | dòng 60–80 | 60–80 | 159 |

## Mục tiêu

«Ông Sáu» ở Dùng chung, Truyện Mùa gió chướng đang dùng, 42 chỗ trong bài đã nối với ông. Tác giả cần ghi quan hệ cho Ông Sáu nên bấm «Sao chép để chỉnh riêng»: Truyện có một Ông Sáu của riêng nó, cả 42 chỗ nối sang bản đó, bản Dùng chung không còn trong danh sách của Truyện này. Truyện khác không đổi gì. Nay Truyện có hai Ông Sáu, 42 chỗ vẫn nối bản cũ, mà hai hồ sơ khác phạm vi nên không gộp được.

## Bất biến

1. Chỉ dữ liệu của **Truyện đó** đổi. Bản Dùng chung và mọi Truyện khác giữ nguyên từng chữ.
2. Sao chép, chuyển chỗ nối và thôi dùng bản chung nằm trong một giao dịch.
3. Không quyết định nào của tác giả mất: chỗ đã xác nhận vẫn xác nhận, chỗ đã từ chối vẫn từ chối.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | như Mục tiêu; trả số chỗ đã chuyển |
| 2 | Xem trước | — | số chỗ trong bài, số trường của hồ sơ khác đang trỏ tới, không ghi gì |
| 3 | Chỗ nối bằng tên khác «Sáu đò» | — | nối vào đúng tên «Sáu đò» của bản riêng |
| 4 | Chỗ đang «Cần gắn lại»; chỗ ở Chương trong Lưu trữ | — | cũng chuyển, trạng thái giữ |
| 5 | Trường «Cha» của hồ sơ Hạnh (của Truyện) trỏ tới Ông Sáu | — | trỏ sang bản riêng |
| 6 | Bản chung từng được gộp, chỗ nối còn ghi ID cũ | — | vẫn tính và chuyển, theo `TARGETS` của `scope.rs` |
| 7 | Truyện chưa dùng bản chung, chưa có chỗ nối | — | chỉ sao chép như nay, số chuyển là 0 |
| 8 | Bản chung đã đổi giữa lúc xem trước và lúc bấm | — | không chặn: số trả về là số thật |
| 9 | Hoàn tác | — | mọi chỗ về bản chung, Truyện dùng lại bản chung, bản riêng vào Lưu trữ |
| 9b | Hoàn tác khi bản riêng đã có quan hệ, cấp bậc, mệnh đề, dữ kiện theo mốc | — | `conflict.state` kèm loại đang giữ; không ghi gì |
| 9c | Hoàn tác khi bản riêng có thêm tên mới, đã nối vài chỗ bằng tên đó | — | các chỗ đó cũng về bản chung, để trống phần «nối bằng tên nào» |
| 10 | Mất phản hồi, gửi lại cùng `op_id` | sau khi ghi | một bản riêng, số chuyển trả lại trống kèm `replayed` như nay |
| 11 | Ngắt giữa lượt | sau khi chép, trước khi chuyển | không có gì đổi |
| 12 | Sao lưu, phục hồi, nhập gói sau đó | — | như đã chuyển |
| 13 | 5.000 chỗ nối | — | ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` và bộ thử; `src-tauri/src/wiki.rs`, `main.rs`, bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `wiki_profile_copy`, hai lệnh, phiếu cho phép); `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Không migration, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `wiki_profile_copy` nhận thêm `take_over`, vắng là không: có thì chép xong chuyển chỗ nối của Truyện đích rồi gỡ quan hệ Dùng chung. Chỉ nhận khi nguồn là hồ sơ Dùng chung, khác thì `input.invalid`. Trả thêm `moved` { `text_links`, `attribute_refs` }.
- Lệnh đọc `wiki_profile_take_over_preview` và lệnh `wiki_profile_take_over_undo` { `op_id`, `copy_op_id` }.
- Chuyển chỗ nối là đổi `profile_id`, `name_id` tại chỗ ở `wiki_text_links` cho **mọi** lần gắn thuộc Truyện đó, không tạo lần gắn mới. Ghép tên cũ với tên mới theo cặp lúc chép, không dò lại bằng chữ.
- Hoàn tác không cần sổ riêng: mọi chỗ của Truyện đang trỏ bản riêng thì về bản chung, tên ghép theo chữ và ngôn ngữ, không có thì để trống.
- Ca 9b: M2 không đọc bảng của mô-đun khác, hỏi qua điểm nối đếm chỗ dùng đang có ở lượt gộp (`ProfileMergeHook::survey`).
- Thuật ngữ bản dịch chỉ nhận hồ sơ của chính Truyện, nên không có gì phải chuyển.
- Phát `PROFILE_CHANGED` cho bản riêng và báo chỉ mục như lượt gộp. Nguồn trích (`wiki_citations`) do lượt chép lo, như nay.
- [P-E42](P-E42-noi-man-menh-de.md), [P-E44](P-E44-noi-wiki-x-timeline.md), [P-F24](P-F24-nhap-he-bac-va-ky-nang.md) dùng cùng nút: gửi `take_over`. [P-G47](P-G47-ten-khac-chi-khac-dau-va-ten-song-qua-tach-doan.md) (#1753) cũng sửa `text_links.rs`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06.
- **Ngoài miền:** hồ sơ Dùng chung nhận thẳng quan hệ, cấp bậc, mệnh đề; đưa bản riêng trở lại Dùng chung.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 5, 9 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi phần nội dung được chép của `copy_profile`.

## Bàn giao

Điền trước khi mở PR.
