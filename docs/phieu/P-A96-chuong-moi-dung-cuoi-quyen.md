# P-A96 · Chương mới đứng đúng cuối Quyển, và Quyển đổi chỗ được trong danh sách

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, số Chương.
- **Bản sửa của** Không có. Gộp P-A98 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. TL viết 29/12 theo [đối chiếu mục đích 20:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2012-cau-truc.md), MD-16; TL đã đọc mã, đúng. **Làm sớm:** Chương mới đang nằm sau cả Quyển 2. TL sửa 30/12 theo mô phỏng vòng 2 [#1281](https://github.com/nguyenvanhoang0/Lilikan/pull/1281), chốt nốt.

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2) · **Mô phỏng** #1281 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-E85](P-E85-chuong-truoc-sau-trong-soan-thao.md), [P-E91](P-E91-sap-lai-trang-quyen.md)

## Mục lục đọc

**12 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A96`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 120–239 | 120–239 | 502 |
| 2 | `docs/phieu/P-A29-tao-hoac-mo-lai-muc-trong.md` | dòng 28–70 | 28–70 | 1.397 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 80–157 | 80–157 | 268 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 320–443 | 320–443 | 312 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 297–309 | 297–309 | 36 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/empty_items.rs` | dòng 50–155 | 50–155 | 502 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/volume_undo.rs` | dòng 203–217 | 203–217 | 30 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 44–58 | 44–58 | 105 |
| 9 | `app/src/lib/bridge/sample-commands.ts` | dòng 1678–1772 | 1678–1772 | 297 |
| 10 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 558–558 | 558–558 | 219 |
| 11 | `app/src/lib/features/structure/volume-options.ts` | dòng 15–45 | 15–45 | 110 |
| 12 | `app/src/lib/features/structure/LiveChapters.svelte` | dòng 161–181 | 161–181 | 45 |

## Mục tiêu

Quyển 1 có Chương 1, 2; Quyển 2 có Chương 3, 4. Thêm Chương cuối Quyển 1: ra **Chương 3**, hai Chương của Quyển 2 thành 4 và 5. Thông báo «Đã tạo Chương 3. 2 chương sau đổi số.» Nay ra Chương 5, được hiểu là kể sau Quyển 2.

## Bất biến

1. Khóa thứ tự của các Chương đã có không đổi; chỉ số hiển thị tính lại.
2. Thứ tự kể là của cả Truyện; Chương mới đứng liền sau Chương cuối của Quyển nhận.
3. Gửi lại cùng `op_id` không tạo thêm, không đổi chỗ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Quyển cuối của Truyện; Truyện không có Quyển | như nay, sau Chương cuối |
| 3 | Quyển chưa có Chương nào | như nay, sau Chương cuối của Truyện |
| 4 | Không chọn Quyển, Truyện có Quyển | như nay, sau Chương cuối của Truyện |
| 5 | Chương cuối **của Quyển đó** còn trống, kể cả khi Quyển sau có Chương | mở lại Chương ấy, không tạo thêm |
| 6 | Quyển có Chương xen kẽ với Chương ngoài Quyển | sau Chương cuối của Quyển theo thứ tự kể |
| 7 | Chương kế đang ở Lưu trữ | khóa thứ tự không trùng; khôi phục về đúng chỗ |
| 8 | Bấm hai lần, gửi lại cùng `op_id` | một Chương |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; mô tả `lib_chapter_create` ở `lenh_nen_v0.toml` (phiếu cho phép); ba câu ở 17 §6.10; `app/src/lib/bridge/` (bộ lệnh mẫu), `app/src/lib/features/library/` (thông báo), `app/src/lib/i18n/vi.json`, `app/tests/`; tệp sinh. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Tách phép tính «khóa ngay sau Chương X» ở `placement_key` (`drafts.rs`) thành hàm dùng chung; **mỗi lệnh tự chọn X**. Không dùng nguyên `placement_key`: khi không có Quyển, hàm đó đặt sau Chương ngoài Quyển cuối cùng, trái ca 4.
- `lib_chapter_create` trả thêm số của Chương mới và số Chương khác bị đổi số, tính trong cùng giao dịch. Thông báo hiện ở trang viết, chỉ khi có Chương khác đổi số.
- Tạo Chương **không** báo điểm nối: Chương mới chưa gắn gì nên không mô-đun nào đổi, như «Tạo Chương từ bản thảo» hôm nay.
- Số trả về: số Chương mới có thể trống (loại không đánh số); `reused = true` thì số Chương đổi số là 0; gửi lại cùng `op_id` thì tính lại theo thứ tự hiện có.
- Sửa **ba** câu ở 17 §6.10 theo «cuối Quyển được chọn; không chọn Quyển thì cuối mạch»: «chỉ nhận lại Chương trống khi nó là Chương cuối của mạch», «luôn đặt Chương mới sau Chương cuối», «Thêm tạo Chương mới ở cuối» (chủ dự án duyệt hướng này 29/12).
- Không ca nào của P-A29 đổi kỳ vọng. Chỉ đổi `numbers_interleaved_chapters_before_filtering_by_volume` (`n2_library/tests.rs`, của P-A03): số thành 1, 2 và 3.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 Chương.
- **Ngoài miền:** chọn chỗ chèn khi tạo; đổi chỗ đặt của «Tạo Chương từ bản thảo».

## Phần 2 · Đổi được chỗ Quyển trong danh sách, và Quyển gom sau đứng đúng chỗ (lõi) (từ P-A98 cũ)

### Mục tiêu

Truyện 12 Chương. Gom Chương 7–12 thành Quyển trước, rồi gom 1–6: Quyển chứa Chương 1–6 đứng đầu và là «Quyển 1». Quyển tiền truyện tạo sau đưa lên đầu được. Nay Quyển luôn xếp theo lúc tạo.

### Bất biến

1. Đổi chỗ Quyển không đổi khóa thứ tự, số hay Quyển của Chương nào.
2. Mỗi Quyển giữ ID, tên, bìa; hai Quyển không trùng khóa thứ tự.
3. Một lượt là một giao dịch, có lịch sử cấu trúc như các lượt khác của N2.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hai ca ở Mục tiêu | như Mục tiêu |
| 2 | Đưa Quyển lên trước, xuống sau; Hoàn tác | chỉ đổi chỗ Quyển; **không Chương nào đổi thứ tự kể hay số** |
| 3 | Đích là chính nó, hoặc đúng chỗ đang đứng | `input.invalid`, không ghi |
| 4 | Có Quyển đang ở Lưu trữ xen giữa | bỏ qua khi tính chỗ; khôi phục về đúng chỗ tương đối |
| 5 | Quyển mới còn trống | cuối danh sách, như nay |
| 6 | Quyển chưa đặt tên, chưa có Chương nhưng có hồ sơ hoặc ý tưởng riêng, bấm «Quyển mới», hoặc gom vào Quyển mới | tạo Quyển mới, không mở lại Quyển ấy như Quyển trống |
| 7 | Gửi lại cùng `op_id`; sao lưu, phục hồi | không ghi lần hai; giữ thứ tự |
| 8 | Gom khi Truyện đang có sẵn Quyển trống | mở lại Quyển ấy và đặt đúng chỗ như ca 1 |
| 9 | Xóa Quyển cuối, đưa Quyển đầu xuống cuối, Hoàn tác xóa | Quyển trở lại, không `conflict.state` |

### Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; `src-tauri/src/library.rs`, `main.rs` (đăng ký lệnh); `app/src/lib/features/structure/`, `app/tests/live-structure.spec.js`; một lệnh mới ở `lenh_nen_v0.toml` (phiếu cho phép); `app/src/lib/bridge/`; tệp sinh. Không migration.

### Hợp đồng

- Lệnh `lib_volume_move` nhận `op_id`, `story_id`, `volume_id`, `before_volume_id` (trống là cuối), trả danh sách mới; Hoàn tác là gọi lại với chỗ cũ. Lịch sử ghi `op_kind = move` với một hàng loại `volume`; lượt dời Chương cũng mang mã này nên phân biệt theo loại hàng.
- Khóa mới không trùng khóa của Quyển đang Lưu trữ; Hoàn tác xóa Quyển mà chỗ cũ đã bị chiếm thì đặt ngay trước, như `undo_move_chapters`.
- Gom vào Quyển mới, **hoặc vào Quyển trống được mở lại:** đặt ngay trước Quyển đầu tiên trong danh sách có Chương đầu kể sau nhóm được gom; không có thì cuối. Bỏ qua Quyển trống. **Tính chỗ sau khi dời xong các Chương**, vì rút Chương khỏi Quyển khác có thể đổi Chương đầu của Quyển đó. Hoàn tác lượt gom trả cả chỗ của Quyển, chỉ khi khóa của Quyển còn đúng bằng khóa lượt gom đã đặt; khác thì để yên Quyển, Chương vẫn về.
- **Hộp Dời, hộp Gom luôn có «+ Quyển mới»** và gửi `new`; lõi quyết mở lại hay tạo. Nay `volume-options.ts` ẩn mục này khi app tự đoán có Quyển trống, nên ca 6, 8 không tới được. Chọn thẳng Quyển trống trong danh sách thì giữ chỗ của nó. Đổi kỳ vọng ca ở `live-structure.spec.js` 700–720.
- Ca 6: N2 không đọc bảng mô-đun; dùng điểm hỏi sẵn có mà xóa Quyển đang dùng để biết «còn gì trong Quyển»: thêm bản `_with_hooks` cho `lib_volume_create`, `move_chapters`, lấy danh sách ở `module_hooks.rs`, để không sửa bộ thử cũ.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** dời Quyển kéo theo thứ tự Chương. [P-F06](P-F06-xep-thu-tu-chuong-ngoai-quyen.md) (#1285) cùng sửa `features/structure/`: bên gộp sau lấy `main`.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 5, 6, 7 đỏ trước khi sửa.
- [x] Phần 2: Mọi ca của Bảng ca, ca 6 và 8 thử cả từ hộp trên app; ca 1, 6, 8 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1296 đã duyệt Đạt.

## Không làm

Đổi cách đánh số.

## Bàn giao

- **Đã đọc** 12/12. Đọc thêm vì phải nối: `structure.rs`, `storage.rs`, `live-moves.ts`, `live-gather.ts`, `renumber.ts`, `src-tauri/src/module_hooks.rs`.
- **Phần 1:** khóa «ngay sau Chương X» là `key_after` (`chapter.rs`), `lib_chapter_create` và «Tạo Chương từ bản thảo» cùng gọi, mỗi lệnh tự chọn X. Res thêm `chapter_no`, `renumbered_count`. Ba câu ở 17 §6.10 đã sửa.
- **Phần 2:** thứ tự Quyển ở `volume_order.rs`: `lib_volume_move`, chỗ của Quyển nhận nhóm, Hoàn tác. «+ Quyển mới…» luôn có trong hộp Dời, hộp Gom; bỏ phần app tự đoán Quyển trống (`empty_volume_id`). Số Quyển mới ở xem trước và thông báo gom theo chỗ thật.
- **Ca đỏ:** Phần 1 chạy trên cách đặt cũ, 7 ca đỏ. Phần 2 phá từng luật (đặt chỗ, điểm hỏi mô-đun, tính trước khi dời, trả chỗ, khóa bị chiếm) thì đúng ca của nó đỏ. Ca 2, 3, 4 của Phần 1 và ca 5 của Phần 2 là hồi quy.
- **Kỳ vọng cũ đã đổi:** `numbers_interleaved…`, ca hộp Dời ở `live-structure.spec.js` như phiếu ghi. Thêm `story-volumes.spec.js` «P-A29 B2» của bộ lệnh mẫu: Chương trống cuối Quyển đầu nay được mở lại, theo ca 5.
- **Ngoài Phạm vi:** `src-tauri/src/tests/gather.rs` (ca 6 qua IPC), nợ hình, ảnh chụp; số dòng ở mục 5 của [P-F06](P-F06-xep-thu-tu-chuong-ngoai-quyen.md) (TL cho phép 29/12).
- **Sửa vòng 1:** xem trước lại sau lượt hết giờ gọi đúng tên Quyển đã tạo, không báo số Quyển mới kế tiếp. Ca «P-A96 reviewing again…» ở `live-structure.spec.js` (hết giờ lúc dời, lúc tạo Quyển), đỏ trên mã cũ.
- **Lấy `main` 31/12** (ba lượt, lượt cuối tới `a1783a56` theo Quyết định TL): giữ cả hai phía; `sample-removal.ts` thêm `placed: null`; sinh lại `gen/commands.ts`.
- **Bộ kiểm:** xem thân PR #1296.
- **Tiêu hao:** bốn phiên, không đo được hạn mức; phiên đầu có thể quá 150k.

**Còn mở** (TL đã trả lời, không cần sửa trong phiếu này)

- Hộp Dời một Chương vào Quyển mới: Quyển mới ở cuối danh sách, giống «+ Quyển», không theo chỗ kể.
- Nhóm gom xen kẽ (Chương 1 và 5, Quyển khác giữ 3, 4): so Chương đầu của hai Quyển, nên nhóm đứng trước. TL xác nhận đúng ý.

**Câu hỏi cho TL**

- [P-G44](P-G44-sao-chep-ban-thao-hoan-tac-tao-chuong.md) mục 1 của Mục lục đọc ghi `drafts.rs` «dòng 186–316»; PR này rút tệp còn 309 dòng nên `check_phieu_doc.py` báo 1 lỗi, lấy `main` không hết. Đổi thành «dòng 186–309» (cùng đoạn)?

**Đóng phiếu (TL, 31/12):** PR #1296 đã gộp vào `main` qua PR ghép #1612.
