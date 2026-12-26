// Truyện hoặc Quyển có bìa, chữ đã qua t() (phiếu P-B58).
export interface CoverTarget {
  name: string;
  // Nơi chứa, đứng trước `name` ở đường dẫn.
  parent: string;
  // Tên riêng của Quyển, ở dòng dưới `name` trên bìa mặc định.
  detail?: string;
}
