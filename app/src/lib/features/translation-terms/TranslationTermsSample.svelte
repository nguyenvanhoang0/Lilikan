<!-- Thuật ngữ bản dịch trên bảng mẫu của A28 (phiếu P-E12), xem ở `#/p/translation-terms-sample`. -->
<script lang="ts">
  import { fail } from "../../bridge/sample-commands";
  import {
    designTermBook,
    emptyTermBook,
    sampleTerms,
  } from "../../bridge/sample-terms";
  import { SAMPLE_WORKSPACE } from "../../samples/workspace";
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState, type ViewState } from "../../shell/view-state";
  import type { TrTermListReq } from "../../types/gen/TrTermListReq";
  import type { TrTermListRes } from "../../types/gen/TrTermListRes";
  import { viewMemory } from "../../ui/list-reader/view-memory";
  import TermsPage from "./TermsPage.svelte";
  import { listView, type TermCommands } from "./terms";

  // Số mục đã duyệt ở tình huống «nhiều», như A28.
  const MANY = 296;

  let { params, onback }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const wikiOff = $derived(params.get("wiki") === "off");
  const story = SAMPLE_WORKSPACE.stories[0];

  function bookFor(state: ViewState) {
    const book = state === "first" ? emptyTermBook() : designTermBook();
    const [first] = book.terms;
    if (state === "many" && first)
      for (let no = 1; no <= MANY; no += 1)
        book.terms.push({
          ...first,
          term_id: `sample-many-${no}`,
          source_text: `${first.source_text} ${no}`,
          note: null,
        });
    return book;
  }

  // Tình huống «không khớp» mở sẵn với chữ đang tìm; tình huống khác không giữ chữ của lần xem trước.
  function rememberQuery(state: ViewState): void {
    if (!story) return;
    const view = listView(story.story_id, {
      source_lang: "vi",
      target_lang: "en",
    });
    viewMemory.delete(view);
    if (state === "no_match")
      viewMemory.set(view, {
        collapsed: [],
        selected: [],
        scrollTop: 0,
        query: "xyz",
        reading: false,
      });
  }

  function commandsFor(state: ViewState): TermCommands {
    rememberQuery(state);
    const book = bookFor(state);
    // Lỗi đọc của mẫu chỉ có ở lượt đầu, để «Thử lại» đưa về bình thường.
    let failing = state === "busy" || state === "locked";
    const read = <T,>(run: () => T): Promise<T> => {
      try {
        return Promise.resolve(JSON.parse(JSON.stringify(run())) as T);
      } catch (error) {
        // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors -- Bridge trả lỗi theo AppError.
        return Promise.reject(error);
      }
    };
    const terms = sampleTerms({
      book: () => book,
      persist: () => undefined,
      read,
      stories: () => SAMPLE_WORKSPACE.stories,
      enabled: state !== "off",
      wikiOff,
      readOnly: state === "read_only",
      fail,
    });
    return {
      ...terms,
      storyTitle: () => Promise.resolve(story?.title ?? ""),
      trTermList: (req: TrTermListReq): Promise<TrTermListRes> => {
        if (state === "loading") return new Promise(() => undefined);
        if (!failing) return terms.trTermList(req);
        failing = false;
        return read(() =>
          fail(state === "locked" ? "vault.locked" : "db.busy"),
        );
      },
    };
  }
</script>

{#key `${situation}/${wikiOff}`}
  {#if story}
    <TermsPage
      commands={commandsFor(situation)}
      story={story.story_id}
      {onback}
      readOnly={situation === "read_only"}
    />
  {/if}
{/key}
