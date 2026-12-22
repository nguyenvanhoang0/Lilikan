# P-A52 · Dời bản thảo độc lập vào Truyện, giữ ID và lịch sử (lõi)

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** [P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md), chỉ mục Tìm kiếm, sao lưu theo Truyện, thống kê phiên viết.
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-02 của PR #532 (rà soát app 21/12 20:44, #521). Ở v0 chưa có thao tác nào dời Doc giữa hai phạm vi (ghi nhận ở P-C12, P-C15).

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N4) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A51](P-A51-danh-sach-ban-thao-va-tao-chuong.md); **Mở khóa** [P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md)

## Mục lục đọc

**5 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A52`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql` | dòng 28–100 | 28–100 | 424 |
| 2 | `docs/phat-trien/sqlite/workspace/nen/0003_n3_soan_thao.sql` | dòng 34–170 | 34–170 | 668 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 105–165 | 105–165 | 233 |
| 4 | `docs/thiet-ke/van-ban/Trang-thai.md` | 5 · Đưa bản thảo vào Truyện: Dời, Sao chép hoặc Liên kết trích dẫn | 41–52 | 121 |
| 5 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | 3 · Bản thảo: đưa vào Truyện và tạo Chương | 110–139 | 234 |

## Mục tiêu

Bản thảo độc lập «Cảnh đoàn tụ» có 8 revision, một mốc ghim và điểm Viết tiếp ở đoạn 5. Dời vào Quyển 2 của «Mùa gió chướng»: bản thảo rời danh sách của Thư viện, có trong danh sách của Quyển 2, cùng `doc_id`, đủ 8 revision và mốc ghim, mở lại đúng đoạn 5. Chưa thành Chương.

## Bất biến

1. **Một Doc, một chỗ.** Sau khi dời, đầu Doc (`doc_heads`, `doc_version_tips`) và vị trí chỉ còn ở ngữ cảnh chính của Truyện đích. Không có trạng thái Doc mở được ở cả hai nơi.
2. **Lịch sử không bị sửa.** `doc_revisions` có trigger cấm sửa và giữ `context_id` cũ: revision trước khi dời vẫn ghi ngữ cảnh Thư viện, đọc được từ ngữ cảnh mới. Mốc, ghim, phiên bản và bản chính giữ nguyên.
3. **Đổi chủ phạm vi.** `objects.owner_scope_id` của Doc chuyển sang Truyện qua ca dùng của N1, cùng giao dịch. Bản sao lưu Truyện sau đó mang đủ Doc và lịch sử; gói «mục Thư viện» cũ của Doc vẫn đọc được.
4. **Dữ liệu trỏ theo ngữ cảnh đi theo.** Neo, ghi chú, điểm Viết tiếp và mọi bảng có `context_id` gắn với Doc chuyển hoặc đọc đúng ở ngữ cảnh mới. Kế hoạch liệt kê đủ từng bảng (nền và mô-đun) và cách xử lý từng bảng; bảng của mô-đun đi qua ca dùng của mô-đun đó.
5. **Không dời khi đang có quyền sửa chưa chốt.** Bên gọi chốt lưu và trả quyền sửa trước. Còn quyền sửa của ngữ cảnh cũ thì `conflict.state`, không ghi.
6. **Hoặc xong hết, hoặc không gì.** Một giao dịch; ngắt giữa chừng thì mở lại vẫn ở Thư viện, đủ dữ liệu.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu, sau khi mở lại kho |
| 2 | Ngắt trước commit | bản thảo còn nguyên ở Thư viện |
| 3 | Gửi lại cùng `op_id` | một lần dời, một sự kiện |
| 4 | Khung khác còn quyền sửa | `conflict.state`, không ghi |
| 5 | Quyển của Truyện khác; Truyện đã Lưu trữ | `input.invalid` (`volume_id`); `notfound.archived` |
| 6 | Khôi phục mốc có từ trước khi dời | mở được, tạo revision mới ở ngữ cảnh Truyện |
| 7 | So sánh revision trước và sau khi dời | so được |
| 8 | Sao lưu Truyện rồi phục hồi vào kho trống | đủ Doc, 8 revision, mốc ghim |
| 9 | Cập nhật chỉ mục sau khi dời | tìm trong Truyện ra; tìm ở phạm vi Thư viện không ra bản cũ |
| 10 | Dời rồi Tạo Chương từ bản thảo | Chương dùng cùng Doc, đủ lịch sử |
| 11 | Nhập lại gói «mục Thư viện» cũ của Doc sau khi dời | theo quyết định nhập, không tạo Doc thứ hai cùng ID ở Thư viện |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`, `n3_editor/`, `n4_versions/`, và phần `n1_vault/object_registry.rs` cho đổi phạm vi sở hữu; bộ chiếu Doc ở `n5_search/doc.rs` nếu ca 9 cần. Cần chạm mô-đun hay migration thì nêu trong kế hoạch và chờ TL.

## Hợp đồng

- **`lib_draft_move`** (mutation): Req `{ op_id, doc_id, from_context_id, story_id, volume_id? }`; Res `{ context_id }` là ngữ cảnh chính của Truyện đích. V0 chỉ nhận nguồn là Bản thảo độc lập của Thư viện; nguồn khác trả `input.invalid` (`from_context_id`).
- Đặt ở cuối chỗ chứa. Phát `structure.moved` với `object_kind = "doc"`, payload có ngữ cảnh cũ và mới, để bộ chiếu chỉ mục bỏ bản cũ và lập bản mới.
- Thống kê phiên đã ghi giữ phạm vi lúc viết (09, dòng «Chi tiết phiên giữ phạm vi tại lúc viết»); không chuyển lịch sử phiên.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; một bản thảo độc lập mỗi lượt, Doc loại `prose`.
- Ngoài miền: dời nhiều bản thảo cùng lúc; dời Doc loại khác (dàn ý, tư liệu, Doc thân).

## Tiến độ

- [ ] Kế hoạch kèm bảng đủ các bảng có `context_id` (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Ca dùng dời và bộ chiếu
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười một ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (ca 7, 10 có thể là ca hồi quy).
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Dời giữa hai Truyện, dời ngược về Thư viện, Sao chép, Liên kết trích dẫn (hai lựa chọn này của Trang-thai §5 để phiếu sau); giao diện ([P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md)).

## Bàn giao
