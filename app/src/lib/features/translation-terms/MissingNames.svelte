<!-- Khối gập «Hồ sơ chưa có tên ở …» (phiếu P-E12, A28 `.tmiss`). Chỉ hỏi lõi khi mở, đọc lại khi bảng đổi. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { TrTermMissingListRes } from "../../types/gen/TrTermMissingListRes";
  import type { TrTermPair } from "../../types/gen/TrTermPair";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { errorText, shortLanguage } from "./labels";
  import ProfileChip from "./ProfileChip.svelte";
  import type { PickedProfile, TermCommands } from "./terms";

  interface Props {
    commands: TermCommands;
    story: StoryId;
    pair: TrTermPair;
    // Bảng vừa đọc; đối tượng mới nghĩa là danh sách này có thể đã cũ.
    version: unknown;
    writable: boolean;
    onadd: (profile: PickedProfile) => void;
  }

  let { commands, story, pair, version, writable, onadd }: Props = $props();

  const id = $props.id();
  let open = $state(false);
  let result = $state.raw<TrTermMissingListRes>();
  let error = $state("");
  let reads = 0;
  const language = $derived(shortLanguage(pair.target_lang));

  async function load(): Promise<void> {
    const read = ++reads;
    error = "";
    try {
      const next = await commands.trTermMissingList({
        story_id: story,
        source_lang: pair.source_lang,
        target_lang: pair.target_lang,
      });
      if (read === reads) result = next;
    } catch (cause) {
      if (read === reads) error = errorText(cause);
    }
  }

  $effect(() => {
    void version;
    if (open) void load();
  });
</script>

<div class="missing" data-missing>
  <button
    type="button"
    class="toggle"
    aria-expanded={open}
    aria-controls={`${id}-list`}
    onclick={() => (open = !open)}
  >
    {result
      ? t("translation_terms.missing.title_count", {
          language,
          count: result.total,
        })
      : t("translation_terms.missing.title", { language })}
    <svg viewBox="0 0 12 12" aria-hidden="true">
      <path d="M3 4.5 6 7.5 9 4.5" />
    </svg>
  </button>
  {#if open}
    <div id={`${id}-list`}>
      {#if error}
        <p class="error" role="alert">{error}</p>
        <Button
          label={t("translation_terms.retry")}
          onclick={() => void load()}
        />
      {:else if !result}
        <LoadingState />
      {:else if result.profiles.length === 0}
        <p>{t("translation_terms.missing.none", { language })}</p>
      {:else}
        <ul>
          {#each result.profiles as profile (profile.profile_id)}
            <li>
              <ProfileChip title={profile.title} />
              <span class="none">{t("translation_terms.missing.no_name")}</span>
              <Button
                label={t("translation_terms.add")}
                disabled={!writable}
                onclick={() => onadd(profile)}
              />
            </li>
          {/each}
        </ul>
        {#if result.profiles.length < result.total}
          <p>
            {t("translation_terms.missing.shown", {
              shown: result.profiles.length,
              total: result.total,
            })}
          </p>
        {/if}
      {/if}
    </div>
  {/if}
</div>

<style>
  .toggle {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-1) var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-soft);
    font: inherit;
    font-size: var(--font-size-secondary);
    cursor: pointer;
  }

  .toggle:hover {
    background: var(--color-selected);
  }

  .toggle:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  svg {
    inline-size: var(--space-3);
    block-size: var(--space-3);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  [aria-expanded="true"] svg {
    transform: rotate(180deg);
  }

  ul {
    margin: var(--space-1) 0 0;
    padding: 0;
    border: var(--border-width) dashed var(--color-control-line);
    border-radius: var(--radius-panel);
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-3);
  }

  li + li {
    border-block-start: var(--border-width) solid var(--color-line);
  }

  .none {
    flex: 1;
    white-space: nowrap;
  }

  p,
  .none {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }

  p {
    margin: var(--space-1) 0;
  }

  p.error {
    color: var(--color-error-text);
  }
</style>
