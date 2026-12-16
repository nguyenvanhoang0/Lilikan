# P-M15 · Dấu Wiki Dùng chung cho sao lưu

- **Tạo lúc** 2026-12-16 15:10 (UTC+07:00)
- **Ảnh hưởng đến** [P-A16](P-A16-sao-luu-cuoi-phien-va-tao-bu.md) (Bất biến «Dấu Wiki Dùng chung»: A16 chỉ nhận closure `DependencyStamp`, hàm lấy dấu do bên sở hữu dữ liệu cung cấp), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (nối closure vào `vault_backup_now` và `vault_backup_list`).
- **Bản sửa của** Không có; hàm còn thiếu mà kế hoạch P-B24 (#279) nêu ở mục «Cần chốt».

- **Làn** D · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Thẳng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** [P-A16](P-A16-sao-luu-cuoi-phien-va-tao-bu.md); **Mở khóa** phần sao lưu của [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md)

## Mục lục đọc

**3 mục · khoảng 100 chữ.** In đúng mục bằng `python3 tools/check_phieu_doc.py --print P-M15`. Ghi số mục đã đọc trong Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A16-sao-luu-cuoi-phien-va-tao-bu.md` | dòng 35–35 | 35–35 | 44 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 300–315 | 300–315 | 36 |
| 3 | `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` | dòng 83–90 | 83–90 | 37 |

Ngoài bảng: DDL `wiki_profiles` và bảng con trong `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql`; `modules/m02_wiki/mod.rs` để đặt tên hàm cho đúng kiểu mô-đun.

## Mục tiêu

Thêm vào M2 một hàm đọc trong giao dịch của bên gọi, trả dấu của tập hồ sơ Wiki Dùng chung mà một phạm vi đang dùng, để adapter dựng `DependencyStamp` cho sao lưu. Dấu đổi khi nội dung của một hồ sơ Dùng chung đã được phạm vi đó tham chiếu đổi; dấu giữ nguyên khi hồ sơ Dùng chung khác đổi. Ví dụ: Truyện A tham chiếu hồ sơ H1 qua `scope_shared_refs`; sửa tiêu đề H1 → dấu đổi; sửa hồ sơ H2 không được A tham chiếu → dấu giữ.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (tệp mới `shared_stamp.rs` và `shared_stamp/tests.rs`, khai ở `mod.rs`). Không đổi `n1_vault`, DDL, migration, lệnh hay `DependencyStamp`. Chỉ đọc bảng bằng SQL đọc; không ghi.

## Hợp đồng

- Chữ ký gợi ý: `shared_wiki_stamp(tx: &Transaction<'_>, using_scope: ScopeId) -> Result<Option<String>, AppError>`; người làm chọn tên cuối theo kiểu của `m02_wiki`.
- Tập đọc: hồ sơ Wiki mà `using_scope` tham chiếu qua `scope_shared_refs` (`object_kind = wiki_profile`) và chủ sở hữu là phạm vi Thư viện; không có tham chiếu nào → `None`.
- Dấu là chuỗi băm ổn định từ các hồ sơ đó theo thứ tự `profile_id` tăng: mỗi hồ sơ góp ID, tình trạng vòng đời, các cột của `wiki_profiles` và **nội dung** (không chỉ mốc giờ) các dòng con thuộc hồ sơ ở mọi bảng `wiki_*` có khóa `profile_id` (gồm `wiki_profile_types`, `wiki_sections`, `wiki_attributes`, `wiki_names`, `wiki_tag_links` và bảng giá trị, đích tham chiếu của `0002`), mỗi bảng xếp theo khóa chính. Lý do (16/12): `wiki_profile_types`, `wiki_sections`, `wiki_names` không có cột `updated_utc_ms`, và sửa mục (`section.rs`) không cập nhật `wiki_profiles.updated_utc_ms`, nên băm mốc giờ sẽ bỏ sót. Cùng dữ liệu → cùng chuỗi giữa hai lần gọi và giữa hai tiến trình. Dùng bộ băm đã có trong lõi.
- Đổi tiêu đề, đổi giá trị trong mục con, Lưu trữ hồ sơ, bỏ tham chiếu → dấu đổi. Thêm tham chiếu tới hồ sơ mới → dấu đổi.

## Miền hỗ trợ

Trong miền: Wiki cơ bản v1, phạm vi Truyện dùng hồ sơ Dùng chung của Thư viện, tối đa vài nghìn hồ sơ. **Ngoài miền:** Wiki nâng cao và dữ liệu Dùng chung ngoài Wiki (Timeline, Ý tưởng); hồ sơ `purged_stub` được tính theo dòng sổ hiện có, không dựng lại phần đã xóa.

## Nghiệm thu

- [ ] Không có tham chiếu Dùng chung → `None`.
- [ ] Sửa tiêu đề hồ sơ được tham chiếu → dấu đổi; sửa hồ sơ không được tham chiếu → dấu giữ.
- [ ] Sửa giá trị mục con, Lưu trữ hồ sơ, thêm và bỏ tham chiếu → dấu đổi từng ca.
- [ ] Đổi loại hồ sơ, đổi tên hoặc ẩn hay dời một mục, thêm tên gọi của hồ sơ Dùng chung → dấu đổi từng ca (các bảng này không có mốc giờ).
- [ ] Hai lần gọi liên tiếp trên cùng dữ liệu, và một lần trên bản sao dữ liệu mở ở tiến trình khác → cùng chuỗi.
- [ ] Ca đi qua `Backup::status` với closure bọc hàm này: sửa Wiki Dùng chung mà `commit_seq` Truyện giữ nguyên → `pending`, đúng ca 13 của P-A16.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nối vào lệnh Tauri (P-B24); dấu cho dữ liệu Dùng chung ngoài Wiki; đổi cách A16 so dấu.

## Bàn giao

- **Đã đọc** (điền khi làm)
