# P-M94 · Đưa một ý tưởng vào hồ sơ Wiki, ghi một lần và giữ nguồn

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** màn Ý tưởng, Duyệt nhanh, trang hồ sơ Wiki (đợt 5).
- **Bản sửa của** Không có. Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Phiếu lõi của đợt 5, WIKI-05 ([Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md)); 09 M2 §2 đã chốt cách giữ nguồn (TL 21/12) và để migration cho phiếu này.

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N10), Schema · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M02](P-M02-tu-dien-truong-va-muc-con-wiki.md), [P-M19](P-M19-hop-dong-doc-wiki-v1-that.md), [P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md) đã gộp); **Mở khóa** codec, lệnh và màn «Đưa vào Wiki» (dự kiến)

## Mục lục đọc

**8 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M94`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 741–752 | 741–752 | 569 |
| 2 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 167–182 | 167–182 | 90 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 30–125 | 30–125 | 449 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/value.rs` | dòng 40–160 | 40–160 | 438 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/profile/names.rs` | dòng 70–108 | 70–108 | 161 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 56–112 | 56–112 | 171 |
| 7 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 1–120 | 1–120 | 544 |
| 8 | `docs/phat-trien/hop-dong/doc/wiki.v1.toml` | dòng 1–52 | 1–52 | 472 |

## Mục tiêu

Ý «Lá thư trong mái chèo» có câu «Ông Sáu giấu thư vì sợ Hạnh bỏ đi». Tác giả chọn câu đó, đưa vào hồ sơ Ông Sáu ở trường «bí mật». Mở ý lại thấy «Đã đưa vào Wiki · Ông Sáu» cho đúng câu ấy. Ý vẫn giữ nội dung, vòng đời và trạng thái dùng.

## Bất biến

1. **Một lượt, một giao dịch.** Hồ sơ (mới hoặc có sẵn), trường, bí danh và bản ghi nguồn cùng ghi hoặc cùng không. Ngắt giữa chừng: không có hồ sơ dở.
2. **Gửi lại không nhân đôi.** Cùng `op_id`, cùng nội dung trả kết quả cũ; khác nội dung `conflict.state`.
3. **Ý tưởng không đổi.** Không ghi bảng của M1, không đổi vòng đời, không đánh dấu đã dùng.
4. **Nguồn bằng neo.** Lấy một phần thì có neo trên bản văn nội dung của ý (chủ `m02_wiki`, vai `idea_source`); lấy cả ý thì neo trống. Sửa ý về sau, neo đi theo hoặc mất; bản ghi nguồn vẫn còn, kèm revision lúc đưa vào.
5. **Trường đang có giá trị khác** thì bên gọi phải nói rõ giữ hay thay, kèm giá trị đã xem; khác giá trị hiện nay: `conflict.stale`, không ghi gì. Trường trỏ nhiều hồ sơ thì được chọn bổ sung.
6. **Phạm vi.** Ý của Truyện vào hồ sơ của Truyện đó hoặc Dùng chung; ý của Thư viện chỉ vào hồ sơ Dùng chung. Ví dụ ý của «Mùa gió chướng» vào hồ sơ của Truyện khác: `input.invalid`.
7. **Đọc theo ý** trả mọi lượt đã đưa, hồ sơ đi theo chuyển hướng gộp. Hồ sơ đã xóa vĩnh viễn thì lượt đó không còn.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho | như Mục tiêu |
| 2 | Tạo hồ sơ mới từ cả ý: tên, nhãn, tóm tắt | một hồ sơ, một bản ghi nguồn, neo trống |
| 3 | Bộ thử làm hỏng câu ghi cuối cùng | không có hồ sơ, trường, neo hay bản ghi nào |
| 4 | Gửi lại cùng `op_id`; cùng `op_id` khác hồ sơ | kết quả cũ; `conflict.state` |
| 5 | Trường đang trống; đang có giá trị khác mà không nói giữ hay thay | ghi; `input.invalid` nêu trường |
| 6 | Chọn thay, giá trị đã xem là cũ | `conflict.stale`, hồ sơ nguyên |
| 7 | Trường trỏ hồ sơ đang có Hạnh, bổ sung Bến Gió; bổ sung cho trường chữ | giữ Hạnh, thêm Bến Gió; `input.invalid` |
| 8 | Hồ sơ đích đã gộp; đang Lưu trữ | ghi vào hồ sơ hiện hành; `notfound.archived` |
| 9 | Vùng chọn trên revision cũ của ý | `conflict.stale`, không có neo mồ côi |
| 10 | Sửa ý sau khi đưa vào; xóa đúng câu đó | đọc ra vùng mới; đọc ra «mất chỗ», vẫn nêu hồ sơ |
| 11 | Một ý đưa vào hai hồ sơ; một câu đưa hai lần | hai lượt; hai lượt, không chặn |
| 12 | Ý ở Thư viện vào hồ sơ của Truyện; ý của Truyện này vào hồ sơ Truyện khác | `input.invalid` |
| 13 | Gộp hồ sơ đích, hoàn tác gộp | đọc theo chuyển hướng; về như cũ |
| 14 | Wiki tắt: ghi; đọc theo ý | `module.off`; `contract.provider_off` |
| 15 | Kho có dữ liệu cũ ở `wiki_adoptions` | migration giữ nguyên, neo trống |

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/m02_wiki/` (một migration mới), `crates/lilikan-core/src/modules/m02_wiki/` và bộ thử; hợp đồng `wiki.v1`: `contracts/wiki.rs`, `contracts/fixture.rs`, `docs/phat-trien/hop-dong/doc/wiki.v1.toml`, schema và bản giả, chỉ thêm một phương thức (phiếu cho phép). Không sửa `m01_idea/`, `m02_wiki/package/`; không lệnh Tauri.

