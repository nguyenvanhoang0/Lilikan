# P-F76 · Thuật ngữ theo kiểu danh sách và trang đọc; hồ sơ Wiki có «Tên theo ngôn ngữ»

- **Tạo lúc** 2026-12-30 21:25 (UTC+07:00)
- **Ảnh hưởng đến** Thuật ngữ bản dịch.
- **Bản sửa của** Không có. Gộp P-F87 vào phiếu này 31/12 22:10 để làm trong một PR (chủ dự án 31/12 22:03). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Chủ dự án chốt 30/12 21:05; hình theo A28 bản 30/12. TL sửa 30/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2130.md). Chủ dự án chốt 31/12 16:06 (câu 44). TL sửa 31/12 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1630.md). TL sửa 31/12 theo mô phỏng [#1695](https://github.com/nguyenvanhoang0/Lilikan/pull/1695).

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1695 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md) đã gộp #1413) ([P-F73](P-F73-khung-danh-sach-va-trang-doc.md) đã gộp #1534); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 5.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F76`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A28-Thuat-ngu-ban-dich.md` | dòng 10–85 | 10–85 | 948 |
| 2 | `docs/thiet-ke/van-ban/A28-Thuat-ngu-ban-dich.md` | dòng 140–160 | 140–160 | 529 |
| 3 | `app/src/lib/features/translation-terms/TermsList.svelte` | dòng 1–200 | 1–200 | 779 |
| 4 | `app/src/lib/features/wiki-browse/WikiProfile.svelte` | dòng 105–175 | 105–175 | 198 |
| 5 | `docs/thiet-ke/van-ban/A28-Thuat-ngu-ban-dich.md` | dòng 118–132 | 118–132 | 198 |
| 6 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 18–28 | 18–28 | 186 |
| 7 | `app/src/lib/features/translation-terms/TermsPage.svelte` | dòng 1–607 | 1–607 | 1.901 |
| 8 | `app/src/lib/features/translation-terms/TermDialog.svelte` | dòng 1–200 | 1–200 | 784 |
| 9 | `app/src/lib/features/translation-terms/terms.ts` | dòng 60–90 | 60–90 | 134 |

## Mục tiêu

Tab Thuật ngữ: bên trái là «Kiếm Tâm → Heart of the Sword», xếp theo Đề xuất, Đã duyệt, Từ chối, Chưa có tên đích; bên phải là mục đang chọn với «Duyệt», «Từ chối». Duyệt xong thì sang mục đề xuất kế. Nay là một bảng năm cột, nút lặp ở mọi hàng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và chỉ bằng bàn phím | như Mục tiêu; hết đề xuất thì dừng, báo «Đã duyệt hết đề xuất» |
| 2 | Từ chối; đưa về đề xuất; Hoàn tác | mục đổi nhóm, số đếm đổi, thông báo có Hoàn tác, chọn lại đúng mục |
| 3 | Enter, bấm đúp | mở hộp «Sửa…», không duyệt (A28 bản 30/12 còn ghi luật Enter cũ) |
| 3b | Tab hẹp dưới 860 px, đang ở trang đọc, bấm Esc hai lần | lần một về danh sách, lần hai về tab |
| 4 | Đổi cặp ngôn ngữ; tìm theo tên gốc, tên đích, ghi chú | như nay, tìm trên mọi nhóm |
| 5 | Tên duyệt lệch tên ở Wiki; hồ sơ đã lưu trữ; Wiki tắt | theo bảng «Tên giữa thuật ngữ và Wiki» của A28 |
| 6 | Nhóm «Chưa có tên đích» | trang đọc có «Thêm thuật ngữ…», điền sẵn tên gốc |
| 6b | Tác giả tự gõ một thuật ngữ ở «Thêm thuật ngữ…» | nút chính (Enter) «Thêm và duyệt»: mục vào thẳng Đã duyệt; nút phụ «Để Đề xuất» như nay. Một thông báo, Hoàn tác gỡ hẳn mục |
| 6b2 | Như ca 6b mà tên gốc **đã có** cách dịch được duyệt | nút chính (Enter) là «Để Đề xuất», «Thêm và duyệt» là nút phụ, kèm câu «Đã có cách dịch được duyệt: …» |
| 6c | Thêm xong mà bước duyệt lỗi | mục nằm ở Đề xuất, thông báo nói rõ, «Thử lại» chỉ duyệt lại, không thêm lần hai |
| 7 | Ghi lỗi; kho chỉ đọc; mức Cơ bản; danh sách trống | báo ở thông báo nổi kèm «Thử lại»; nút mờ kèm lý do; theo A28 |
| 8 | 2.000 thuật ngữ | như ca 6 của P-F73 |

