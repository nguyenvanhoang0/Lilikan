<!-- Hộp «Tạo phiên bản» (phiếu P-B82, P-F46; A24 mục 2, A3 F12). Hai tên đều không bắt buộc nên Enter hay nút Tạo luôn gửi
     được. Hộp ở lại tới khi ghi xong; lỗi hiện ngay trong hộp (phiếu P-F95, ca 1). -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { DocVersionInfo } from "../../types/gen/DocVersionInfo";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import { versionLabel, versionName, versionNumber } from "./labels";
  import type { CreateProblem, VersionCreation } from "./live-versions.svelte";

  interface Props {
    open: boolean;
    // Kho không ghi được, kể cả khi đổi lúc hộp đang mở: hộp ở lại, chỉ không gửi được.
    readOnly: boolean;
    docTitle: string;
    // Bản được chép sang bản mới, và nó có phải bản đang viết không.
    source: DocVersionInfo;
    sourceWorking: boolean;
    // Tên của mốc đang đọc, khi chép một mốc chứ không phải bản mới nhất của `source`.
    markName?: string;
    // Số của phiên bản sắp tạo.
    nextNumber: number;
    // Bắt đầu một lượt tạo; mọi lần gửi lại của một lần mở hộp đi chung lượt đó.
    oncreate: () => VersionCreation;
  }

  let {
    open = $bindable(),
    readOnly,
    docTitle,
    source,
    sourceWorking,
    markName,
    nextNumber,
    oncreate,
  }: Props = $props();

  let name = $state("");
  let keptName = $state("");
  let sending = $state(false);
  let problem = $state.raw<CreateProblem | null>(null);
  // Bản được chép và số mới lúc gửi: tạo xong mà đổi tên lỗi thì danh sách đã có thêm bản mới.
  let sent = $state.raw<{
    readonly creation: VersionCreation;
    readonly source: DocVersionInfo;
    readonly nextNumber: number;
  } | null>(null);
  let root: HTMLDivElement;
  const copied = $derived(sent?.source ?? source);
  const next = $derived(
    t("versions.panel.version", { number: sent?.nextNumber ?? nextNumber }),
  );
  const kept = $derived(versionNumber(copied));
  const locked = $derived(problem?.resend === true);

  // Mỗi lần mở là một tên mới. `Dialog` đã đưa con trỏ vào ô đầu; đưa thêm lần nữa ở khung hình sau thì giật con trỏ
  // khỏi ô thứ hai.
  $effect(() => {
    if (!open) return;
    name = "";
    problem = null;
    sent = null;
    keptName = untrack(() => versionLabel(source));
  });

  askAboutForm({
    open: () => open && (sending || !readOnly),
    dirty: () => retyped(name) || retyped(keptName, versionLabel(copied)),
    sending: () => sending,
    discard: () => (open = false),
  });

  async function submit(): Promise<void> {
    if (!open || sending || readOnly) return;
    sent ??= { creation: oncreate(), source, nextNumber };
    const label = keptName.trim();
    sending = true;
    problem = await sent.creation.send(
      name.trim() || null,
      label === versionLabel(copied) ? undefined : label || null,
    );
    sending = false;
    if (!problem) {
      open = false;
      return;
    }
    // Ô đang gõ vừa bị khóa thì nơi kế tiếp là «Thử lại».
    await tick();
    if (root?.ownerDocument.activeElement?.matches("body, input:disabled"))
      root.querySelector<HTMLElement>("[data-submit] button")?.focus();
  }

  onMount(() => {
    // Chờ `Dialog` trả focus xong rồi mới báo, như `wiki-browse/ProfileDialog.svelte`.
    const onClose = () => {
      const creation = sent?.creation;
      globalThis.setTimeout(() => creation?.closed());
    };
    root.addEventListener("close", onClose, true);
    return () => root.removeEventListener("close", onClose, true);
  });

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    void submit();
  }
</script>

<div bind:this={root}>
  <Dialog bind:open title={t("versions.create.title")} busy={sending}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="content" {onkeydown}>
      <p class="crumb">{docTitle}</p>
      {#if markName !== undefined}
        <p>{t("versions.create.from", { name: markName })}</p>
      {:else if !sourceWorking}
        <p>{t("versions.create.shown", { version: versionName(copied) })}</p>
      {/if}
      <p>{t("versions.create.effect", { kept, next })}</p>
      <TextField
        label={t("versions.create.name", { next })}
        bind:value={name}
        disabled={locked}
        readonly={sending}
      />
      <TextField
        label={t("versions.create.kept_name", { kept })}
        bind:value={keptName}
        disabled={locked}
        readonly={sending}
      />
      {#if problem}<p class="problem" role="alert">{problem.message}</p>{/if}
    </div>
    {#snippet footer()}
      <Button
        label={t("versions.create.cancel")}
        disabled={sending}
        onclick={() => (open = false)}
      />
      <span data-submit>
        <Button
          variant="primary"
          label={t(
            problem ? "versions.create.retry" : "versions.create.submit",
          )}
          busy={sending}
          disabled={readOnly && !sending}
          onclick={() => void submit()}
        />
      </span>
    {/snippet}
  </Dialog>
</div>

<style>
  .content {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .problem {
    color: var(--color-error);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .crumb {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
