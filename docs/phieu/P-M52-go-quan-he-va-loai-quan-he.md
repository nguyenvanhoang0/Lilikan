# P-M52 · Gỡ quan hệ và xóa loại quan hệ, có xem trước và khôi phục

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** tab Quan hệ của hồ sơ, codec `m03_rel` (8A-6), lệnh Quan hệ (8A-7).
- **Bản sửa của** Không có. Hàng 8A-2 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 23/12 09:24. Sửa 23/12 (TL) theo báo cáo định kì 10:30, chủ dự án đồng ý 14:01: quan hệ đã gỡ khi loại đổi hay vào Lưu trữ. Sửa 23/12 (TL) theo mô phỏng #690, chủ dự án đồng ý 22:07: cổng Wiki khi chuyển loại, kiểm nhóm sau khi khôi phục, quan hệ và hồ sơ đang Lưu trữ, khóa nhật ký có ngữ cảnh, kiểm theo lô. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: từ chối khi chuyển loại làm trùng cặp, nghĩa của `kept`.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Thường · **Dấu** Schema · **Mô phỏng** #690 đã duyệt 23/12 · **Trạng thái** cho_duyet · **Nhận** linhLan22
- **Cần có trước** — ([P-M42](P-M42-quan-he-truc-tiep.md) đã gộp); **Mở khóa** 8A-7 (Kế hoạch đợt 4)

## Mục lục đọc

