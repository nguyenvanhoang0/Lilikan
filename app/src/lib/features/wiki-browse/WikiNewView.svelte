<!-- Trang tạo hồ sơ (phiếu P-E05; A15 mục 1): mở như một tài liệu, không có nút tạo (chủ dự án chốt 23/12, P-B66).
     Hồ sơ ra đời khi nhấn Enter hoặc rời cụm ô; sang ô Thuộc về hay nhãn thì chưa, để gắn nhãn trước khi tạo. -->
<script lang="ts">
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { WikiTypeEntry } from "../../types/gen/WikiTypeEntry";
  import Button from "../../ui/basic/Button.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import { filterRows } from "./browse";
  import { guardRoute } from "../../shell/leave-guard";
  import {
    errorText,
    isWikiOff,
    profileHref,
    replaceWithProfile,
    publishProfile,
    scopeOf,
    session,
  } from "./live";
  import {
    findSameName,
    findUnusedShared,
    readScopes,
    type SameName,
    type ScopeChoices,
  } from "./new-profile";
  import NoticeBand from "./NoticeBand.svelte";
  import { PendingOp } from "../../bridge/pending-op";
  import TypeChecks from "./TypeChecks.svelte";

  let { params, onback }: FeatureViewProps = $props();

  // Phiếu P-E05: tra trùng tên sau 200 ms ngưng gõ.
  const LOOKUP_DELAY_MS = 200;

  const commands = appCommands();
  const { folder, view: browse } = session(commands);
  const readOnly = $derived(commands.readOnly());
  const ops = new PendingOp();

  let choices = $state.raw<ScopeChoices>();
  let loadError = $state.raw<unknown>();
  let attempt = $state(0);
  let typesAttempt = $state(0);
  let scope = $state("");
  let name = $state("");
  let types = $state.raw<readonly WikiTypeEntry[]>([]);
  let chosen = $state.raw<readonly string[]>([]);
  let wikiOff = $state(false);
  let same = $state.raw<SameName>();
  let composing = $state(false);
  // `unsure`: lượt tạo mất phản hồi. Ô vẫn khóa để lượt gửi lại đúng là lượt cũ.
  let phase = $state<"idle" | "sending" | "unsure" | "created">("idle");
  let failure = $state.raw<{ error: unknown; again: () => void }>();
  let discardOpen = $state(false);
  let proceed: () => void = () => undefined;
  // Tác giả đã chọn bỏ: lượt đi tiếp không hỏi lần nữa.
  let dropped = $state(false);

  let page: HTMLDivElement;
  let back: HTMLButtonElement;
  let group = $state<HTMLDivElement>();
  let input = $state<HTMLInputElement>();
  let left = false;
  onDestroy(() => (left = true));

  const title = $derived(name.trim());
  const locked = $derived(phase !== "idle" || readOnly);
  const typed = $derived(!readOnly && !wikiOff && !dropped && retyped(name));
  // Đổi màn thì hộp của trang này hỏi trước (`guardRoute`); cổng chung lo phần còn lại: đóng cửa sổ, đổi kho, lượt tạo
  // đang chờ hay chưa rõ kết quả (phiếu P-F95, ca 4b).
  askAboutForm({
    open: () => phase !== "created",
    dirty: () => typed,
    sending: () => phase === "sending",
    discard: () => (dropped = true),
  });
  const target = $derived(scopeOf(scope, scope === choices?.libraryId));

  $effect(() => {
    void attempt;
    let active = true;
    loadError = undefined;
    const shared = untrack(() => params.get("source") === "shared");
    readScopes(commands, shared).then(
      (read) => {
        if (!active) return;
        choices = read;
        scope = read.initial;
      },
      (error: unknown) => {
        if (active) loadError = error;
      },
    );
    return () => {
      active = false;
    };
  });

  $effect(() => input?.focus());

  // Nhãn và cờ Wiki theo phạm vi. Nhãn đã chọn mà phạm vi mới không có thì bỏ.
  $effect(() => {
    void typesAttempt;
    const scope_id = scope;
    if (!scope_id) return;
    const scopeTarget = target;
    let active = true;
    void commands.features
      .isEnabled(scopeTarget, "wiki.prof")
      .catch(() => true)
      .then((enabled) => {
        if (active) wikiOff = !enabled;
      });
    commands.wikiProfileList({ scope_id, limit: 1 }).then(
      (list) => {
        if (!active) return;
        types = (list.types ?? []).filter(({ hidden }) => !hidden);
        chosen = untrack(() => chosen).filter((code) =>
          types.some((type) => type.code === code),
        );
      },
      (error: unknown) => {
        if (active) failure = { error, again: () => typesAttempt++ };
      },
    );
    return () => {
      active = false;
    };
  });

  // Đổi tên hay Thuộc về thì câu báo cũ hết đúng; kết quả về trễ của tên cũ bị bỏ.
  $effect(() => {
    const text = title;
    const scope_id = scope;
    same = undefined;
    if (!text || !scope_id || composing || wikiOff) return;
    let active = true;
    const timer = globalThis.setTimeout(() => {
      findTaken(scope_id, text).then(
        (found) => {
          if (active && untrack(() => phase) === "idle") same = found;
        },
        // Lượt tra ngay trước khi tạo sẽ báo lỗi.
        () => undefined,
      );
    }, LOOKUP_DELAY_MS);
    return () => {
      active = false;
      globalThis.clearTimeout(timer);
    };
  });

  // Tên đã có ở phạm vi đang chọn, không thì ở Dùng chung mà Truyện chưa dùng.
  async function findTaken(
    scope_id: string,
    text: string,
  ): Promise<SameName | undefined> {
    const libraryId = choices?.libraryId ?? null;
    const taken = await findSameName(commands, scope_id, text);
    if (taken || libraryId === null || scope_id === libraryId) return taken;
    return findUnusedShared(commands, libraryId, text);
  }

  // Đang trùng tên thì chờ tác giả chọn ở dải báo.
  function settle(): void {
    if (same || phase !== "idle") return;
    void create(false);
  }

  async function create(evenIfSame: boolean): Promise<void> {
    if (!title || !scope || readOnly || wikiOff || composing) return;
    if (phase === "sending" || phase === "created") return;
    const resending = phase === "unsure";
    const request = { scope_id: scope, title, type_codes: [...chosen] };
    phase = "sending";
    failure = undefined;
    try {
      // Gửi lại thì không tra: hồ sơ của lượt trước có thể đã có và mang đúng tên này.
      if (!evenIfSame && !resending) {
        same = await findTaken(request.scope_id, request.title);
        if (same || left) {
          phase = "idle";
          return;
        }
      }
      const { profile_id } = await ops.run(JSON.stringify(request), (op_id) =>
        commands.wikiProfileCreate({ op_id, ...request }),
      );
      phase = "created";
      await tick();
      open(profile_id, createdText(request));
    } catch (error) {
      if (isWikiOff(error)) commands.features.invalidate(target);
      phase = ops.unsure ? "unsure" : "idle";
      failure = { error, again: () => void create(evenIfSame) };
    }
  }

  // Danh sách đang lọc mà không có hồ sơ mới thì thông báo ghi nơi chứa, để tác giả biết tìm ở đâu.
  function createdText(request: {
    scope_id: string;
    title: string;
    type_codes: string[];
  }): string {
    const place =
      choices?.options.find(({ value }) => value === request.scope_id)?.label ??
      "";
    const shared = request.scope_id === choices?.libraryId;
    const row = {
      id: "",
      shared,
      title: request.title,
      other_names: [],
      tags: [],
      types: request.type_codes,
      summary: "",
      updated_utc_ms: 0,
      source: shared
        ? { kind: "shared" as const }
        : { kind: "story" as const, title: place },
    };
    return filterRows([row], browse.view).length > 0
      ? t("wiki_browse.new.created", { title: request.title })
      : t("wiki_browse.new.created_in", { title: request.title, place });
  }

  // «Dùng hồ sơ đó trong Truyện này»: không tạo gì, thêm hồ sơ Dùng chung vào Truyện rồi mở nó.
  async function useShared(found: SameName): Promise<void> {
    if (readOnly || phase === "sending" || phase === "created") return;
    const story_id = scope;
    const place =
      choices?.options.find(({ value }) => value === story_id)?.label ?? "";
    phase = "sending";
    failure = undefined;
    try {
      await ops.run(`share:${found.id}:${story_id}`, (op_id) =>
        commands.wikiProfileShare({ op_id, profile_id: found.id, story_id }),
      );
      phase = "created";
      await tick();
      open(
        found.id,
        t("wiki_browse.toast.shared", { name: found.title, story: place }),
      );
    } catch (error) {
      if (isWikiOff(error)) commands.features.invalidate(target);
      phase = ops.unsure ? "unsure" : "idle";
      failure = { error, again: () => void useShared(found) };
    }
  }

  // Gọi sau một `tick`: cổng chờ lưu đã gỡ thì màn mới đổi được ngay trong lượt báo địa chỉ.
  function open(id: string, message: string): void {
    if (commands.vaultFolder() !== folder) return;
    void publishProfile(commands, id);
    showToast({ message });
    if (left) return;
    replaceWithProfile(id);
  }

  // Chọn hồ sơ đang có thay cho hồ sơ mới: tên vừa gõ không còn là chữ chưa lưu.
  async function openSame(id: string): Promise<void> {
    dropped = true;
    await tick();
    globalThis.location.hash = profileHref(id);
  }

  // Nơi vừa bấm chuột; bấm vào chữ của ô nhãn thì focus không cho biết đích.
  let pressed: Node | null = null;

  async function leaveFields(event: FocusEvent): Promise<void> {
    const next = (event.relatedTarget as Node | null) ?? pressed;
    pressed = null;
    // Đổi cửa sổ thì ô vẫn là phần tử đang chọn; ô bị gỡ thì không có nơi bấm nào.
    const switched = page.ownerDocument.activeElement === event.target;
    if (switched || composing || !next || group?.contains(next)) return;
    // Lối đi nơi khác: «Quay lại», hoặc nơi nhận focus ở ngoài trang.
    if (back.contains(next)) return;
    if (event.relatedTarget && !page.contains(next)) return;
    await tick();
    if (!left) settle();
  }

  onMount(() => {
    const view = page.ownerDocument.defaultView;
    if (!view) return;
    const onPress = (event: PointerEvent) => (pressed = event.target as Node);
    const onKey = () => (pressed = null);
    view.addEventListener("pointerdown", onPress, true);
    view.addEventListener("keydown", onKey, true);
    const unguard = guardRoute(
      view,
      () => phase === "idle" && !dropped && (typed || chosen.length > 0),
      (go) => {
        proceed = () => {
          dropped = true;
          // Hàm chờ của cổng chung phải gỡ xong trước khi địa chỉ đổi.
          void tick().then(go);
        };
        discardOpen = true;
      },
    );
    return () => {
      view.removeEventListener("pointerdown", onPress, true);
      view.removeEventListener("keydown", onKey, true);
      unguard();
    };
  });
