<!-- Khối «Bản thảo» ở cuối trang Truyện và trang Quyển (phiếu P-B59). Tự đọc lượt đầu, nên lỗi đọc bản thảo chỉ nằm
     trong khối này và thử lại không đọc lại cả trang. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import { paintPart } from "../../shell/first-paint.svelte";
  import { remembered } from "../../shell/session-memory";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { Draft } from "../../types/gen/Draft";
  import type { LibDraftListRes } from "../../types/gen/LibDraftListRes";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import type { DraftRef } from "./draft-moves";
  import DraftList from "./DraftList.svelte";
  import type { DraftHome, LibraryAdapter } from "./library-adapter";

  interface Props {
    library: LibraryAdapter;
    home: DraftHome;
    docHref: (target: DocTarget) => string;
    readOnly: boolean;
    // Mở hộp «Tạo Chương từ bản thảo…» (phiếu P-B60).
    ontochapter: (draft: DraftRef, index: number) => void;
    // Không truyền thì dòng không có «Lưu trữ» (phiếu P-E33).
    onarchive?: ((draft: Draft, index: number) => void) | undefined;
    // Trang vừa đọc lại sau khi một dòng thành Chương: focus về dòng ở chỗ này.
    focusAt?: number | null;
  }

  let {
    library,
    home,
    docHref,
    readOnly,
    ontochapter,
    onarchive,
    focusAt = null,
  }: Props = $props();

  const headingId = $props.id();
  const commands = appCommands();
  const memoryOf = ({ context_id, volume_id }: DraftHome) =>
    remembered<LibDraftListRes>(
      commands,
      `library.drafts:${context_id}:${volume_id ?? ""}`,
    );
  let first = $state.raw(untrack(() => memoryOf(home).data));
  const settle = paintPart(untrack(() => first !== null));
  let error = $state.raw<unknown>(null);
  let attempt = $state(0);
  let heading = $state<HTMLHeadingElement>();
  let list = $state<{ focusRow(index: number): boolean }>();
  let returnTo = untrack(() => focusAt);

  $effect(() => {
    void attempt;
    let current = true;
    const memory = memoryOf(home);
    first = memory.data;
    error = null;
    library.listDrafts(home, 0).then(
      (result) =>
        settle(() => {
          if (!current) return;
          first = memory.data = result;
          void returnFocus();
        }),
      (received: unknown) =>
        settle(() => {
          if (current) error = received;
        }),
    );
    return () => {
      current = false;
    };
  });

  async function returnFocus() {
    const index = returnTo;
    if (index === null) return;
    returnTo = null;
    await tick();
    if (!list?.focusRow(index)) heading?.focus();
  }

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
  {/if}
  {#if first === null}
    {#if error === null}<LoadingState />{/if}
  {:else}
    <DraftList
      bind:this={list}
      {library}
      {home}
      {first}
      {docHref}
      empty={t("library.draft.none_outside")}
      actions={[
        {
          label: t("library.promote.open"),
          locked: readOnly,
          run: ({ doc_id, title }: Draft, index: number) =>
            ontochapter(
              { target: { context_id: home.context_id, doc_id }, title },
              index,
            ),
        },
        ...(onarchive
          ? [
              {
                label: t("library.draft.archive"),
                locked: readOnly,
                run: onarchive,
              },
            ]
          : []),
      ]}
    />
  {/if}
</section>

<style>
  h2 {
    margin: 0 0 var(--space-3);
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }
</style>
