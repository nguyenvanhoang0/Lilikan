# Lilikan · Hai lượt đối chiếu định kỳ: giao diện với thiết kế, chức năng với mong muốn

- **Tạo lúc** 2026-12-29 17:10 (UTC+07:00)
- **Ảnh hưởng đến** [lam-tu-dong.md](lam-tu-dong.md) mục 8 (TL đọc hai sổ báo cáo ở bước 5 của lượt điều phối).
- **Bản sửa của** Không có. Yêu cầu 29/12 16:55 của chủ dự án.

Duyệt PR hỏi «mã có đúng phiếu không». Hai lượt này hỏi điều duyệt PR không hỏi: **màn đã làm có giống thiết kế không**, và **chức năng đúng phiếu có giúp được tác giả không**. Cả hai chỉ đọc và báo cáo. TL đọc sổ, kiểm lại, rồi mới sửa phiếu hoặc viết phiếu mới.

| | A · Giao diện với thiết kế | B · Chức năng với mong muốn |
|---|---|---|
| Đối chiếu | Màn chạy thật trên `main` với bảng thiết kế | Thiết kế, phiếu và app với Lilikan-doc, `docs/hien-hanh/` |
| Nhánh, thư mục | `bao-cao-doi-chieu-thiet-ke` | `bao-cao-doi-chieu-muc-dich` |
| Mã mục | `HD-nn` | `MD-nn` |
| Chọn mục | `chon_ra_soat.py hinh` (34 màn) | `chon_ra_soat.py muc-dich` (25 việc của tác giả) |

Danh mục ở [cong-cu/ra_soat.toml](cong-cu/ra_soat.toml). Lệnh chọn mục chưa soát trước, rồi mục có mã hay thiết kế đổi từ lần trước, rồi mục soát lâu nhất; mục đã soát trong 24 giờ thì bỏ qua. Mỗi lượt một mục, mỗi loại một phiên một lúc.

## 1. Nơi ghi báo cáo

Mỗi loại có **một PR nháp thường trực, không gộp**. Trên nhánh chỉ có tệp `.md` trong thư mục cùng tên nhánh, nên không chạy CI nặng:

- `<thư mục>/YYYY-MM-DD/HHMM-<mã mục>.md`: báo cáo của lượt (giờ UTC+7). Tên tệp phải đúng dạng này vì lệnh chọn mục đọc nó.
- `<thư mục>/so.md`: sổ mọi phát hiện, một dòng mỗi mục: mã, mức, màn hoặc việc, tóm tắt, trạng thái (`mở`, `TL nhận: <phiếu>`, `đã sửa <ngày>`, `bỏ: <lý do>`).

TL trả lời bằng bình luận trên PR, ví dụ «HD-03 nhận, P-E70 · HD-04 bỏ, chủ dự án chốt 24/12». Lượt sau chép vào sổ.

## 2. Mức

| Mức | A · Giao diện | B · Chức năng |
|---|---|---|
| 🔴 | Thiếu hoặc sai làm tác giả không làm được việc, hoặc hiểu sai dữ liệu | Làm mất chữ, sai dữ liệu, hoặc chức năng đi ngược mục đích đã ghi |
| 🟠 | Sai bố cục, thứ tự, trạng thái, chữ hay phím so với thiết kế | Làm được việc nhưng vòng vèo, dễ hiểu sai, hoặc thiếu một bước tác giả cần |
| 🟡 | Lệch nhỏ về số đo, màu, khoảng cách | Thừa, khó thấy, hoặc tên gọi chưa hợp |

## 3. Prompt A · Giao diện đã làm so với thiết kế

