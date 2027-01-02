# P-K51 · «Gom vào Quyển…» giữ nguyên thứ tự kể

- **Tạo lúc** 2027-01-02 10:12 (UTC+07:00)
- **Ảnh hưởng đến** Hộp Gom Chương vào Quyển.
- **Bản sửa của** Không có. Chủ dự án chốt 2/1 10:07, câu 61 ở [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). Thay chốt 23/12 của [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md) (luôn đứng sau Chương cuối). TL sửa 2/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1030.md).

- **Làn** B · **Bước** Đợt 5 (trước beta) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K51`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/structure/renumber.ts` | dòng 1–159 | 1–159 | 753 |
| 2 | `app/src/lib/features/structure/GatherDialog.svelte` | dòng 28–75 | 28–75 | 183 |

## Mục tiêu

Viết 8 Chương ngoài Quyển, tạo Quyển 1, viết Chương 9 trong đó, rồi gom tám Chương đầu: thứ tự vẫn 1 đến 9. Nay Chương 9 thành Chương 1, tám Chương đầu thành 2 đến 9.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | không Chương nào đổi số; xem trước nói «Không đổi thứ tự» |
| 2 | Chương đứng sau Quyển | vào cuối Quyển |
| 3 | Vừa có Chương trước, vừa có Chương sau Quyển | trước vào đầu, sau vào cuối, mỗi nhóm giữ thứ tự |
| 4 | Chương ngoài Quyển xen giữa các Chương của Quyển | giữ đúng chỗ |
| 5 | Giữa Chương được chọn và Quyển đích có Quyển khác | vẫn vào đầu hoặc cuối theo phía; xem trước nêu đủ Chương nào đổi số |
| 6 | Quyển chọn sẵn | Quyển làm **ít Chương đổi số nhất**; bằng nhau thì Quyển đứng sau |
| 6b | Ba Chương đứng trước Quyển 1, năm Chương đứng sau Quyển 3, tất cả được đánh dấu sẵn | không chọn Quyển bắt ba Chương đầu nhảy qua Quyển 1 và 2 nếu có Quyển khác đổi ít số hơn |
| 6c | Bỏ, thêm dấu một Chương; tác giả đã tự chọn Quyển rồi mới đổi dấu | tính lại; Quyển đã tự chọn giữ nguyên |
| 6d | Ca ở Mục tiêu, thêm Quyển 2 lập sẵn còn trống | chọn Quyển 1, không phải Quyển 2 |
| 6e | Ca 6b, thêm Quyển 4 còn trống | không chọn Quyển 4 |
| 7 | Gom vào Quyển mới, Quyển trống | như nay |
| 8 | Hoàn tác; danh sách đổi khi hộp đang mở; mất phản hồi | như nay |
| 9 | «Dời…» (hộp khác) | không đổi |

## Phạm vi sửa

`app/src/lib/features/structure/` (`renumber.ts`, `GatherDialog.svelte`, `labels.ts`, `vi.json`), `app/src/lib/bridge/` (lệnh mẫu nếu cần), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust: lõi nhận chỗ đứng của từng Chương.

## Hợp đồng

- Chỗ đứng tính ở `renumber.ts`, kèm ca thử cho từng hàng 1 đến 6.
- Lõi từ chối một cách đặt nào đó thì dừng, ghi Bàn giao, không đổi lõi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; chuột, bàn phím; 3.000 Chương.
- **Ngoài miền:** gom bản thảo chưa thành Chương.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Việc ngoài các ca trên.

## Bàn giao

- **Đã đọc:** 2/2; thêm `chapter_moves.rs` (lõi nhận mốc cho từng Chương), `sample-structure.ts`, câu 61 ở Kế hoạch đợt 5 và 6.
- **Đã xong:** `planGather` ở `renumber.ts` tính chỗ đứng: Chương kể trước Quyển vào đầu, kể sau vào cuối, xen giữa đứng yên; `gatherVolume` chọn sẵn Quyển làm ít Chương đổi số nhất, bằng nhau thì Quyển đứng sau. Chỉ so Quyển đã có Chương đứng yên; không có Quyển nào như vậy thì chọn Quyển đầu, chưa có Quyển thì Quyển mới (Quyết định TL 2/1 20:51, ca 6d, 6e). Hộp Gom tính lại Quyển chọn sẵn mỗi khi đổi dấu, tới khi tác giả tự chọn. Bỏ `lastPlace` vì không còn nơi dùng. Không đổi Rust: theo `write_round`, lõi đặt từng Chương trước mốc riêng của nó, không đòi các mốc liền nhau (ca lõi có sẵn `interleaved_group_equals_single_moves`, `random_groups_equal_single_moves_and_undo_to_the_start`).
- **Câu mới ở bước xem trước:** «{Quyển}, không đổi thứ tự» (ca 1, 4) và «{Quyển}, theo thứ tự kể» (Chương vào từ hai phía). Vào đầu Quyển dùng câu có sẵn «{Quyển}, đầu Quyển».
- **Kiểm:** 17 ca Node, 7 ca Playwright (ca 1 đến 6e; ca 1 đến 5 có ghi thật vào cầu mẫu rồi Hoàn tác). Ca 6d, 6e cùng ba ca kề bên đỏ trên bản trước khi sửa vì chọn Quyển trống; hai ca Playwright mới chạy lặp 10/10. Trên mã cũ: 7 ca Node đỏ vì sai thứ tự hoặc sai Quyển, 4 ca Playwright đỏ vì câu nơi đến hoặc Quyển chọn sẵn; ca 2, 7 và ca bằng nhau là hồi quy. Ca 8 dựa vào các ca có sẵn của `live-gather.spec.js`, ca 9 vào `structure.spec.js`.
- **Bộ kiểm:** đạt đủ; ba ca P-C13 về chỉ mục chỉ đọc đỏ khi chạy bằng root, xanh khi chạy bằng người dùng thường. Playwright chạy sáu tệp liên quan (230 ca), phần còn lại để CI.
- **Đổi kỳ vọng:** ca «gathering every kind» của `live-gather.spec.js` đổi dữ liệu mẫu: Chương đã đăng nằm ở Quyển 3 để lượt gom vẫn làm nó đổi số.
- **Số đo:** 3.000 Chương, 100 Quyển: tính Quyển chọn sẵn khoảng 70 ms mỗi lần đổi dấu, xem trước khoảng 2 ms (Node, máy đám mây).
- **Chỗ lệch bản sao:** A21 chỉ vẽ «cuối Quyển»; các câu khác ghi ở nợ hình.
- **Câu hỏi cho TL:** Chương ngoài Quyển **không được đánh dấu** đứng giữa nhóm và Quyển (hay gặp: Ngoại truyện bỏ dấu sẵn) thì nhóm vẫn đứng sát Quyển, nên nhảy qua Chương đó, đúng chữ «vào đầu, vào cuối» của ca 2, 3. Có muốn giữ nguyên chỗ trong trường hợp này không?
