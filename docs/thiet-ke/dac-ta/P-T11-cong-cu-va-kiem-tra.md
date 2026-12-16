# Gắn cảnh và đổi mức an toàn

Đặc tả bổ sung cho hai ca phức tạp. Chín phần Đặc tả màn, các trạng thái và Bảng tương tác đầy đủ mở ngay dưới từng bản thử. [Gắn đầu và cuối cảnh](../mau/P-T11/doi-muc-va-xem-truoc.html#gan-canh) · [Xem trước, áp và hoàn tác](../mau/P-T11/doi-muc-va-xem-truoc.html#xem-truoc)

## Hai biên của phần cảnh

Giữ cùng một đích gồm ngữ cảnh nhánh, cảnh, phần cảnh, Doc và revision. Mẫu gắn từ vùng đang chọn của Chương 12 «Cầu Bến Gió». Biên đầu bao gồm, biên cuối loại trừ. Nếu tác giả chọn đến hết đoạn cuối, lấy biên sau ký tự cuối của đoạn đó. Dùng ID đoạn và offset Unicode scalar theo 17 §6.1. Ghi hai biên vào neo **Bản văn** của phần cảnh đang chọn; **Dàn ý** có tham chiếu độc lập. [17 §6.1](../../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

| Ca | Dữ liệu và phản hồi trong lát cắt |
|---|---|
| Có cảnh đã chọn và vùng chữ hợp lệ | Thấy tên cảnh, hai câu trích và đích Bản văn. Sau khi ghi một lượt, tô phần đã gắn, focus đầu đoạn và có toast Hoàn tác. [Đã gắn](../mau/P-T11/doi-muc-va-xem-truoc.html#gan-canh-da-gan) |
| Chưa chọn cảnh hoặc biên | Mở bộ chọn cảnh. Chọn lại đoạn giữ lựa chọn cảnh. Không ghi nếu biên chưa xác định. [Chọn cảnh](../mau/P-T11/doi-muc-va-xem-truoc.html#gan-canh-chon-canh) |
| Bản văn mới hơn hoặc neo mơ hồ | Giữ biên cũ và trích dẫn để xác định lại. Khi cần, chuyển vào Cần gắn lại đúng vai trò nguồn. Neo lịch sử tiếp tục mở revision đã ghim. [Bản văn đã đổi](../mau/P-T11/doi-muc-va-xem-truoc.html#gan-canh-loi) |
| Khung phụ hoặc thiếu mức | Giữ quyền sửa nguyên vị trí. Lối gắn cảnh đi tới khung đang có quyền hoặc hàng Timeline của Quyển. [Khung chỉ đọc](../mau/P-T11/doi-muc-va-xem-truoc.html#gan-canh-khoa) · [Thiếu mức](../mau/P-T11/doi-muc-va-xem-truoc.html#gan-canh-thieu) |

Dữ liệu đối chiếu gồm `timeline.v1.scene_get`, `tl_scenes.title`, `tl_scene_parts.part_order`, cặp `prose_anchor_id/prose_binding_no` và `outline_anchor_id/outline_binding_no`; quyền Doc và revision qua `ed_doc_open`. **Cần chốt** lệnh chọn, ghi, hoàn tác phần cảnh, trường hợp nhiều phần của một cảnh trong cùng Doc và cách xử lý hai biên ở hai Doc. Mẫu dùng một phần đã chọn trong Doc đang sửa và có nút Hoàn tác rõ đích.

## Một lượt đổi mức có xem trước

Giữ ngữ cảnh và phiên bản nguồn của lượt xem. Khi áp, kiểm lại cấu hình, phụ thuộc và Quyển kế thừa. Chốt ghép chữ rồi đợi lưu bền nếu cần trước khi ẩn khung đang sửa hoặc chuyển quyền. Nếu nguồn đổi hay lưu lỗi, giữ nguyên đích sửa và cấu hình đang dùng; tải lại tác động từ nguồn hiện hành trước khi có thể áp. [17 §4.4](../../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

| Ca | Tác động và nơi kiểm |
|---|---|
| Bật Timeline Nâng cao | Nêu Ngang, Làn và phân bổ phần cảnh. Giữ dữ liệu và cấu hình các Quyển chỉnh riêng. Chọn Rà dần trong nền, Rà phạm vi này ngay hoặc Chỉ rà thay đổi mới. [Bật](../mau/P-T11/doi-muc-va-xem-truoc.html#tac-dong-bat) |
| Hạ hoặc tắt | Nêu lối sẽ ẩn và các mô-đun phải tắt theo. Dừng việc mới của phần bị tắt, giữ các dấu nguồn cần để bắt kịp khi bật lại. Nếu thiếu chỉ mục hoặc dấu đối chiếu, theo ca dựng lại và Cần gắn lại của 17. [Hạ](../mau/P-T11/doi-muc-va-xem-truoc.html#tac-dong-ha) · [Tắt](../mau/P-T11/doi-muc-va-xem-truoc.html#tac-dong-them-tat-timeline) |
| Áp lại bộ hoặc lấy mức Theo Truyện | Nêu giá trị sẽ đổi cùng phạm vi thừa hưởng. Giữ dữ liệu và chỉnh tay còn hiệu lực. Đổi mặc định không chạy việc rà cho các Truyện hiện có. [Áp bộ](../mau/P-T11/doi-muc-va-xem-truoc.html#tac-dong-them-doi-bo) · [Theo Truyện](../mau/P-T11/doi-muc-va-xem-truoc.html#tac-dong-them-theo-truyen) |
| Đang rà, tạm dừng và hoàn tác | Tiến độ ở khối công cụ. Tạm dừng ở lô đã ghi và tiếp tục từ dấu nguồn. Hoàn tác kiểm đích còn ở lượt vừa áp rồi phục hồi cấu hình và nguồn cũ, giữ dữ liệu hợp lệ đã phát sinh. [Đã áp](../mau/P-T11/doi-muc-va-xem-truoc.html#tac-dong-da-ap) · [Hoàn tác](../mau/P-T11/doi-muc-va-xem-truoc.html#tac-dong-hoan-tac) |
| Không ghi được | Lỗi lưu giữ bản đang viết. Nguồn đổi yêu cầu xem trước lại, giữ đích gọi và cấu hình cũ. [Lỗi lưu](../mau/P-T11/doi-muc-va-xem-truoc.html#tac-dong-loi-luu) · [Nguồn đổi](../mau/P-T11/doi-muc-va-xem-truoc.html#tac-dong-nguon-doi) |

Mức mô-đun và phụ thuộc đối chiếu `cfg_scope_get`, `module_preferences`, `feature_overrides` và `[mo_dun_can]`. Lượt áp theo `cfg_module_set`, `cfg_kit_apply`, `kit_applies.prev_apply_id/undone_utc_ms` và sự kiện đã có `scope.level_changed`. **Cần chốt** hợp đồng trả số tác động và phiên bản nguồn, trường tiến độ/tham số rà, cùng cách hoàn tác mức đơn. Khi nguồn chưa trả số đáng tin cậy, mẫu dùng tên nhóm bị ảnh hưởng.

[Đối chiếu F1–F6 và A1.2](P-T11-doi-chieu-canvas.md)