```text
Bạn đối chiếu giao diện đã làm của app Lilikan với thiết kế, theo docs/quy-trinh/ra-soat-dinh-ky.md. Mỗi lượt MỘT màn. Chỉ đọc và báo cáo: không sửa mã, phiếu, thiết kế; không duyệt hay bình luận PR khác.

1. CHỌN MÀN
   git fetch origin && git switch main && git pull --ff-only
   python3 docs/quy-trinh/cong-cu/chon_ra_soat.py hinh
   Lấy dòng CHỌN. "Không có mục nào cần soát": trả lời vậy và dừng.
   Nhánh bao-cao-doi-chieu-thiet-ke đã có thì đọc bao-cao-doi-chieu-thiet-ke/so.md (git show origin/bao-cao-doi-chieu-thiet-ke:...) và báo cáo trước của màn này.
2. ĐỌC, chỉ phần của màn này
   - Bảng thiết kế lệnh đã in: bản chữ docs/thiet-ke/van-ban/<tên>.md trước, rồi đúng đoạn HTML trong docs/thiet-ke/bang/<tên>.dc.html (bố cục, số đo, màu, trạng thái). Mục nào của bảng thuộc màn: docs/quy-trinh/tra-cuu-thiet-ke.md. Mở được canvas gốc (https://claude.ai/artifact/HUP2DT6F7em9yheN7BmP42) thì canvas là chuẩn; không mở được thì theo bản sao và ghi rõ "theo bản sao".
   - Bảng trái nhau: theo docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md, mục "Quyết định chờ ghép" và "Chờ đưa lên canvas" ở docs/thiet-ke/README.md. Bảng M.. và L1, T1 là bảng nguồn cũ, thua A0 và A20 đến A29.
   - Phiếu đã dựng màn (grep tên bảng và thư mục mã trong docs/phieu): mục Chốt, Không làm, Bàn giao; và nợ hình docs/phat-trien/no-hinh/<mã>.md.
3. CHẠY MÀN THẬT
   bash tools/setup_env.sh, rồi trong app/ chạy pnpm run dev ở nền (cổng 1420). Không dựng được môi trường thì trả lời "Không có môi trường, dừng"; không viết báo cáo chỉ từ việc đọc mã.
   node docs/quy-trinh/cong-cu/do_man.mjs '<địa chỉ>' --anh <tệp ngoài repo>.png --do '<bộ chọn>' (cách dùng ở đầu tệp: bấm, cỡ cửa sổ, chủ đề, tình huống). Mở ảnh ra xem.
   Xem đủ: 1440x900 và 1100x900; sang và dark; đủ dữ liệu, rỗng, đang tải, lỗi, chỉ đọc (?sample=empty, ?sample=error, ?vault=read-only, hoặc ô "Tình huống" ở màn mẫu); mọi menu, hộp, tab của màn; đi hết bằng bàn phím (Tab, mũi tên, Enter, Esc, chỗ con trỏ về khi đóng hộp).
4. ĐỐI CHIẾU theo thứ tự: thiếu hoặc thừa phần tử; thứ tự và bố cục; trạng thái; chữ (so với app/src/lib/i18n/vi.json); phím và focus; số đo, màu, biểu tượng, bo góc. Số đo lấy từ lệnh trên, không ước lượng bằng mắt.
   KHÔNG phải sai lệch: phần chưa làm đã có phiếu chưa xong; chỗ chủ dự án hay TL đã chốt khác thiết kế; chỗ phiếu ghi ở "Không làm" hoặc "chỗ lệch"; ô "Tình huống" và chữ mẫu của màn mẫu (#/p/...); mục đã có trong so.md. Phần chưa làm mà KHÔNG phiếu nào nhận thì có báo.
   Nợ hình ghi "chưa duyệt" không phải là đã chấp nhận: vẫn đối chiếu, và ghi rõ chỗ nào trong nợ hình nay đã xem, khớp hay lệch.
   Trước khi ghi một mục: mở lại màn và mở lại bảng, thấy cả hai lần mới ghi. App hợp lý hơn thiết kế thì ghi "nên sửa thiết kế", không ép app theo.
5. BÁO CÁO
   Chuyển sang nhánh bao-cao-doi-chieu-thiet-ke (chưa có thì tạo từ origin/main, mở một PR nháp "Báo cáo đối chiếu giao diện với thiết kế · không gộp"). Thêm tệp bao-cao-doi-chieu-thiet-ke/YYYY-MM-DD/HHMM-<mã mục>.md (giờ UTC+7):
     # Đối chiếu giao diện · <tên màn> · <ngày giờ>
     - **Main** <sha đủ 40 ký tự>
     - **Đã xem** cỡ, chủ đề, tình huống, menu và hộp đã mở; phần không xem được và lý do
     - **Tóm tắt** một câu: lệch đáng sửa nhất; số mục theo mức
     ## Sai lệch: mỗi mục "HD-nn · mức · tên ngắn", rồi Thiết kế (bảng, mục, dòng), App (tệp:dòng, số đo thật), Cách thấy lại, Đề xuất, Phiếu đã dựng
     ## Đã khớp: một dòng mỗi nhóm
     ## Mục cũ của màn này: còn, đã sửa, hay bỏ
   Cập nhật so.md, kể cả câu trả lời của TL ở bình luận PR. Không đưa ảnh lên nhánh.
   Số HD tiếp số lớn nhất trong so.md. Đẩy bị từ chối thì fetch, đặt commit của mình lên sau, đánh lại số nếu trùng; không đẩy đè. Tắt app do bạn mở.
6. TRẢ LỜI NGẮN: màn, số mục theo mức, ba mục đáng sửa nhất, phần chưa xem được. Không có sai lệch thì nói không có, không cố tìm cho đủ.
```

