// Trang cuộn trong vùng dưới dải khung, không cuộn cửa sổ (phiếu P-E18). Màn ngoài vỏ vẫn cuộn bằng cửa sổ.
const PANE = "[data-scroll-pane]";

export const pageTop = (page) =>
  page.evaluate(
    (pane) =>
      (document.querySelector(pane) ?? document.scrollingElement).scrollTop,
    PANE,
  );

export const scrollPageTo = (page, top) =>
  page.evaluate(
    ([pane, top]) =>
      (document.querySelector(pane) ?? document.scrollingElement).scrollTo({
        top,
      }),
    [PANE, top],
  );

// Phần trang dài hơn chỗ nhìn thấy.
export const pageOverflow = (page) =>
  page.evaluate((pane) => {
    const area = document.querySelector(pane) ?? document.scrollingElement;
    return area.scrollHeight - area.clientHeight;
  }, PANE);

// Bề rộng trang kể cả phần tràn ngang; không tràn thì đúng bằng bề rộng cửa sổ.
export const pageWidth = (page) =>
  page.evaluate((pane) => {
    const area = document.querySelector(pane) ?? document.scrollingElement;
    return innerWidth + area.scrollWidth - area.clientWidth;
  }, PANE);
