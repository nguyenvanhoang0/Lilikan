<!-- Dưới đầu hồ sơ (phiếu P-F16): hồ sơ Dùng chung đang dùng ở những Truyện nào, thôi dùng từng nơi, và bản sao lấy từ
     hồ sơ nào. Khung bên của Soạn thảo chỉ đọc nên không có nút thôi dùng. -->
<script lang="ts">
  import { tick } from "svelte";
  import { isAppError } from "../../bridge/gen/commands";
  import { PendingOp } from "../../bridge/pending-op";
  import { t } from "../../i18n/translate";
  import type { WikiProfileGetRes } from "../../types/gen/WikiProfileGetRes";
  import Button from "../../ui/basic/Button.svelte";
  import { errorText, profileHref } from "./live";
  import ProfileDialog from "./ProfileDialog.svelte";
  import type { Announce, ProfileWriter, StoryChoice } from "./profile-writer";

  interface Props {
    profile: WikiProfileGetRes;
    // Bỏ trống thì chỉ đọc.
    writer?: ProfileWriter;
    // Kho chỉ đọc hay hồ sơ đang ở Lưu trữ: nút mờ, lý do đã ghi ở đầu trang.
    locked: boolean;
    onopenprofile?: (id: string, title: string) => void;
  }

  let { profile, writer, locked, onopenprofile }: Props = $props();

  const uid = $props.id();
  const ops = new PendingOp();
  let open = $state(false);
  let leaving = $state.raw<StoryChoice>();
  let anchor = $state<HTMLElement>();

  const count = $derived(profile.used_in.length);
  const uses = $derived(
    profile.used_in.find(({ id }) => id === leaving?.id)?.use_count ?? 0,
  );

  function ask(story: StoryChoice): void {
    leaving = story;
    // Số chỗ trỏ tới có thể đã đổi ở màn khác từ lúc mở trang.
    void writer?.refresh();
  }

  async function leave(story: StoryChoice): Promise<Announce | void> {
    try {
      return await writer?.setShared(ops, story, false);
    } catch (error) {
      await writer?.refresh();
      throw error;
    }
  }

  async function closed(unsure: boolean): Promise<void> {
    leaving = undefined;
    if (unsure) void writer?.refresh();
    await tick();
    // Hàng vừa mất mang theo focus.
    const { activeElement, body } = globalThis.document;
    if (!activeElement || activeElement === body) anchor?.focus();
  }

  const refusal = (error: unknown): string =>
    isAppError(error) && error.code === "conflict.state"
      ? t("wiki_browse.unshare.refused")
      : errorText(error);
</script>

{#if profile.shared}
  <div class="scope" data-profile-scope>
    {#if count > 0}
      <button
        class="toggle"
        type="button"
        aria-expanded={open}
        aria-controls={`${uid}-stories`}
        bind:this={anchor}
        onclick={() => (open = !open)}
      >
        <svg class:open viewBox="0 0 12 12" aria-hidden="true">
          <path d="M4.5 3 7.5 6 4.5 9" />
        </svg>
        {t("wiki_browse.used_in.count", { count })}
      </button>
      <ul
        id={`${uid}-stories`}
        aria-label={t("wiki_browse.used_in.label")}
        hidden={!open}
      >
        {#each profile.used_in as story (story.id)}
          <li>
            <span>{story.title}</span>
            {#if story.use_count > 0}
              <small>
                {t("wiki_browse.used_in.uses", { count: story.use_count })}
              </small>
            {/if}
            {#if writer}
              <Button
                label={t("wiki_browse.unshare.open_named", {
                  story: story.title,
                })}
                disabled={locked}
                onclick={() => ask({ id: story.id, label: story.title })}
              />
            {/if}
          </li>
        {/each}
      </ul>
    {:else}
      <span class="none" tabindex="-1" bind:this={anchor}>
        {t("wiki_browse.used_in.none")}
      </span>
    {/if}
  </div>
{/if}
{#if profile.copied_from}
  {@const { id, title } = profile.copied_from}
  <p class="origin" data-profile-origin>
    {#if id === null}
      {t("wiki_browse.origin.missing")}
    {:else}
      {t("wiki_browse.origin.from")}
      {#if onopenprofile}
        <button type="button" onclick={() => onopenprofile(id, title)}>
          {title}
        </button>
      {:else}
        <a href={profileHref(id)}>{title}</a>
      {/if}
    {/if}
  </p>
{/if}

{#if leaving}
  {@const story = leaving}
  <ProfileDialog
    title={t("wiki_browse.unshare.title", { story: story.label })}
    primary={t("wiki_browse.unshare.submit")}
    close={t("wiki_browse.dialog.cancel")}
    disabled={uses > 0}
    explain={refusal}
    onsubmit={() => leave(story)}
    onclosed={(unsure: boolean) => void closed(unsure)}
  >
    <p>
      {uses > 0
        ? t("wiki_browse.unshare.blocked", { count: uses })
        : t("wiki_browse.unshare.free")}
    </p>
  </ProfileDialog>
{/if}

<style>
  .scope {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .toggle,
  .origin a,
  .origin button {
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    cursor: pointer;
  }

  .toggle {
    display: inline-flex;
    align-items: center;
    align-self: flex-start;
    gap: var(--space-1);
    min-block-size: var(--space-5);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }

  .toggle:focus-visible,
  .origin a:focus-visible,
  .origin button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  svg {
    flex: none;
    inline-size: var(--space-3);
    block-size: var(--space-3);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  svg.open {
    transform: rotate(90deg);
  }

  ul {
    margin: 0;
    padding: 0;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    list-style: none;
  }

  li + li {
    border-block-start: var(--border-width) solid var(--color-line);
  }

  li span {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  small,
  .none,
  .origin {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .none:focus {
    outline: none;
  }

  .origin {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .origin a,
  .origin button {
    text-align: start;
    text-decoration: underline;
  }
</style>
