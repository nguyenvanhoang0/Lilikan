# P-G92 · Kho chỉ hỏng một phần: một Chương, hay riêng nhật ký viết, thì không phải thay cả kho

- **Tạo lúc** 2027-01-01 11:35 (UTC+07:00)
- **Ảnh hưởng đến** mở Chương, mở kho.
- **Bản sửa của** Không có. Câu hỏi để lại của [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md): duyệt và Bàn giao [#1689](https://github.com/nguyenvanhoang0/Lilikan/pull/1689).

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N4), Hợp đồng, UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md), [P-G65](P-G65-phuc-hoi-nhan-lai-nhat-ky.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G92`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/opening.rs` | dòng 150–225 | 150–225 | 268 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/storage/migration.rs` | dòng 150–262 | 150–262 | 364 |
| 3 | `docs/phieu/P-G11-phuc-hoi-khi-ban-lam-viec-hong.md` | dòng 28–75 | 28–75 | 1.130 |
| 4 | `docs/phieu/P-G65-phuc-hoi-nhan-lai-nhat-ky.md` | dòng 28–60 | 28–60 | 793 |

## Mục tiêu

Ổ đĩa làm hỏng vài byte trong Chương 12. Mở Chương 12: app nói chữ của bản này không đọc được, và mời mở mốc gần nhất còn đọc được, «hôm qua 21:40», hay lấy Chương này từ gói sao lưu. Các Chương khác không đổi gì. Nay khung chỉ có câu lỗi.

Nhật ký viết hỏng mà bản văn còn lành: kho vẫn mở, nhật ký lấy lại từ gói sao lưu. Nay app mời thay cả kho.

## Bất biến

1. Phần còn đọc được không bị thay bằng bản cũ hơn.
2. Không xóa phần hỏng: cất lại, và nói cất ở đâu.
3. Không tự chọn thay tác giả khi việc đó làm mất chữ.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca đầu ở Mục tiêu, chọn mốc gần nhất | giữa lượt ghi | bản đang viết là mốc đó, như một lượt Khôi phục; các phiên bản khác giữ nguyên |
| 2 | Không mốc nào của Chương đọc được | — | chỉ còn lối lấy từ gói sao lưu; không có gói thì nói thẳng, kèm «Xem trong thư mục kho» |
| 3 | Lấy Chương 12 từ gói | — | chỉ Chương 12 đổi; dùng đường nhập gói sẵn có với một mục |
| 4 | Phần hỏng nằm ở một mốc cũ, không phải bản đang viết | — | như [P-G40](P-G40-moc-cu-hong-khong-chan-mo-app.md): kho và Chương mở bình thường |
| 5 | Chỉ `journal.sqlite3` hỏng hoặc mất | giữa lượt thay | kho mở; cất tệp hỏng, lấy nhật ký từ gói mới nhất đọc được, không có thì dựng mới; một dòng nói thiếu từ ngày nào |
| 6 | Cả nhật ký lẫn bản văn hỏng | — | như P-G11 |
| 7 | Ổ báo lỗi đọc vùng hỏng (mã CRC của Windows) | — | nói ổ đĩa có vùng hỏng, khuyên chép sang ổ khác; mời phục hồi sang **chỗ khác**, không ghi đè lên ổ đó |
| 8 | Kho chỉ đọc; gửi lại cùng `op_id` | — | chỉ xem được mốc cũ; một kết quả |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/`, `n4_versions/` và bộ thử; `src-tauri/src/vault.rs`, `vault/`, `editor.rs`; `docs/phat-trien/hop-dong/` (`loi.toml`, `lenh_nen_v0.toml`), phiếu cho phép; `app/src/app/DocPane.svelte`, `VaultGate.svelte`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Ca 1: dùng ca dùng Khôi phục của N4, không viết đường ghi thứ hai. Bản hỏng giữ nguyên trong kho.
- Ca 5: lấy nhật ký bằng phần P-G65 đã dựng.
- Hộp và câu chữ: bản sao thiết kế chưa vẽ, ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-07; 1.100 và 1.440 px.
- **Ngoài miền:** sửa từng byte; nhiều Chương hỏng cùng lúc (làm lần lượt).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 5 đỏ trước khi sửa.
- [ ] **Người kiểm:** thử ca 1, 5 trên Windows với kho thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật «thế nào là hỏng» của P-G11 cho cả kho.

## Bàn giao

Điền trước khi mở PR.
