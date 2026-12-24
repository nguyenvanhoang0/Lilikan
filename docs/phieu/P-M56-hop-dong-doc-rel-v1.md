# P-M56 · Hợp đồng đọc Quan hệ `rel.v1` chạy trên dữ liệu thật

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** M7 quan hệ theo mốc (9-5), tìm theo quan hệ ([P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md)), tab Quan hệ của hồ sơ.
- **Bản sửa của** Không có. Hàng 8A-5 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 23/12 09:24. TL đã viết hợp đồng, schema, bản giả và truy vấn tham chiếu cùng phiếu này. Sửa 23/12 (TL) theo mô phỏng #695, chủ dự án đồng ý 22:07: ID trùng, hồ sơ đã gộp, Truyện chưa gieo loại, hồ sơ không có.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #695 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M42](P-M42-quan-he-truc-tiep.md) đã gộp); **Mở khóa** 9-5 (Kế hoạch đợt 4)

## Mục lục đọc

**10 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M56`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/doc/rel.v1.toml` | toàn tệp | 1–32 | 342 |
| 2 | `docs/phat-trien/hop-dong/kiem_hop_dong.py` | dòng 244–293 | 244–293 | 369 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/data.rs` | dòng 21–94 | 21–94 | 263 |
| 4 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 152–194 | 152–194 | 263 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/tests/wiki_reader.rs` | dòng 80–150 | 80–150 | 201 |
| 6 | `crates/lilikan-core/src/contracts/fixture.rs` | dòng 1–125 | 1–125 | 386 |
| 7 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 59–98 | 59–98 | 127 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 252–260 | 252–260 | 25 |
| 9 | `crates/lilikan-core/src/modules/m03_rel/mod.rs` | dòng 74–88 | 74–88 | 42 |
| 10 | `crates/lilikan-core/src/contracts/fixture/tests.rs` | dòng 124–210 | 124–210 | 253 |

## Mục tiêu

M7 và Tìm kiếm đọc được quan hệ của Hạnh qua `rel.v1` mà không chạm bảng `rel_`. Trên dữ liệu mẫu, kết quả trùng từng ca của `gia/rel.v1.json`.

## Phạm vi sửa

`crates/lilikan-core/src/contracts/rel.rs` (mới), `contracts/mod.rs`, `contracts/fixture.rs` và bộ thử của chúng (ngoại lệ làn TL, phiếu cho phép); `crates/lilikan-core/src/modules/m03_rel/` (bên cung cấp, bộ thử). Không sửa `docs/phat-trien/hop-dong/`; thấy hợp đồng lệch dữ liệu thật thì dừng và hỏi TL.

## Hợp đồng

- Trait `RelationProvider<Tx>` với ba phương thức của `rel.v1.toml`, kiểu theo `rel.v1.schema.json`, chạy trong giao dịch của bên gọi; nhận `WikiProvider` từ bên gọi để `resolve`, vì M3 không import M2. Khuôn: `contracts/wiki.rs` và `wiki_reader.rs`.
- Cùng một tập với `list_relations`: hai bên dùng chung một câu truy vấn, không chép điều kiện lọc.
- `ids` ngoài 1–500: `input.invalid` (`ids`); ID trùng trả một lần, áp cho cả `relations` lẫn `missing`, giữ thứ tự gặp đầu; cận 1–500 tính trước khi bỏ trùng. Nhánh không có: `notfound.object` (`scope_for` trả `input.invalid`, không dùng thẳng). Hồ sơ không có hoặc của Truyện khác: `relations_of` trả rỗng.
- `types_list` chỉ đọc loại đã gieo: Truyện chưa ghi quan hệ nào và chưa gọi `seed_types` thì trả rỗng, không tự gieo.
- **Quan hệ ghi ở ID cũ trước khi gộp hồ sơ** chưa hiện ở ID mới: lượt gộp nay không chuyển quan hệ, việc đó của [P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md). Không tự gom ở bên cung cấp, để cùng một tập với `list_relations`.
- `wiki.prof` hoặc `wiki.rel` tắt ở Truyện: `contract.provider_off`.
- Bản giả `FixtureProvider` nhận thêm `rel.v1`.

## Miền hỗ trợ

MHT-01, MHT-02, MHT-05. Hồ sơ tới 500 quan hệ.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Trait, bản giả, bên cung cấp; Bàn giao

## Nghiệm thu

- [x] Mọi ca của `gia/rel.v1.json` chạy trên kho dựng từ dữ liệu mẫu (bật `wiki.prof`, `wiki.rel` ở Truyện mẫu trước, như `sample_vault` của M2), kết quả trùng và đạt schema.
- [x] Hồ sơ đã gộp, có quan hệ gắn ID hiện hành: gọi bằng ID cũ ra cùng kết quả với ID mới, **không rỗng**, `direction` và `other_id` đúng.
- [x] `ids` có ID trùng, cả ID có thật và ID không có: mỗi ID một lần ở đúng danh sách.
- [x] Loại không hướng: `direction` là `both` ở cả hai hồ sơ. Loại có tên nghịch: chiều vào ghi tên nghịch.
- [x] Quan hệ có một đầu đang Lưu trữ: không có ở `relations_of`, còn ở `relation_get`. Quan hệ đang Lưu trữ: `relation_get` trả `archived`.
- [x] Đủ năm chế độ biên của khoảng, gồm phút thế giới có phần lẻ.
- [x] Quan hệ không đặt `important`: theo loại; đặt `0` khi loại là `1`: `false`.
- [x] Tắt `wiki.rel`, rồi tắt `wiki.prof`: `contract.provider_off` ở cả ba phương thức.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #722, duyệt vòng 1 Đạt, CI xanh, gộp `042842b` 24/12)

## Không làm

Sự kiện đổi quan hệ (thêm khi có bên đọc lưu kết quả); ghi quan hệ; lệnh Tauri.

## Bàn giao

- **Đã đọc 12/12 mục bước + 10/10 mục phiếu**, thêm 1/1 mục Rust. Ngoài mục lục, đối chiếu #695 và quyết định TL để xác định giới hạn gộp, SO_HUU và mẫu PR để bàn giao, schema và ca JSON rel.v1 để kiểm kiểu, bốn danh mục để tra mã. Đọc phần dữ liệu mẫu, DDL M3 và archive_ops để dựng ca, sample_vault và Wiki thử để bật tính năng và kiểm chuyển hướng, wiki_reader.rs và lifecycle.rs của M2 để xác định hành vi khi thiếu hồ sơ hoặc khác Truyện, scope_for và ánh xạ biên của M3 để dùng chung.
- **Đã xong** Ba phương thức trong giao dịch bên gọi, bản giả và chín ca thử. Hai đường liệt kê dùng chung truy vấn. Lô kiểm cận trước khi bỏ trùng. Kho chưa gieo loại vẫn rỗng sau khi đọc.
- **Kiểm** Năm ca JSON khớp schema và kết quả ở cả hai bên cung cấp. API chưa có trên mã cũ, tám ca đối chiếu đỏ qua đường đọc cũ với lớp thử tạm, đã bỏ lớp này. Chạy đủ lệnh AGENTS.md, Rust đạt 2.100 ca, bỏ qua 4. Kiểm nhanh hết 900 giây ở cargo test khi chạy đồng thời, bộ đầy đủ đạt. Dùng môi trường có sẵn vì setup thiếu sudo.
- **Còn mở** P-M57 chuyển quan hệ ghi trước lúc gộp. Bên đọc chỉ theo chuyển hướng tới ID hiện hành.
- **Tiêu hao** 1 phiên. Môi trường không cung cấp % hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không có.
