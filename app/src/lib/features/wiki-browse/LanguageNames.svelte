<!-- «Tên theo ngôn ngữ» của một hồ sơ (phiếu P-F76 Phần 2, A15): đọc từ bảng thuật ngữ của Truyện, không lưu ở
     Wiki. Mỗi cách dịch một dòng và mở đúng mục ở Thuật ngữ bản dịch. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import type { StoryTermTables } from "../../bridge/story-terms";
  import { t } from "../../i18n/translate";
  import { findFeatureView } from "../../shell/registry";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { WikiProfileGetRes } from "../../types/gen/WikiProfileGetRes";
  import Button from "../../ui/basic/Button.svelte";
  import { languageNames } from "./language-names";

  interface Props {
    profile: WikiProfileGetRes;
    // Vì sao chưa thêm được tên, đã qua t().
    blocked?: string;
  }

  let { profile, blocked }: Props = $props();

  const app = appCommands();
  const uid = $props.id();
  const story = $derived(profile.scope_id as StoryId);
  let found = $state.raw<StoryTermTables>();
  let failed = $state(false);
  let adding = $state(false);
  let reads = 0;

  const names = $derived(languageNames(found?.tables ?? [], profile.id));
  const dialog = $derived(
    adding ? findFeatureView("translation-term-add") : undefined,
  );

  async function load(storyId: StoryId): Promise<void> {
    const read = ++reads;
    failed = false;
    try {
      const next = await app.storyTerms.read(storyId);
      if (read === reads) found = next;
    } catch {
      if (read === reads) failed = true;
    }
  }

  $effect(() => {
    const storyId = story;
    untrack(() => void load(storyId));
    const stop = app.storyTerms.onchange(() => void load(storyId));
    return () => {
      stop();
      reads += 1;
    };
  });

  const hrefOf = ({ pair, term }: (typeof names)[number]) =>
    "#/p/translation-terms?" +
    new URLSearchParams({
      story,
      source: pair.source_lang,
      target: pair.target_lang,
      term: term.term_id,
    }).toString();
</script>

{#if failed || found?.enabled}
  <div class="names" role="group" aria-labelledby={`${uid}-label`}>
    <span class="label" id={`${uid}-label`}>
      {t("wiki_browse.language.label")}
    </span>
    <div class="body">
      {#if failed}
        <span role="alert">{t("wiki_browse.language.error")}</span>
        <Button
          label={t("wiki_browse.retry")}
          onclick={() => void load(story)}
        />
      {:else}
        {#if names.length > 0}
          <ul>
            {#each names as entry (entry.term.term_id)}
              <li>
                <a href={hrefOf(entry)}>
                  {t("wiki_browse.language.item", {
                    language: entry.pair.target_lang.toUpperCase(),
                    name: entry.term.target_text,
                    status: t(
                      `wiki_browse.language.status.${entry.term.status}`,
                    ),
                  })}
                </a>
              </li>
            {/each}
          </ul>
        {:else}
          <span>{t("wiki_browse.language.empty")}</span>
        {/if}
        <button
          class="add"
          type="button"
          aria-label={t("wiki_browse.language.add_label", {
            name: profile.title,
          })}
          aria-describedby={blocked ? `${uid}-blocked` : undefined}
          disabled={blocked !== undefined}
          onclick={() => (adding = true)}
        >
          {t("wiki_browse.language.add")}
        </button>
        {#if blocked}<small id={`${uid}-blocked`}>{blocked}</small>{/if}
      {/if}
    </div>
  </div>
{/if}

{#if dialog}
  <dialog.component
    params={new URLSearchParams({
      story,
      profile: profile.id,
      title: profile.title,
    })}
    onback={() => (adding = false)}
  />
{/if}

<style>
  /* Cùng hàng trường của thẻ hồ sơ (`.field` ở WikiProfile). */
  .names {
    display: grid;
    grid-template-columns: calc(var(--space-8) * 3) minmax(0, 1fr);
    gap: var(--space-3);
    padding-block: var(--space-1);
    border-block-start: var(--border-width) solid var(--color-line);
  }

  .label,
  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .body {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-2);
  }

  ul {
    flex-basis: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  a {
    color: var(--color-accent);
    overflow-wrap: anywhere;
  }

  .add {
    min-block-size: var(--space-5);
    padding: 0 var(--space-2);
    border: var(--border-width) dashed var(--color-line);
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--color-text);
    font-family: inherit;
    font-size: var(--font-size-label);
    cursor: pointer;
  }

  .add:disabled {
    cursor: default;
    opacity: 0.55;
  }

  a:focus-visible,
  .add:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>