## 4. Prompt B · Chức năng so với mong muốn của dự án

```text
Bạn đối chiếu chức năng của Lilikan với công dụng dự án mong muốn, theo docs/quy-trinh/ra-soat-dinh-ky.md. Câu hỏi của lượt: "làm đúng phiếu, nhưng có giúp được tác giả viết truyện dài như tài liệu đã nói không?" Mỗi lượt MỘT việc của tác giả. Chỉ đọc và báo cáo: không sửa mã, phiếu, tài liệu; không duyệt hay bình luận PR khác.

1. CHỌN VIỆC
   git fetch origin && git switch main && git pull --ff-only
   python3 docs/quy-trinh/cong-cu/chon_ra_soat.py muc-dich
   Lấy dòng CHỌN. "Không có mục nào cần soát": trả lời vậy và dừng.
   Tải kho tài liệu nghiên cứu ra ngoài repo app: git clone --depth 1 https://github.com/nguyenvanhoang0/Lilikan-doc <thư mục tạm>. Không tải được thì vẫn làm với tài liệu trong repo và ghi dòng đầu báo cáo "Chưa đọc được Lilikan-doc".
   Nhánh bao-cao-doi-chieu-muc-dich đã có thì đọc bao-cao-doi-chieu-muc-dich/so.md và báo cáo trước của việc này.
2. VIẾT RA MONG MUỐN TRƯỚC, khi chưa xem thiết kế hay mã
   Đọc phần nói về việc này ở Lilikan-doc/nghien-cuu (01 Quy trình sáng tác và nhu cầu tác giả; 06 Thị trường), docs/hien-hanh/Lilikan-00 và các tài liệu lệnh đã in (grep rồi đọc đúng mục, không đọc cả tệp), và Tổng hợp quyết định đã chốt.
   Ghi 3 đến 7 mong muốn, mỗi mong muốn một câu dạng "Tác giả <loại, lúc nào> cần <điều gì> để <kết quả>", kèm tệp và dòng. Không có nguồn thì không ghi; không tự nghĩ ra nhu cầu.
3. XEM HIỆN TRẠNG
   Thiết kế (bảng lệnh đã in, bản chữ trước), phiếu liên quan (cả phiếu chưa xong), mã. Màn đã có thì chạy thật: bash tools/setup_env.sh, pnpm run dev trong app/, node docs/quy-trinh/cong-cu/do_man.mjs. Đi thử việc đó từ đầu tới cuối như một tác giả, đếm số bước, ghi chỗ phải dừng lại nghĩ. Phần chỉ chạy ở lõi thì đọc ca thử của lõi. Phần chưa kiểm được thì ghi là chưa kiểm.
   Thử với ít nhất hai kiểu tác giả có trong tài liệu, ví dụ người viết theo mạch không lập dàn ý và người dựng thế giới trước khi viết.
4. ĐỐI CHIẾU từng mong muốn: Đạt, Đạt một phần, Sai, Thiếu, hoặc Chưa tới (có phiếu hay đợt nhận, ghi mã). Tìm riêng:
   - Sai công dụng: chức năng chạy đúng phiếu nhưng giải bài toán khác, hoặc buộc tác giả làm việc mà tài liệu nói app phải tránh (nhập liệu trước khi viết, ngắt mạch, chấm điểm văn, gây sợ mất dữ liệu).
   - Đứt đoạn: từng màn đúng nhưng nối lại thì không làm xong việc.
   - Thừa hoặc sai mức: thứ hiếm dùng chiếm chỗ thứ hay dùng; thứ Nâng cao hiện cho người chưa cần.
   - Hiểu lầm: tên, câu báo hay số làm tác giả tin điều không đúng.
   - Tài liệu trái nhau: Lilikan-doc, đặc tả, thiết kế nói khác nhau. Quyết định mới hơn của chủ dự án thắng.
   KHÔNG phải phát hiện: điều chủ dự án đã chốt (docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md, A1.2, mục Chốt của phiếu); việc đã có phiếu chưa xong nhận đủ; lệch hình (việc của prompt A); lỗi chữ hay số dòng của phiếu (việc của PR #409); mục đã có ở so.md, hoặc còn mở ở PR #521, #409, #539 thì chỉ dẫn mã. Thấy một chốt cũ nay gây hại rõ thì ghi riêng thành câu hỏi cho chủ dự án, không ghi là lỗi.
   Mỗi phát hiện cần đủ ba thứ: câu trong tài liệu (tệp:dòng), điều app hay thiết kế đang làm (tệp:dòng hoặc bước thử), và tình huống cụ thể tác giả gặp hại. Thiếu một thứ thì không ghi.
5. BÁO CÁO
   Chuyển sang nhánh bao-cao-doi-chieu-muc-dich (chưa có thì tạo từ origin/main, mở một PR nháp "Báo cáo đối chiếu chức năng với mong muốn · không gộp"). Thêm tệp bao-cao-doi-chieu-muc-dich/YYYY-MM-DD/HHMM-<mã mục>.md (giờ UTC+7):
     # Đối chiếu mục đích · <tên việc> · <ngày giờ>
     - **Main** <sha đủ 40 ký tự> · **Lilikan-doc** <sha>
     - **Tóm tắt** một câu: chỗ lệch mong muốn nặng nhất; số mục theo mức
     ## Mong muốn và hiện trạng: bảng mong muốn, nguồn, kết quả, bằng chứng
     ## Phát hiện: mỗi mục "MD-nn · mức · tên ngắn", rồi Tài liệu muốn, Hiện đang, Tác giả gặp gì, Đề xuất nhỏ nhất, Phiếu hoặc bảng phải đổi, Ai quyết (TL hay chủ dự án)
     ## Câu hỏi cho chủ dự án: mỗi câu kèm đề xuất
     ## Mục cũ của việc này: còn, đã sửa, hay bỏ
   Cập nhật so.md, kể cả câu trả lời của TL ở bình luận PR. Số MD tiếp số lớn nhất trong so.md. Đẩy bị từ chối thì fetch, đặt commit của mình lên sau, đánh lại số nếu trùng; không đẩy đè.
6. TRẢ LỜI NGẮN: việc đã soát, số mục theo mức, ba mục đáng sửa nhất, câu cần chủ dự án. Không có phát hiện thì nói không có, không cố tìm cho đủ.
```