## Phạm vi sửa

`app/src/lib/features/translation-terms/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust, không lệnh mới. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Dựng trên khung của [P-F73](P-F73-khung-danh-sach-va-trang-doc.md). Bỏ `TermTable` khi không còn nơi dùng.
- Hộp Sửa, Gắn hồ sơ và mọi lệnh giữ nguyên; hộp Thêm chỉ đổi nút (ca 6b): gọi `tr_term_save` rồi `tr_term_status_set`. Hoàn tác thì đưa về Đề xuất rồi `tr_term_remove`.
- **Câu có tên đó ở hai thứ tiếng** (A28) cần lõi trả dữ liệu: chưa làm, không vẽ khối trống, ghi Chỗ lệch.
- Duyệt vẫn không chép tên về Wiki; câu nhắc ở cuối trang đọc.
- A28 còn ghi «Mới luôn là đề xuất» và nút «Thêm đề xuất», trái chốt 31/12 16:06: ghi Chỗ lệch, làm theo ca 6b.
- Ca 6b2: dò riêng mục **đã duyệt** trùng tên gốc; `duplicateOf` trả mục trùng đầu tiên nên không dùng thẳng. Ca 4: đọc nhóm «Chưa có tên đích» ngay lúc mở màn; còn trang sau thì ghi «Hiện 50 / 120 hồ sơ» ở trang đọc.
- Không sửa khung danh sách chung: ⋯ chỉ ở đầu trang đọc (không có menu chuột phải trên hàng), nhãn «đã lưu trữ, không vào gói» đủ ở trang đọc, ở hàng chỉ có chấm. Ghi Chỗ lệch với A28.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** duyệt nhiều mục một lượt.

## Phần 2 · Hồ sơ Wiki có «Tên theo ngôn ngữ», đọc và ghi vào chính bảng Thuật ngữ (từ P-F87 cũ)

### Mục tiêu

Lập hồ sơ «Kiếm Tâm», ghi luôn tên tiếng Anh «Heart Sword» ngay ở hồ sơ. Lúc bắt đầu dịch, bảng Thuật ngữ đã có sẵn. Nay ghi vào «Tên khác» thì Thuật ngữ vẫn báo «chưa có tên đích», phải gõ lại 60 tên.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Thuật ngữ bật; hồ sơ có thuật ngữ gắn | Tổng quan có dòng «Tên theo ngôn ngữ»: «EN · Heart Sword · Đã duyệt»; bấm thì mở đúng mục ở Thuật ngữ |
| 1b | (TL bỏ ca này 1/1 09:34, [#1788](https://github.com/nguyenvanhoang0/Lilikan/pull/1788): không lệnh nào ghi hay trả tên vai «bản dịch» theo hồ sơ) Chưa có thuật ngữ mà Wiki đã có tên loại «bản dịch» (`translated`) | «EN · Heart Sword · Tên ở Wiki» kèm nút «Đưa vào thuật ngữ…»; có cả hai mà khác nhau thì hiện cả hai, thuật ngữ đứng trước |
| 2 | Bấm «Thêm…» | hộp Thêm thuật ngữ, điền sẵn tên gốc và hồ sơ; lưu xong dòng hiện ngay |
| 3 | Hồ sơ «chưa có tên đích» ở Thuật ngữ mà đã có «Tên khác» | hộp Thêm gợi ý các tên đó để bấm chọn; không tự chọn |
| 4 | Nhiều ngôn ngữ, nhiều cách dịch cho một ngôn ngữ | mỗi cách một dòng, Đã duyệt đứng trước |
| 5 | Thuật ngữ tắt; kho chỉ đọc; hồ sơ Dùng chung | ẩn; mờ kèm lý do; ẩn, vì Thuật ngữ không nhận hồ sơ Dùng chung |
| 6 | Truyện có ba ngôn ngữ đích, mỗi bảng 2.000 thuật ngữ, chọn lần lượt 20 hồ sơ | mỗi bảng chỉ đọc một lần, giữ theo Truyện, đọc lại khi thuật ngữ đổi |

### Phạm vi sửa

`app/src/lib/features/wiki-browse/`, `app/src/lib/features/translation-terms/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust: các lệnh thuật ngữ sẵn có đủ dùng.

