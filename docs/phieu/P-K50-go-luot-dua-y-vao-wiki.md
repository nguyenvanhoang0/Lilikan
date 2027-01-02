# P-K50 · Gỡ một lượt đưa ý vào Wiki khi đưa nhầm hồ sơ (lõi và lệnh)

- **Tạo lúc** 2027-01-02 09:56 (UTC+07:00)
- **Ảnh hưởng đến** Hồ sơ Wiki, Ý tưởng.
- **Bản sửa của** Không có. TL sửa 2/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0830.md). Mục 6. TL sửa 2/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1030.md).

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-E46](P-E46-dua-y-vao-wiki-tren-man.md)

## Mục lục đọc

**2 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K50`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/commands/adoption.rs` | dòng 1–160 | 1–160 | 576 |
| 2 | `docs/phieu/P-M94-dua-y-tuong-vao-wiki.md` | dòng 40–90 | 40–90 | 1.120 |

## Mục tiêu

Đưa nhầm câu của Hạnh vào hồ sơ Ông Sáu. Ở danh sách nguồn của Ông Sáu bấm «Gỡ nguồn»: ý không còn ghi «Đã đưa vào Wiki · Ông Sáu». Nay dòng đó ở lại mãi, trừ khi xóa vĩnh viễn hồ sơ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; Hoàn tác | dòng biến mất ở cả danh sách nguồn của hồ sơ và ở Ý tưởng; bản ghi đưa ý và neo của nó hết hiệu lực; Hoàn tác trả đủ, kể cả chỗ trích |
| 2 | Chữ của trường đã đưa vào; ý nguồn; bí danh đã thêm | không đổi |
| 3 | Một ý đưa vào hai hồ sơ, gỡ một | hồ sơ kia còn |
| 4 | Gỡ rồi đưa lại đúng ý đó vào đúng trường đó | được, như lần đầu |
| 5 | Hồ sơ hay ý ở Lưu trữ | `notfound.archived`, không ghi |
| 6 | Gửi lại cùng `op_id`; Wiki tắt; kho chỉ đọc | một kết quả; `module.off`; `vault.read_only` |
| 7 | Sao lưu, phục hồi, nhập gói sau khi gỡ | vẫn đã gỡ; gói của máy kia còn lượt đó thì theo lựa chọn của hồ sơ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` và bộ thử; `src-tauri/src/wiki.rs`, `main.rs` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh), `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại sự kiện nếu cần), phiếu cho phép; `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Cần cột mới thì một migration ở thư mục M2, phiếu cho phép. Không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Lệnh `wiki_idea_adoption_remove` { `op_id`, `context_id`, `adoption_id` } và `wiki_idea_adoption_restore`, theo khuôn gỡ và lấy lại nguồn sẵn có (`wiki_citation_remove`). Không thêm đường ghi ở M1: Ý tưởng chỉ đọc trạng thái (09, M2 §2).
- `wiki_idea_adoption_list` **và** `wiki_citation_list` (danh sách nguồn của hồ sơ, `citations/reader.rs`) bỏ các lượt đã gỡ.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06.
- **Ngoài miền:** trả trường về chữ trước khi đưa ý.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nút trên màn ([P-E46](P-E46-dua-y-vao-wiki-tren-man.md)).

## Bàn giao

- **Đã đọc** 2/2 mục phiếu, 12/12 bước bắt đầu, 1/1 Rust. Đọc thêm: `citations.rs`, `citations/reader.rs` (khuôn gỡ nguồn), `m02_wiki/package/` và `n1_vault/import/apply/children.rs` (ca 7: ai quyết trạng thái gỡ), P-E46 (bên dùng).
- **Đã xong** `wiki_idea_adoption_remove`, `wiki_idea_adoption_restore`; `wiki_idea_adoption_list`, `wiki_citation_list` và `wiki.v1.idea_adoptions` bỏ lượt đã gỡ; migration `0009_go_luot_dua_y.sql` thêm cột `removed_utc_ms`; hai lệnh ở cầu mẫu.
- **Cách làm** Hàng và neo ở lại, chỉ ghi giờ gỡ, nên chỗ trích vẫn đi theo chữ trong lúc gỡ. Mỗi lượt phát một `wiki.profile_changed` có sẵn, không thêm loại sự kiện.
- **Nhập gói** Gói mang cả lượt đã gỡ. Hai bên khác nhau ở trạng thái gỡ thì lượt nhập hỏi ở hồ sơ; lấy ý mà giữ hồ sơ thì lượt đã gỡ không sống lại. Hồ sơ đã gộp thì theo hồ sơ hiện hành.
- **Kiểm** Hàm đều mới nên ca đỏ được chứng minh bằng 17 bản mã sai có chủ ý, mỗi bản làm đỏ ca của nó (bảng ở thân PR). Bộ đầy đủ đạt trên Linux; ba ca `p_c13_…read_only…` đỏ khi chạy bằng root, đạt bằng người dùng thường.
- **Lấy `main` 2/1 14:30** Xung đột ở `bridge/gen/commands.ts` (sinh lại) và cuối `tests/wiki_placed_package.rs` (hai bên cùng thêm ca, giữ cả hai). Không đổi mã của phiếu. Đường nhập mới trên `main` (neo đi theo bản gói, mục chưa xử lý) không đọc hay ghi trạng thái gỡ.
- **Sửa theo duyệt vòng 1** (1 Chặn) Truyện thêm hồ sơ Dùng chung từ trước khi gộp bị từ chối khi gỡ nguồn, vì chỉ dò ID hiện hành. Nay dùng `stored_references` như các chỗ khác của M2. Ca `a_story_that_used_the_profile_before_a_merge_can_still_remove_a_source` (gộp hai lần, gỡ rồi lấy lại, Truyện dùng hồ sơ khác vẫn bị từ chối) đỏ trên mã cũ với `input.invalid` ở `context_id`.
- **Nhập gói, chọn Chép ý và Lấy hồ sơ** Trạng thái gỡ trong gói theo bản chép; lượt của ý gốc giữ trạng thái ở máy này, nên nguồn đã gỡ trong gói vẫn có thể hiện ở hồ sơ qua ý gốc. Phiếu không nói cặp này.
- **Ngoài Phạm vi sửa** `docs/phat-trien/hop-dong/doc/wiki.v1.toml` (một câu và một cột nguồn của `idea_adoptions`, vì phương thức đọc cột mới); `crates/lilikan-core/tests/wiki_placed_package.rs` (ca 7 cần cả M1 lẫn M2).
- **Điểm nối** Màn P-E46 gửi `context_id` của Truyện đang mở, hoặc của Thư viện. Lượt đã gỡ hay đã lấy lại từ trước trả kết quả như cũ, không ghi gì.
- **Còn mở** Số 0008 để cho PR #1966. Bản app cũ đọc gói mới không biết cột này nên vẫn hiện lượt đã gỡ.
- **Tiêu hao** 3 phiên (phiên 2 chỉ lấy `main`, phiên 3 sửa theo duyệt vòng 1). Không có số đo hạn mức.
- **Câu hỏi cho TL** (đã chọn cách hẹp nhất, không chặn)
  1. Phiếu không nói `context_id` là nơi của ý hay nơi tác giả đang đứng. Đã chọn nơi đang đứng, vì hồ sơ Dùng chung hiện nguồn của mọi Truyện. Wiki phải bật ở đó và ở phạm vi của hồ sơ; nơi không thấy hồ sơ trả `input.invalid`.
  2. Lượt đã gỡ không còn tính là chỗ đang dùng hồ sơ, nên Hoàn tác tạo hồ sơ ở lượt duyệt cất được hồ sơ đó.
- **Câu hỏi cho chủ dự án** Không có.
