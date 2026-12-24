<!-- Khối «Bản thảo» ở cuối trang Truyện và trang Quyển (phiếu P-B59). Tự đọc lượt đầu, nên lỗi đọc bản thảo chỉ nằm
     trong khối này và thử lại không đọc lại cả trang. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { LibDraftListRes } from "../../types/gen/LibDraftListRes";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import DraftList from "./DraftList.svelte";
  import type { DraftHome, LibraryAdapter } from "./library-adapter";

  interface Props {
    library: LibraryAdapter;
    home: DraftHome;
    docHref: (target: DocTarget) => string;
  }

  let { library, home, docHref }: Props = $props();

  const headingId = $props.id();
  let first = $state.raw<LibDraftListRes | null>(null);
  let error = $state.raw<unknown>(null);
  let attempt = $state(0);
  let heading = $state<HTMLHeadingElement>();

  $effect(() => {
    void attempt;
    let current = true;
    first = null;
    error = null;
    library.listDrafts(home, 0).then(
      (result) => {
        if (current) first = result;
      },
      (received: unknown) => {
        if (current) error = received;
      },
    );
    return () => {
      current = false;
    };
  });

  function retry() {
    // Nút Thử lại biến mất khi đọc lại, nên đưa focus về tiêu đề khối trước.
    heading?.focus();
    attempt += 1;
  }
</script>

<section aria-labelledby={headingId}>
  <h2 id={headingId} tabindex="-1" bind:this={heading}>
    {first === null
      ? t("library.draft.heading")
      : t("library.draft.count", { count: first.total })}
  </h2>
  {#if error !== null}
    <ErrorState {error} onretry={retry} />
  {:else if first === null}
    <LoadingState />
  {:else}
    <DraftList {library} {home} {first} {docHref} />
  {/if}
</section>

<style>
  h2 {
    margin: 0 0 var(--space-3);
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }
</style>
