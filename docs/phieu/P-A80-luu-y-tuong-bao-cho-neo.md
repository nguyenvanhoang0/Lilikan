# P-A80 · Sửa ý tưởng thì neo trên nội dung ý được dò lại

- **Tạo lúc** 2026-12-29 00:45 (UTC+07:00)
- **Ảnh hưởng đến** đưa ý vào Wiki ([P-M94](P-M94-dua-y-tuong-vao-wiki.md)).
- **Bản sửa của** Không có. Tách từ mô phỏng [#1020](https://github.com/nguyenvanhoang0/Lilikan/pull/1020), [#1021](https://github.com/nguyenvanhoang0/Lilikan/pull/1021) (TL 29/12). 

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-M94](P-M94-dua-y-tuong-vao-wiki.md)

## Mục lục đọc

**6 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A80`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/body.rs` | dòng 28–55 | 28–55 | 87 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 203–275 | 203–275 | 334 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/commands.rs` | dòng 180–202 | 180–202 | 70 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 28–118 | 28–118 | 310 |
| 5 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 206–226 | 206–226 | 68 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 436–442 | 436–442 | 10 |

## Mục tiêu

Một câu của ý «Lá thư trong mái chèo» có neo. Tác giả sửa ý, thêm chữ phía trước rồi lưu: phần sở hữu neo được báo và neo dời theo, giống như khi lưu một Chương. Hôm nay `edit_idea` lưu qua `body::save` với danh sách điểm nối rỗng nên neo đứng yên.

## Bất biến

1. **Cùng cơ chế với Chương.** Lưu nội dung ý chạy đúng `scan_saved_doc` với các điểm nối đã đăng ký, trong cùng giao dịch.
2. **M1 không biết phần nào sở hữu neo.** M1 chỉ chuyền danh sách `&[&dyn AnchorSaveHook]`; không import mô-đun khác.
3. **Điểm nối lỗi thì cả lượt sửa quay lui:** nội dung, tiêu đề, sự kiện, giờ sửa.
4. **Gửi lại hoặc nội dung không đổi** thì không dò lại.
5. **Không có đường lưu nội dung ý nào bỏ sót.** Danh sách điểm nối là tham số bắt buộc, không có bản rút gọn mặc định rỗng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Neo ở câu hai, thêm chữ vào đầu ý | điểm nối nhận `Relinked`, vùng mới đúng câu cũ |
| 2 | Xóa câu có neo | nhận `NeedsRelink(Lost)` |
| 3 | Điểm nối trả lỗi | ý, tiêu đề, revision, sự kiện như trước |
| 4 | Gửi lại cùng `op_id` | không gọi điểm nối lần hai |
| 5 | Chỉ đổi tiêu đề | không gọi điểm nối |
| 6 | Hai chủ neo khác nhau trên cùng ý | mỗi điểm nối chỉ nhận neo của mình |
| 7 | Ý của Thư viện; ý của Truyện | ngữ cảnh gốc đúng, cả hai đều dò |
| 8 | Sửa bằng lệnh `idea_update` thật ở adapter | dùng đúng danh sách `AppState` đã đăng ký cho Soạn thảo |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/` (`body.rs`, hàm đọc danh sách điểm nối ở `mod.rs`); ngoài làn, phiếu cho phép: `crates/lilikan-core/src/modules/m01_idea/` (`ideas.rs`, `commands.rs`, bộ thử: chỉ thêm tham số ở chỗ gọi), `src-tauri/src/` (chỗ gọi `idea_update`, `idea_create`). Không migration, không đổi `Req`, `Res` của lệnh.

## Hợp đồng

- `body::save(…, hooks: &[&dyn AnchorSaveHook], now)`; `edit_idea`, `idea_update` nhận cùng danh sách. Tạo ý mới chưa có neo: truyền danh sách rỗng, ghi rõ lý do ở chỗ gọi.
- Adapter lấy danh sách từ `Editor` đang giữ, không dựng danh sách thứ hai.
- Bộ thử dùng điểm nối giả với chủ có trong danh mục phần sở hữu.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** neo trên nội dung hồ sơ Wiki; giao diện.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Chuyền điểm nối từ adapter tới N3
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 2, 3, 6, 8 đỏ trên mã cũ.
- [ ] Bộ thử ý tưởng sẵn có đạt; chỉ thêm tham số ở chỗ gọi, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

`WikiAnchorSave` ([P-M94](P-M94-dua-y-tuong-vao-wiki.md), [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md)); đổi cách so khớp ([P-A79](P-A79-neo-khi-chu-trich-lap.md)).

## Bàn giao

Điền trước khi mở PR.
