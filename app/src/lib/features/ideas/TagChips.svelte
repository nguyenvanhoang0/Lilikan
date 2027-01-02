<!-- Nhóm «Tag» của cột chi tiết, chung cho trang mẫu và kho thật (phiếu P-B68, P-F45): mỗi tag một thẻ bo tròn. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { IdeaTag } from "../../types/gen/IdeaTag";

  interface Props {
    tags: readonly IdeaTag[];
    writable: boolean;
    heading?: HTMLElement;
    onremove: (tagId: string) => void;
  }

  let { tags, writable, heading = $bindable(), onremove }: Props = $props();
</script>

<h3 tabindex="-1" bind:this={heading}>{t("ideas.detail.tags")}</h3>
{#if tags.length === 0}
  <p>{t("ideas.detail.no_tag")}</p>
{:else}
  <ul>
    {#each tags as tag (tag.id)}
      <li>
        <span>{tag.name}</span>
        {#if writable}
          <button
            type="button"
            aria-label={t("ideas.detail.remove_tag", { name: tag.name })}
            title={t("ideas.detail.remove_tag", { name: tag.name })}
            onclick={() => onremove(tag.id)}
          >
            ×
          </button>
        {/if}
      </li>
    {/each}
  </ul>
{/if}

<style>
  h3,
  p,
  ul {
    flex-shrink: 0;
    margin: 0;
    padding: 0;
  }

  h3 {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }

  h3:focus {
    outline: none;
  }

  h3:focus-visible,
  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  p {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  ul {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    min-block-size: var(--space-5);
    padding-inline: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    font-size: var(--font-size-label);
  }

  button {
    inline-size: var(--space-5);
    block-size: var(--space-5);
    margin-inline-end: calc(-1 * var(--space-2));
    padding: 0;
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
</style>
