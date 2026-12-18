<!-- Dùng Navbar thật để đối chiếu bốn mép của A0 với chủ đề đang chọn trong Catalog. -->
<script lang="ts">
  import Navbar from "../../../app/Navbar.svelte";

  const positions = ["left", "right", "top", "bottom"] as const;
</script>

<div class="samples">
  {#each positions as position (position)}
    <div class="sample" data-position={position}>
      <Navbar
        {position}
        inLibrary={position === "left" || position === "top"}
        libraryHref="#/catalog"
      />
      <div class="page" aria-hidden="true"></div>
    </div>
  {/each}
</div>

<style>
  .samples {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-4);
  }

  .sample {
    display: flex;
    min-inline-size: 0;
    min-block-size: calc(var(--space-8) * 4);
    overflow: hidden;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
  }

  .sample[data-position="right"] {
    flex-direction: row-reverse;
  }

  .sample[data-position="top"] {
    flex-direction: column;
    grid-column: 1 / -1;
    min-block-size: var(--space-8);
  }

  .sample[data-position="bottom"] {
    flex-direction: column-reverse;
    grid-column: 1 / -1;
    min-block-size: var(--space-8);
  }

  .page {
    flex: 1;
    background: var(--color-bg);
  }
</style>
