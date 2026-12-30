/** Tên bài trên trang giấy của khung Chính, bấm để đổi (phiếu P-F63). @param {import("@playwright/test").Page} page */
export const paperName = (page) =>
  page.locator("[data-paper-name] .title").getByRole("button");
