<!--
  Hộp «Ghi ý» (phiếu P-F11): mở từ trang Ý tưởng, hoặc bằng phím ở mọi màn ngoài Soạn thảo. Esc và × giữ chữ cho lần
  mở sau, «Hủy» thì bỏ.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { ScopeTarget } from "../../types/gen/ScopeTarget";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import type { Captured } from "../../workspace/idea-capture.svelte";
  import { answered, message } from "../../workspace/idea-writes";
  import { captureDesk, readScopes } from "./capture-desk.svelte";

  interface Props {
    // Thiếu thì ở nguyên trang và báo bằng thông báo.
    onsaved?: (saved: Captured) => void;
  }

  let { onsaved }: Props = $props();

  const id = $props.id();
  const api = appCommands();
  const desk = captureDesk(api);
  const { capture } = desk;

  interface Choice {
    readonly value: string;
    readonly label: string;
    readonly target: ScopeTarget;
  }

  let open = $state(false);
  let left = $state(false);
  let choices = $state.raw<readonly Choice[]>([]);
  let field = $state<HTMLTextAreaElement>();
  // Lượt mở mới nhất; đóng hộp hay đổi màn thì lượt đang đọc bỏ.
  let turn = 0;

  $effect(() => {
    if (!open) return;
    capture.visible += 1;
    return () => {
      capture.visible -= 1;
    };
  });

  // Cổng đóng cửa sổ cũng ghi được chữ trong hộp: chữ đã vào kho thì hộp không còn việc.
  $effect(() => {
    void desk.version;
    untrack(() => {
      if (capture.text === "") open = false;
    });
  });

  // `scope`: Truyện của trang đang đứng, rỗng thì là phạm vi trang Ý tưởng đang lọc, rồi Thư viện. Chữ dở thì giữ nơi
  // chứa của nó.
  export async function show(scope: string): Promise<void> {
    if (open) return;
    if (api.readOnly()) {
      showToast({ message: t("loi.vault.read_only") });
      return;
    }
    const current = ++turn;
    try {
      const { library, stories } = await answered(readScopes(api));
      const all: Choice[] = [
        ...(library
          ? [
              {
                value: library,
                label: t("ideas.live.library"),
                target: { kind: "library", id: library } as const,
              },
            ]
          : []),
        ...stories.map(({ story_id, title }) => ({
          value: story_id,
          label: title || t("library.story.untitled"),
          target: { kind: "story", id: story_id } as const,
        })),
      ];
      capture.aim(undefined);
      const kept = capture.text === "" ? undefined : capture.place?.scope_id;
      const wanted =
        all.find(({ value }) => value === kept) ??
        all.find(({ value }) => value === (scope || desk.scope || library)) ??
        all[0];
      if (!wanted) return;
      const enabled = await answered(
        api.features.isEnabled(wanted.target, "idea.quick"),
      );
      if (current !== turn || globalThis.document.querySelector("dialog[open]"))
        return;
      if (!enabled) {
        showToast({ message: t("ideas.capture.off", { scope: wanted.label }) });
        return;
      }
      choices = all;
      aim(wanted.value);
      left = capture.text.trim() !== "";
      open = true;
    } catch (cause) {
      if (current === turn) showToast({ message: message(cause) });
    }
  }

  // Đổi màn: đóng hộp, chữ giữ như Esc.
  export function close(): void {
    turn += 1;
    open = false;
  }

  function aim(value: string): void {
    const choice = choices.find((each) => each.value === value);
    if (choice) capture.aim({ scope_id: value, scope_label: choice.label });
  }

  async function save(): Promise<void> {
    if (capture.sending || capture.text.trim() === "") return;
    const saved = await capture.save();
    if (!saved) return;
    if (onsaved) onsaved(saved);
    else
      showToast({
        message: t("ideas.capture.saved", {
          scope: saved.place?.scope_label ?? t("ideas.live.library"),
        }),
      });
  }

  function onkeydown(event: KeyboardEvent): void {
    // Đang ghép chữ thì Windows báo `key` là «Process».
    const enter = event.key === "Enter" || event.code === "Enter";
    if (!enter || !event.ctrlKey || event.altKey || event.metaKey) return;
    event.preventDefault();
    if (event.repeat) return;
    if (!event.isComposing) {
      void save();
      return;
    }
    // Bỏ focus để bộ gõ chốt chữ vào ô trước khi lưu.
    field?.blur();
    globalThis.setTimeout(() => {
      field?.focus();
      void save();
    }, 0);
  }

  function drop(): void {
    if (capture.cancel()) open = false;
  }
</script>

<!-- Vỏ app luôn mang hộp này: chưa mở lần nào thì không dựng gì. -->
{#if choices.length > 0}
  <Dialog bind:open title={t("ideas.list.capture")} busy={capture.sending}>
    <div class="form">
      {#if left}<p id={`${id}-left`}>{t("ideas.capture.left")}</p>{/if}
      <label>
        {t("ideas.detail.body")}<textarea
          rows="5"
          bind:this={field}
          bind:value={() => capture.text, (value) => capture.input(value)}
          readonly={capture.sending}
          aria-describedby={left ? `${id}-left` : undefined}
          {onkeydown}></textarea>
      </label>
      <Dropdown
        label={t("ideas.live.scope")}
        value={capture.place?.scope_id ?? ""}
        options={choices}
        disabled={capture.sending || capture.uncertain}
        onchange={aim}
      />
      {#if capture.error}<p role="alert">{capture.error}</p>{/if}
    </div>
    {#snippet footer()}
      <Button
        label={t("ideas.live.cancel")}
        disabled={capture.sending}
        onclick={drop}
      />
      <Button
        label={t(capture.error ? "ideas.live.retry" : "ideas.list.capture")}
        variant="primary"
        disabled={!capture.text.trim() || api.readOnly()}
        busy={capture.sending}
        onclick={() => void save()}
      />
    {/snippet}
  </Dialog>
{/if}

<style>
  .form {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-3);
  }

  p {
    margin: 0;
  }

  label {
    inline-size: 100%;
  }

  textarea {
    display: block;
    box-sizing: border-box;
    inline-size: 100%;
    padding: var(--space-2);
    font: inherit;
    color: inherit;
    background: var(--color-paper);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    resize: vertical;
  }
</style>
