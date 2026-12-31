<!-- Nơi dùng của một ý (phiếu P-B68, P-E06; A26 `.vcol`), chung cho trang mẫu và kho thật. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import { USE_CODES, type IdeaUse, type UseCode } from "./ideas";
  import { useLabel } from "./labels";

  interface Props {
    uses: readonly IdeaUse[];
    writable: boolean;
    heading?: HTMLElement;
    onuse: (use: IdeaUse, code: UseCode) => void;
    onopen: (use: IdeaUse) => void;
    // Mở Timeline của Truyện chứa cảnh; thiếu thì không có mục này.
    ontimeline?: (storyId: string) => void;
    ondetach: (use: IdeaUse) => void;
  }

  let {
    uses,
    writable,
    heading = $bindable(),
    onuse,
    onopen,
    ontimeline,
    ondetach,
  }: Props = $props();

  const options = $derived(
    USE_CODES.map((value) => ({
      value,
      label: useLabel(value),
      disabled: !writable,
    })),
  );
</script>

<h3 tabindex="-1" bind:this={heading}>
  {t("ideas.detail.uses")}
  {#if uses.length > 0}
    <small>{t("ideas.detail.use_count", { count: uses.length })}</small>
  {/if}
</h3>
{#if uses.length === 0}
  <p class="note">{t("ideas.detail.no_use")}</p>
{:else}
  <ul>
    {#each uses as use (use.use_id)}
      <li data-use={use.use_id}>
        <div class="use">
          {#if use.openable}
            <button
              type="button"
              class="target link"
              onclick={() => onopen(use)}
            >
              {use.target_label}
            </button>
          {:else}
            <span class="target">{use.target_label}</span>
          {/if}
          {#if use.place}<span class="note">{use.place}</span>{/if}
          {#if use.target_presence !== "active"}
            <span class="note">
              {t(`ideas.detail.use_${use.target_presence}`)}
            </span>
          {/if}
          <SegmentedControl
            label={t("ideas.detail.use_state", { target: use.target_label })}
            {options}
            value={use.use_code}
            onchange={(code: UseCode) => onuse(use, code)}
          />
        </div>
        <MenuButton
          label={t("ideas.detail.use_menu", { target: use.target_label })}
          items={[
            ...(use.openable
              ? [{ id: "open", label: t("ideas.detail.use_open") }]
              : []),
            ...(ontimeline && use.timeline_story !== undefined
              ? [{ id: "timeline", label: t("ideas.detail.use_timeline") }]
              : []),
            {
              id: "detach",
              label: t("ideas.detail.use_detach"),
              danger: true,
              disabled: !writable,
              separatorBefore:
                use.openable ||
                (ontimeline !== undefined && use.timeline_story !== undefined),
            },
          ]}
          onselect={(item: string) => {
            if (item === "open") onopen(use);
            else if (item === "timeline" && use.timeline_story !== undefined)
              ontimeline?.(use.timeline_story);
            else ondetach(use);
          }}
        >
          <svg class="dots" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M6 12h.01M12 12h.01M18 12h.01" />
          </svg>
        </MenuButton>
      </li>
    {/each}
  </ul>
{/if}

<style>
  h3,
  p,
  ul {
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
  .link:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  small,
  .note {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-regular);
    line-height: var(--line-height-label);
  }

  ul {
    display: flex;
    list-style: none;
    flex-direction: column;
    gap: var(--space-2);
  }

  li {
    display: flex;
    align-items: flex-start;
    gap: var(--space-1);
    padding: var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  .use {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  .target {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }

  .link {
    min-block-size: var(--space-5);
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-accent);
    font-family: inherit;
    text-align: start;
    text-decoration: underline;
    text-underline-offset: 2px;
    cursor: pointer;
  }

  .dots {
    display: block;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-width: 2.4;
  }
</style>
