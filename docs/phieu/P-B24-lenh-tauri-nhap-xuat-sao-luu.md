# P-B24 · Lệnh Tauri nhập, xuất, sao lưu và hộp chọn tệp

- **Làn** B · **Bước** Đợt 2 (2c) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A16](P-A16-sao-luu-cuoi-phien-va-tao-bu.md), [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md), [P-A18](P-A18-nhap-goi-co-xem-truoc.md), [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md), [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md), [P-A19](P-A19-xuat-chuong-markdown.md), [P-C13](P-C13-khoi-phuc-va-dung-lai-chi-muc.md) (dựng chỉ mục sau phục hồi); **Mở khóa** P-B28

## Mục lục đọc

**4 mục · khoảng 5.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B24`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B22-man-chua-mo-kho-theo-a19.md` | Đã chốt (11/12 chiều, sửa 12/12 theo duyệt vòng 1 của #154, TL) | 33–41 | 392 |
| 2 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | toàn tệp | 1–73 | 1.490 |
| 3 | `src-tauri/src/vault.rs` | toàn tệp | 1–539 | 2.214 |
| 4 | `docs/quy-trinh/quy-uoc-ma.md` | toàn tệp | 1–99 | 1.494 |

Ngoài bảng: Bàn giao của P-A16, P-A17, P-A18, P-A25, P-A26, P-A19 và P-C13 sau khi gộp (chữ ký hàm lõi); `src-tauri/src/state.rs`; `docs/phat-trien/hop-dong/loi.toml` cho `hien` của từng mã.

## Mục tiêu

Nối hàm lõi vào lệnh Tauri: `vault_backup_now`, `vault_backup_list`, `vault_backup_restore`, `vault_import_preview`, `vault_import`, `vault_export`, `vault_job_status`, `vault_rebuild_folder`, `vault_folder_relink`, kèm hộp chọn tệp hoặc thư mục của hệ điều hành. Lệnh chỉ chuyển đổi: không SQL, không nghiệp vụ. Kiểm bằng: gọi mỗi lệnh qua Tauri với bản giả hàm lõi, `job_id` trả về và `vault_job_status` báo tiến độ.

## Nội dung cần làm

1. Mỗi lệnh đúng tên, một `Req` một `Res`, `Result<Res, AppError>`, mutation có `op_id`, theo `lenh_nen_v0.toml` (không đổi tên, không thêm lệnh).
2. Hộp chọn tệp hoặc thư mục: lệnh `pick_*` đã có hoặc cần thêm theo `quy-uoc-ma.md`; **Cần chốt** nếu `lenh_nen_v0.toml` chưa có tên (dừng ở bước kế hoạch, TL thêm).
3. Việc nền: lệnh mutation trả `job_id` ngay; tiến độ qua `vault_job_status`; hủy qua cơ chế hủy việc nền đã có (không thêm lệnh mới).
4. Ánh xạ lỗi từ lõi sang `AppError` đúng mã ở `loi.toml` (`io.disk_full`, `io.unreadable`, `io.legacy_encoding`, `vault.id_mismatch`, `vault.format_newer`, `vault.locked`, `op.cancelled`, …).
5. Đăng ký lệnh ở `main.rs`; nối cầu `app/src/lib/bridge/` nếu lệnh dùng giao diện (kiểu TS sinh bằng `python3 tools/gen_ts.py`, commit kèm).
6. Nối đúng trạng thái adapter theo quy tắc "trạng thái ở adapter" của `phieu-viec.md`: mọi đường ghi và xóa trạng thái nhớ (ví dụ đích lượt mở gần nhất) được liệt kê trong kế hoạch.
7. Sau khi P-A17 dựng và kho mới đã đăng ký thành công, gọi điểm lõi dựng chỉ mục của P-C13 cho kho đã đăng ký. Trong miền MHT-02/05, kho phục hồi có ID bền, thiếu Index → nhận việc dựng và `search_status.updating = true` trong khi việc đang chạy. Nếu đăng ký lỗi → 0 lượt dựng. Lỗi khi bắt đầu dựng chỉ mục sau đăng ký giữ kho đã đăng ký để thử lại.
8. Nối trình kiểm và hàm nạp Wiki của P-M13 vào đường dựng P-A17. Nối giao diện đăng ký P-A17 vào sổ đang có theo MHT-05. Tra `job_id` cùng dấu kê khai và đích trước khi cấp kho hoặc dựng lại. Dưới khóa sổ, ý định phục hồi ghi bền ID trước đổi tên, chỉ cho phép hoàn tất từ bản đã đọc kiểm đủ. Chốt mục kho và kết quả `job_id` trong cùng lần thay `vaults.json`. Chốt giữ `open_seq = 0` và giờ mở `null`. Đường mở thông thường giữ hành vi P-B11. Ví dụ: tiến trình ngắt sau công bố J1 → lần sau đọc lại sổ trả V1, chỉ một mục và một bản làm việc. Nếu lần sau đưa J1 với gói hoặc đích khác → `conflict.state` trước ghi. Dùng lại khóa tệp và đường công bố của sổ hiện tại.
9. Chuyển nguyên trường lỗi `destination/synced_destination` từ A16 cho bên hiển thị hướng dẫn chọn NTFS cục bộ. Ví dụ: đích OneDrive → có khóa cảnh báo, ổ bị rút → giữ chẩn đoán P-A23. Nối nhà cung cấp dấu Wiki Dùng chung của lõi vào yêu cầu A16 và giữ giao dịch chụp của bên gọi. Khi thế hệ 41 đang chạy, danh sách vẫn trả thế hệ 40 đã xác thực và độ phủ 40.

## Phạm vi sửa

`src-tauri/src/` (tệp mới `backup.rs`, `import_export.rs`; `main.rs` để đăng ký; `state.rs` nếu cần trạng thái việc nền); `app/src/lib/bridge/gen/commands.ts` (sinh lại). Không chạm `crates/` (ngoài việc gọi), `app/src/` giao diện, migration.

## Hợp đồng

Không đổi tên lệnh hay mã lỗi. Nếu cần trường mới trong `Req`/`Res`: ghi **Cần chốt** và dừng ở kế hoạch.

## Điểm nối

- `P-A18` (PR #233, chưa gộp; TL điền đủ mục này khi các phiếu cần có trước đã gộp) → `vault_import_preview(&Vault, &Path, &CodecRegistry) -> Result<ImportPreview, AppError>` ở `n1_vault/import/mod.rs`. **Cảnh báo về `ImportMatch.can_reuse` (15/12, TL):** với đối tượng không phải revision, `can_reuse = false` kèm `conflict = None` nghĩa là «chưa so» (P-A25 so ở vùng tạm), không phải «không dùng lại được»; chỉ revision có `conflict.state` (`detail.kind = "identity"`) mới là «khác». Adapter chuyển nguyên hai trường, không suy ra cờ hay chữ «không dùng lại». Ví dụ: xem trước gói của chính kho, Chương `c1` không đổi → `Res` mang `can_reuse: false`, `conflict: null`, và màn nhập không được hiện mục này là «không dùng lại». Cần trường riêng cho «chưa so» trong `Res` thì ghi **Cần chốt** theo mục Hợp đồng.

## Dữ liệu

Không migration. Không SQL ở adapter.

## Miền hỗ trợ

- Trong miền: Windows cục bộ, thư mục NTFS, tên có dấu (MHT-07 đến MHT-11) theo hàm lõi.
- **Ngoài miền:** thư mục OneDrive, Dropbox (lõi từ chối, adapter chỉ chuyển mã lỗi); hộp chọn trên ổ mạng; đo hiệu năng.

## Tiến độ

- [ ] Kế hoạch (danh sách lệnh, hộp chọn, trạng thái adapter, Cần chốt nếu có)
- [ ] Lệnh sao lưu và phục hồi, xuất
- [ ] Lệnh nhập có xem trước, dựng lại và chỉ chỗ mới
- [ ] Hộp chọn, ánh xạ lỗi, đăng ký IPC, kiểu TS sinh
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Mỗi lệnh có ca qua Tauri với hàm lõi giả: thành công, lỗi đúng mã, hủy
- [ ] Ca thật của `vault_backup_restore` qua P-A17: đăng ký thành công mới khởi động đúng một việc dựng chỉ mục C13, quan sát `updating`; đăng ký lỗi thì không khởi động
- [ ] Lặp ca 3–4 của A17 với gói thật, `vaults.json` thật và trạng thái adapter mở lại từ đĩa. Ngắt trước công bố → chưa có mục kho; thử lại công bố đúng một mục. Ngắt sau công bố trước trả kết quả → cùng `job_id` trả đúng ID đã lưu, không thêm bản làm việc. Kiểm ca kề đổi gói hoặc đích và chạy lại các ca P-B11 (kể cả sổ cũ).
- [ ] Mọi lệnh đã đăng ký ở `main.rs`
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Màn giao diện sao lưu, nhập, xuất (P-B26, P-B28); hàm lõi (P-A16 đến P-A19); lệnh tìm (P-B29).

## Bàn giao

(Người làm điền khi xong)
