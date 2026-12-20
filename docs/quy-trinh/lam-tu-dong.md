# Lilikan · Người làm tự động

- **Tạo lúc** 2026-12-20 08:15 (UTC+07:00)
- **Ảnh hưởng đến** [phien-code.md](phien-code.md) (người làm tự động đi đúng quy trình phiên); [duyet-pr.md](duyet-pr.md) (PR nhãn `tu-dong` duyệt như PR người làm); [mo-phong-phieu.md](mo-phong-phieu.md) (phiếu đã có PR tự động không còn được mô phỏng).
- **Bản sửa của** Không có. Quyết định 20/12 08:09 của chủ dự án: một tác tử chạy theo lịch (Antigravity) tự nhận phiếu, tối đa hai PR mở, chỉ phiếu Thẳng hoặc cỡ S, làm tiếp khi bị duyệt trả lại, chỉ sửa PR có nhãn tự động.

Người làm tự động là một **người làm thật**: nhận phiếu, sửa mã, mở PR, xin duyệt và sửa theo góp ý đúng như [phien-code.md](phien-code.md). Khác người làm thường ở bốn chỗ: tự chọn phiếu theo quy tắc dưới, mọi PR mang nhãn `tu-dong`, giới hạn số PR mở, và chỉ được đụng PR mang nhãn đó.

## 1. Quy tắc

