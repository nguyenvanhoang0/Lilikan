# Lilikan · Mô phỏng phiếu chưa làm

- **Tạo lúc** 2026-12-19 10:45 (UTC+07:00)
- **Ảnh hưởng đến** [phien-code.md](phien-code.md) §1 (PR mô phỏng không tính là nhận phiếu); [phieu-viec.md](phieu-viec.md) (Sửa phiếu đã có người nhận); [muc-luc-doc-theo-buoc.md](muc-luc-doc-theo-buoc.md) (bước `mo-phong`); `tools/check_phieu_doc.py` (cổng `mo-phong`).
- **Bản sửa của** Không có. Quyết định 19/12 10:36 của chủ dự án, sau báo cáo mô phỏng P-C19 (bản Word chủ dự án gửi TL 19/12 10:26): mô phỏng tìm ra câu hỏi và lỗi nghi là lỗi sản phẩm trước khi có người nhận.

Mô phỏng là một lượt **đọc, tra và lập kế hoạch** cho phiếu `san_sang` chưa ai nhận, không sửa mã sản phẩm. Kết quả là một báo cáo đặt trong PR riêng, để TL đọc ngay trong PR, trả lời câu hỏi và sửa phiếu trước khi người làm thật nhận. Dùng được mô hình nhanh; phiếu Cơ chế khó có thể dùng mức cao hơn.

## 1. Quy tắc

1. **Điều kiện duy nhất: chưa ai làm phiếu** (chủ dự án 19/12 11:07). Phiếu có tệp, trạng thái `san_sang` hoặc `cho` (phiếu cần có trước chưa xong vẫn mô phỏng được), và chưa có PR mở nào, thật hay mô phỏng: `gh pr list --state open --search "<mã> in:title"`. Có PR thì dừng. **Phiếu đã có dấu `**Mô phỏng** #<số> đã duyệt`** thì chỉ mô phỏng lại khi nội dung đã đổi (chủ dự án 23/12 19:04). Xem phần đổi bằng `git diff $(git log -1 --format=%h -S'**Mô phỏng** #<số>' -- <tệp phiếu>) -- <tệp phiếu>`: chỉ đổi Mục lục đọc (số dòng, số chữ), dòng Trạng thái, Cần có trước, Bản sửa của, chỗ ghi nợ hình, danh sách chủ đề, liên kết sang phiếu khác hoặc ghi chú phiếu khác đã gộp thì dừng (thêm ba loại giữa 24/12, chủ dự án đồng ý 22:13). **Không cần điều kiện môi trường**: không dựng môi trường, không build; mô phỏng chạy được cả ở mô hình không chạy lệnh (xem mục 2).
2. **PR mô phỏng:** nhánh `mo-phong/<mã>`, tiêu đề `[Mô phỏng] <mã> · <tên phiếu>`, PR nháp. Commit duy nhất là tệp báo cáo `docs/mo-phong/<mã>.md`. **Không** đổi tệp phiếu, không sửa mã, không đổi trạng thái phiếu.
3. **PR mô phỏng không phải nhận phiếu.** Người làm thật vẫn nhận được phiếu theo [phien-code.md](phien-code.md) §1; cổng `bat-dau` bỏ qua PR có tiêu đề bắt đầu bằng `[Mô phỏng]`. TL vẫn được sửa tệp phiếu trên `main`.
4. **Chạy lệnh là tùy chọn:** có môi trường thì được chạy bộ thử có sẵn, lặp một ca, đọc log CI để lấy bằng chứng (không commit mã hay bộ thử, ghi lệnh và kết quả vào báo cáo). Không có môi trường thì chỉ đọc mã và tài liệu, phần cần chạy ghi «chưa xác minh» kèm lệnh người làm thật nên chạy. Phiếu `cho`: ghi rõ phiếu cần có trước nào chưa gộp và phần nào của kế hoạch phụ thuộc vào nó.
5. **Ghi commit đã đọc** ở đầu báo cáo. Mọi trích dẫn có tệp và dòng. Điều chưa kiểm được ghi «chưa xác minh», không đoán.
6. **Không gộp PR mô phỏng.** TL đọc, đưa phần đúng vào phiếu (PR TL), bình luận đã nhận gì, rồi đóng PR mô phỏng (giữ nhánh). Người làm thật đọc báo cáo qua liên kết TL ghi ở phiếu.