## Hợp đồng

- Migration thêm cột `source_anchor_id BLOB REFERENCES text_anchors (anchor_id)` vào `wiki_adoptions`, kèm chỉ mục.
- `adopt_idea(vault, req, now)`: `req { op_id, source, destination, fields, aliases }`.
  - `source { idea_id, doc, part? }`; `doc` là bản văn nội dung của ý và revision đã xem, trống khi ý chỉ có tiêu đề; `part` là vùng chọn. Wiki kiểm ý qua sổ đối tượng (loại `idea`, phạm vi, không ở Lưu trữ), không đọc bảng của M1.
  - `destination` là `new { scope_id, title, types, summary? }` hoặc `existing { profile_id }`.
  - `fields: [{ attribute_code, value, mode }]`, `mode` là `set`, `replace { seen }`, `append`. Bỏ trường nào thì không gửi trường đó.
- Các hàm ghi của hồ sơ, trường, bí danh nay mở giao dịch riêng: tách phần làm việc trong giao dịch để dùng chung, hàm công khai giữ nguyên chữ ký và hành vi.
- **`wiki.v1.idea_adoptions`** `{ idea_ids (1–500) }` → mỗi lượt: `idea_id`, `adoption_id`, `profile_id` hiện hành, `adopted_utc_ms`, `anchor` (`anchor_id`, trạng thái gắn) hoặc trống. Đọc theo lô.
- Neo của nguồn cần một điểm nối khi lưu với chủ `m02_wiki`, chung với [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md): phiếu nào gộp trước thì tạo `WikiAnchorSave`, phiếu sau dùng lại.
- Trùng tên với hồ sơ có sẵn không chặn ở lõi; màn dùng `find_by_name` để gợi ý trước.
- **Sao lưu chưa mang `wiki_adoptions`** ([P-M34](P-M34-codec-goi-wiki.md) để lại), nên phiếu lệnh phải chờ phiếu codec. Ghi vào Bàn giao.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 40 trường mỗi lượt, 50 lượt mỗi ý.
- **Ngoài miền:** hoàn tác cả lượt đưa vào (09 M2 §2 để sau v0); đưa ảnh; tách một ý thành nhiều hồ sơ trong một lượt.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch, kèm chỗ tách giao dịch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Migration, ca dùng, phương thức đọc
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười lăm ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Bộ thử hồ sơ, trường, bí danh sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn «Đưa vào Wiki» (chưa có thiết kế hộp, xem [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md)); codec; lệnh Tauri; gợi ý trường từ nội dung ý.

## Bàn giao

Điền trước khi mở PR.