1. **Giới hạn hai PR.** Mọi lúc có tối đa **2** PR mở mang nhãn `tu-dong` (nháp hay chờ duyệt đều tính). Đủ 2 thì lượt đó chỉ làm tiếp PR cũ, không nhận phiếu mới.
2. **Phiếu được nhận:** trạng thái `san_sang`, cột Nhận trống, chưa có PR mở nào cho mã đó ngoài PR `[Mô phỏng]`, và **Hạng Thẳng hoặc Cỡ S**. Phiếu Hạng Cơ chế (cỡ S) đi đúng quy tắc phiên đầu chỉ nộp kế hoạch. Không nhận phiếu `cho`, `dang_lam`, `cho_duyet`, `xong`.
3. **Cần chạy được môi trường.** Phải chạy được các lệnh kiểm ở `AGENTS.md` (mục Lệnh). Không chạy được thì dừng ở bước 0, không nhận phiếu, trả lời lý do. Không đẩy mã chưa chạy kiểm.
4. **Đánh dấu PR:** nhãn `tu-dong`; tiêu đề bắt đầu `[Tự động] ` rồi theo mẫu PR thường (`[Tự động] <mã> · <tên phiếu>`); dòng đầu thân PR `Người làm tự động · <tài khoản> · <mô hình>`. Mở PR nháp **ngay sau bước 0** để khai báo nhận phiếu (quy tắc #406), rồi mới sửa mã.
5. **Chỉ đụng PR nhãn `tu-dong`.** Không đẩy, không bình luận duyệt, không đóng, không sửa nhánh của PR khác (kể cả PR mô phỏng, PR TL, PR báo cáo). Không sửa tệp phiếu ngoài phiếu mình đang làm (phần Tiến độ, Bàn giao như người làm thường).
6. **Làm tiếp khi bị trả lại.** PR của mình có lượt duyệt mới nhất kết luận **Cần sửa** (hoặc Quyết định TL yêu cầu sửa) sau commit cuối thì làm theo prompt «Sửa theo góp ý»: chỉ sửa điều được nêu, trả lời từng mục, xin duyệt lại. PR đã **Dừng vá** (duyet-pr.md) thì không vá tiếp: ghi Bàn giao, để TL quyết.
7. **Không bao giờ:** gộp PR, tự duyệt, tự tick ô «Người kiểm», sửa CI hay `tools/` để qua kiểm, đổi trạng thái phiếu khác, xóa nhánh. Phiếu có bước Người kiểm trên Windows thì để trống ô đó và ghi vào Bàn giao.
8. **Câu hỏi:** gặp điều phiếu không nói rõ thì hỏi trong PR (mục Câu hỏi cho TL) và dừng phần đó; không đoán mã, số, tên ngoài danh mục.
9. **Chờ:** không có PR cần làm tiếp và không có phiếu nhận được thì trả lời «Không có việc» và dừng; lượt sau kiểm lại.

## 2. Prompt chạy theo lịch

Dán nguyên khối dưới. Mỗi lượt làm **một** việc: làm tiếp một PR, hoặc nhận một phiếu.

```text
Bạn là người làm tự động của repo nguyenvanhoang0/Lilikan, theo docs/quy-trinh/lam-tu-dong.md. Bạn là người làm thật: làm đúng docs/quy-trinh/phien-code.md và AGENTS.md. Mỗi lượt chỉ làm một việc.

0. Môi trường
   git fetch origin && git switch main && git pull --ff-only
   Chạy thử: cargo --version && python3 --version. Không chạy được lệnh kiểm ở AGENTS.md thì trả lời "Không có môi trường, dừng" và dừng.

1. PR của mình
   gh pr list --state open --label tu-dong --json number,title,headRefName,isDraft
   Với từng PR (số nhỏ trước): đọc lượt duyệt và bình luận mới nhất sau commit cuối (gh pr view <số> --comments).
   - Có kết luận "Cần sửa" hoặc Quyết định TL yêu cầu sửa, chưa "Dừng vá": switch sang nhánh của PR, đọc python3 tools/check_phieu_doc.py --print-step sua-gop-y rồi sửa theo góp ý. Chỉ sửa điều được nêu, chạy lại bộ kiểm, đẩy, trả lời từng mục trong PR, xin người duyệt xem lại. XONG LƯỢT.
   - PR còn nháp vì phiên trước dừng giữa chừng: đọc python3 tools/check_phieu_doc.py --print-step tiep-tuc rồi làm tiếp. XONG LƯỢT.
   - Còn lại (đang chờ duyệt, Đạt chờ gộp, Dừng vá): bỏ qua.

2. Nhận phiếu mới (chỉ khi bước 1 không có việc)
   Số PR ở bước 1 từ 2 trở lên thì trả lời "Đủ 2 PR tự động" và dừng.
   python3 tools/check_phieu_doc.py --status  → các phiếu san_sang, Nhận trống.
   Lần lượt từng phiếu (thứ tự trong bảng), lấy phiếu đầu tiên thỏa cả:
   - dòng đầu tệp phiếu ghi Hạng Thẳng HOẶC Cỡ S;
   - gh pr list --state open --search "<mã> in:title" không có PR nào ngoài PR tiêu đề bắt đầu "[Mô phỏng]";
   - python3 tools/check_phieu_doc.py --gate bat-dau <mã> ĐẠT.
   Không có phiếu nào: trả lời "Không có việc" và dừng.

3. Khai báo ngay
   git switch -c lam/<mã>-<mô tả ngắn>; cập nhật dòng Trạng thái dang_lam, Nhận <tài khoản> trong tệp phiếu; commit; đẩy.
   gh pr create --draft --label tu-dong --title "[Tự động] <mã> · <tên phiếu>" theo .github/pull_request_template.md; dòng đầu thân PR: "Người làm tự động · <tài khoản> · <mô hình>".

4. Làm phiếu
   Theo docs/quy-trinh/phien-code.md từ bước đọc: --print-step bat-dau, --print <mã>, các bước mã theo phiếu. Phiếu Hạng Cơ chế: phiên này chỉ nộp kế hoạch vào PR rồi dừng.
   Ca đỏ trước, rồi sửa, rồi bộ kiểm đầy đủ (AGENTS.md mục Lệnh). Bàn giao đủ mục. Câu hỏi chưa rõ ghi ở "Câu hỏi cho TL", không đoán.
   Xong: chuyển PR khỏi nháp (gh pr ready), trạng thái phiếu cho_duyet, xin duyệt.

Không bao giờ: gộp PR; duyệt PR; tick ô "Người kiểm"; đụng PR không có nhãn tu-dong; sửa tools/, CI hay tệp phiếu khác; xóa nhánh.

5. Trả lời ngắn: việc đã làm (PR số, phiếu), kết quả bộ kiểm, câu hỏi còn mở, và việc lượt sau sẽ làm.
```

## 3. Việc của TL và người duyệt

- PR nhãn `tu-dong` duyệt như PR người làm thường ([duyet-pr.md](duyet-pr.md)), cùng số vòng và quy tắc Dừng vá. Gộp vẫn cần Đạt, CI 5/5 và chủ dự án nói rõ.
- TL theo dõi số vòng duyệt và số Chặn của PR tự động so với phiếu cùng cỡ của người làm thường; ghi nhận xét vào Bàn giao của phiếu khi đóng.
- Sửa tệp phiếu đang có PR tự động: như phiếu có người nhận (đăng Quyết định TL lên PR, không sửa thẳng trên main).
