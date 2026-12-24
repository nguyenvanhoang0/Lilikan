<!-- Cột chi tiết của một ý (phiếu P-B68; A26 `.vcol`): nội dung, tag, gợi ý tên và nơi dùng. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import type { DetailActions } from "./actions";
  import AttachDialog from "./AttachDialog.svelte";
  import {
    USE_CODES,
    type AttachTarget,
    type Idea,
    type IdeaScope,
    type IdeaUse,
    type ScopedTag,
    type UseCode,
  } from "./ideas";
  import { lifecycleLabel, scopeLabel, tagLine, useLabel } from "./labels";
  import TagNameDialog from "./TagNameDialog.svelte";

  interface Props extends DetailActions {
    idea: Idea;
    tags: readonly ScopedTag[];
    scopes: readonly IdeaScope[];
    targets: readonly AttachTarget[];
    writable: boolean;
    onclose: () => void;
  }

  let {
    idea,
    tags,
    scopes,
    targets,
    writable,
    onclose,
    onbody,
    onlinktag,
    oncreatetag,
    onuse,
    onattach,
    ondetach,
    onrestoreuse,
    onopenuse,
    onignorename,
    onrestorename,
    oncreateprofile,
  }: Props = $props();

  const NEW_TAG = "new";
  const id = $props.id();
  let heading = $state<HTMLElement>();
  let tagsHeading = $state<HTMLElement>();
  let usesHeading = $state<HTMLElement>();
  let attaching = $state(false);
  let naming = $state(false);
  // «Để sau» chỉ ẩn gợi ý trong lần mở này.
  let postponed = $state(false);

  const freeTags = $derived(
    tags.filter(
      (tag) =>
        tag.scope_id === idea.scope_id &&
        !idea.tags.some((linked) => linked.id === tag.id),
    ),
  );
  const suggested = $derived(postponed ? undefined : idea.suggested_name);
  const useOptions = $derived(
    USE_CODES.map((value) => ({
      value,
      label: useLabel(value),
      disabled: !writable,
    })),
  );

  // Cột đứng sau cả danh sách trong thứ tự Tab nên phải nhận focus khi mở.
  onMount(() => heading?.focus());

  // Nút vừa bấm mất theo hàng của nó: đưa focus về tiêu đề nhóm. `Toast` nhớ phần tử đang có focus lúc hiện để
  // trả focus sau Hoàn tác, nên chờ hàm này xong rồi mới gọi `showToast`.
  async function focusAfter(target: HTMLElement | undefined): Promise<void> {
    await tick();
    target?.focus();
  }

  // Chữ đang ghép chưa ghi; `compositionend` báo sau `input` cuối nên ghi ở đó.
  function saveBody(event: Event & { currentTarget: HTMLTextAreaElement }) {
    if (event instanceof InputEvent && event.isComposing) return;
    onbody(idea.id, event.currentTarget.value);
  }

  function selectTag(itemId: string): void {
    if (itemId === NEW_TAG) naming = true;
    else onlinktag(idea.id, itemId, true);
  }

  function createTag(name: string): boolean {
    onlinktag(idea.id, oncreatetag(idea.scope_id, name).id, true);
    return true;
  }

  function unlinkTag(tagId: string): void {
    onlinktag(idea.id, tagId, false);
    void focusAfter(tagsHeading);
  }

  function attach(target: AttachTarget): void {
    const ideaId = idea.id;
    const useId = onattach(ideaId, target);
    if (useId === null) {
      // Không có Hoàn tác: nó sẽ gỡ mất nơi dùng đã gắn từ trước.
      showToast({
        message: t("ideas.attach.exists", { target: target.label }),
      });
      return;
    }
    showToast({
      message: t("ideas.attach.done", { target: target.label }),
      onundo: () => ondetach(ideaId, useId),
    });
  }

  async function detach(use: IdeaUse): Promise<void> {
    ondetach(idea.id, use.use_id);
    await focusAfter(usesHeading);
    showToast({
      message: t("ideas.detail.detached", { target: use.target_label }),
      onundo: () => {
        if (!onrestoreuse(use.use_id))
          showToast({ message: t("loi.conflict.state") });
      },
    });
  }

  async function ignoreName(name: string): Promise<void> {
    const ideaId = idea.id;
    onignorename(ideaId);
    await focusAfter(heading);
    showToast({
      message: t("ideas.suggest.ignored", { name }),
      onundo: () => onrestorename(ideaId),
    });
  }

  async function postponeName(name: string): Promise<void> {
    postponed = true;
    await focusAfter(heading);
    showToast({
      message: t("ideas.suggest.postponed", { name }),
      onundo: () => (postponed = false),
    });
  }