## 2. Prompt giao việc

Dán nguyên khối dưới, thay `<mã>`:

```text
Bạn mô phỏng phiếu <mã> của repo nguyenvanhoang0/Lilikan theo docs/quy-trinh/mo-phong-phieu.md. Đây KHÔNG phải nhận phiếu: không sửa mã, không đổi tệp phiếu.

Điều kiện duy nhất: chưa ai làm phiếu (chưa có PR mở nào cho <mã>). Không cần dựng môi trường. Không chạy được lệnh thì đọc tệp trên nhánh main của GitHub và bỏ qua các bước lệnh.

1. git fetch origin && git switch main && git pull --ff-only
2. gh pr list --state open --search "<mã> in:title"  (có PR nào, thật hay mô phỏng, thì dừng). Phiếu đã có dấu "Mô phỏng #… đã duyệt" mà từ đó chỉ đổi số dòng, trạng thái, chỗ ghi nợ hình, danh sách chủ đề, liên kết hay ghi chú thì cũng dừng (mục 1 điều 1)
3. python3 tools/check_phieu_doc.py --gate mo-phong <mã>  (chỉ DỪNG khi phiếu đã có người làm, đã xong hay chưa có tệp)
4. Đọc python3 tools/check_phieu_doc.py --print-step mo-phong, rồi làm như người làm thật ở phiên đầu: --print-step bat-dau, --print-step ma-rust hoặc ma-ts nếu phiếu chạm mã đó, --print <mã>. Ghi số mục và số chữ đã đọc.
5. Tra thêm khi cần (tệp, dòng, log CI, Bàn giao phiếu liên quan); mỗi lần tra ghi lý do và điều rút ra.
6. Có môi trường thì được chạy bộ thử có sẵn, lặp ca, đọc log để lấy bằng chứng; không có thì ghi «chưa xác minh» kèm lệnh nên chạy. Không commit mã.
7. Viết docs/mo-phong/<mã>.md theo khuôn ở mục 3 của mo-phong-phieu.md. Ba lưu ý (rút từ #411, #412): đọc phiếu chỉ qua --print, không mở cả tệp; ca đỏ phải chỉ ra lỗi RIÊNG của từng ca còn lại sau khi đã có phần mã cơ bản (không ghi «đỏ vì chưa có mã»); lệnh kiểm chép đúng mục Lệnh của AGENTS.md (cargo fmt/clippy/test, kiem_tra.py, kiem_hop_dong.py, tools/check_*.py), không tự thêm lệnh.
8. git switch -c mo-phong/<mã>; commit chỉ tệp báo cáo; đẩy; mở PR nháp tiêu đề "[Mô phỏng] <mã> · <tên phiếu>". Thân PR: phần "Ý chính" và "Câu hỏi cho TL" của báo cáo.
9. Trả lời ngắn: số PR, số câu hỏi, đề xuất sửa phiếu quan trọng nhất.
```

## 3. Khuôn báo cáo

