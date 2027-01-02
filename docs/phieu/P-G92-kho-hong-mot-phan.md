# P-G92 · Kho chỉ hỏng một phần: một Chương, hay riêng nhật ký viết, thì không phải thay cả kho

- **Tạo lúc** 2027-01-01 11:35 (UTC+07:00)
- **Ảnh hưởng đến** mở Chương, mở kho.
- **Bản sửa của** Không có. Câu hỏi để lại của [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md): duyệt và Bàn giao [#1689](https://github.com/nguyenvanhoang0/Lilikan/pull/1689). TL sửa 1/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1230.md). TL sửa 1/1 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1830.md). TL sửa 1/1 theo [đối chiếu giao diện 1/1 19:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/1910-su-co.md). TL sửa 1/1 theo mô phỏng [#1885](https://github.com/nguyenvanhoang0/Lilikan/pull/1885). TL sửa 1/1 theo mô phỏng [#1891](https://github.com/nguyenvanhoang0/Lilikan/pull/1891).

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N4), Hợp đồng, UI/UX · **Mô phỏng** #1891 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G73](P-G73-giu-ban-truoc-khi-nang-cap-kho.md), [P-G60](P-G60-xoa-toan-bo-nhat-ky-viet.md) ([P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md) đã gộp #1689) ([P-G65](P-G65-phuc-hoi-nhan-lai-nhat-ky.md) đã gộp #1679); **Mở khóa** —

## Mục lục đọc

