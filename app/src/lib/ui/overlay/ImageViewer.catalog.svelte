<!-- Ví dụ catalog của khung xem ảnh: ảnh ngang 4:1 thấy trọn, thêm một nút trước «Đóng». -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../basic/Button.svelte";
  import ImageViewer from "./ImageViewer.svelte";

  const IMAGE =
    "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='1600' height='400'%3E%3Crect width='1600' height='400' fill='%237a8f86'/%3E%3C/svg%3E";
  let open = $state(false);
</script>

<Button
  label={t("ui.overlay.catalog.image_viewer.open")}
  onclick={() => (open = true)}
/>

<ImageViewer bind:open label={t("ui.overlay.catalog.image_viewer.image")}>
  <img src={IMAGE} alt={t("ui.overlay.catalog.image_viewer.image")} />
</ImageViewer>

<style>
  img {
    position: absolute;
    inset: 0;
    margin: auto;
    max-inline-size: 100%;
    max-block-size: 100%;
  }
</style>
