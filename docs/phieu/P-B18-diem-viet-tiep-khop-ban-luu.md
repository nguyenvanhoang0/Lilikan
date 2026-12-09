# P-B18 · Điểm Viết tiếp khớp bản đã lưu khi tiến trình bị ngắt

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N3) · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md) · **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 4.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B18`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 5.2. Vòng ghi và quyền sửa › khối Bất biến kết phiên | 252–259 | 527 |
| 2 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Sửa sau duyệt vòng 1 (07/12) | 83–112 | 727 |
| 3 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Sửa sau duyệt vòng 2 (07/12) | 113–136 | 410 |
| 4 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Người kiểm trên Windows (08/12) | 162–178 | 207 |
| 5 | `app/src/lib/workspace/writing-session.ts` | toàn tệp | 1–420 | 2.418 |
| 6 | `app/src/lib/workspace/caret.ts` | toàn tệp | 1–58 | 383 |

## Mục tiêu

Sau khi tiến trình bị ngắt giữa lúc gõ, mở lại thì con trỏ về đúng vị trí trong bản đã lưu, kể cả khi phần bị mất nằm giữa đoạn. Phát hiện khi người kiểm P-B10 trên Windows ngày 08/12: sau ca End task, SD-02 ghi `automatic.right_doc_wrong_position` (lần chạy `D812B6CE`, 15:09). Phần mất là một từ ở cuối đoạn nên vị trí bị kẹp về cuối đoạn trùng chỗ đúng; nếu phần mất nằm giữa đoạn, con trỏ sẽ sai.

## Nguyên nhân cần xác nhận

`offset` của điểm vượt độ dài đoạn trong revision đã lưu, tức điểm được ghi với vị trí lấy sau lần gõ chưa lưu. Trái bất biến 3 và 6a của 17 §5.2: vị trí lấy cùng lúc với bản nội dung của từng yêu cầu lưu; điểm chỉ ghi từ kết quả lưu thành công mà `Autosave` đã chấp nhận. Bước đầu là tìm đường ghi điểm không đi qua bất biến này (ví dụ ghi điểm cấp Doc lúc đổi vùng chọn, hay lượt gửi lại dùng vị trí mới).

## Bất biến

"Lưu bền": yêu cầu lưu có kết quả thành công từ lõi và revision đổi (17 §5.2 bất biến 6b). Độ dài và `offset` tính theo đơn vị UTF-16, như `caret.ts`.

1. **Điểm khớp bản đã lưu.** Mọi điểm Viết tiếp đã ghi (cấp Doc và cấp không gian) có `paragraph_id` có trong revision bền mới nhất lúc ghi điểm, và `offset` không vượt độ dài đoạn đó trong revision ấy. Ví dụ: r5 có đoạn p3 dài 120; tác giả gõ thêm 7 ký tự (con trỏ 127), tiến trình bị ngắt trước nhịp lưu kế → điểm đã ghi là vị trí chụp cùng r5 (≤ 120), không phải (p3, 127).
2. **Vị trí đi cùng bản nội dung.** Vị trí ghi vào điểm là vị trí chụp cùng lúc với bản nội dung của chính yêu cầu lưu đã thành công (17 §5.2 bất biến 3, 6a). Không đường nào khác (đổi vùng chọn, gửi lại, kết phiên, chốt mẫu SD-02) được ghi vị trí mới hơn bản đã lưu. Dời con trỏ khi không soạn trước lúc chốt được nhận (giữ B10-1, quyết định 09/12); **từ lúc cổng kết phiên bắt đầu** (khóa vùng viết), vị trí của lượt chốt cố định, mọi lần dời sau đó bị bỏ qua (09/12, duyệt vòng 1 #106, C2). Ví dụ: r6 chụp (p3, 118); con trỏ dời tới 125 rồi phản hồi gửi lại của r6 mới về → điểm vẫn (p3, 118).
3. **Mở lại đúng chỗ.** Ngắt tiến trình chính ở bất kỳ ô nào của Bảng ca, mở lại thì con trỏ ở đúng điểm và SD-02 ghi `automatic.right_doc_right_position`. Ví dụ: lần chạy `D812B6CE` ngày 08/12 ghi `automatic.right_doc_wrong_position` vì vị trí bị kẹp; sau phiếu này phải là `right_doc_right_position`.

## Bảng ca

Mọi ca bắt đầu từ: lần lưu bền r5 chụp con trỏ tại X. Kết quả trong ô là điểm đọc được khi mở lại; mọi ô còn đòi hỏi SD-02 `automatic.right_doc_right_position`.

| Sửa sau r5 | Ngắt trước nhịp lưu kế | Ngắt khi yêu cầu lưu r6 chưa có phản hồi | Ngắt khi lượt ghi điểm của r6 đang gửi lại |
|---|---|---|---|
| Gõ thêm ở cuối đoạn | X | X | X, hoặc vị trí chụp cùng r6 nếu lượt ghi đã thành công |
| Sửa giữa một đoạn phía trên | X | X | như trên |
| Enter tạo đoạn mới rồi gõ | X (không trỏ đoạn mới) | X | như trên; đoạn mới chỉ được trỏ khi r6 đã lưu bền |
| Chỉ đổi vùng chọn, không gõ | X | (không có r6) | (không có r6) |

Phạm vi ở `app/src/app/StudioPage.svelte` (09/12, duyệt vòng 1 #106): ngoài việc báo `moveCaret` khi chỉ đổi vùng chọn lúc không soạn, `readCaret` đọc vị trí **trực tiếp từ trạng thái editor** lúc được gọi, không dùng bản lưu cập nhật theo `selectionUpdate` (C1). Không sửa gì khác ở tệp này.

Ngoại lệ của cột cuối (09/12, duyệt vòng 1 #106): nếu đoạn của X không còn trong r6 (ví dụ nối hai đoạn rồi lượt ghi điểm r6 lỗi và đang gửi lại), mở lại dò neo theo 09 (thiếu đoạn thì về đầu Doc), SD-02 `automatic.right_doc_default_position` được chấp nhận.

Không thuộc phiếu này: ngắt sau khi r6 lưu bền nhưng trước khi lượt ghi điểm của r6 được gửi. Khi đó điểm còn là X của r5, đối chiếu với r6; đoạn bị rút ngắn thì lõi kẹp như hiện nay. Muốn khép ca này phải ghi điểm cùng giao dịch lưu (đổi hợp đồng), cần phiếu riêng.

## Phạm vi sửa

`app/src/lib/workspace/`, `app/tests/`; thêm `app/src/app/StudioPage.svelte` chỉ để báo vị trí khi chỉ đổi vùng chọn (chủ dự án mở 09/12, PR #106)

## Hợp đồng

Không đổi.

## Dữ liệu

Không đổi.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; ngắt tiến trình chính ở bất kỳ lúc nào giữa hai nhịp lưu.
- Ngoài miền: như P-B10.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2): bất biến, ca đỏ cho từng ô Bảng ca; chờ xác nhận
- [x] Viết ca đỏ: gõ giữa một đoạn sau lần lưu bền, ngắt trước nhịp lưu kế, mở lại
- [x] Sửa đường ghi điểm cho đúng bất biến 3, 6a
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] Ca: điểm Doc và điểm không gian sau mọi chuỗi gõ, lưu, ngắt luôn có `offset` không vượt đoạn trong revision đã lưu
- [x] Các ca B10-1 đến B10-10 và B13 vẫn đạt
- [ ] **Người kiểm:** trên Windows sửa giữa một đoạn ở trên, End task `lilikan.exe` trước nhịp lưu, mở lại: con trỏ ở đúng chỗ đã lưu; SD-02 ghi `automatic.right_doc_right_position` (chờ người kiểm)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không khôi phục vị trí cuộn (`scroll_ratio`).

## Bàn giao

- **Đã đọc** 12/12 mục bước + 6/6 mục phiếu + 1/1 mục ma-ts. Thêm ngoài mục lục: `workspace/autosave.ts`, `app/StudioPage.svelte` (dòng 100–200), `editor/create-editor.ts` (`report`), 09 "Mở tài liệu và Viết tiếp", vì vị trí và nội dung được chụp ở đó.
- **Đã xong:**
  - **Nguyên nhân:** `#save` và `#end` đọc vị trí của editor lúc gửi hay lúc kết phiên. Khi từ đang soạn qua IME chưa được báo, vị trí đó đi trước nội dung đã giao.
  - **Sửa:** phiên chụp vị trí ở `change()`; lượt gửi, gửi lại và kết phiên dùng vị trí đó. Studio gọi `moveCaret()` khi chỉ đổi vùng chọn và không đang soạn, nên điểm vẫn lưu "vị trí viết" như B10-1 (quyết định 09/12).