```markdown
# Mô phỏng <mã> · <tên phiếu>

- **Tạo lúc** YYYY-MM-DD HH:mm (UTC+07:00)
- **Ảnh hưởng đến** [<mã>](../phieu/<tệp phiếu>) (đề xuất sửa phiếu, chưa áp dụng).
- **Bản sửa của** Không có.

Commit đã đọc: `<sha>` · Mô hình: <tên, mức> · Tài khoản: <tên>

## Ý chính
Ba đến năm dòng: phiếu có làm được như viết không, chỗ vướng lớn nhất, đề xuất quan trọng nhất.

## 1. Cổng
Kết quả `--gate mo-phong` và `--gate bat-dau` (ĐẠT, DỪNG, dòng tự xác nhận).

## 2. Đọc bắt buộc
Bảng: # · tệp và mục · dòng · chữ · cần cho phiếu này không (cần / chỉ quy định chung / thừa). Tổng số mục và chữ.

## 3. Tra thêm ngoài mục lục
Bảng: tệp và dòng · vì sao tra · rút ra gì. Phần đáng đưa vào Mục lục đọc của phiếu thì đánh dấu.

## 4. Bằng chứng đã chạy
Lệnh, kết quả, số lượt. Log CI liên quan (job, dòng lỗi). Chưa chạy được thì ghi vì sao.

## 5. Kế hoạch dự thảo
Phiếu Cơ chế: từng bất biến nói lại kèm ví dụ số; mỗi ô Bảng ca một ca đỏ và cách làm nó đỏ trên mã hiện tại. Ca đỏ phải phân biệt: giả sử phần mã cơ bản đã có, ca này còn bắt được lỗi gì; «đỏ vì chưa có codec/hàm» không tính. Phiếu khác: các bước, tệp sẽ sửa, ca kiểm. Không phải kế hoạch chính thức: người làm thật tự nộp lại.

## 6. Câu hỏi cho TL
Mỗi câu: điều cần chốt · các lựa chọn · đề xuất của bạn · đã tra những gì.

## 7. Đề xuất sửa phiếu
Mỗi mục: chỗ trong phiếu · sửa thành gì · vì sao (sai so với mã, thiếu ca, phạm vi hẹp, mục lục thiếu hoặc thừa).

## 8. Ước tính
Số phiên dự kiến, số vòng duyệt dự kiến, rủi ro chính. Không đoán phần trăm hạn mức nếu không đo được.
```

## 4. Việc của TL khi đọc PR mô phỏng

- Kiểm lại bằng chứng chính (log, dòng mã) trước khi nhận.
- Phần đúng: PR TL sửa phiếu (câu hỏi đã chốt, ca, phạm vi, mục lục), ghi liên kết PR mô phỏng ở dòng **Bản sửa của** hoặc Quyết định của TL.
- Bình luận lên PR mô phỏng: nhận điểm nào, bỏ điểm nào và vì sao; rồi đóng PR (giữ nhánh).
- **Ghi dấu đã duyệt** (22/12): trong chính PR TL sửa phiếu, thêm `**Mô phỏng** #<số PR mô phỏng> đã duyệt <dd/mm>` vào dòng đầu tệp phiếu, ngay trước **Trạng thái**. Mô phỏng lại thì đổi sang số PR mới. Phiên làm phiếu chỉ nhận phiếu Cơ chế, Đầu nhóm có dấu này; Hạng Thẳng, Thường nhận được luôn, trừ khi ghi «cần vòng 2» (chủ dự án 31/12, [lam-tu-dong.md](lam-tu-dong.md) mục 4). `**Mô phỏng** miễn` là chủ dự án cho bỏ qua mô phỏng của riêng phiếu đó.
- **Vòng 2** (chủ dự án 28/12 23:39): vòng 1 có vấn đề **nặng** thì TL sửa phiếu nhưng ghi `**Mô phỏng** #<số PR> cần vòng 2` thay cho dấu đã duyệt. Nặng là một trong: hàm, bảng hay lệnh phiếu dựa vào không có thật; hai điều trong phiếu trái nhau; phải thêm hoặc đổi hợp đồng, DDL, phạm vi sửa sang phần khác; phải viết lại Bất biến hoặc từ ba ô Bảng ca. Sau vòng 2, TL chốt nốt và ghi đã duyệt, hoặc tách phiếu; không có vòng 3.
- Cập nhật trang quản lý phiếu: ghi «đã mô phỏng, PR #N» ở ghi chú phiếu.
