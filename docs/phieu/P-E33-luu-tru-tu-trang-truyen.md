# P-E33 · Lưu trữ Chương, bản thảo và cả Quyển từ trang Truyện

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, trang Lưu trữ.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 5. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa tiếp theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 6, 7. TL sửa theo mô phỏng [#1163](https://github.com/nguyenvanhoang0/Lilikan/pull/1163) 29/12.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1163 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A74](P-A74-lenh-luu-tru-va-khoi-phuc.md), [P-B80](P-B80-luu-tru-xoa-khoi-phuc.md) đã gộp) ([P-A83](P-A83-xem-truoc-khi-luu-tru.md) đã gộp #1151) ([P-E20](P-E20-noi-trang-luu-tru.md) đã gộp #1081) ([P-E11](P-E11-gom-chuong-va-nhan-chuong.md) đã gộp #1095); **Mở khóa** [P-A95](P-A95-hai-lua-chon-khi-xoa-luu-tru-quyen.md)

## Mục lục đọc

**9 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E33`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/archive/ArchiveDialog.svelte` | dòng 1–60 | 1–60 | 265 |
| 2 | `app/src/lib/features/archive/undo-toast.ts` | dòng 1–15 | 1–15 | 97 |
| 3 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 32–35 | 32–35 | 154 |
| 4 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 9–43 | 9–43 | 227 |
| 5 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 77–92 | 77–92 | 246 |
| 6 | `app/src/lib/features/library/StoryPage.svelte` | dòng 588–668 | 588–668 | 199 |
| 7 | `app/src/lib/features/library/VolumePage.svelte` | dòng 195–290 | 195–290 | 245 |
| 8 | `app/src/lib/features/library/DraftList.svelte` | dòng 75–105 | 75–105 | 59 |
| 9 | `app/src/lib/features/archive/VolumePage.svelte` | dòng 130–160 | 130–160 | 108 |

## Mục tiêu

Ở trang Quyển 2, tác giả bấm ⋯ của Chương 12 › Lưu trữ. Hộp nêu 2 bản thảo cấu thành Chương, 3 ghi chú và số phiên bản đi cùng. Chương rời danh sách, Chương 13 thành 12, thông báo có Hoàn tác và «Xem trong Lưu trữ».

## Phạm vi sửa

`app/src/lib/features/archive/`, `features/structure/` (`ChapterRows`, `ChapterPanel`, `LiveChapters`), `features/library/` (`VolumePage`, `StoryPage`, `DraftList`, `DraftSection`, `library-adapter`), chỗ ghép ở `app/src/app/App.svelte`, `app/src/lib/bridge/`, `app/tests/`. Không sửa lõi.

## Hợp đồng

- Gắn thẳng vào trang Truyện và trang Quyển, **không** thêm `register.ts`; `archive-actions` ở lại bản mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Lệnh `vault_archive` cho Chương, bản thảo; Quyển qua `lib_volume_delete` với lựa chọn đã chốt 24/12: bản thảo đi theo Quyển.
- **Chỗ bấm:** Lưu trữ Chương ở ⋯ của hàng Chương, ở trang Quyển và ở khối Chương ngoài Quyển của trang Truyện (`structure/ChapterRows`, một chỗ dùng cho cả hai); Chương trong Quyển trên trang Truyện vẫn là danh sách tên. Lưu trữ cả Quyển ở ⋯ mới tại đầu trang Quyển. Bản thảo ở dòng của nó.
- Rời Soạn thảo đã phải lưu xong nên không có chữ chờ ở đây; bản thảo đang giữ quyền sửa thì lõi trả `conflict.edit_rights`: báo, không ghi.
- `extra` sai: lưu trữ ngay, có Hoàn tác. Đúng: mở hộp, nhãn «Bản thảo cấu thành Chương». Quyển có `outcome` là `delete_empty`: câu và nút nói rõ là xóa hẳn, không có «Xem trong Lưu trữ», Hoàn tác bằng `lib_volume_delete_undo`.
- Số ở hộp đọc từ `vault_archive_preview` ([P-A83](P-A83-xem-truoc-khi-luu-tru.md)), đủ ba số như trang Lưu trữ; đọc lỗi thì không lưu trữ. **Câu báo và Hoàn tác theo `archived` mà lệnh ghi trả,** không theo `outcome` xem trước: nơi khác có thể vừa dời hết Chương đi. Bản thảo có phiên bản cũ: lưu trữ ngay, có Hoàn tác.

| Việc | Ghi | Hoàn tác |
|---|---|---|
| Chương, bản thảo | `vault_archive` | `vault_restore`, `outside_volume` sai |
| Quyển có nội dung | `lib_volume_delete`, `mode: archive` | `vault_restore` với ID Quyển |
| Quyển trống | cùng lệnh, trả `archived` sai | `lib_volume_delete_undo` |

- Hoàn tác bị `conflict.state`: «Không hoàn tác được vì mục này đã đổi ở nơi khác», kèm «Xem trong Lưu trữ». Lỗi khác: bấm lại với cùng `op_id`. `runUndo` nay không bắt lỗi: sửa.
- Hoàn tác trả đúng vị trí cũ; Chương khác đã đổi chỗ thì theo lõi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Truyện 3.000 Chương.
- **Ngoài miền:** Xóa Quyển, Xóa Chương ([P-A95](P-A95-hai-lua-chon-khi-xoa-luu-tru-quyen.md)); xóa vĩnh viễn; lưu trữ nhiều Chương một lượt; lưu trữ từ Soạn thảo.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Đi hết Mục tiêu. Gõ dở ở Chương đó, về trang Quyển, lưu trữ, khôi phục: chữ còn đủ.
- [x] Lưu trữ Chương 12 rồi cả Quyển 2, bấm Hoàn tác của Chương 12: có câu báo. Bấm Lưu trữ hai lần nhanh: một lượt ghi. Hết hạn chờ rồi bấm lại: thành công.
- [x] Số ở hộp bằng số ở trang Lưu trữ sau đó.
- [x] Hoàn tác sau khi đã dời Chương khác.
- [x] Lưu trữ Chương cuối cùng của Truyện: trang hiện trạng thái trống.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1247 đã duyệt Đạt.
- [ ] **Người kiểm:** thử trên Windows với kho thật.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Xóa vĩnh viễn (chờ chủ dự án chốt).

## Bàn giao

- **Đã đọc:** 9/9. Đọc thêm: mô phỏng #1163; `LiveChapters`, `live-moves.ts` (khuôn Hoàn tác, gửi lại); `VaultArchive`, `vault-restore.ts`, `vault-rows.ts` (mã lỗi, `?focus=`); `archive_preview.rs`, `archive_commands.rs` (mã lỗi, số đếm); bộ lệnh mẫu.
- **Đã xong:** «Lưu trữ» ở ⋯ của hàng Chương (trang Quyển, khối ngoài Quyển), ở dòng bản thảo; «Lưu trữ cả Quyển…» ở ⋯ mới đầu trang Quyển. Luồng ở `archive/LiveArchive.svelte`, vỏ nối với hai trang qua `bridge/archive-request.ts` (RG-06).
- **Lỗi:** đọc số lỗi hay ghi lỗi thì mở hộp có Thử lại; lượt chưa rõ kết quả giữ `op_id` tới khi rời trang. Lõi từ chối thì báo và đọc lại trang. Hoàn tác lỗi thì báo, giữ Hoàn tác và đọc lại trang, vì lượt đó có thể đã tới kho.
- **Kiểm:** `archive-story.spec.js` 24 ca. Sau duyệt vòng 1: hai ca hoàn tác mất câu trả lời (Chương, Quyển) đỏ trên mã cũ; ca «dời Chương khác» chờ thông báo dời rồi mới nhả lệnh, nhả sớm thì đỏ 2/2 đúng câu của CI. Phá thử bốn chỗ (chặn bấm đúp, giữ `op_id`, `conflict.state` khi hoàn tác, theo `archived`): ca tương ứng đỏ. Ca «chữ gõ dở còn đủ» là hồi quy trên bộ lệnh mẫu. Kết quả bộ đầy đủ ở thân PR.
- **Ngoài Phạm vi sửa:** một ca nối thật ở `src-tauri/src/tests/timeline/chapter_scenes.rs`, theo trả lời của TL; khóa chữ `library.draft.archive` ở `i18n/vi.json`; `live-structure.spec.js` thêm «Lưu trữ» vào danh sách menu. Bộ lệnh mẫu nay dời Chương, bản thảo, Quyển thật (`sample-removal.ts`).
- **Chỗ lệch bản sao** (A20 `1798520565-0dc5`):
  - ⋯ của Quyển chỉ có «Lưu trữ cả Quyển…»; Xóa Quyển ở [P-A95](P-A95-hai-lua-chon-khi-xoa-luu-tru-quyen.md), ô chọn dữ liệu riêng của Quyển cần lõi (#849).
  - Câu cuối hộp Quyển giữ câu của P-B80 (hồ sơ, ý tưởng, cảnh dự kiến chuyển lên Truyện) vì đúng với lõi; bản sao ghi «không đổi».
  - Hộp Quyển đếm Chương và bản thảo, bằng số hàng ở trang Lưu trữ; ba số theo Chương ở dòng phụ.
  - Bản thảo dùng nút chữ cạnh «Tạo Chương từ bản thảo…», không phải ⋯.
- **Còn mở:** Người kiểm trên Windows. Phần hình ở [nợ hình](../phat-trien/no-hinh/P-E33.md).
- **Tiêu hao:** một phiên; không đo được % hạn mức.

**TL đã trả lời (29/12 17:41):** giữ câu «Neo cần gắn lại» ở hộp Chương; tab Soạn thảo đang mở Chương vừa lưu trữ để P-E81 lo.

**Câu hỏi cho TL:**

1. Trên `main` đã có #1226, lưu trữ Chương qua lệnh thật vẫn không mở việc `anchor_relink` nào: `NARRATIVE` ở `module_hooks.rs` không có Timeline. Cảnh được giữ lại, khôi phục thì về đúng đoạn (ca nối thật ở `src-tauri/src/tests/timeline/chapter_scenes.rs`, hồi quy). Nửa sau của câu trong hộp vì vậy chưa đúng với lõi. Mở phiếu cho Timeline nghe lưu trữ Chương, hay đổi câu?

**Đóng phiếu (TL, 30/12):** PR #1247 đã gộp vào `main` qua PR ghép #1355. TL trả lời: đổi câu, không mở phiếu mới; việc đổi câu ở [P-A95](P-A95-hai-lua-chon-khi-xoa-luu-tru-quyen.md).
