# Lilikan · Mô phỏng phiếu chưa làm

- **Tạo lúc** 2026-12-19 10:45 (UTC+07:00)
- **Ảnh hưởng đến** [phien-code.md](phien-code.md) §1 (PR mô phỏng không tính là nhận phiếu); [phieu-viec.md](phieu-viec.md) (Sửa phiếu đã có người nhận); [muc-luc-doc-theo-buoc.md](muc-luc-doc-theo-buoc.md) (bước `mo-phong`); `tools/check_phieu_doc.py` (cổng `mo-phong`).
- **Bản sửa của** Không có. Quyết định 19/12 10:36 của chủ dự án, sau báo cáo mô phỏng P-C19 (bản Word chủ dự án gửi TL 19/12 10:26): mô phỏng tìm ra câu hỏi và lỗi nghi là lỗi sản phẩm trước khi có người nhận.

Mô phỏng là một lượt **đọc, tra và lập kế hoạch** cho phiếu `san_sang` chưa ai nhận, không sửa mã sản phẩm. Kết quả là một báo cáo đặt trong PR riêng, để TL đọc ngay trong PR, trả lời câu hỏi và sửa phiếu trước khi người làm thật nhận. Dùng được mô hình nhanh; phiếu Cơ chế khó có thể dùng mức cao hơn.

## 1. Quy tắc

1. **Điều kiện duy nhất: chưa ai làm phiếu** (chủ dự án 19/12 11:07). Phiếu có tệp, trạng thái `san_sang` hoặc `cho` (phiếu cần có trước chưa xong vẫn mô phỏng được), và chưa có PR mở nào, thật hay mô phỏng: `gh pr list --state open --search "<mã> in:title"`. Có PR thì dừng. **Không cần điều kiện môi trường**: không dựng môi trường, không build; mô phỏng chạy được cả ở mô hình không chạy lệnh (xem mục 2).
2. **PR mô phỏng:** nhánh `mo-phong/<mã>-<yyyymmdd-hhmm>` (giờ UTC+07:00, để mô phỏng lại không trùng nhánh cũ), tiêu đề `[Mô phỏng] <mã> · <tên phiếu>`, PR nháp. Commit duy nhất là tệp báo cáo `docs/mo-phong/<mã>.md`. **Không** đổi tệp phiếu, không sửa mã, không đổi trạng thái phiếu.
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
2. gh pr list --state open --search "<mã> in:title"  (có PR nào, thật hay mô phỏng, thì dừng)
3. python3 tools/check_phieu_doc.py --gate mo-phong <mã>  (chỉ DỪNG khi phiếu đã có người làm, đã xong hay chưa có tệp)
4. Đọc python3 tools/check_phieu_doc.py --print-step mo-phong, rồi làm như người làm thật ở phiên đầu: --print-step bat-dau, --print-step ma-rust hoặc ma-ts nếu phiếu chạm mã đó, --print <mã>. Ghi số mục và số chữ đã đọc.
5. Tra thêm khi cần (tệp, dòng, log CI, Bàn giao phiếu liên quan); mỗi lần tra ghi lý do và điều rút ra.
6. Có môi trường thì được chạy bộ thử có sẵn, lặp ca, đọc log để lấy bằng chứng; không có thì ghi «chưa xác minh» kèm lệnh nên chạy. Không commit mã.
7. Viết docs/mo-phong/<mã>.md theo khuôn ở mục 3 của mo-phong-phieu.md. Ba lưu ý (rút từ #411, #412): đọc phiếu chỉ qua --print, không mở cả tệp; ca đỏ phải chỉ ra lỗi RIÊNG của từng ca còn lại sau khi đã có phần mã cơ bản (không ghi «đỏ vì chưa có mã»); lệnh kiểm chép đúng mục Lệnh của AGENTS.md (cargo fmt/clippy/test, kiem_tra.py, kiem_hop_dong.py, tools/check_*.py), không tự thêm lệnh.
8. git switch -c mo-phong/<mã>-<yyyymmdd-hhmm>; commit chỉ tệp báo cáo; đẩy; mở PR nháp tiêu đề "[Mô phỏng] <mã> · <tên phiếu>". Thân PR: phần "Ý chính" và "Câu hỏi cho TL" của báo cáo.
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
- Ghi vào dòng **Bản sửa của** của phiếu cụm `Đã mô phỏng: #<số PR> (dd/mm)`. Lượt tự động bỏ qua phiếu có cụm này; muốn mô phỏng lại (phiếu đổi nhiều, phụ thuộc vừa gộp) thì xóa cụm đó.
- Cập nhật trang quản lý phiếu: ghi «đã mô phỏng, PR #N» ở ghi chú phiếu.

## 5. Chạy tự động mỗi giờ

Quyết định 19/12 14:46 của chủ dự án: Antigravity chạy mỗi giờ một lượt, mỗi lượt 2–3 phiếu.

- **Chọn phiếu:** theo số phiếu tăng dần, **thay phiên nhóm làn**: giờ chẵn (UTC+07:00) lấy làn A và B, giờ lẻ lấy làn C và D. `python3 tools/check_phieu_doc.py --mo-phong-chon` in danh sách của nhóm giờ hiện tại (thêm `AB` hoặc `CD` để chọn tay). Danh sách đã bỏ phiếu Hạng TL, phiếu đã xong, đang làm, chờ duyệt, và phiếu có cụm `Đã mô phỏng: #`.
- **Từ danh sách:** lấy 2–3 phiếu đầu tiên chưa có PR mở nào (`gh pr list --state open --search "<mã> in:title"`).
- **Giới hạn tồn:** đang có từ 6 PR `[Mô phỏng]` mở chờ TL trở lên thì lượt đó không làm gì, chỉ trả lời một dòng lý do.
- Mỗi phiếu chạy đúng prompt ở mục 2, một PR riêng. Nhóm hết phiếu thì kết thúc lượt, không mở PR.

Prompt cho lượt tự động:

```text
Lượt mô phỏng tự động của repo nguyenvanhoang0/Lilikan (docs/quy-trinh/mo-phong-phieu.md §5). Không sửa mã, không đổi tệp phiếu.

1. git fetch origin && git switch main && git pull --ff-only
2. gh pr list --state open --search "[Mô phỏng] in:title" --json number --jq length  → từ 6 trở lên thì trả lời "Đủ 6 PR mô phỏng chờ TL, bỏ lượt này" và dừng.
3. python3 tools/check_phieu_doc.py --mo-phong-chon  → danh sách phiếu của nhóm làn giờ này, theo số tăng dần. Danh sách rỗng thì trả lời "Nhóm hết phiếu" và dừng.
4. Đi lần lượt từ đầu danh sách; với mỗi phiếu: gh pr list --state open --search "<mã> in:title". Có PR thì bỏ qua phiếu đó. Lấy tối đa 3 phiếu (ít nhất 2 nếu danh sách còn đủ), và không vượt quá 6 PR mô phỏng đang mở.
5. Với từng phiếu đã lấy: làm đúng prompt ở mục 2 của docs/quy-trinh/mo-phong-phieu.md (thay <mã>), mỗi phiếu một nhánh mo-phong/<mã>-<yyyymmdd-hhmm> và một PR nháp riêng. Quay lại main trước phiếu kế tiếp.
6. Trả lời ngắn: nhóm làn, các phiếu đã làm kèm số PR, các phiếu bỏ qua và lý do.
```
