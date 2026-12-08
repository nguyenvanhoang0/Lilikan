# Lilikan · Quy trình phiếu việc

- **Tạo lúc** 2026-12-03 16:45 (UTC+07:00)
- **Ảnh hưởng đến** [docs/phieu](../phieu/README.md) (mọi phiếu theo mẫu này); [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §7 Phiếu việc tối thiểu (bản này là dạng dùng được của bảng đó). Cập nhật 05/12: mục **Miền hỗ trợ** và câu hỏi cho chủ dự án. Cập nhật 08/12: **Mục lục đọc** thay mục Đọc, kiểm bằng [tools/check_phieu_doc.py](../../tools/check_phieu_doc.py).
- **Bản sửa của** Không có.

Một phiếu là một kết quả quan sát được, làm xong trong một đến vài phiên, ra một PR. Phiếu ghi đủ để người nhận không phải đọc thêm ngoài các mục phiếu chỉ tới.

## Mã và vị trí

- Tệp `docs/phieu/P-<làn><số>-<mô-tả>.md`, ví dụ `P-A03-vong-ghi-ban-van.md`. Làn theo [SO_HUU.toml](../../SO_HUU.toml): A, B, C, D.
- Danh sách và trạng thái ở [docs/phieu/README.md](../phieu/README.md). Người nhận đổi trạng thái trong cùng PR làm phiếu.

## Trạng thái

`cho` (chưa đủ phụ thuộc) → `san_sang` (đủ phụ thuộc, có mục **Miền hỗ trợ**) → `dang_lam` (ghi tài khoản nhận) → `cho_duyet` (đã mở PR) → `xong` (PR đã gộp). Phiếu bị chặn ghi `bi_chan` kèm lý do và phiếu cần có trước.

## Mẫu

```markdown
# P-XNN · <Kết quả quan sát được>

- **Làn** A · **Bước** S1 (15 §4 / Chia nhóm §11) · **Cỡ** S/M · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** P-…; **Mở khóa** P-…

## Mục lục đọc

**N mục · khoảng X chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-XNN`; không mở cả tệp. Đọc đủ N/N mục trước khi sửa, ghi "Đã đọc N/N" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/….md` | <tiêu đề> › khối <chữ đậm đầu> | (--fix điền) | (--fix điền) |

## Mục tiêu
Một câu: sau phiếu này, ai làm được gì, kiểm bằng cách nào.

## Phạm vi sửa
Thư mục được sửa. Thư mục không được chạm.

## Hợp đồng
Lệnh, kiểu, lỗi, sự kiện, bảng được ghi. Có đổi hợp đồng không (mặc định: không).

## Dữ liệu
Migration nào chạy; dữ liệu mẫu dùng; cách phục hồi khi lỗi.

## Miền hỗ trợ
Mặc định: "Chỉ các mã MHT" ([mien-ho-tro.md](mien-ho-tro.md)), chỉ ghi sau khi đã đọc các mục đặc tả mà phiếu dẫn tới. Phiếu chạm thời gian, tệp trên đĩa, ghi đồng thời, phạm vi hoặc ngưỡng số thì ghi ranh giới: đầu vào nào phải xử lý đúng, đầu vào nào chỉ cần từ chối. Điều đặc tả chưa quyết thì ghi dòng **Cần chốt trước `san_sang`**; phiếu còn dòng này chưa chuyển `san_sang`.

## Tiến độ
3–5 bước con có ô đánh dấu, theo thứ tự làm. Hết phiên giữa chừng: tick tới đâu, mở PR nháp, phiên sau tiếp từ ô chưa tick.

## Nghiệm thu
Ca cụ thể, có đầu vào và kết quả mong đợi. Ca chỉ người kiểm được (chạy trên Windows, gõ IME, cảm nhận độ mượt, ảnh chụp) ghi **Người kiểm:** ở đầu; AI không tự tick ca này. Lệnh kiểm phải đạt.

## Không làm
Những việc dễ lan sang mà thuộc phiếu khác.

## Bàn giao
(Người làm điền khi xong) commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.
**Câu hỏi cho chủ dự án:** đặc tả chưa nói, hoặc ca ngoài miền đáng lo (nêu đầu vào và điều đã chọn).
```

## Mục lục đọc

Đặt ngay dưới dòng đầu phiếu, trước Mục tiêu, để người nhận thấy tổng số mục trước khi làm (quyết định 08/12, sau phân tích phiên làn B: ngữ cảnh vượt 150k gấp 2,2–2,5 lần, nhiều lượt đọc cả tệp).

- **Chỉ đích danh, không cả tệp.** Mỗi dòng là một phần của một tệp. Cột Mục nhận:
  - `<tiêu đề>`: cả mục, tới tiêu đề kế cùng cấp hoặc cao hơn. Viết đúng chữ của tiêu đề, gồm cả số mục (`5.2. Vòng ghi và quyền sửa`).
  - `<tiêu đề> › khối <chữ đậm đầu>`: đoạn hoặc gạch đầu dòng mở đầu bằng chữ đậm đó.
  - `<tiêu đề> › dòng <mã>`: dòng bảng có ô đó (`HP-01`, `KT-25 · Mốc sẵn sàng và phiên app`).
  - `toàn tệp`: chỉ cho tệp mã hay tệp ngắn mà phiếu sẽ sửa.
  - `dòng a–b`: chỉ cho tệp không có tiêu đề (TOML, mã); phải sửa khi tệp đổi.
- **Đủ mà không thừa.** Mọi phần mà Mục tiêu, Hợp đồng, Miền hỗ trợ, Nghiệm thu nhắc tới đều có dòng; không thêm phần "để biết".
- **Dòng tổng** `**N mục · khoảng X chữ.**` và cột Dòng, Chữ do `python3 tools/check_phieu_doc.py --fix` điền. CI chạy công cụ này: phiếu chưa `xong` thiếu mục lục, hoặc có mục không tìm thấy, là lỗi; cột Dòng, Chữ lệch chỉ cảnh báo vì `--print` luôn tìm lại theo tiêu đề.
- Phiếu `xong` trước 08/12 giữ mục Đọc cũ.

## Quy tắc

- **Nhỏ:** sửa dự kiến dưới khoảng 600 dòng mã (không tính kiểu sinh, dữ liệu mẫu). **Cỡ** S dưới khoảng 250 dòng, M đến 600; ước lớn hơn là L và phải tách trước khi giao. Dấu hiệu cần tách: quá 5 lệnh, hoặc gom hai cơ chế độc lập (ví dụ chạy migration và hàng ghi).
- **Tách mà vẫn song song:** phiếu đầu đặt API hoặc quy ước (chữ ký hàm, thư mục, cách gom) trong mục Hợp đồng; phiếu sau giữ nguyên để các phiếu khác không phải chờ.
- **Một làn:** phiếu chạm hai làn tách thành hai phiếu nối nhau, hoặc ghi rõ phần của làn kia là gọi API có sẵn.
- **Không đổi hợp đồng ngầm:** cần đổi DDL, danh mục, lệnh, lỗi, hợp đồng đọc thì mở phiếu `TL` riêng hoặc ghi mục **Hợp đồng** là "đổi", liệt kê bên dùng bị ảnh hưởng; người duyệt quyết.
- **Thiếu đặc tả:** ghi vào **Câu hỏi cho chủ dự án** ở Bàn giao, chọn cách hẹp và an toàn nhất trong phạm vi, không tự mở rộng tính năng.
- **Ranh giới mới trước:** phiếu chạm ranh giới chưa có dòng MHT thì thêm dòng bằng phiếu `TL` trước khi chuyển `san_sang`.
