<!-- Vòng chờ dùng chung cho nút đang chạy và trạng thái đang tải (phiếu P-B06).
     Chỉ là hình: chữ báo trạng thái do thành phần chứa nó đặt. Giảm chuyển động thì đứng yên,
     vẽ nét đứt như biểu tượng "Đang lưu…" của He-thiet-ke. -->
<span class="spinner" aria-hidden="true"></span>

<style>
  .spinner {
    display: inline-block;
    flex: none;
    inline-size: 1em;
    block-size: 1em;
    border: calc(var(--border-width) * 2) solid currentColor;
    border-inline-end-color: transparent;
    border-radius: var(--radius-pill);
    animation: spin 0.8s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(1turn);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .spinner {
      animation: none;
      border-style: dashed;
      border-inline-end-color: currentColor;
    }
  }
</style>
