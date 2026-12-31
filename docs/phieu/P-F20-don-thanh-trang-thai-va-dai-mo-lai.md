# P-F20 · Dải báo khi mở lại biết tự hết, thanh trạng thái không bị tên dài đẩy mất số tiếng; Chương đã vào Lưu trữ thì có nút mở

- **Tạo lúc** 2026-12-29 23:55 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Thư viện, Ý tưởng.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu giao diện 23:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2311-viet-tiep.md), HD-68, HD-69, HD-70, HD-72, HD-73, HD-75, và mục Nên sửa của duyệt [#1235](https://github.com/nguyenvanhoang0/Lilikan/pull/1235). TL sửa 30/12 theo mô phỏng [#1331](https://github.com/nguyenvanhoang0/Lilikan/pull/1331): hàng 2 tách sang P-F40. TL nhập P-F40 vào phiếu này 31/12 (chủ dự án 30/12 16:50: gom phiếu nhỏ). TL chốt 31/12 theo mô phỏng vòng 2 [#1563](https://github.com/nguyenvanhoang0/Lilikan/pull/1563). TL sửa 31/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0230.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Mô phỏng** #1563 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E60](P-E60-cong-dong-chung-cho-moi-man.md) đã gộp #1235); **Mở khóa** —

## Mục lục đọc

**21 mục · khoảng 3.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F20`; không mở cả tệp. Đọc đủ 21/21 mục trước khi sửa, ghi "Đã đọc 21/21" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/StudioPage.svelte` | dòng 344–379 | 344–379 | 272 |
| 2 | `app/src/app/StudioPage.svelte` | dòng 1823–1858 | 1823–1858 | 115 |
| 3 | `app/src/lib/features/resume/StatusItem.svelte` | dòng 1–78 | 1–78 | 235 |
| 4 | `app/src/lib/features/resume/status.ts` | dòng 165–186 | 165–186 | 110 |
| 5 | `app/src/lib/features/resume/StatusBar.svelte` | dòng 217–322 | 217–322 | 207 |
| 6 | `app/src/app/StudioStatus.svelte` | dòng 214–237 | 214–237 | 73 |
| 7 | `app/src/app/LiveResumeCard.svelte` | dòng 118–147 | 118–147 | 119 |
| 8 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 64–82 | 64–82 | 333 |
| 9 | `app/src/lib/features/resume/StatusBar.svelte` | dòng 110–165 | 110–165 | 343 |
| 10 | `app/src/lib/ui/overlay/MenuList.svelte` | dòng 28–60 | 28–60 | 137 |
| 11 | `app/src/lib/features/ideas/idea-editor.svelte.ts` | dòng 104–137 | 104–137 | 110 |
| 12 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 283–300 | 283–300 | 115 |
| 13 | `app/tests/resume.spec.js` | dòng 423–460 | 423–460 | 159 |
| 14 | `app/src/lib/features/archive/register.ts` | dòng 1–13 | 1–13 | 54 |
| 15 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 203–236 | 203–236 | 126 |
| 16 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 330–345 | 330–345 | 66 |
| 17 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 467–524 | 467–524 | 227 |
| 18 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 733–755 | 733–755 | 115 |
| 19 | `app/src/lib/workspace/writing-session.ts` | dòng 505–552 | 505–552 | 234 |
| 20 | `app/src/lib/features/resume/resume.ts` | dòng 110–135 | 110–135 | 123 |
| 21 | `app/src/lib/features/archive/VaultArchive.svelte` | dòng 115–205 | 115–205 | 383 |

## Mục tiêu

Mỗi hàng dưới đây hết lỗi, kèm một ca đỏ trước khi sửa.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Dải «Mở ở đoạn 1, chỗ gần nhất còn đúng» ở mãi dù đã viết thêm ba đoạn | hết sau lần lưu đầu tiên của tài liệu vừa mở tới; đã hết thì đổi tab qua lại không hiện lại |
| 3 | Tên dài: 1.100 px không còn mục nào, tất cả vào ⋯; tên ghi hai lần | tên tab trùng tên tài liệu thì ghi một lần; tên dài cắt bằng «…», chú giải có tên đủ; Quyền sửa, Bản chính co tới khoảng 160 px trước; vẫn thiếu chỗ thì gấp từ cuối lên như nay, riêng Số tiếng giữ lại sau cùng |
| 4 | Mục không có việc để làm, khi vào ⋯ thì bấm được mà không có gì xảy ra | dòng mờ bằng `disabled` của menu, vẫn đọc được; ⋯ chỉ có dòng mờ thì Esc vẫn đóng và trả focus |
| 5 | Đang chờ, lỗi, ổn cùng là chấm tròn đặc | A1.1: ổn là chấm đặc, chờ là vòng rỗng, lỗi là ô vuông và chữ đậm |
| 6 | Thẻ Viết tiếp: Thử lại xong thì mất focus | focus tới «Viết tiếp» của thẻ, chỉ khi focus vừa mất; không còn điểm thì tới tiêu đề «Thư viện» |
| 7 | Trang Ý tưởng: đóng khi kho bận (ở lại), Thử lại (đã lưu), gõ tiếp, đóng khi kho bận lần nữa: hỏi ngay | lại ở lại trước như lần đầu: `refused` ở `VaultIdeas.svelte` xóa khi không còn gì chưa lưu ở cả ý đang mở lẫn hộp «Ghi ý» |

## Phạm vi sửa

`app/src/lib/features/resume/`, `app/src/app/` (`StudioPage`, `StudioStatus`, `LiveResumeCard`), `app/src/lib/features/ideas/VaultIdeas.svelte` (hàng 7), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Phần này không Rust. Cộng phạm vi của Phần 2.

## Hợp đồng

- Hàng 1: chỉ lượt lưu của đúng tài liệu đó; mở tài liệu khác thì theo luật như nay.
- Số tiếng, Vị trí đoạn, Phiên bản bấm được khi có cột đích: [P-E25](P-E25-noi-cot-phien-ban.md), [P-E27](P-E27-noi-kiem-tra-khi-viet.md) nối phần của mình.
- [P-E94](P-E94-bao-loi-sao-luu-dung-truyen.md), [P-E70](P-E70-don-giao-dien-sau-duyet-29-12.md) cũng sửa `StatusBar`, `LiveResumeCard`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** thanh trạng thái ở trang khác, cỡ và chỗ đứng của thanh (HD-71, HD-76, chờ chủ dự án).

## Phần 2 · Dải nói Chương đang viết đã vào Lưu trữ có nút «Xem trong Lưu trữ» (từ P-F40 cũ)

Chương đang viết hôm qua đã vào Lưu trữ. Mở lại app: dải nói vậy và có «Xem trong Lưu trữ»; bấm thì trang Lưu trữ mở, hàng của đúng Chương đó được tô và cuộn tới. Nay dải không có nút.

| # | Tình huống | Được |
|---|---|---|
| 8 | Ca trên, khung chính còn một tài liệu khác để mở; Chương nằm ở trang thứ hai của Lưu trữ | dải có nút, tới đúng trang |
| 8b | Cất đúng Chương đang mở, không còn tài liệu nào khác, đóng rồi mở app | app về Thư viện; chỗ «Viết tiếp» ghi «Chương 12 đã vào Lưu trữ» kèm «Xem trong Lưu trữ». Nay không hiện gì, mà đây là ca hay gặp nhất |
| 8c | Cả Truyện vào Lưu trữ | [P-G31](P-G31-luu-tru-ca-truyen.md) chưa gộp: `null`, không có nút. Gộp rồi: `kind` nhận thêm `story`, tô hàng Truyện; bên gộp sau nối |
| 9 | Bản thảo vào Lưu trữ; cả Quyển vào Lưu trữ | tô bản thảo; tô Quyển chứa nó |
| 10 | Phiên bản đang viết vào Lưu trữ | không có nút: trang Lưu trữ chưa có hàng cho phiên bản |
| 11 | Mục vừa được khôi phục trước khi bấm | mở Lưu trữ, báo «Mục này đã được lấy lại» |
| 12 | Kho chỉ đọc | vẫn mở xem được |

- Phạm vi thêm: `crates/lilikan-core/src/foundation/n3_editor/resume.rs` và bộ thử; `app/src/lib/workspace/writing-session.ts` và bộ thử (nay chỉ chép bốn trường của `ed_resume_get`, trường mới bị rơi); `src-tauri/src/` (lệnh `ed_resume_get`), `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả, phiếu cho phép); `app/src/app/StudioPage.svelte`, `app/src/lib/features/resume/`, `app/src/lib/features/archive/` (cuộn, tới trang), `app/src/lib/i18n/vi.json`, `app/tests/`; tệp sinh.
- **Lõi nay chưa biết Chương đã vào Lưu trữ:** lưu trữ Chương, Quyển chỉ đánh dấu ở Chương, không ở Doc của nó, còn `resume.rs` chỉ xem Doc. Thêm phép xét «Chương chứa Doc này còn đang dùng» ở `require_target`, `main_pane_target`, `read_recent` của `resume.rs`. **Không** sửa `read_doc_scope`: hàm đó dùng cho cả lượt lưu, đổi ở đó thì chữ chưa kịp lưu của một Chương vừa vào Lưu trữ bị từ chối. Ca lõi: tạo Chương, đặt điểm, lưu trữ **Chương** (không phải Doc), đọc lại điểm.
- `EdResumeGetRes` thêm `lost_archive_item: Option<{ kind, id }>`, `kind` là `volume`, `chapter` hay `doc` như `VaultArchiveItem.item_kind`, `id` là mục gốc của lượt lưu trữ (`archive_ops.root_object_id`). Chỉ có khi lý do là `notfound.archived`, không phải mất phiên bản, và hàng còn ở Lưu trữ; còn lại là `null`. `point` giữ như nay. Cập nhật dữ liệu mẫu ở `resume/sample.ts`.
- Ca 8b: `LiveResumeCard` đọc `reason` và `lost_archive_item` cả khi `point` trống. [P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md) (#1564) đổi thẻ thành một dòng: bên gộp sau nối.
- Nút chỉ hiện khi có `lost_archive_item`; `inArchive()` ở `resume.ts` nay đúng cả với phiên bản, đổi theo trường mới.
- Lưu trữ mở với `?focus=<id>`: nạp tiếp các trang bằng `extendListing` tới khi gặp, cuộn hàng vào khung nhìn; đọc hết mà không thấy thì câu ở ca 11, áp cho mọi `?focus=`.
- `resume.spec.js` ca «dải không có nút» chạy vòng ba nhánh: chỉ nhánh mất Chương đổi theo ca 8, hai nhánh kia vẫn không có nút.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Phần 2: ca 8 đến 12, ca 8 qua lệnh thật.
- [x] Phần 1: sáu hàng đạt; hàng 1, 3, 6, 7 có ca đỏ trước khi sửa. Hàng 3 thử tên 63 chữ cái, hai khung, 1.100 và 1.440 px.
- [x] Bộ thử của P-B76, P-E26 đạt, trừ ca «folds from the end» đổi theo hàng 3, kể tên ở Bàn giao.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1593 đã duyệt Đạt.

## Không làm

Thêm mục mới vào thanh.

## Bàn giao

- **Đã đọc** 12/12 mục bước, 21/21 mục phiếu, 1/1 Rust, 1/1 TypeScript, mô phỏng #1563.
- **Đã xong** Phần 1: sáu hàng. Phần 2: `ed_resume_get` trả `lost_archive_item`; điểm, khung chính và Mở gần nhất không còn nhận Chương đã vào Lưu trữ. Lượt lưu không đổi; `ed_doc_open` có `workspace_key` tới Chương đã cất nay trả `notfound.archived`, cầu mẫu cũng vậy. Dải và dòng Viết tiếp ở đầu Thư viện (P-E73) có «Xem trong Lưu trữ». `?focus=` đọc tiếp tới đúng trang; không thấy thì báo «Mục này đã được lấy lại».
- **Kiểm** Lõi `resume_archive.rs` 6 ca, IPC `tests/resume_archive.rs` 3 ca, cầu mẫu 3 ca, hai bên so cùng `mau-viet-tiep/resume-archive.json`. Giao diện: `resume-reopen.spec.js` 15 ca, `archive-live` 2, `pending-saves` 1. Trên mã cũ 5 ca lõi, 15 ca giao diện đỏ đúng lỗi. Ca mới lặp 10/10. Bộ kiểm đầy đủ đạt sau khi lấy `main`; ba ca `p_c13_…` của N5 đỏ khi chạy bằng root, xanh bằng người dùng thường.
- **Sửa bộ thử cũ** `resume.spec.js`: «folds from the end» (Số tiếng, Phiên bản ở lại sau cùng); hai ca phiên bản, Chương ở Lưu trữ (nút theo hàng, ca 10). `resume.test.js`: `inArchive`, gấp mục. `versions-live.spec.js`: ở 620 px mục vào ⋯ là Khung Chính.
- **Ngoài phạm vi** `app/src/lib/bridge/sample-*.ts`: cầu mẫu phải trả trường mới như lõi. `docs/phat-trien/hop-dong/`: tệp mẫu, một mục README. `App.svelte`, `LibraryPage.svelte`, `resume-head.ts`: nối ca 8b và focus vào đầu trang của P-E73.
- **Điểm nối** [P-G31](P-G31-luu-tru-ca-truyen.md): thêm `story` ở `find_archive_item`.
- **Còn mở** Ô Người kiểm; [nợ hình](../phat-trien/no-hinh/P-F20.md).
- **Tiêu hao** Một phiên; không đo hạn mức.
- **Câu hỏi cho TL** 1) Mục của công cụ đang tắt không có trong danh sách, nên `?focus=` tới nó cũng báo «đã được lấy lại». Giữ vậy không? 2) Không đọc được tên mục đã cất thì ghi «Chỗ viết lần trước đã vào Lưu trữ» (câu tôi đặt). Đúng chữ chưa? 3) Hàng 3 giữ Số tiếng sau cùng, P-F69 giữ Phiên bản sau cùng. Tôi để Phiên bản ở lại lâu nhất, kế là Số tiếng. Đúng chưa?

### Chỗ lệch bản sao

- A24 có «Xem trong Lưu trữ» khi phiên bản đã cất; phiếu (ca 10) bỏ nút vì trang Lưu trữ chưa có hàng.
- Dòng Viết tiếp của mục đã cất không có trong bản sao, dựng theo dòng của P-E73, nút phụ đứng cùng dòng.

**Đóng phiếu (TL, 1/1):** PR #1593 đã gộp vào `main` qua PR ghép #1680. Dải báo khi mở lại, thanh trạng thái, thẻ Viết tiếp. Thứ tự gấp của thanh hẹp giữ như PR: Phiên bản còn lại sau cùng, kề trước là Số tiếng. Gợi ý về focus ở hàng 6 của P-F94.