**9 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M52`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 35–104 | 35–104 | 201 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 224–279 | 224–279 | 195 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 16–94 | 16–94 | 234 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 119–234 | 119–234 | 447 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 1–12 | 1–12 | 62 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 57–120 | 57–120 | 321 |
| 7 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 114–115 | 114–115 | 125 |
| 8 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 70–128 | 70–128 | 230 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 227–298 | 227–298 | 240 |

## Mục tiêu

Lão Lục là sư phụ của Hạnh; Hạnh kính trọng và sợ Lão Lục. Tác giả gỡ «sư phụ của»: thấy trước cả hai chiều «sư phụ của · đệ tử của» và hai thái độ giữa cặp này, chọn gỡ theo «sợ», giữ «kính trọng». Khôi phục một lần thì cả hai quan hệ trở lại với đủ khoảng tồn tại.

## Bất biến

1. **Gỡ là Lưu trữ.** Quan hệ chính là gốc, các quan hệ chọn gỡ theo đi cùng một lượt N1 (`archive` với `child_ids`). Không xóa hàng, không đổi khoảng.
2. **Xem trước không ghi.** Trả tên loại, tên nghịch, hai đầu, khoảng, và mọi thái độ (`half_edge = 1`) đang dùng giữa hai đầu ở cả hai chiều. Quan hệ được mệnh đề dùng (`proposition_id`) thì nêu ID mệnh đề, không tự sửa mệnh đề.
3. **Chỉ gỡ theo thái độ của đúng cặp đó.** ID khác trong danh sách gỡ theo: `input.invalid` (`relation_ids`), không ghi gì.
4. **Khôi phục kiểm cả nhóm.** Mọi quan hệ trong lượt được kiểm hai đầu, tối đa và vòng **sau khi** cả nhóm đã trở lại, trong cùng giao dịch; một quan hệ sai thì quay lui cả lượt. `archive::restore` gọi bộ kiểm **trước** khi đổi trạng thái, nên kiểm nhóm phải chạy sau khi `restore` trả về; làm theo khuôn `set_archived` sẽ để lọt vòng (đã chạy thử). Ví dụ: gỡ A→B và B→C của loại không vòng cùng loại, thêm C→A, khôi phục thì `cycle`. Loại của quan hệ đang Lưu trữ thì `input.invalid` (`type_id`), không ghi.
5. **Xóa loại có hai cách.** *Chuyển* sang loại khác: giữ ID, hai đầu, ghi chú và khoảng; biến thể không có ở loại đích thì bỏ trống. Áp cho cả quan hệ đang Lưu trữ của loại, ghi vào `rel_type_changes`. *Gỡ cả*: loại là gốc, mọi quan hệ đang dùng của loại đi cùng. Cả hai đều đưa loại vào Lưu trữ, không xóa hẳn, kể cả loại mẫu; `seed` không gieo lại loại mẫu đang Lưu trữ.
6. **Chuyển loại không đoán chiều.** Loại nguồn không hướng mà loại đích có hướng thì bên gọi quyết định chiều cho từng quan hệ, kể cả quan hệ đang Lưu trữ: `reversed` là đảo hai đầu, `kept` là giữ nguyên chiều. Mỗi quan hệ nằm ở **đúng một** danh sách; thiếu hoặc nằm ở cả hai thì `input.invalid`. Loại nguồn có hướng thì hai danh sách trống. Thái độ chỉ chuyển sang thái độ, quan hệ thường chỉ sang quan hệ thường. Loại đích đang Lưu trữ, sai loại hồ sơ, quá tối đa hoặc tạo vòng: từ chối cả lượt, lỗi nêu quan hệ đầu tiên bị vướng ở `detail`. **Trùng cặp cũng từ chối cả lượt:** loại đích đã có quan hệ, đang dùng hoặc đang Lưu trữ, giữa cùng hai đầu và cùng chiều (loại không hướng thì bất kể chiều), hoặc hai quan hệ trong lượt chuyển thành trùng nhau: `input.invalid` (`type_id`), lý do `duplicate_pair`, `detail` nêu cặp đầu tiên. Quan hệ đang Lưu trữ không kiểm tối đa và vòng lúc chuyển; lúc khôi phục mới kiểm.
7. **Khôi phục loại** trả các quan hệ đã chuyển về loại cũ, đúng chiều và biến thể cũ, nếu từ đó chưa đổi loại lần nữa. Quan hệ đã đổi tiếp hoặc đã Lưu trữ thì để nguyên và đếm trong kết quả. Hồ sơ ở một đầu đang Lưu trữ **không** chặn việc chuyển hay khôi phục **loại**; vẫn chặn khi khôi phục **một quan hệ**, như nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa hai bước | như Mục tiêu |
| 2 | Xem trước rồi đọc lại | không hàng nào đổi, không sự kiện |
| 3 | Gỡ theo một quan hệ «sở hữu» | `input.invalid` (`relation_ids`), không ghi |
| 4 | Ví dụ ở Bất biến 4 | `input.invalid` (`cycle`), cả hai vẫn ở Lưu trữ |
| 5 | Chuyển 5 cặp «thích» sang «yêu», một cặp đã có «yêu» cùng chiều | `input.invalid` (`type_id`, `duplicate_pair`), `detail` nêu cặp trùng; không quan hệ nào đổi |
| 6 | Chuyển «kết nghĩa» sang «bảo hộ», đủ chiều; rồi thiếu chiều một cặp | lần đầu đạt, đúng chiều; lần sau `input.invalid`, không ghi |
| 7 | Gỡ cả loại mẫu «liên minh» có 3 cặp, gọi `seed` | loại và 3 cặp ở Lưu trữ, không gieo lại; khôi phục đủ 3 cặp |
| 8 | Khôi phục loại sau ca 5 bản đạt; một quan hệ đã được chuyển tiếp | 4 cặp về «thích», 1 giữ nguyên, kết quả nêu 1 |
| 9 | Tạo quan hệ với loại đang Lưu trữ (hồi quy) | `input.invalid` (`type_id`) |
| 10 | Gửi lại cùng `op_id` của từng lượt, gồm Gỡ cả loại và gỡ kèm thái độ | trả kết quả cũ, không ghi lần hai; tập mục lấy theo lượt đã ghi, không tính lại |
| 11 | Gỡ một quan hệ, rồi Chuyển loại của nó; khôi phục quan hệ | trở lại với loại mới |
| 12 | Gỡ một quan hệ, rồi Gỡ cả loại; khôi phục quan hệ | `input.invalid` (`type_id`); khôi phục loại trước thì được |
| 13 | `wiki.rel` tắt | ghi `module.off`; xem trước vẫn chạy |
| 14 | Chuyển «bảo hộ» giữa hai Nhân vật sang «đặt tại» (Tổ chức tới Nơi chốn) | `input.invalid` (`profile_type_mismatch`), không ghi |
| 15 | Loại có 3 cặp, một hồ sơ vào Lưu trữ; Gỡ cả loại rồi khôi phục loại | đủ 3 cặp trở lại; cặp có hồ sơ Lưu trữ vẫn ẩn ở `list_relations` |
| 16 | Chuyển loại không hướng sang có hướng, một quan hệ đang Lưu trữ thiếu quyết định chiều | `input.invalid`, không ghi; `preview_type_removal` có nêu quan hệ đó |
| 17 | Chuyển quan hệ thường sang loại thái độ, và ngược lại | `input.invalid` (`type_id`) ở cả hai chiều |
| 18 | Như ca 5, nhưng quan hệ «yêu» có sẵn đang Lưu trữ; và loại không hướng, cặp có sẵn ghi ngược đầu | cả hai `duplicate_pair` |
| 19 | Một quan hệ nằm ở cả `reversed` lẫn `kept` | `input.invalid`, không ghi |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/`, một migration mới trong `docs/phat-trien/sqlite/workspace/m03_rel/` (số kế tiếp), mục sổ chủ sinh bằng `kiem_tra.py --tao-so`, và mốc ở `m03_rel/tests/migration.rs` đang ghi cứng `applied_sequence == 3`. Cùng dãy migration với P-M54, P-M55: bên gộp sau đổi số. Không lệnh Tauri.

