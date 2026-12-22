# P-B42 · Lệnh Tauri của Wiki (phần hồ sơ, tên và bí danh)

- **Tạo lúc** 2026-12-20 21:05 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Wiki (P-B47, dự kiến), Tìm kiếm nhóm Hồ sơ Wiki (P-B29 dùng mẫu tới phiếu này), `lenh_nen_v0.toml` (mười lệnh `wiki_*` thêm 20/12, lệnh thứ mười một `wiki_profile_find` thêm 21/12), [P-M18](P-M18-wiki-tao-ho-so-ten-bi-danh-luu-tru.md).
- **Bản sửa của** Không có. Viết từ dự kiến đợt 3 (17/12) theo lệnh chủ dự án 20/12 20:56. Codec M2 ([P-M34](P-M34-codec-goi-wiki.md)) đã gộp. Mục, trường, giá trị, gộp hồ sơ, xóa vĩnh viễn và tham chiếu, sao chép theo phạm vi ([P-M27](P-M27-wiki-sao-chep-va-tham-chieu-theo-pham-vi.md)) để phiếu lệnh sau. Sửa 21/12 theo báo cáo định kì 01:30: bí danh ở Mục tiêu, nghĩa của `null` ở `wiki_alias_add`. Sửa 21/12 theo mô phỏng #504 (nhóm 2): kiểu Req/Res riêng, không sửa `contracts/wiki.rs`, không đăng ký `WikiSearchProjector`. Sửa 21/12 theo mô phỏng #504 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo lựa chọn D2, C1 (chủ dự án 13:54): tách `wiki_profile_find`, chờ P-M45.