</script>

<aside aria-label={t("ideas.detail.label")} data-idea-detail>
  <div class="head">
    <div class="title">
      <h2 tabindex="-1" bind:this={heading}>{idea.title}</h2>
      <small>{tagLine(idea, scopes)} · {lifecycleLabel(idea)}</small>
    </div>
    <Button
      iconOnly
      icon={cross}
      label={t("ideas.detail.close")}
      onclick={onclose}
    />
  </div>
  {#if idea.archived}
    <p class="note" role="note">{t("ideas.detail.archived")}</p>
  {/if}

  <label class="group" for={`${id}-body`}>{t("ideas.detail.body")}</label>
  <textarea
    id={`${id}-body`}
    rows="5"
    value={idea.body}
    readonly={!writable}
    oninput={saveBody}
    oncompositionend={(event) => onbody(idea.id, event.currentTarget.value)}
  ></textarea>

  {#if suggested}
    <div class="suggest">
      <span>{t("ideas.suggest.text", { name: suggested })}</span>
      <Button
        icon={plus}
        label={t("ideas.suggest.create", { name: suggested })}
        disabled={!writable}
        onclick={() => oncreateprofile(suggested)}
      />
      <Button
        label={t("ideas.suggest.ignore")}
        disabled={!writable}
        onclick={() => ignoreName(suggested)}
      />
      <Button
        label={t("ideas.suggest.later")}
        onclick={() => postponeName(suggested)}
      />
    </div>
  {/if}

  <h3 class="group" tabindex="-1" bind:this={tagsHeading}>
    {t("ideas.detail.tags")}
  </h3>
  {#if idea.tags.length === 0}
    <p class="note">{t("ideas.detail.no_tag")}</p>
  {:else}
    <ul class="tags">
      {#each idea.tags as tag (tag.id)}
        <li>
          <span>{tag.name}</span>
          {#if writable}
            <button
              type="button"
              aria-label={t("ideas.detail.remove_tag", { name: tag.name })}
              title={t("ideas.detail.remove_tag", { name: tag.name })}
              onclick={() => unlinkTag(tag.id)}
            >
              ×
            </button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  {#if writable}
    <div>
      <MenuButton
        label={t("ideas.detail.add_tag")}
        items={[
          ...freeTags.map((tag) => ({ id: tag.id, label: tag.name })),
          {
            id: NEW_TAG,
            label: t("ideas.detail.new_tag"),
            separatorBefore: freeTags.length > 0,
          },
        ]}
        onselect={selectTag}
      />
    </div>
  {/if}

  <h3 class="group" tabindex="-1" bind:this={usesHeading}>
    {t("ideas.detail.uses")}
    {#if idea.uses.length > 0}
      <small>
        {t("ideas.detail.use_count", { count: idea.uses.length })}
      </small>
    {/if}
  </h3>
  {#if idea.uses.length === 0}
    <p class="note">{t("ideas.detail.no_use")}</p>
  {:else}
    <ul class="uses">
      {#each idea.uses as use (use.use_id)}
        {@const missing = use.target_presence === "missing"}
        <li data-use={use.use_id}>
          <div class="use">
            {#if missing}
              <span class="target">{use.target_label}</span>
            {:else}
              <button
                type="button"
                class="target link"
                onclick={() => onopenuse(use)}
              >
                {use.target_label}
              </button>
            {/if}
            {#if use.target_presence !== "active"}
              <span class="note">
                {t(`ideas.detail.use_${use.target_presence}`)}
              </span>
            {/if}
            <SegmentedControl
              label={t("ideas.detail.use_state", { target: use.target_label })}
              options={useOptions}
              value={use.use_code}
              onchange={(code: UseCode) => onuse(idea.id, use.use_id, code)}
            />
          </div>
          <MenuButton
            label={t("ideas.detail.use_menu", { target: use.target_label })}
            items={[
              ...(missing
                ? []
                : [{ id: "open", label: t("ideas.detail.use_open") }]),
              {
                id: "detach",
                label: t("ideas.detail.use_detach"),
                danger: true,
                disabled: !writable,
                separatorBefore: !missing,
              },
            ]}
            onselect={(item: string) =>
              item === "open" ? onopenuse(use) : detach(use)}
          >
            <svg class="dots" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M6 12h.01M12 12h.01M18 12h.01" />
            </svg>
          </MenuButton>
        </li>
      {/each}
    </ul>
  {/if}
  <div class="foot">
    <Button
      variant="primary"
      label={t("ideas.detail.attach")}
      disabled={!writable}
      onclick={() => (attaching = true)}
    />
  </div>
</aside>

{#snippet cross()}×{/snippet}

{#snippet plus()}
  <svg class="plus" viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
{/snippet}

<AttachDialog
  bind:open={attaching}
  title={idea.title}
  {targets}
  onsubmit={attach}
/>
<TagNameDialog
  bind:open={naming}
  title={t("ideas.tag_name.create_title", {
    scope: scopeLabel(scopes, idea.scope_id),
  })}
  submitLabel={t("ideas.tag_name.create")}
  scope={scopeLabel(scopes, idea.scope_id)}
  onsubmit={createTag}
/>

<style>
  /* 360 px theo đặc tả của A26; cột đứng yên khi cuộn danh sách. */
  aside {
    position: sticky;
    inset-block-start: calc(var(--frame-height) + var(--space-2));
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--space-3);
    box-sizing: border-box;
    inline-size: calc(var(--space-8) * 5);
    max-block-size: calc(100vh - var(--frame-height) - var(--space-4));
    padding: var(--space-4) var(--space-3);
    overflow-y: auto;
    border-inline-start: var(--border-width) solid var(--color-line);
    background: var(--color-bg);
    overflow-wrap: anywhere;
  }

  /* Cột cuộn chứ không ép các khối con thấp lại. */
  aside > * {
    flex-shrink: 0;
  }

  .head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-2);
  }

  .title {
    min-inline-size: 0;
  }

  h2,
  h3,
  p,
  ul {
    margin: 0;
    padding: 0;
  }

  ul {
    list-style: none;
  }

  h2 {
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-heading);
  }

  h2:focus,
  h3:focus {
    outline: none;
  }

  h2:focus-visible,
  h3:focus-visible,
  textarea:focus-visible,
  .link:focus-visible,
  .tags button:focus-visible {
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

  .group {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }

  textarea {
    box-sizing: border-box;
    inline-size: 100%;
    padding: var(--space-2) var(--space-3);
    resize: vertical;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
  }

  textarea:read-only {
    background: transparent;
  }

  .suggest {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding: var(--space-2);
    border: var(--border-width) dashed var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .suggest span:first-child {
    flex-basis: 100%;
  }

  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .tags li {
    display: flex;
    align-items: center;
    min-block-size: var(--space-5);
    padding-inline: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    font-size: var(--font-size-label);
  }

  .tags button {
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

  .uses {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .uses li {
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

  .dots,
  .plus {
    display: block;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
  }

  .dots {
    stroke-width: 2.4;
  }

  .plus {
    stroke-width: 1.7;
  }

  .foot {
    display: flex;
    justify-content: flex-end;
  }
</style>
