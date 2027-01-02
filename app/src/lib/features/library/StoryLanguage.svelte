<!-- Ô ngôn ngữ ở hộp «Cài đặt của Truyện» (phiếu P-U06 ca 4). Ghi ngay khi chọn. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import {
    TRANSLATION_LANGUAGES,
    vietnameseLanguageName,
  } from "../../text/languages";
  import type { StoryId } from "../../types/gen/StoryId";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { turnFor, type WriteTurn } from "./draft-moves";
  import type { LibraryAdapter } from "./library-adapter";

  interface Props {
    library: LibraryAdapter;
    storyId: StoryId;
    // Thẻ đang dùng lúc mở hộp.
    value: string;
  }

  const props: Props = $props();
  // Cố định cho cả đời hộp, như `StorySettingsDialog`.
  const { library, storyId, value } = untrack(() => ({ ...props }));

  let language = $state(value);
  let error = $state.raw<unknown>(null);
  let turn: WriteTurn | null = null;
  // Các lượt chọn ghi lần lượt, lượt chọn sau cùng thắng.
  let writes: Promise<void> = Promise.resolve();

  // Thẻ ngoài danh sách đã đặt từ trước vẫn hiện và chọn lại được.
  const tags = TRANSLATION_LANGUAGES.includes(value)
    ? TRANSLATION_LANGUAGES
    : [value, ...TRANSLATION_LANGUAGES];
  const options = tags.map((tag) => ({
    value: tag,
    label: vietnameseLanguageName(tag),
  }));

  function choose(tag: string): void {
    language = tag;
    error = null;
    const mine = (turn = turnFor(turn, tag));
    writes = writes.then(async () => {
      try {
        await library.setLanguage(mine.opId, storyId, tag);
        if (turn === mine) turn = null;
      } catch (received) {
        // Đã chọn thẻ khác sau đó thì lỗi của lượt này không còn đáng nói.
        if (turn === mine) error = received;
      }
    });
  }
</script>

<section aria-labelledby="story-settings-language">
  <div class="text">
    <h3 id="story-settings-language">{t("library.settings.language")}</h3>
    <p>{t("library.settings.language_text")}</p>
  </div>
  <Dropdown
    label={t("library.settings.language")}
    variant="field"
    {options}
    value={language}
    onchange={choose}
  />
</section>
{#if error !== null}
  <ErrorState {error} onretry={() => choose(language)} />
{/if}

<style>
  section {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding-block-start: var(--space-3);
    border-block-start: var(--border-width) solid var(--color-line);
  }

  .text {
    flex: 1;
    min-inline-size: 0;
  }

  h3,
  p {
    margin: 0;
  }

  h3 {
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    font-weight: var(--font-weight-strong);
  }

  p {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