## Hợp đồng

- Bảng mới `rel_type_changes (op_id, context_id, relation_id, from_type_id, to_type_id, reversed, old_variant)`, khóa `(op_id, context_id, relation_id)` vì khóa của `rel_relations` là `(context_id, relation_id)`: nhật ký của lượt chuyển, đủ để làm Bất biến 7.
- `preview_removal(vault, context, relation_id)`; `remove_relation(vault, context, op_id, relation_id, attitude_ids, now)`; `restore_removed(vault, context, op_id, relation_id, now)` thay nhánh khôi phục của `set_archived`, vốn chỉ kiểm quan hệ gốc.
- `list_types(vault, scope)`; `preview_type_removal(vault, type_id)` (nêu cả quan hệ đang Lưu trữ của loại); `remove_type(vault, wiki, op_id, type_id, mode, now)`, `wiki` để đọc loại hồ sơ hai đầu như `create_relation`, `mode` là `Convert { to, reversed: Vec<Uuid>, kept: Vec<Uuid> }` hoặc `RemoveAll`; `restore_type(vault, op_id, type_id, now)`.
- Khóa lý do `duplicate_pair` do TL thêm vào `loi.toml` (PR danh mục 24/12); ngoài khóa đó chỉ dùng khóa đã có. `create_relation` vẫn cho trùng cặp như nay.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06. Một loại tới 2.000 cặp: đọc dữ liệu của loại một lần rồi kiểm cả nhóm trên bộ nhớ, không gọi bộ kiểm từng cặp (cách đó tăng theo bình phương, 2.000 cặp mất hàng chục phút ở bản debug). Đo cỡ này, ghi thời gian vào Bàn giao. Ngoài miền: xóa vĩnh viễn, phần suy ra.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Gỡ và khôi phục nhóm
- [x] Xóa, chuyển, khôi phục loại; Bàn giao

## Nghiệm thu

- [x] Mười chín ca của Bảng ca đạt; các ca mới đỏ trước khi sửa, trừ ca 9 là hồi quy.
- [x] Các ca đã có của P-M42 vẫn đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Việc Cần đối chiếu cho mệnh đề dùng quan hệ (chờ điểm nối chung của N2); sửa tính chất của loại; giao diện.

## Bàn giao

- **Đã đọc 12/12 mục bước + 9/9 mục phiếu**, Rust 1/1. Ngoài mục lục: #744 để đối chiếu đề xuất trùng cặp, SO_HUU và các danh mục để kiểm làn, mã, lỗi; wiki.v1 và wiki_reader.rs để kiểm lô 500; DDL N1/M3, direct.rs, graph.rs, data.rs, mod.rs để giữ khóa, biên, cờ và cách đọc; tests/direct.rs, migration.rs để dùng kho thật. Xem ca activity.rs khi kiểm Tauri lỗi thời gian, mẫu PR để bàn giao.
- **Đã xong** Gỡ nhóm theo N1, kiểm sau khôi phục trong giao dịch. Xem trước hai chiều, thái độ, mệnh đề. Chuyển hoặc gỡ cả loại, khôi phục theo nhật ký 0004. Kiểm theo ngữ cảnh và lát thời gian. Gửi lại dùng lượt N1 đã ghi.
- **Kiểm** Trên main, 42 ca M3 đạt. Qua lớp nối thử tạm dùng thao tác cũ cho API chưa có, 18 ca đỏ và ca 9 xanh. Ca 4 gọi thẳng set_archived cũ. Sau sửa 64/64 đạt, gồm ca bổ sung nêu đúng cạnh chuyển khi cạnh cũ bắt đầu muộn. Linux debug, 2.000 cặp bảo hộ → sư phụ của, chuyển 365 ms, khôi phục 96 ms. fmt, clippy, cargo test (3 luồng, 2.116 đạt, 4 bỏ qua), SQLite, hợp đồng, mọi check_*.py và pnpm check/lint/format:check đạt. quick_check hết 900 giây ở cargo test. Ca Tauri late_marks lỗi lần đầu, đạt khi chạy riêng và chạy lại toàn bộ.
- **Còn mở** Theo dõi CI trên PR #753. Khi gộp sau P-M54 hoặc P-M55 cần kiểm lại số migration.
- **Tiêu hao** Hạn mức 5 giờ trước → sau không hiển thị. Một phiên, không có số đo đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Giữ ca 18 tính trùng cả cặp đã gỡ. Nếu gỡ riêng vẫn không chuyển được, có cần cách xử lý sau như #744 nêu? Khi khôi phục loại sau khi sửa khoảng, đã chọn từ chối cả lượt nếu tạo vòng hoặc quá tối đa. Xin xác nhận.
