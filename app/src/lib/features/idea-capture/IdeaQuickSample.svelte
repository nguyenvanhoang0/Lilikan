<!--
  Vùng viết mẫu để thử ô ghi ý nhanh (phiếu P-B69; A26 mục 2), xem ở `#/p/idea-quick-sample`; `?doc=draft` là bản thảo độc
  lập, ý ghi ra thuộc Thư viện. Ô neo ở dòng có con trỏ, đóng thì trả đúng vùng chọn cũ.
-->
<script lang="ts">
  import { tick } from "svelte";
  import type { DocEditor as DocEditorApi } from "../../editor/create-editor";
  import DocEditor from "../../editor/DocEditor.svelte";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Floating from "../../ui/overlay/Floating.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import { caretLine } from "./caret-line";
  import { isQuickIdeaKey, type SaveOutcome } from "./ideas";
  import OffNotice from "./OffNotice.svelte";
  import QuickIdea from "./QuickIdea.svelte";
  import { SAMPLE_CONTENT, SAMPLE_PLACES, sampleStore } from "./sample";

  let { params }: FeatureViewProps = $props();

  const store = $derived(sampleStore(viewState(params), params.get("case")));
  const place = $derived(
    params.get("doc") === "draft" ? SAMPLE_PLACES.draft : SAMPLE_PLACES.chapter,
  );
  const situation = $derived(store.situation);
  const readOnly = $derived(
    situation === "read_only" || situation === "locked",
  );
  const available = $derived(!readOnly && situation !== "off");
  const count = $derived(
    store.ideas.filter(
      (idea) => idea.scope_id === place.scope_id && !idea.archived,
    ).length,
  );

  let root = $state<HTMLElement>();
  let area = $state<HTMLElement>();
  let line = $state<HTMLElement>();
  let host = $state<{ docEditor(): DocEditorApi | null }>();
  let quick = $state<{ focus: () => void }>();
  let open = $state(false);
  // Giữ chữ gõ dở khi tác giả bấm ra ngoài; chỉ Esc mới bỏ.
  let draft = $state("");
  let windowWidth = $state(0);
  let top = $state(0);

  $effect(() => {
    void windowWidth;
    const view = root?.ownerDocument.defaultView;
    if (root && view) top = root.getBoundingClientRect().top + view.scrollY;
  });

  $effect(() => {
    host?.docEditor()?.editor.setEditable(!readOnly, false);
  });

  // Đặt thẳng vào phần tử neo: `Floating` đọc lại khung của nó ngay trong cùng sự kiện đổi cỡ.
  function placeLine(): void {
    const view = host?.docEditor()?.editor.view;
    if (!view || !area || !line) return;
    const box = caretLine(view);
    const frame = area.getBoundingClientRect();
    line.style.top = `${box.top - frame.top + area.scrollTop}px`;
    line.style.left = `${box.left - frame.left + area.scrollLeft}px`;
    line.style.height = `${box.height}px`;
  }

  async function show(): Promise<void> {
    if (!available) return;
    if (!open) {
      placeLine();
      line?.scrollIntoView({ block: "nearest" });
      open = true;
      await tick();
    }
    quick?.focus();
  }

  async function close(): Promise<void> {
    open = false;
    await tick();
    // `view.focus` dựng lại đúng vùng chọn ProseMirror đang giữ, không chỉ trả focus.
    host?.docEditor()?.editor.view.focus();
  }

  function save(text: string): SaveOutcome {
    if (store.capture(text, place.scope_id) === undefined) return "busy";
    void close();
    return "saved";
  }

  function onShortcut(event: KeyboardEvent): void {
    if (!isQuickIdeaKey(event) || isComposing(event)) return;
    // Nhận ở lượt đi xuống và chặn cả khi không ghi được: editor hiểu Ctrl+Shift+I là In nghiêng, trình duyệt có lệnh
    // riêng.
    event.preventDefault();
    event.stopPropagation();
    if (!event.repeat) void show();
  }

  function onfocusout(event: FocusEvent): void {
    const next = event.relatedTarget;
    if (!(next instanceof Node) || !(event.currentTarget instanceof Node))
      return;
    if (!event.currentTarget.contains(next)) dismiss();
  }

  // Kho bận thì ô ở lại cùng chữ, kể cả khi bấm «Thử lại».
  function dismiss(): void {
    if (situation !== "busy") open = false;
  }

  function retry(): void {
    store.retry();
    if (open) quick?.focus();
  }
