# P-B16 · Giao diện sập không làm kẹt cửa sổ và kho

- **Làn** B · **Bước** 4 · **Cỡ** M · **Hạng** Đầu nhóm · **Dấu** Cơ chế (N0, N13) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md), [P-B13](P-B13-huy-dong-vo-hieu-yeu-cau-cho.md); chốt hai dòng **Cần chốt trước `san_sang`** dưới · **Mở khóa** [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md)

## Mục lục đọc

**8 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B16`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 5.2. Vòng ghi và quyền sửa › khối Bất biến kết phiên | 252–259 | 527 |
| 2 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Sửa sau duyệt vòng 1 (07/12) | 83–112 | 727 |
| 3 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Sửa sau duyệt vòng 3 (07/12) | 137–161 | 372 |
| 4 | `docs/phieu/P-B13-huy-dong-vo-hieu-yeu-cau-cho.md` | Bàn giao | 47–80 | 798 |
| 5 | `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md` | 2. Lệnh Tauri | 27–57 | 990 |
| 6 | `app/src/lib/bridge/runtime.ts` | toàn tệp | 1–35 | 207 |
| 7 | `src-tauri/src/main.rs` | toàn tệp | 1–117 | 316 |
| 8 | `docs/thiet-ke/README.md` | 09/12 (2) · Khung cửa sổ riêng và các trạng thái sự cố (A19, A0) | 20–30 | 429 |

## Mục tiêu

Khi tiến trình WebView2 của Lilikan sập hoặc bị tắt, tác giả vẫn thoát được app và mở lại được kho, chỉ mất phần chưa qua nhịp lưu. Phát hiện khi người kiểm P-B10 trên Windows ngày 08/12: tắt nhóm "WebView2 Manager" trong Task Manager làm cửa sổ đen, bấm X không đóng, tiến trình chính vẫn giữ khóa kho nên lần mở sau báo `vault.locked`.

## Nguyên nhân (đọc mã `main` 274fcaa)

- `app/src/lib/bridge/runtime.ts`: yêu cầu đóng chờ giao diện chốt phần đang sửa rồi mới hủy cửa sổ (17 §5.2, bất biến kết phiên). Giao diện đã chết thì không bao giờ trả lời, cửa sổ ở lại mãi.
- `src-tauri/src/main.rs`: không nghe sự kiện tiến trình WebView2 lỗi, không có đường đóng dự phòng phía Rust.
- Khóa kho (`fs2`, `n1_vault/storage/mod.rs`) đúng thiết kế: nhả khi tiến trình chính chết. Không sửa.

## Thiết kế

Canvas A19 §2 (09/12): ba đường đi, màn mở lại, dải sau tự tải lại, cửa sổ sự cố. Phiếu này làm phần adapter và tín hiệu; phần hiển thị (dải, trang cửa sổ sự cố, chip "Đang lưu trước khi đóng…") là [P-B22](P-B22-man-su-co-va-chua-mo-kho.md). Bất biến và bảng ca dưới viết theo các đề xuất ở dòng Cần chốt; chủ dự án chốt thì bỏ chữ "Đề xuất".

## Bất biến

1. **Xác nhận đóng.** *Xác nhận đóng* là tín hiệu giao diện gửi adapter ngay khi nhận một yêu cầu đóng, trước mọi việc chờ của cổng kết phiên. Đây là sự kiện Tauri trong adapter, không phải lệnh trong `lenh_nen_v0.toml`. Giao diện xác nhận mọi yêu cầu, kể cả yêu cầu bị từ chối vì hộp xác nhận đóng đang mở (P-B13). Hạn `[cua_so] xac_nhan_dong_toi_da` (đề xuất 3000 ms) tính từ lúc adapter chuyển yêu cầu tới lúc nhận xác nhận; không tính thời gian lưu. Ví dụ: xác nhận sau 40 ms, lưu mất 9 s → không đóng dự phòng. Không có xác nhận sau 3000 ms → đóng dự phòng.
2. **Đã xác nhận thì giao diện quyết định.** Có xác nhận cho một yêu cầu thì adapter không tự hủy cửa sổ vì yêu cầu đó; hủy cửa sổ hay hủy đóng theo 17 §5.2 bất biến 7 và P-B13. Ngoại lệ duy nhất là bất biến 5b. Ví dụ: xác nhận lúc 0 s, hộp xác nhận đóng mở lúc 2 s, tác giả để yên 5 phút → cửa sổ vẫn mở.
3. **Một hạn cho mỗi lượt chờ.** Yêu cầu đóng đến trong lúc đang chờ xác nhận không tạo hạn mới, không kéo dài hạn cũ. Ví dụ: Alt+F4 lúc 0 ms, Alt+F4 lần nữa lúc 2000 ms, không có xác nhận → đóng dự phòng lúc 3000 ms.
4. **Đóng dự phòng.** Ẩn cửa sổ ngay khi quyết định (tác giả không thấy khung đen), hủy cửa sổ, thoát bằng đường thoát thường của Tauri; khóa kho nhả theo tiến trình. Không gửi lại lượt lưu nào, không chờ thêm. Ghi kết cục lần chạy `forced_close` (`run_outcome` trong `danh_muc_ma.toml`, đã có). Ví dụ: lượt lưu của 14:35 đang chờ kết quả khi đóng dự phòng → bỏ; lần mở sau Viết tiếp theo điểm ghi bền lúc 14:32.
5. **WebView2 lỗi.** *WebView2 lỗi* là sự kiện adapter nhận khi tiến trình trình duyệt hoặc trình kết xuất của WebView2 kết thúc bất thường hoặc không còn trả lời (ProcessFailed).
   - a. Không có yêu cầu đóng đang chờ hay đang xử lý: nếu số lần đã tự tải lại trong tiến trình nhỏ hơn `[cua_so] tai_lai_giao_dien_toi_da` (đề xuất 2) thì tải lại trang chính ngay, không hỏi, rồi tăng số đếm. Đã bằng giới hạn thì không tải lại, mà mở cửa sổ sự cố (bất biến 7). Ví dụ: lỗi lần 1 → tải lại (đếm 1); lỗi lần 2 → tải lại (đếm 2); lỗi lần 3 → cửa sổ sự cố.
   - b. Có yêu cầu đóng đang chờ xác nhận hoặc đã xác nhận: đóng dự phòng ngay (bất biến 4), không tải lại, vì tác giả đang muốn đóng.
6. **Tải lại đi đường khởi động thường.** Trang tải lại chạy đúng đường B05-R3: đọc điểm Viết tiếp, vào Studio hoặc Thư viện. Adapter chỉ thêm dấu "vừa tải lại sau lỗi" vào địa chỉ trang (tham số truy vấn, không lưu bền) để giao diện hiện dải thông báo (P-B22). Ví dụ: điểm ghi lúc 14:32 ở Chương 12, đoạn 7; lỗi lúc 14:35 → mở lại Chương 12, đoạn 7; chữ gõ từ 14:32 đến 14:35 không còn.
7. **Cửa sổ sự cố.** Adapter mở một cửa sổ mới nạp trang sự cố của app (P-B22) với loại sự cố "lỗi lặp lại". Không tạo được cửa sổ hay WebView mới thì hiện hộp thoại Windows qua `tauri-plugin-dialog` (đã có), cùng chữ và cùng nút mặc định. Thoát Lilikan → thoát như bất biến 4 nhưng ghi kết cục `crash`. Mở lại một lần nữa → tải lại thêm một lần; lỗi tiếp thì lại cửa sổ sự cố.
8. **Kết cục lần chạy.** Ghi đúng một lần lúc thoát: có đóng dự phòng → `forced_close`; không có đóng dự phòng nhưng đã có ít nhất một lần WebView2 lỗi → `crash`; còn lại `clean`. Ví dụ: lỗi một lần lúc 10:00, tải lại xong, 11:00 đóng bình thường → `crash`.

## Bảng ca

Mỗi ô một kết quả. "Hạn" là `xac_nhan_dong_toi_da` (đề xuất 3000 ms); "giới hạn" là `tai_lai_giao_dien_toi_da` (đề xuất 2).

| Ca | Sự kiện và thứ tự | Điểm ngắt | Kết quả |
|---|---|---|---|
| B16-1 | Yêu cầu đóng → xác nhận sau 40 ms → lưu thành công | — | Cửa sổ hủy sau lưu; kết cục `clean` |
| B16-2 | Yêu cầu đóng → xác nhận → lưu chờ 9 s | giữ lệnh lưu 9 s | Không đóng dự phòng; cửa sổ hủy sau khi lưu xong |
| B16-3 | Yêu cầu đóng → xác nhận → lưu lỗi → hộp xác nhận đóng | để yên 5 phút | Cửa sổ vẫn mở, hộp còn đó |
| B16-4 | Yêu cầu đóng, giao diện không xác nhận | giao diện treo | Lúc 3000 ms: ẩn, hủy, thoát; khóa kho nhả; kết cục `forced_close`; mở lại vào điểm ghi bền gần nhất |
| B16-5 | Yêu cầu đóng lúc 0 ms, yêu cầu nữa lúc 2000 ms, không xác nhận | giao diện treo | Đóng dự phòng lúc 3000 ms, đúng một lần |
| B16-6 | Hộp xác nhận đóng đang mở → yêu cầu đóng nữa | — | Giao diện xác nhận, trả `false`, focus về hộp (P-B13); không đóng dự phòng |
| B16-7 | WebView2 lỗi, không đang đóng, số đếm 0 | lỗi giữa lúc gõ | Tải lại ngay; địa chỉ có dấu tải lại; vào lại đúng Chương; số đếm 1 |
| B16-8 | WebView2 lỗi, số đếm đã bằng giới hạn | — | Không tải lại; mở cửa sổ sự cố "lỗi lặp lại" |
| B16-9 | Cửa sổ sự cố → Thoát Lilikan | — | Thoát; kết cục `crash`; khóa kho nhả |
| B16-10 | Cửa sổ sự cố → Mở lại một lần nữa → lỗi tiếp | — | Tải lại một lần; lỗi tiếp → cửa sổ sự cố lần nữa |
| B16-11 | Không tạo được WebView cho cửa sổ sự cố | tạo cửa sổ lỗi | Hộp thoại Windows cùng chữ, cùng nút mặc định |
| B16-12 | Yêu cầu đóng đang chờ xác nhận → WebView2 lỗi | lỗi trước xác nhận | Đóng dự phòng ngay; không tải lại; `forced_close` |
| B16-13 | Yêu cầu đóng đã xác nhận, đang lưu → WebView2 lỗi | lỗi giữa lượt lưu | Đóng dự phòng ngay; lượt lưu bỏ; `forced_close` |
| B16-14 | WebView2 lỗi lúc 10:00, tải lại xong, 11:00 đóng bình thường | — | Đóng như B16-1; kết cục `crash` |

## Phạm vi sửa

`src-tauri/src/`, `app/src/lib/bridge/`, `app/src/lib/workspace/`, `app/tests/`. Tham số mới (nếu chốt) đi qua PR TL vào `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` trước.

## Hợp đồng

Không thêm lệnh. Đóng dự phòng và tải lại giao diện nằm hoàn toàn trong adapter Tauri.

## Dữ liệu

Không ghi bảng mới. Phần đã lưu bền giữ nguyên; điểm Viết tiếp là điểm đã ghi gần nhất.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; tiến trình WebView2 sập, bị tắt hoặc không trả lời yêu cầu đóng; tiến trình chính còn sống.
- Ngoài miền: tiến trình chính bị tắt (đã có ở P-B10 ca Người kiểm 2).
- **Cần chốt trước `san_sang`:** hạn chờ giao diện trả lời yêu cầu đóng là bao lâu (tham số mới, không đặt hằng trong mã). **Đề xuất (A19 §5):** hạn chỉ áp cho xác nhận đóng (bất biến 1), không áp cho thời gian lưu; `[cua_so] xac_nhan_dong_toi_da = 3000 ms`, trạng thái `thu`. Chốt thì thêm vào `tham_so_mac_dinh.toml` qua PR TL.
- **Cần chốt trước `san_sang`:** WebView2 sập thì tự tải lại giao diện ngay (vào lại Viết tiếp), hay hiện hộp báo trước; giới hạn số lần tự tải lại trong một tiến trình. **Đề xuất (A19 §5):** tự tải lại ngay, không hỏi; `[cua_so] tai_lai_giao_dien_toi_da = 2` lần mỗi tiến trình; lần vượt thì cửa sổ sự cố (bất biến 7).
- Khung cửa sổ riêng ([P-B21](P-B21-khung-cua-so-rieng.md)): khi giao diện chết, ba nút của khung không bấm được; lối đóng còn lại là Alt+F4 và thanh tác vụ, cùng đường yêu cầu đóng của adapter. Phiếu này không phụ thuộc P-B21; bộ thử không bấm nút khung.

## Tiến độ

- [ ] Viết ca đỏ: giả lập giao diện không trả lời yêu cầu đóng (bridge Tauri mô phỏng như ca Node của P-B10 vòng 2)
- [ ] Đóng dự phòng phía Rust: quá hạn chờ thì hủy cửa sổ và thoát, nhả khóa kho
- [ ] Nghe sự kiện tiến trình WebView2 lỗi, tải lại giao diện theo quyết định đã chốt
- [ ] Xác nhận đóng từ giao diện, mở cửa sổ sự cố và hộp dự phòng, ghi kết cục lần chạy
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Ca: giao diện không trả lời yêu cầu đóng, sau hạn chờ cửa sổ bị hủy và tiến trình thoát
- [ ] Ca: giao diện trả lời trong hạn, các ca kết phiên của P-B10 (B10-1 đến B10-10) và P-B13 vẫn đạt
- [ ] **Người kiểm:** trên Windows tắt nhóm "WebView2 Manager" giữa lúc gõ: app không còn cửa sổ đen kẹt; mở lại (hoặc tự tải lại) vào đúng Chương, chỉ mất phần chưa qua nhịp lưu
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không đổi khóa kho, vòng lưu, lệnh. Không vẽ dải, chip, trang sự cố ([P-B22](P-B22-man-su-co-va-chua-mo-kho.md)). Mở lần hai khi kho đang mở: [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md).

## Bàn giao

(Người làm điền khi xong)
