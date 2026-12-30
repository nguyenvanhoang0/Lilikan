<!-- Bộ chọn hồ sơ, để trích dẫn hoặc để điền trường tham chiếu. Đang ghép chữ Telex, VNI thì chưa lọc và Enter thuộc bộ gõ. -->
<script lang="ts" generics="Profile extends PickableProfile">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import type { PickableProfile } from "./profile";

  interface Props {
    open: boolean;
    // Đã qua t(); bỏ trống thì là hộp trích dẫn.
    title?: string;
    profiles: readonly Profile[];
    typeNames?: (profile: Profile) => string;
    // Chữ đã gõ sẵn trong ô tìm khi mở.
    initialQuery?: string;
    onpick: (profile: Profile) => void;
  }

  let {
    open = $bindable(),
    title = t("wiki_edit.pick.title"),
    profiles,
    typeNames = () => "",
    initialQuery = "",
    onpick,
  }: Props = $props();

  let host = $state<HTMLElement>();
  let text = $state("");
  // Chữ đang dùng để lọc: chỉ theo ô nhập khi bộ gõ đã chốt vần.
  let query = $state("");
  let composing = false;

  const visible = $derived.by(() => {
    const needle = foldVi(query.trim());
    return profiles.filter(({ title: main, other_names }) =>
      [main, ...other_names].some((name) => foldVi(name).includes(needle)),
    );
  });

  $effect(() => {
    if (!open) return;
    text = query = untrack(() => initialQuery);
    // Dialog đặt focus vào nút đóng trước; người mở bộ chọn cần gõ ngay.
    void tick().then(() => host?.querySelector("input")?.focus());
  });

  function pick(profile: Profile | undefined): void {
    if (!profile) return;
    open = false;
    onpick(profile);
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    if (!(event.target instanceof HTMLInputElement)) return;
    event.preventDefault();
    pick(visible[0]);
  }
</script>

<Dialog bind:open {title} size="medium">
  <!-- Nghe phím và lượt ghép chữ nổi lên từ ô tìm; bản thân khung không nhận focus. -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    role="search"
    bind:this={host}
    onkeydown={onKeydown}
    oncompositionstart={() => (composing = true)}
    oncompositionend={() => {
      composing = false;
      query = text;
    }}
  >
    <TextField
      label={t("wiki_edit.pick.search")}
      bind:value={text}
      oninput={(value: string) => {
        if (!composing) query = value;
      }}
    />
  </div>
  {#if visible.length > 0}
    <ul aria-label={t("wiki_edit.pick.list")}>
      {#each visible as profile (profile.id)}
        <li>
          <button type="button" onclick={() => pick(profile)}>
            <span>{profile.title}</span>
            <small>{typeNames(profile)}</small>
          </button>
        </li>
      {/each}
    </ul>
  {:else}
    <p role="status">{t("wiki_edit.pick.empty")}</p>
  {/if}
</Dialog>

<style>
  ul {
    max-block-size: calc(var(--space-8) * 4);
    margin: var(--space-3) 0 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  button {
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
    inline-size: 100%;
    min-block-size: var(--control-height);
    padding: var(--space-1) var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  button:hover {
    background: var(--color-selected);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  small,
  p {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }
</style>