- **Ca đỏ:** đỏ trên mã cũ (`6e044c0`).
  - Node: ca không IME; ba hàng Bảng ca, mỗi hàng qua ba cột, kiểm bất biến 1 cho mọi điểm; phiên không sửa.
  - Playwright B18-1 (giữa đoạn): điểm ghi 9 thay vì 6, mở lại vẫn ra "exact" mà lệch. B18-2 (cuối đoạn): điểm ghi 24, đoạn đã lưu dài 19.
  - Ca "chỉ đổi vùng chọn" và ca "dời con trỏ lúc đang soạn rồi kết phiên" là ca chặn lùi cho `moveCaret()` mới. Trên mã cũ hai ca này đỏ chỉ vì chưa có hàm `moveCaret`.
- **Kiểm:** Node 44/44; Playwright 130/130 (B10-1…10, B13, B18); `pnpm run check`, `lint`, `format:check`; `cargo fmt`, `clippy`, `test`; `kiem_tra.py` 1872/0; `kiem_hop_dong.py` 212/0; mọi `tools/check_*.py` đều đạt. Playwright chạy bằng Chromium cài sẵn của máy (`executablePath`), vì `cdn.playwright.dev` bị chặn.
- **Còn mở:** ca Người kiểm trên Windows, chạy bằng cả bàn phím Tiếng Việt của Windows và Unikey/EVKey, ghi bộ gõ đã dùng. Ngoài phiếu như đã ghi: ngắt sau khi r6 lưu bền mà trước khi lượt ghi điểm được gửi.
- **Tiêu hao:** % hạn mức 5 giờ không đo được từ phiên; 3 phiên; ngữ cảnh cao nhất khoảng 130k.

### Câu hỏi cho chủ dự án

1. Kết phiên khi IME báo muộn, sau khi lượt chốt đã dựng: phần nội dung đó không được lưu (như trước). Tôi chọn cách hẹp: điểm lấy vị trí của revision bền, không thêm cơ chế lưu phần báo muộn.