</script>

<svelte:window
  bind:innerWidth={windowWidth}
  onresize={() => open && placeLine()}
  onkeydowncapture={onShortcut}
/>

<div class="sample" bind:this={root} style:--top={`${top}px`}>
  <div class="notices">
    <ViewStateNotice state={situation} onretry={retry} />
    {#if situation === "off"}<OffNotice />{/if}
  </div>
  <div class="writing" bind:this={area} data-writing>
    <span class="line" aria-hidden="true" bind:this={line} data-caret-line
    ></span>
    <header>
      <div>
        <p class="crumb">{place.crumb.join(" › ")}</p>
        <h1>{place.title}</h1>
      </div>
      {#if situation !== "off"}
        <MenuButton
          label={t("idea_capture.quick.tools")}
          items={[
            {
              id: "quick",
              label: t("idea_capture.quick.title"),
              shortcut: t("idea_capture.quick.shortcut"),
              disabled: readOnly,
            },
          ]}
          onselect={() => void show()}
        >
          <svg class="plus" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M12 5v14M5 12h14" />
          </svg>
          {t("idea_capture.quick.tools")}
        </MenuButton>
      {/if}
    </header>
    <DocEditor
      bind:this={host}
      content={SAMPLE_CONTENT}
      label={t("idea_capture.quick.editor")}
      lang="vi"
    />
  </div>
  {#if situation !== "off"}
    <footer>
      <output>{t("idea_capture.quick.count", { count })}</output>
    </footer>
  {/if}
  <Floating
    {open}
    anchor={line}
    returnFocus={undefined}
    onDismiss={dismiss}
    data-quick-idea
    {onfocusout}
  >
    {#if open}
      <div class="box">
        <QuickIdea
          bind:this={quick}
          bind:value={draft}
          busy={situation === "busy"}
          onsave={save}
          oncancel={() => void close()}
        />
      </div>
    {/if}
  </Floating>
</div>

<style>
  .sample {
    display: flex;
    flex-direction: column;
    block-size: calc(100vh - var(--top));
    overflow: hidden;
  }

  .notices {
    padding-inline: var(--space-6);
  }

  .notices :global(> *) {
    margin-block-start: var(--space-3);
  }

  .writing {
    position: relative;
    flex: 1;
    min-block-size: 0;
    overflow: auto;
    padding: var(--space-5) var(--space-6);
    background: var(--color-paper);
  }

  /* Dòng có con trỏ: chỗ neo của ô ghi ý, không vẽ gì. */
  .line {
    position: absolute;
    inline-size: 0;
    pointer-events: none;
  }

  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-4);
    margin-block-end: var(--space-5);
  }

  .crumb {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  h1 {
    margin: 0;
    font-family: var(--font-writing);
    font-size: var(--font-size-page-title);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-page-title);
  }

  .plus {
    inline-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
  }

  footer {
    padding: var(--space-1) var(--space-4);
    border-block-start: var(--border-width) solid var(--color-line);
    background: var(--color-chrome);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    text-align: end;
  }

  /* 320 px của `.qpop2`, trừ đệm của lớp nổi. */
  .box {
    box-sizing: border-box;
    inline-size: calc(var(--space-6) * 10 - 2 * var(--space-1));
    max-inline-size: 100%;
    padding: var(--space-1);
  }
</style>
