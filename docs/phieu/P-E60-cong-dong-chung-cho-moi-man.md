# P-E60 · Đóng cửa sổ hay đổi màn thì mọi màn đang có chữ chưa lưu đều được chờ

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** trang Ý tưởng, Tiến độ, trang hồ sơ Wiki, đóng app.
- **Bản sửa của** Không có. [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1330.md), mục 1 (mức đỏ) và [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1430.md), mục 3. **Làm sớm:** đang mất chữ thật ở trang Ý tưởng.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B46](P-B46-noi-trang-y-tuong.md), [P-E09](P-E09-noi-trang-tien-do.md) đã gộp); **Mở khóa** [P-E53](P-E53-viet-bai-o-muc-ho-so.md), [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md)

## Mục lục đọc

**7 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E60`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/workspace/pending-progress.ts` | dòng 1–12 | 1–12 | 62 |
| 2 | `app/src/lib/workspace/writing-session.ts` | dòng 119–232 | 119–232 | 579 |
| 3 | `app/src/app/App.svelte` | dòng 866–907 | 866–907 | 191 |
| 4 | `app/src/app/App.svelte` | dòng 975–992 | 975–992 | 57 |
| 5 | `app/src/lib/features/ideas/leave.ts` | dòng 1–62 | 1–62 | 233 |
| 6 | `app/src/lib/features/ideas/idea-editor.svelte.ts` | dòng 1–126 | 1–126 | 496 |
| 7 | `app/src/lib/features/progress/StoryProgress.svelte` | dòng 195–240 | 195–240 | 143 |

## Mục tiêu

Tác giả gõ thêm một câu vào ý «Lá thư trong mái chèo» rồi bấm Alt+F4 ngay. Cửa sổ đóng sau khi câu đó đã vào kho; mở lại thấy đủ. Hôm nay trang Ý tưởng chờ 800 ms mới lưu, còn lúc đóng app không hỏi trang này, nên phần gõ cuối mất; lưu đang lỗi thì mất hết phần chưa lưu mà không có câu nào.

## Bất biến

1. **Đóng cửa sổ không làm mất chữ của màn nào** (17 §5.2, bất biến kết phiên 2).
2. **Một cổng, nhiều màn.** Mỗi màn đăng ký một hàm; hàm sau không thay hàm trước. Gỡ màn chỉ gỡ đúng hàm của nó.
3. **Một hàm báo chưa xong thì ở lại:** cửa sổ không đóng, màn không đổi, địa chỉ trả về chỗ đang đứng, chữ còn nguyên và có câu lỗi. Lần đóng sau mới hỏi «Bỏ phần chưa lưu?», đúng cách của Soạn thảo.
4. Mỗi lượt đóng gọi mỗi hàm một lần; bấm đóng nhiều lần liền không tạo lượt lưu thừa.
5. Hành vi của Soạn thảo và Tiến độ không đổi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Đóng cửa sổ khi lệnh lưu ý trả `db.busy` | cửa sổ ở lại, chữ còn, có Thử lại; đóng lần hai thì hỏi |
| 3 | Đóng khi ý đang xung đột với bản đã đổi ở nơi khác | như ca 2, nêu xung đột |
| 4 | Hộp «Ghi ý» có chữ mà chưa lưu, đóng cửa sổ | lưu thành ý rồi đóng; lưu lỗi thì ở lại |
| 5 | Hai màn cùng đăng ký, một xong, một lỗi | ở lại; màn đã xong không lưu lại lần nữa |
| 6 | Đổi màn bằng menu, Lùi, phím tắt khi ý còn chữ chưa lưu | như nay: lưu xong mới đổi, một lượt lưu |
| 7 | Đổi màn, đóng cửa sổ khi trang Tiến độ đang ghi (hồi quy) | như nay |
| 8 | Màn đã gỡ rồi mới đóng cửa sổ | hàm cũ không được gọi |

## Phạm vi sửa

`app/src/lib/workspace/pending-progress.ts` (đổi tên thành `pending-saves.ts`), `writing-session.ts` (chỗ gọi cổng), `app/src/app/App.svelte` (`followHash`, chỗ đổi kho), `app/src/lib/features/progress/StoryProgress.svelte` (chỗ đăng ký), `app/src/lib/features/ideas/` (đăng ký), bộ thử. Không Rust, không lệnh mới.

## Hợp đồng

- `registerPendingSave(drain)`, `sendPendingSaves(closing)` thay hai hàm cũ; bên trong là một danh sách. `drain(closing)` trả đã xong hay chưa, như nay.
- `followHash` hỏi mọi hàm đang đăng ký, bỏ điều kiện ghi cứng `route.id === "progress"`; không hàm nào đăng ký thì đổi màn ngay như nay.
- Trang Ý tưởng đăng ký `IdeaEditor` và hộp «Ghi ý». `guardIdeas` ở `leave.ts` đang chặn sớm hơn cho việc đổi màn và đổi tab: giữ, hai lớp không được lưu hai lần.
- Đổi tên hàm kéo theo ba ca ở `app/tests/story-progress.spec.js` đang nạp thẳng tệp cũ: sửa đường dẫn, giữ kỳ vọng.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; một cửa sổ; Telex, VNI (đang ghép chữ thì chốt chữ rồi lưu).
- **Ngoài miền:** hai cửa sổ; mất điện, tắt tiến trình (đã có nhật ký).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1 đến 5 đỏ trước khi sửa.
- [ ] Bộ thử Soạn thảo, Tiến độ, đóng cửa sổ sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** gõ ở một ý rồi Alt+F4 ngay trên Windows, mở lại xem đủ chữ.

## Không làm

Đổi thời gian chờ tự lưu; giao diện mới.

## Bàn giao

Điền trước khi mở PR.
