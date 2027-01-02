<!-- «Viết từ ý này» (phiếu P-F38): bản thảo mới có sẵn chữ của ý, mở ở Soạn thảo với con trỏ ở cuối. Ý dùng chung mà
     không lọc theo Truyện nào thì hỏi nơi viết trước. -->
<script lang="ts">
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { IdeaDetail } from "../../types/gen/IdeaDetail";
  import type { IdeaDraftCreateRes } from "../../types/gen/IdeaDraftCreateRes";
  import type { IdeaUsingStory } from "../../types/gen/IdeaUsingStory";
  import type { LibraryId } from "../../types/gen/LibraryId";
  import type { StoryId } from "../../types/gen/StoryId";
  import Button from "../../ui/basic/Button.svelte";
  import StoryDialog from "../../ui/overlay/StoryDialog.svelte";
  import { requestCaretAtEnd } from "../../workspace/caret-request";
  import { answered, message } from "./idea-editor.svelte";
  import type { IdeaScope } from "./ideas";
  import ChangeProblem from "./ChangeProblem.svelte";
  import { draftPlaces } from "./draft-places";
  import { storyName } from "./labels";
  import { PendingOp } from "../../bridge/pending-op";
  import { noteOff } from "./undo";

  interface Props {
    idea: IdeaDetail;
    title: string;
    usedIn: readonly IdeaUsingStory[];
    // Phạm vi đang lọc ở danh sách; trống là mọi nơi.
    filter: string;
    library: LibraryId | null;
    writable: boolean;
    // Nơi nhận duy nhất đang tắt Ý tưởng: nút và mục ở ⋯ mờ kèm câu này.
    refusal: string;
    // Đang tạo: trang khóa ô nội dung, để chữ trong bản thảo đúng là chữ của ý.
    busy: boolean;
    // Chốt và lưu chữ đang gõ của ý; không lưu được thì trang đã tự báo.
    settle: () => Promise<boolean>;
  }

  let {
    idea,
    title,
    usedIn,
    filter,
    library,
    writable,
    refusal = $bindable(),
    busy = $bindable(),
    settle,
  }: Props = $props();

  const api = appCommands();
  const pending = new PendingOp();
  let picking = $state(false);
  // Lượt viết ngay bị từ chối: báo dưới nút, như các lượt khác của cột (phiếu P-F45, hàng 2). Lỗi ở hộp chọn nơi thì
  // hộp tự báo.
  let failure = $state.raw<{ problem: string; scope: string }>();
  let starting = false;
  // Đổi khi lõi vừa báo tắt, để hỏi lại công tắc.
  let checked = $state(0);

  const places = $derived(draftPlaces(idea.scope_id, usedIn, filter));

  const isOn = (scope: string): Promise<boolean> =>
    api.features.isEnabled(
      scope === library
        ? { kind: "library", id: scope as LibraryId }
        : { kind: "story", id: scope as StoryId },
      "idea.quick",
    );

  $effect(() => {
    void checked;
    refusal = "";
    const [only] = places;
    // Nơi chứa ý đã có câu riêng ở đầu cột.
    if (places.length > 1 || !only || only === idea.scope_id) return;
    let live = true;
    void isOn(only)
      .catch(() => true)
      .then((on) => {
        if (live && !on) refusal = t("ideas.stories.off");
      });
    return () => {
      live = false;
      refusal = "";
    };
  });

  async function rows() {
    const names = new Map(
      usedIn.map((story) => [story.id, storyName(story.title)]),
    );
    return Promise.all(
      places.map(async (id) => {
        const label = names.get(id) ?? t("ideas.live.library");
        if (await isOn(id)) return { id, label };
        const off = names.has(id)
          ? "ideas.stories.off"
          : "ideas.places.off_library";
        return { id, label, reason: t(off) };
      }),
    );
  }

  function create(scope_id: string): Promise<IdeaDraftCreateRes> {
    const { id: idea_id, revision_id } = idea;
    // Ý đã sửa sau lượt mất phản hồi thì bấm lại là ý định mới, không nhận bản thảo mang chữ cũ.
    return pending.run(`${revision_id}:${scope_id}`, (op_id) =>
      answered(api.ideaDraftCreate({ op_id, idea_id, scope_id })),
    );
  }

  // Không import `app/router`: router chờ sổ đăng ký, còn sổ đăng ký nạp chính màn này.
  function open({ context_id, doc_id }: IdeaDraftCreateRes): void {
    requestCaretAtEnd({ context_id, doc_id });
    const place = [context_id, doc_id].map(encodeURIComponent).join("/");
    globalThis.location.hash = `#/studio/${place}`;
  }

  function failed(error: unknown): void {
    noteOff(api, error);
    checked += 1;
  }

  async function write(scope: string): Promise<void> {
    busy = true;
    try {
      const made = await create(scope);
      failure = undefined;
      open(made);
    } catch (error) {
      failed(error);
      failure = { problem: message(error), scope };
    } finally {
      busy = false;
    }
  }

  async function submit({ id }: IdeaScope): Promise<string | (() => void)> {
    try {
      const made = await create(id);
      return () => open(made);
    } catch (error) {
      failed(error);
      return message(error);
    }
  }

  export async function start(): Promise<void> {
    if (starting || !writable || refusal) return;
    starting = true;
    try {
      if (!(await settle())) return;
      if (places.length > 1) picking = true;
      else await write(places[0] ?? idea.scope_id);
    } finally {
      starting = false;
    }
  }
</script>

<div class="draft" data-idea-draft>
  <Button
    label={t("ideas.draft.open")}
    disabled={!writable || refusal !== ""}
    onclick={() => void start()}
  />
  {#if refusal}<small>{refusal}</small>{/if}
</div>
{#if failure}
  {@const { problem, scope } = failure}
  <ChangeProblem
    title={t("ideas.draft.failed")}
    {problem}
    {busy}
    disabled={!writable || refusal !== ""}
    onretry={() => void write(scope)}
  />
{/if}

<StoryDialog
  bind:open={picking}
  title={t("ideas.draft.open")}
  crumb={t("ideas.attach.crumb", { title })}
  hint={t("ideas.draft.hint")}
  submitLabel={t("ideas.draft.submit")}
  labels={{
    search: t("ideas.places.search"),
    list: t("ideas.places.label"),
    loading: t("ideas.places.loading"),
    empty: t("ideas.places.no_match"),
    noMatch: t("ideas.places.no_match"),
    cancel: t("ideas.attach.cancel"),
    retry: t("ideas.live.retry"),
  }}
  load={rows}
  onsubmit={submit}
  formatError={message}
/>

<style>
  .draft {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
</style>