</script>

{#snippet sameActions()}
  {#if same?.unused}
    <Button
      label={t("wiki_browse.new.shared_use")}
      disabled={locked || wikiOff}
      onclick={() => same && void useShared(same)}
    />
  {:else}
    <Button
      label={t("wiki_browse.new.same_open")}
      onclick={() => same && void openSame(same.id)}
    />
  {/if}
  <Button
    label={t("wiki_browse.new.same_create")}
    variant="primary"
    disabled={locked || wikiOff}
    onclick={() => void create(true)}
  />
{/snippet}

{#snippet retry()}
  <Button
    label={t("wiki_browse.retry")}
    onclick={() => {
      const again = failure?.again;
      failure = undefined;
      again?.();
    }}
  />
{/snippet}

<div class="page" bind:this={page}>
  <button class="back" type="button" bind:this={back} onclick={onback}>
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d="M19 12H5M11 6l-6 6 6 6" />
    </svg>
    {t("wiki_browse.profile.back")}
  </button>
  {#if readOnly}
    <ViewStateNotice state="read_only" onretry={() => undefined} />
  {/if}
  <h1>{t("wiki_browse.new.title")}</h1>
  {#if loadError}
    <ErrorState error={loadError} onretry={() => attempt++} />
  {:else if !choices}
    <LoadingState label={t("wiki_browse.new.loading")} />
  {:else}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="fields"
      bind:this={group}
      onfocusout={leaveFields}
      onkeydown={(event) => {
        if (event.key !== "Enter" || isComposing(event)) return;
        if (
          !(event.target as HTMLElement).matches("[data-name], [type=checkbox]")
        )
          return;
        event.preventDefault();
        settle();
      }}
    >
      <Dropdown
        label={t("wiki_browse.new.scope")}
        options={choices.options}
        bind:value={scope}
        disabled={locked}
      />
      <input
        class="name"
        type="text"
        data-name
        aria-label={t("wiki_browse.new.name")}
        placeholder={t("wiki_browse.new.name")}
        readonly={locked}
        bind:this={input}
        bind:value={name}
        oncompositionstart={() => (composing = true)}
        oncompositionend={() => (composing = false)}
      />
      {#if types.length > 0}
        <TypeChecks
          legend={t("wiki_browse.new.types")}
          {types}
          {chosen}
          disabled={locked}
          onchange={(codes: string[]) => (chosen = codes)}
        />
      {/if}
    </div>
    {#if wikiOff}
      <NoticeBand tone="warn" message={t("loi.module.off")} />
    {:else if same}
      <NoticeBand tone="warn" message={same.message} actions={sameActions} />
    {/if}
    {#if failure}
      <NoticeBand
        tone="error"
        message={errorText(failure.error)}
        actions={retry}
      />
    {/if}
    <p class="hint" role="status">
      {phase === "sending"
        ? t("wiki_browse.new.sending")
        : same || wikiOff || readOnly
          ? ""
          : t("wiki_browse.new.hint")}
    </p>
  {/if}
</div>

<Dialog bind:open={discardOpen} title={t("wiki_browse.new.discard_title")}>
  <p class="discard">{t("wiki_browse.new.discard_body")}</p>
  {#snippet footer()}
    <Button
      label={t("wiki_browse.new.discard_stay")}
      onclick={() => (discardOpen = false)}
    />
    <Button
      label={t("wiki_browse.new.discard_confirm")}
      variant="primary"
      onclick={() => {
        discardOpen = false;
        proceed();
      }}
    />
  {/snippet}
</Dialog>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    box-sizing: border-box;
    max-inline-size: var(--content-max-width);
    padding: var(--space-5) var(--space-6) var(--space-7);
  }

  .back {
    display: inline-flex;
    align-items: center;
    align-self: start;
    gap: var(--space-2);
    min-block-size: var(--control-height);
    padding: 0;
    border: 0;
    background: none;
    color: var(--color-text-muted);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    cursor: pointer;
  }

  svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  h1 {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }

  .fields {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: var(--space-4);
  }

  .fields > :global(:first-child) {
    align-self: start;
    max-inline-size: 100%;
  }

  .name {
    box-sizing: border-box;
    inline-size: 100%;
    padding: var(--space-2) 0;
    border: 0;
    border-block-end: var(--border-width) solid var(--color-line);
    background: transparent;
    color: var(--color-text);
    font-family: var(--font-writing);
    font-size: var(--font-size-writing);
    line-height: var(--line-height-writing);
  }

  .name:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .hint,
  .discard {
    margin: 0;
  }

  .hint {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