### Hợp đồng

- Hai màn không import nhau: hộp Thêm mở qua sổ màn.
- Không chép tên về Wiki, không thêm chỗ lưu.
- Ít nhất một ca so cầu mẫu với lõi thật.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính (Phần 1)
- [x] Phần 2 · «Tên theo ngôn ngữ» ở hồ sơ Wiki
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; bộ thử của P-E12 đạt, chỉ đổi chỗ tìm hàng và nút, kể ở Bàn giao.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1788 đã duyệt Đạt).
- [ ] Phần 2: Mọi ca của Bảng ca; ca 1, 2 qua lệnh thật.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1788 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1788 đã duyệt Đạt.

## Không làm

Chuẩn bị chương, gói gửi người dịch.

## Bàn giao

**Trạng thái: xong cả hai phần, chờ duyệt** (PR #1788).

- **Đã đọc:** 9/9. Đọc thêm: `ListReader.svelte`, `layout.ts`, `view-memory.ts` (khung phải dùng, không sửa); bản HTML của A28; `App.svelte` chỗ `provideCommands` (cách đưa lệnh cho màn); báo cáo mô phỏng #1695.
- **Phần 1:** `TermsList.svelte` thay `TermTable`, `MissingNames`. `TermsList.show(id)` ghi `viewMemory` rồi dựng lại khung, không sửa khung chung. Cú bấm thứ hai của một lần bấm đúp lên «Duyệt», «Từ chối» bị bỏ qua.
- **Phần 2:** `LanguageNames.svelte` ở Tổng quan; hộp Thêm là màn `translation-term-add` trong sổ màn, trang hồ sơ dựng ngay tại chỗ nên không rời trang. Bấm một dòng mở `#/p/translation-terms` với `source`, `target`, `term`.
- **Nhớ bảng (ca 6):** `bridge/story-terms.ts` giữ bảng theo Truyện; `provideCommands` nghe các lệnh ghi thuật ngữ, gộp và gỡ gộp hồ sơ, nhập gói rồi bỏ bảng đã nhớ. Màn không phải tự báo.
- **Tách ra:** lượt ghi kèm Hoàn tác, Thử lại sang `term-writer.ts`, hai hộp Thêm dùng chung.
- **Ca của P-E12 đổi:** chỗ tìm hàng, nút, nhóm; «Thêm đề xuất» thành «Để Đề xuất»; nhóm «Chưa có tên đích» đọc lúc mở màn; bỏ ca chuột phải, Shift+F10 và ca đo năm cột.
- **Ngoài phạm vi:** một ca ở `src-tauri/src/tests/translation/terms.rs` và một dòng ở `tools/ci_scope.sh`, để so cầu mẫu với lõi thật (phien-code.md §3); một dòng ở `feature-library.test.js`, vì hộp Thêm là màn chỉ mở từ hồ sơ. Không đổi mã Rust của sản phẩm.
- **Kiểm:** xem thân PR.
- **Chỗ lệch bản sao:** [nợ hình](../phat-trien/no-hinh/P-F76.md).
- **Tiêu hao:** 2 phiên; không đọc được % hạn mức.

**Câu hỏi cho TL:**

1. Hồ sơ mở ở khung bên của Soạn thảo chưa có dòng «Tên theo ngôn ngữ», vì khung đó chỉ đọc và bấm liên kết không được đổi trang. Có cần hiện dạng chữ không?
2. Cách dịch bị Từ chối vẫn hiện ở hồ sơ, đứng cuối và ghi rõ «Từ chối», vì phiếu ghi «mỗi cách một dòng». Có nên ẩn không?

**Đóng phiếu (TL, 1/1):** PR #1788 đã gộp vào `main` qua PR ghép #1840. Thuật ngữ theo kiểu danh sách và trang đọc; hồ sơ Wiki có «Tên theo ngôn ngữ».
