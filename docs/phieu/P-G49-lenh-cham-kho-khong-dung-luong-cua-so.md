# P-G49 · Lệnh chạm kho không làm cửa sổ đứng: chạy ngoài luồng chính

- **Tạo lúc** 2026-12-31 05:00 (UTC+07:00)
- **Ảnh hưởng đến** vỏ Tauri, mọi màn gọi lệnh.
- **Bản sửa của** Không có. Nguồn: [kiểm định mã 31/12 3:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/0348.md), mục 1. TL sửa 31/12 theo duyệt [#1546](https://github.com/nguyenvanhoang0/Lilikan/pull/1546).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N3) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G49`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/editor.rs` | dòng 150–300 | 150–300 | 608 |
| 2 | `src-tauri/src/state.rs` | dòng 1–200 | 1–200 | 779 |
| 3 | `src-tauri/src/main.rs` | dòng 150–424 | 150–424 | 497 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/storage/writer.rs` | dòng 1–100 | 1–100 | 314 |
| 5 | `docs/quy-trinh/quy-uoc-ma.md` | dòng 1–101 | 1–101 | 1.572 |
| 6 | `app/src/lib/bridge/pending-op.ts` | dòng 1–44 | 1–44 | 252 |

## Mục tiêu

Kho 20 triệu từ đang sao lưu, tác giả vẫn viết. Lượt tự lưu phải chờ hai giây: chữ vẫn gõ được, cửa sổ kéo được, nút đóng bấm được. Nay 215 trong 238 lệnh khai `#[tauri::command]` thường, tức chạy trên luồng chính của cửa sổ, nên lượt lưu chờ bao lâu thì cả cửa sổ đứng bấy lâu.

## Bất biến

1. Lệnh đọc hay ghi kho không chạy trên luồng chính. Lệnh cần luồng chính (cửa sổ, hộp của hệ điều hành) có chú thích nói vì sao.
2. Hai lượt ghi mà giao diện gửi **nối tiếp, không chờ nhau** cho cùng một tài liệu cho kết quả như nay: không mất chữ, không đảo thứ tự, không thêm lượt báo «đã sửa tiếp» giả.
3. Đóng cửa sổ vẫn chờ lượt ghi dở và vẫn thoát trong hạn như bộ thử `b33`, `b34`, `b35` đòi.
4. Không lệnh nào đổi tên, `Req`, `Res` hay mã lỗi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Một lượt ghi nền giữ hàng ghi 2 giây, gọi `ed_doc_save` | luồng chính vẫn xử lý sự kiện cửa sổ trong lúc chờ (ca thử đo ở vỏ, không đo bằng mắt); lượt lưu xong khi tới lượt |
| 2 | Gọi `lib_chapter_list` 20.000 Chương, `idea_list` ở kho lớn trong lúc kéo cửa sổ | như ca 1; ghi số đo trước và sau |
| 3 | `ed_doc_open` rồi `ed_doc_save` gửi liền; hai lượt `ed_doc_save` cùng tài liệu gửi liền | đúng thứ tự gửi, hoặc giao diện không bao giờ gửi vậy: nêu bằng chứng ở thân PR |
| 4 | Đổi Quyền sửa, đóng tab, đổi kho, phục hồi trong khi một lệnh đọc còn chạy | lệnh đọc trả kết quả cũ hoặc `vault.locked` như nay; không treo, không panic |
| 5 | Đóng cửa sổ khi lượt ghi đang chờ hàng | như bộ thử sẵn có |
| 6 | Lệnh mới khai `#[tauri::command]` thường mà không có chú thích | bộ kiểm ở `tools/` đỏ, nêu tên lệnh |
| 7 | Hai lệnh cùng khóa phiên làm việc (`session.lock_grant()` và khóa khác) | không khóa chéo: kể thứ tự lấy khóa ở thân PR, có ca chạy 1.000 lượt xen kẽ |
| 8 | Lượt lưu quá hạn 15 giây, giao diện gửi lại cùng `op_id` khi lượt đầu còn chạy | hai lượt chạy chồng nhau mà vẫn một kết quả, và **một** dòng `save_recovered` cho một đợt (`outages.rs`; nay chỉ đúng vì luồng chính chạy lần lượt) |

## Phạm vi sửa

`src-tauri/src/` (khai báo lệnh, khóa trạng thái) và bộ thử; một bộ kiểm mới ở `tools/` cùng bộ thử của nó; một mục ở `docs/quy-trinh/quy-uoc-ma.md`. Không sửa lõi, không sửa giao diện: gặp chỗ giao diện dựa vào thứ tự chạy thì ghi ở Bàn giao, báo TL.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): danh sách lệnh theo ba nhóm (đổi ngay, phải giữ thứ tự, ở lại luồng chính), và cách giữ thứ tự cho nhóm hai.
- Dùng `#[tauri::command(async)]` như 23 lệnh đang có; hàm vẫn là hàm thường.
- Nhóm phải giữ thứ tự: tối thiểu các lệnh `ed_*` ghi. Hàng ghi của N1 xếp theo lúc tới, nên hai lệnh gửi liền có thể tới ngược.
- Chạm nhiều tệp ở `src-tauri/`: bên gộp sau lấy `main`; chỉ đổi dòng khai báo để dễ gộp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Linux và Windows.
- **Ngoài miền:** hạn chờ cho hàng ghi của N1; làm nhanh từng lệnh.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca, ca 1 trước hết
- [ ] Đổi khai báo, giữ thứ tự
- [ ] Bộ kiểm và quy ước
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa.
- [ ] Bộ thử `b33`, `b34`, `b35` và bộ thử lưu, Quyền sửa đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** trên Windows, viết và kéo cửa sổ trong lúc sao lưu một kho lớn.

## Không làm

Đổi hạn chờ 15 giây ở giao diện.

## Bàn giao

Điền trước khi mở PR.