- **Làn** B · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** — ([P-M45](P-M45-module-off-khi-tinh-nang-tat.md) đã gộp 21/12 #529, mã `module.off` khi tính năng tắt; [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) đã gộp 21/12 #279, registry codec chung của adapter; [P-M18](P-M18-wiki-tao-ho-so-ten-bi-danh-luu-tru.md), [P-M19](P-M19-hop-dong-doc-wiki-v1-that.md), [P-M34](P-M34-codec-goi-wiki.md) đã gộp); **Mở khóa** P-B47 (dự kiến)

## Mục lục đọc

**4 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B42`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 79–88 | 79–88 | 280 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 25–160 | 25–160 | 584 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 100–145 | 100–145 | 151 |
| 4 | `src-tauri/src/library.rs` | dòng 1–60 | 1–60 | 145 |

## Mục tiêu

Từ giao diện (hoặc bộ thử adapter), tác giả tạo hồ sơ «Hạnh», thêm bí danh «Hạnh Nhi», đổi tên chính giữ ID, đặt loại Nhân vật, tìm «hanh nhi» thấy hồ sơ, Lưu trữ rồi khôi phục, qua mười một lệnh Tauri sinh kiểu TS. Sao lưu rồi phục hồi qua adapter giữ hồ sơ (codec `m02_wiki` đã đăng ký).

## Điểm nối

- Ca dùng sẵn có: `create_profile`, `get_profile`, `set_profile_types`, `archive_profile`, `restore_profile` (`profile.rs`); `rename_profile`, `add_alias`, `edit_alias`, `remove_alias` (`profile/names.rs`); đọc danh sách qua `WikiReadProvider` (`wiki_reader.rs`, `profiles_list`, `find_by_name` của `wiki.v1`).
- Khuôn lệnh: hàm lệnh nhận Req, trả Res ở lõi (`n2_library::lib_story_create`), adapter một dòng.
- Codec `m02_wiki` của P-M34 → registry chung của adapter do P-B24 dựng (P-B24 đã nhận việc đăng ký `m02_wiki`; phiếu này chỉ kiểm có mặt). P-B24 gộp 21/12 (#279) có hàm dựng registry chung `package_codecs()` ở `src-tauri/src/backup.rs` (đăng ký `WikiPackageCodec`, `LegacyWikiCodec` cho cả đường chụp và đường nạp); phiếu này kiểm có mặt, không đăng ký lại (Quyết định TL 20/12 trên #279, mục 3; mô phỏng #504).
- [P-M45](P-M45-module-off-khi-tinh-nang-tat.md) (#529): ca dùng M2 trả `module.off` với `detail = "wiki.prof"` khi tính năng tắt; lệnh đi nguyên mã lõi, bộ thử adapter khẳng định mã này.

## Phạm vi sửa

`src-tauri/src/` (tệp lệnh mới cho M2, đăng ký lệnh), kiểu TS sinh lại; `crates/lilikan-core/src/modules/m02_wiki/` chỉ thêm tệp `commands.rs` (hàm lệnh Req → Res gọi ca dùng và `WikiReadProvider` sẵn có) (ngoại lệ làn D, ghi lý do trong PR). Không SQL, không nghiệp vụ ở adapter; không đổi ca dùng. Kiểu Req/Res khai riêng trong `commands.rs` (kèm `Serialize`, `Deserialize`, `TS`), không thêm derive lên kiểu của ca dùng hay của `crate::contracts`; thêm `pub mod commands;` vào `mod.rs` của mô-đun; chạy `python3 tools/gen_ts.py` để sinh lại `app/src/lib/bridge/gen/commands.ts` (sửa 21/12, mô phỏng #504). Không đăng ký `WikiSearchProjector` (phiếu nối nhóm Hồ sơ Wiki của Tìm kiếm).

## Hợp đồng

- Mười một lệnh ở `lenh_nen_v0.toml` dòng 79–89; tên kiểu PascalCase. Mutation có `op_id`; Res không có dữ liệu là `{}`.
- `wiki_profile_create`: Req theo `NewProfile`, `op_id` là ID hồ sơ; Res `{ profile_id }`.
- `wiki_profile_list`: Req `{ scope_id, types?, after?, limit? }` theo `ProfilesListRequest`; Res `{ items, next? }` theo `ProfilePage` (mặc định 50, tối đa 500).
- `wiki_profile_find`: Req `{ scope_id, text, language_tag?, limit? }` theo `FindByNameRequest`; Res `{ matches }` là `NameMatch[]` (mặc định 20). Hai lệnh tách theo lựa chọn D2 (chủ dự án chốt 21/12).
- `wiki_alias_add`: Res `{ name_id }` theo `add_alias`: `null` khi bí danh trùng tên chính sau bỏ dấu (ví dụ «Hanh» với «Hạnh»); bí danh tương đương đã có thì trả ID của bí danh đó.
- `wiki_profile_archive`, `wiki_profile_restore`: Req `{ op_id, profile_id, reason? }` dựng `ArchiveOperation`.
- Lỗi đi nguyên từ lõi (`input.invalid`, `notfound.object`, `contract.provider_off` khi đọc danh sách lúc Wiki tắt); lệnh ghi theo đúng kiểm tính năng của ca dùng (`module.off` kèm `detail = "wiki.prof"` sau P-M45), không thêm kiểm ở adapter.

**Chốt 21/12** (mô phỏng #504, chủ dự án đồng ý 09:03):

- Res không có dữ liệu là struct không trường kèm derive `TS`; dùng đúng kiểu TS sinh ra. `create_profile` giữ nguyên cách xử lý tiêu đề rỗng.
- Tên trường của `wiki_profile_list`, `wiki_profile_find` theo `wiki.v1` (lựa chọn D2).

## Miền hỗ trợ

MHT-02, MHT-06 (gửi lại).

## Tiến độ

- [x] Hàm lệnh và kiểu ở `commands.rs`, kiểu TS sinh
- [x] Mười một lệnh ở adapter
- [x] Bộ thử adapter, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu chạy qua lệnh, kết quả khớp ca dùng lõi.
- [x] Mỗi lệnh có một ca thành công và một ca lỗi đi nguyên mã lõi.
- [x] `wiki_profile_list` qua 3 trang `limit = 2`: không lặp, không sót.
- [x] `wiki_profile_find` với «hanh nhi» ra hồ sơ Hạnh qua bí danh; `text` rỗng: lỗi đi nguyên từ `find_by_name`.
- [x] Sao lưu rồi phục hồi qua adapter giữ hồ sơ, tên, bí danh.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mục, trường và giá trị, gộp và hoàn tác gộp, xóa vĩnh viễn, tham chiếu và sao chép theo phạm vi (P-M27): phiếu lệnh sau (khi P-M27 đã gộp, `wiki_profile_list` gồm cả hồ sơ Dùng chung đã tham chiếu; phiếu này không viết ca cho điểm đó); nối nhóm Hồ sơ Wiki của Tìm kiếm; giao diện (P-B47).

## Bàn giao

- **Đã đọc 12/12 mục bước + 4/4 mục phiếu**, Rust 1/1, TS 1/1. Đọc thêm dòng 89 của `lenh_nen_v0.toml` cho lệnh gỡ, SO_HUU và danh mục để đối chiếu phạm vi, mã. Xem chữ ký M2, wiki.v1, ArchiveOperation, mẫu IPC và registry P-B24 để nối lệnh. Kiểm thân `wiki_reader.rs` vì ca chuỗi rỗng, `package/{capture,records,load}.rs` vì ca sao lưu đỏ. Tra mẫu PR, khung phieu-viec, danh sách duyet-pr để tự duyệt L2.
- **Đã xong** 99aefef0 nối 11 lệnh vào ca dùng và bộ đọc M2, sinh kiểu và cầu nối TS. Đổi tên giữ ID, tên cũ thành bí danh. Ba trang 2/2/1 đủ 5 ID. Gửi lại lượt tạo giữ ID. Chụp và nạp lại hồ sơ Nhân vật giữ tên, loại và bí danh qua registry hiện có.
- **Kiểm** 15/15 ca IPC đỏ trên mã cũ do thiếu lệnh, xanh sau đăng ký. 26/26 ca sinh kiểu đạt. Cargo fmt, clippy, test, kiểm SQLite, hợp đồng, mọi check_*.py, pnpm check, lint, format:check đạt. Dùng môi trường có sẵn vì setup thiếu sudo.
- **Còn mở** giao diện P-B47 và nối Tìm kiếm thuộc phiếu sau.
- **Tiêu hao** 1 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc ngữ cảnh đỉnh.
- **Câu hỏi cho chủ dự án**
  - `find_by_name` so khớp cả chuỗi rỗng. Kho thử trả `matches: []`. Giữ nguyên kết quả lõi, không thêm lỗi IPC. Có sửa mô tả nghiệm thu cho khớp wiki.v1 không?
  - Hồ sơ không nhãn tạo được nhưng `vault_backup_now` trả `io.unreadable` vì codec ghi `profile_type` null rồi đòi chuỗi. Có tách phiếu M2 xử lý không? P-B42 không sửa codec hay ép nhãn.
