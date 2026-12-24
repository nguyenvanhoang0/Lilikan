<!-- Biểu tượng nét của nút ray (phiếu P-B64, A0 `.rb svg`); chỉ để nhìn, tên đọc do nút mang. -->
<script lang="ts">
  interface Props {
    path?: string;
  }

  // Biểu tượng công cụ chung (ô lưới, `EP.grid` của A0) cho màn không khai báo `iconPath`.
  const GENERIC = "M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z";

  let { path = GENERIC }: Props = $props();
</script>

<svg viewBox="0 0 24 24" aria-hidden="true"><path d={path} /></svg>

<style>
  svg {
    flex: none;
    inline-size: calc(var(--space-4) + var(--space-1));
    block-size: calc(var(--space-4) + var(--space-1));
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
