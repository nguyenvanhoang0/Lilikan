<!-- Dòng «2 ý để dành» của một cảnh (phiếu P-K39), dùng chung ở cột Timeline và màn Timeline. Không có ý thì nơi dùng
     không dựng dòng này. -->
<script lang="ts">
  import { t } from "../i18n/translate";

  interface Props {
    count: number;
    // Tên cảnh, để trình đọc màn phân biệt các dòng giống nhau.
    scene: string;
    onopen: () => void;
  }

  let { count, scene, onopen }: Props = $props();
</script>

<button
  type="button"
  data-scene-ideas
  aria-label={t("workspace.scene_ideas.label", { count, scene })}
  onclick={onopen}
>
  {t("workspace.scene_ideas.count", { count })}
</button>

<style>
  button {
    display: block;
    min-block-size: var(--space-5);
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    text-align: start;
    cursor: pointer;
  }

  button:hover {
    text-decoration: underline;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }
</style>
