<!-- Sinh từ bang/F2-Luong-thao-tac.dc.html bằng tools/design_to_text.py; không sửa tay -->

Lilikan · Luồng thao tác chức năng
Luồng điều hướng · bảng chức năng
## 79 chức năng, đường vào và số thao tác
Mỗi hàng là một việc người viết cần làm. Đường vào tính từ thanh điều hướng, mỗi ô là một lần bấm hoặc một phím tắt; nét đứt là đường dự kiến cho chức năng chưa có trong A0. Lọc theo trạng thái, khu vực, hoặc chỉ xem chức năng cần từ 4 thao tác. Cập nhật 16/12: Tìm kiếm theo B5 (đã ghép A0), sao lưu, phục hồi, nhập, xuất theo B4. Rà soát 17/12: Cần xử lý và Xuất cả Truyện, Quyển đổi nhãn cho khớp F5. 17/12 tối: Lưu trữ, Khôi phục đã ghép A0 (T09); hướng sửa trỏ tới bảng T đã vẽ; 22/12 đổi sang bảng A20–A26 đã gộp. Trạng thái vẫn tính theo A0.
Chủ đề
Không có lựa chọn khớp
### 1 · Tổng quan
32Có chỗ đứngCó lối vào trong A0, tối đa 3 thao tác, làm được việc
12Có chỗ, còn thiếuCó lối vào, nhưng một phần luồng còn là toast hoặc chưa ghép
5Nhiều thao tácLàm được, nhưng đường ngắn nhất cần 4 thao tác trở lên
11Lối vào cụtCó nút hoặc mục menu, bấm vào chỉ ra toast “bước sau” hoặc trang giữ chỗ
17Chưa có lối vàoĐã thiết kế ở bảng riêng, A0 chưa có đường tới
2Chưa thiết kếCần cho người viết, chưa có ở bảng nào
### 2 · Bảng chức năng
Bấm tên ở mục 3 để nhảy tới hàng. Bảng rộng hơn khung thì kéo hoặc cuộn ngang; tiêu đề cột giữ ở trên khi cuộn dọc.
Trạng thái
Không có lựa chọn khớp
Khu vực
Không có lựa chọn khớp
Xếp
Không có lựa chọn khớp

| Chức năng | Trạng thái | Đường vào | Thao tác | Ghi chú, hướng sửa |
|---|---|---|---|---|

Không có chức năng khớp bộ lọc.
Bỏ lọc
### 3 · Việc cần xử lý theo nhóm
Ba danh sách rút từ bảng. Bấm một mục để lọc bảng về đúng chức năng đó.