**12 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G92`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-G11-phuc-hoi-khi-ban-lam-viec-hong.md` | dòng 28–75 | 28–75 | 1.130 |
| 2 | `docs/phieu/P-G65-phuc-hoi-nhan-lai-nhat-ky.md` | dòng 28–60 | 28–60 | 884 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 247–276 | 247–276 | 79 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 892–912 | 892–912 | 73 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 1009–1042 | 1009–1042 | 120 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/storage/probe.rs` | dòng 115–145 | 115–145 | 160 |
| 7 | `crates/lilikan-core/src/foundation/n4_versions/restore.rs` | dòng 44–139 | 44–139 | 319 |
| 8 | `crates/lilikan-core/src/foundation/n4_versions/content.rs` | dòng 55–110 | 55–110 | 166 |
| 9 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 437–462 | 437–462 | 97 |
| 10 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 627–640 | 627–640 | 39 |
| 11 | `app/src/app/DamagedChapter.svelte` | dòng 1–68 | 1–68 | 208 |
| 12 | `src-tauri/src/vault/replaced.rs` | dòng 148–184 | 148–184 | 155 |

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
| 2 | Không mốc nào của Chương đọc được | — | chỉ còn lối lấy từ gói sao lưu; không có gói thì nói thẳng, kèm «Xem trong thư mục kho» (`vault_folder_show` sẵn có) |
| 1b | Như ca 1, Chương có hai cảnh, năm tên đã nối theo chữ | — | khôi phục được. Bản cũ không đọc được thì coi như không có, dò chỗ bằng chữ trích đã lưu; không chắc thì «Cần gắn lại». Nay lượt dò đọc bản ngay trước, chính là bản hỏng, nên cả lượt bị bỏ |
| 1c | Một gói sao lưu đọc được có **đúng** chữ đó (cùng mã nội dung) | giữa lượt thay | mời lối này **trước** mốc hôm qua: cất phần hỏng ra tệp rồi mới thay; không mất chữ nào. Ngắt ở giữa thì mở lại vẫn là bản hỏng kèm tệp đã cất, chạy lại được |
| 1d | Gõ lại đúng bài cũ, hay nhập Chương từ gói mà chữ trùng mã với phần hỏng | — | dòng cũ đọc thử không được thì cất ra tệp rồi ghi lại; dòng cũ lành thì giữ. Nay lượt ghi thấy trùng mã nên bỏ qua, báo đã lưu mà lần sau vẫn không đọc được |
| 3 | Lấy Chương 12 từ gói | — | chỉ Chương 12 đổi; dùng đường nhập gói Thư viện sẵn có, chỉ chọn Chương 12. Không thêm `PackageScope` |
| 3b | Mở một Chương hỏng (HD-490) | — | **không** hiện hộp «Không mở được trang này» che mất lối phục hồi; khung nói thẳng về Chương, không nhắc «tệp không phải của Lilikan»; con trỏ ở nút phục hồi, hủy hộp phục hồi thì về đúng nút đó. Mở lại app ở Chương hỏng mà chưa biết tên thì bỏ câu có tên, không ghi «Chương này» trong ngoặc |
| 4 | Phần hỏng nằm ở một mốc cũ, không phải bản đang viết | — | như [P-G40](P-G40-moc-cu-hong-khong-chan-mo-app.md): kho và Chương mở bình thường |
| 5 | Chỉ `journal.sqlite3` hỏng hoặc mất | giữa lượt thay | kho mở; cất tệp hỏng, lấy nhật ký từ gói mới nhất đọc được, không có thì dựng mới; một dòng nói thiếu từ ngày nào |
| 6 | Cả nhật ký lẫn bản văn hỏng | — | như P-G11 |
| 5b | Tác giả đã xóa toàn bộ nhật ký ([P-G60](P-G60-xoa-toan-bo-nhat-ky-viet.md)), tuần sau tệp nhật ký hỏng | — | chỉ lấy gói tạo **sau** giờ xóa; không lấy từ bản giữ của [P-G73](P-G73-giu-ban-truoc-khi-nang-cap-kho.md) nếu biên nhận ghi nhật ký đã xóa; không có thì dựng mới và nói rõ |
| 7 | Ổ báo lỗi đọc vùng hỏng (mã CRC của Windows) | — | nói ổ đĩa có vùng hỏng, nhắc sao lưu sang ổ khác và phục hồi ở máy hay ổ lành; không ghi đè lên vùng đó. Lõi trả mã mới `io.disk_error` (không thử lại, hiện hộp), nay chung mã `db.integrity` |
| 8 | Kho chỉ đọc; gửi lại cùng `op_id` | — | chỉ xem được mốc cũ; một kết quả |

## Phạm vi sửa

`crates/lilikan-core/src/common/error.rs` (mã `io.disk_error`), `crates/lilikan-core/src/foundation/n1_vault/`, `n3_editor/` (dò chỗ khi bản trước hỏng, ca 1b), `n4_versions/` và bộ thử; `src-tauri/src/vault.rs`, `vault/`, `editor.rs`, `main.rs`; `docs/phat-trien/hop-dong/` (`loi.toml`, `lenh_nen_v0.toml`), phiếu cho phép; `app/src/app/DocPane.svelte`, `DamagedChapter.svelte`, `VaultGate.svelte`, `app/src/lib/features/library/` (`LoadError.svelte`), `app/src/lib/features/settings/` (`vault-damage.svelte.ts`), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Ca 1: dùng ca dùng Khôi phục của N4, không viết đường ghi thứ hai. Hàng của bản hỏng ở `doc_revisions` giữ nguyên trong kho.
- **Nơi cất (ca 1c, 1d, 5):** mỗi lượt cất là **một thư mục con** `vaults.replaced/<mã kho>/<giờ>/` theo khuôn `free_kept_name`, để `vault_replaced_folder_show` mở đúng; trong đó tệp mang mã nội dung. Đường dẫn do tầng Tauri đưa vào `Vault` lúc mở kho (trống trong bộ thử thì không cất được, trả lỗi, không đè); `ContentBlob::store` và `restore_blob` lấy từ đó, nên đường gõ lại và đường nhập gói cùng cất. Ghi tệp xong và đồng bộ xong mới đổi dòng trong kho.
- **Ca 3b:** kiểm cả kho trả «lành» mà riêng chữ của Chương không đọc được thì vẫn hiện khung Chương hỏng. Không đổi `probe.rs`.
- Ca 5, tệp **mất**: nay lõi tự dựng tệp trống mà không báo (`storage/mod.rs`, và `probe.rs` coi là lành); phải coi như hỏng. Kho mới tạo thì không phải mất.
- Ca 5: lấy nhật ký bằng phần P-G65 đã dựng.
- Hộp và câu chữ: bản sao thiết kế chưa vẽ, ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-07; 1.100 và 1.440 px.
- **Ngoài miền:** sửa từng byte; nhiều Chương hỏng cùng lúc (làm lần lượt); đặt bản làm việc ở ổ khác.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1b, 1d, 5, 5b đỏ trước khi sửa.
- [ ] **Người kiểm:** thử ca 1, 5 trên Windows với kho thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật «thế nào là hỏng» của P-G11 cho cả kho.

## Bàn giao

Điền trước khi mở PR.
