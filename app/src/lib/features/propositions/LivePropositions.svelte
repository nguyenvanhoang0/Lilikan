<!-- Nối tab Mệnh đề với lõi (phiếu P-E42): đọc lại sau mỗi lượt ghi, gửi lại cùng `op_id`, Hoàn tác đúng một thao tác bằng
     lệnh ngược. Bảng, nhãn và gợi ý đều của lõi. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import {
    dismissToast,
    showToast,
    type ToastRequest,
  } from "../../shell/toast";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import type { ContextId } from "../../types/gen/ContextId";
  import type { OpId } from "../../types/gen/OpId";
  import type { PropClosingRecord } from "../../types/gen/PropClosingRecord";
  import type { StoryId } from "../../types/gen/StoryId";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import { answered, mayBeWritten, message } from "../../workspace/idea-writes";
  import { studioIfOpen } from "../../workspace/studio-context";
  import {
    caretParagraph,
    readBoard,
    readDetail,
    readReopens,
    readStanding,
    sceneAtCaret,
    type KnownReopens,
    type Opened,
  } from "./live";
  import {
    closingPlaceOf,
    isLost,
    movedTo,
    placeOf,
    suggestionOf,
  } from "./live-map";
  import { closingPlaceLabel, finalText, placeLabel } from "./labels";
  import { duplicateOf, liveWrites } from "./live-writes";
  import PropositionsTab from "./PropositionsTab.svelte";
  import { rememberedView, rememberView } from "./view-memory";
  import {
    DuplicateQuestion,
    finalsWith,
    isBeforeStart,
    NO_FILTERS,
    READER,
    type Board,
    type ClosingKind,
    type ClosingOptions,
    type ClosingPlace,
    type ClosingSuggestion,
    type Filters,
    type FocusReturn,
    type ListView,
    type LiveActions,
    type PropositionFields,
    type PropositionView,
    type ReopenReason,
  } from "./propositions";

  interface Props {
    story: string | null;
    // Tab đang hiện. Tab ẩn vẫn sống, nên mỗi lần hiện lại thì đọc lại con trỏ và cả bảng.
    shown: boolean;
    initialId: string | null;
  }

  let { story, shown, initialId }: Props = $props();

  const app = appCommands();
  const studio = studioIfOpen();

  let opened = $state.raw<Opened>();
  let detail = $state.raw<PropositionView | null>(null);
  let standing = $state.raw<ReadonlySet<string>>(new Set());
  let reopens = $state.raw<ReadonlyMap<string, readonly ReopenReason[]>>(
    new Map(),
  );
  let savedView = $state.raw<ListView | null>(null);
  let tab = $state<FocusReturn>();
  let error = $state("");
  let off = $state(false);
  let openId: string | null = null;
  let filters: Filters = NO_FILTERS;
  let reads = 0;
  let alive = true;
  let undoToast: ToastRequest | undefined;

  const situation = $derived(
    off
      ? "off"
      : opened === undefined
        ? "loading"
        : app.readOnly()
          ? "read_only"
          : "normal",
  );
  const byChapter = $derived(opened?.byChapter ?? false);
  const board = $derived.by<Board>(() => {
    if (!opened)
      return { people: [], scenes: [], profiles: [], propositions: [] };
    const now = detail;
    return {
      ...opened.board,
      standing,
      propositions: opened.board.propositions.map((row) =>
        row.proposition_id === now?.proposition_id
          ? now
          : { ...row, reopen: reopens.get(row.proposition_id) },
      ),
    };
  });

  // Chương của khung vừa viết, khi khung đó thuộc đúng Truyện của tab.
  const writingChapter = $derived.by<ChapterId | null>(() => {
    const place = studio?.homeOf(studio.target).place;
    return place?.kind === "chapter" && place.story_id === story
      ? place.chapter_id
      : null;
  });
  // Cảnh có con trỏ, xét lại mỗi lần tab hiện ra.
  let caretScene = $state("");
  const contextId = $derived(opened?.context_id);
  $effect(() => {
    if (!shown || !writingChapter || !contextId) return;
    const [context_id, chapter] = [contextId, writingChapter];
    return untrack(() => {
      caretScene = "";
      const caret = studio?.editor ? caretParagraph(studio.editor) : null;
      if (!studio || !caret) return;
      let stale = false;
      void sceneAtCaret(
        app,
        context_id,
        chapter,
        studio.target.doc_id,
        caret,
      ).then(
        (scene) => {
          if (!stale) caretScene = scene ?? "";
        },
        // Không đọc được thì chỗ chọn sẵn là chỗ đầu của Chương.
        () => undefined,
      );
      return () => {
        stale = true;
      };
    });
  });

  // «Tính tới»: mở từ Soạn thảo thì mặc định Chương đang viết, mở từ nơi khác thì cuối truyện.
  let pickedReading = $state<ChapterId | null>();
  const readingChapter = $derived(
    pickedReading === undefined ? writingChapter : pickedReading,
  );
  const at = $derived(
    readingChapter && { chapter_id: readingChapter, scene_id: null },
  );
  const reading = $derived.by(() => {
    const index =
      opened?.chapters.findIndex(
        ({ chapter_id }) => chapter_id === readingChapter,
      ) ?? -1;
    return index < 0 ? "" : String(index + 1);
  });

  // Chỗ chọn sẵn khi thêm mệnh đề: cảnh có con trỏ, không thì chỗ đầu của Chương đang viết.
  const startPlace = $derived.by(() => {
    if (!opened) return "";
    const index = opened.chapters.findIndex(
      ({ chapter_id }) => chapter_id === writingChapter,
    );
    const { scenes } = opened.board;
    return (
      scenes.find(({ scene_id }) => scene_id === caretScene) ??
      scenes.find(({ chapter_no }) => chapter_no === index + 1 && index >= 0) ??
      scenes.at(-1)
    )?.scene_id;
  });

  function current(): Opened {
    if (!opened) throw new Error("Propositions are not loaded");
    return opened;
  }

  function noticeOff(cause: unknown): void {
    if (!isAppError(cause) || cause.code !== "module.off") return;
    off = true;
    if (story !== null)
      app.features.invalidate({ kind: "story", id: story as StoryId });
  }

  // Lượt đọc cũ về sau thì bỏ. Đọc lỗi giữ nguyên bảng đang hiện, kèm Thử lại.
  async function load(): Promise<void> {
    if (story === null) return;
    const read = ++reads;
    for (const id of touched.splice(0)) knownReopens.read.delete(id);
    try {
      const next = await readBoard(app, story as StoryId, openId, at);
      if (!savedView) {
        savedView = viewOf(story, next);
        // Câu lọc đã nhớ phải có ngay ở lượt đọc này, vì `onfilter` chỉ đọc lại khi vai hay người đổi.
        filters = savedView.filters;
      }
      const [view, matched] = await Promise.all([
        openId === null ? null : readDetail(app, next, openId),
        readStanding(app, next, filters, at),
      ]);
      if (read !== reads) return;
      opened = next;
      detail = view;
      standing = matched;
      off = !next.enabled;
      error = "";
      void markReopens(next, read);
    } catch (cause) {
      if (read !== reads) return;
      noticeOff(cause);
      error = t("propositions.read_failed", { reason: message(cause) });
    }
  }

  function viewOf(storyId: string, { chapters, board }: Opened): ListView {
    const saved = rememberedView(storyId, chapters);
    if (!saved) return { filters, sort: "created", group: "none" };
    const { person } = saved.filters;
    const known =
      person === READER || board.people.some(({ id }) => id === person);
    // Hồ sơ không còn thì bỏ cả vai, vì «biết đúng», «tin sai» phải có người.
    return known
      ? saved
      : { ...saved, filters: { ...saved.filters, person: "", role: "any" } };
  }

  // Điểm đóng đã đọc từ lúc tab hiện ra, và mệnh đề vừa có lượt ghi điểm đóng nên phải đọc lại.
  const knownReopens: KnownReopens = { places: "", read: new Map() };
  const touched: string[] = [];

  // Dấu «Cần mở lại» tới sau danh sách; đọc lỗi thì giữ dấu cũ, lượt đọc sau thử lại.
  async function markReopens(next: Opened, read: number): Promise<void> {
    const found = await readReopens(
      app,
      next,
      knownReopens,
      () => read !== reads,
    ).catch(() => null);
    if (found && read === reads) reopens = found;
  }

  // Đọc mỗi lần tab hiện ra, và mỗi khi đổi chỗ đang tính tới.
  $effect(() => {
    if (shown) untrack(() => knownReopens.read.clear());
  });
  $effect(() => {
    void readingChapter;
    if (shown) untrack(() => void load());
  });

  onMount(() => {
    return () => {
      alive = false;
      reads += 1;
      if (undoToast) dismissToast(undoToast);
    };
  });

  function onopened(id: string | null): void {
    if (openId === id) return;
    openId = id;
    detail = null;
    if (opened) void load();
  }

  function onfilter(next: Filters): void {
    const before = filters;
    filters = next;
    if (opened && (before.role !== next.role || before.person !== next.person))
      void load();
  }

  // ---------- ghi ----------

  // Lượt của hộp đang mở còn chưa rõ kết quả: gửi lại đúng nội dung đó thì dùng lại `op_id` (MHT-06).
  let unsure: { readonly content: string; readonly op: OpId } | undefined;

  async function send<T>(
    content: unknown,
    run: (op: OpId) => Promise<T>,
  ): Promise<T> {
    const key = JSON.stringify(content);
    const again = unsure?.content === key;
    const op = again && unsure ? unsure.op : newOpId();
    try {
      const result = await answered(run(op));
      unsure = undefined;
      return result;
    } catch (cause) {
      unsure = mayBeWritten(cause, again) ? { content: key, op } : undefined;
      noticeOff(cause);
      throw cause;
    }
  }

  function notify(request: ToastRequest): void {
    // Ghi xong sau khi đã rời màn thì vẫn báo, đúng một lần.
    undoToast = showToast(request);
  }

  // Hoàn tác đúng một thao tác; thông báo sau thay thông báo trước. Lỗi thử lại được thì giữ nút, gửi lại cùng `op_id`.
  // `focus` là chỗ nhận focus khi nút của nó đã mất theo lượt Hoàn tác.
  function undoable(
    text: string,
    undo: (op: OpId) => Promise<unknown>,
    {
      focus = "heading",
      undone = t("propositions.toast.undone"),
    }: { focus?: "closing" | "heading"; undone?: string } = {},
  ): void {
    const op = newOpId();
    const onundo = (): void => {
      void answered(undo(op))
        .then(
          () => notify({ message: undone }),
          (cause: unknown) => {
            noticeOff(cause);
            notify({
              message: message(cause),
              ...(isAppError(cause) && cause.retry ? { onundo } : {}),
            });
          },
        )
        .then(() => (alive ? load() : undefined))
        .then(() => (alive ? tab?.returnFocus(focus) : undefined));
    };
    notify({ message: text, onundo });
  }

  // Lý do của màn, thay cho câu lỗi chung của lõi.
  class Refusal extends Error {}
  const reasonOf = (cause: unknown): string =>
    cause instanceof Refusal ? cause.message : message(cause);

  // Việc bấm thẳng trên trang, không có hộp để giữ lỗi: báo ở thông báo, kèm Thử lại cùng `op_id`.
  async function act<T>(
    run: (op: OpId) => Promise<T>,
    done: (result: T) => void,
    op = newOpId(),
  ): Promise<void> {
    try {
      done(await answered(run(op)));
    } catch (cause) {
      noticeOff(cause);
      notify({
        message: reasonOf(cause),
        ...(isAppError(cause) && cause.retry
          ? {
              viewLabel: t("ui.basic.error_state.retry"),
              onview: () => void act(run, done, op),
            }
          : {}),
      });
    }
    if (alive) await load();
  }

  const keyOf = (
    id: string,
  ): { context_id: ContextId; proposition_id: string } => ({
    context_id: current().context_id,
    proposition_id: id,
  });

  function placeName(sceneId: string | undefined): string {
    const scene = board.scenes.find(({ scene_id }) => scene_id === sceneId);
    return placeLabel(scene ?? null, byChapter);
  }

  const turnPlace = (turnId: string): string =>
    placeName(
      detail?.turns.find(({ turn_id }) => turn_id === turnId)?.scene_id,
    );

  // Chỗ không còn thì để lõi từ chối bằng câu lỗi của nó.
  const sentPlace = (sceneId: string) =>
    placeOf(sceneId, current().chapters) ?? {
      before_story: false,
      chapter_id: null,
      scene_id: null,
    };

  async function create(fields: PropositionFields): Promise<string> {
    const { context_id } = current();
    let sent: string | undefined;
    const { proposition_id } = await send(fields, (op_id) => {
      sent = op_id;
      return app.propCreate({
        op_id,
        context_id,
        question: fields.question,
        note: fields.note ?? "",
        start: sentPlace(fields.start_scene_id),
        answers: fields.answers.map(({ text, is_final, profile_id }) => ({
          ...(profile_id === undefined ? { text } : { profile_id }),
          is_final,
        })),
        participants: [
          ...fields.participants.map((profile_id) => ({
            profile_id,
            role: "witness" as const,
          })),
          ...fields.subjects.map((profile_id) => ({
            profile_id,
            role: "subject" as const,
          })),
        ],
        first_turn: null,
      });
    }).catch(async (cause: unknown) => {
      const same = duplicateOf(cause, sent);
      if (same === null) throw cause;
      await load();
      throw new DuplicateQuestion(same);
    });
    undoable(
      t("propositions.toast.created", { question: fields.question }),
      (op_id) => app.propArchive({ op_id, context_id, proposition_id }),
    );
    openId = proposition_id;
    await load();
    return proposition_id;
  }

  function removeTurn(id: string, turn_id: string): Promise<void> {
    const target = keyOf(id);
    const place = turnPlace(turn_id);
    return act(
      (op_id) => app.propTurnRemove({ op_id, ...target, turn_id }),
      ({ turn }) => {
        // Trống khi lượt đã được xóa từ trước: không còn gì để đặt lại.
        if (turn)
          undoable(t("propositions.toast.turn_removed", { place }), (op_id) =>
            app.propTurnRestore({ op_id, ...target, turn }),
          );
      },
    );
  }

  // Bấm nhanh nhiều công tắc: gửi lần lượt để bảng theo lần bấm cuối.
  let switching: Promise<void> = Promise.resolve();
  function switchTurn(id: string, turn_id: string, on: boolean): void {
    const target = keyOf(id);
    const place = turnPlace(turn_id);
    switching = switching.then(() =>
      act(
        (op_id) =>
          app.propTurnHiddenSet({ op_id, ...target, turn_id, hidden: !on }),
        () =>
          undoable(
            t(`propositions.toast.turn_${on ? "on" : "off"}`, { place }),
            (op_id) =>
              app.propTurnHiddenSet({ op_id, ...target, turn_id, hidden: on }),
          ),
      ),
    );
  }

  // Bấm nhanh hai ô: lượt sau tính trên tập của lượt trước, nên gửi lần lượt như công tắc.
  function setFinal(id: string, answerId: string, final: boolean): void {
    const target = keyOf(id);
    switching = switching.then(async () => {
      const answers = detail?.answers ?? [];
      const before = answers.flatMap(({ answer_id, is_final }) =>
        is_final ? [answer_id] : [],
      );
      const answer_ids = [...finalsWith(answers, answerId, final)];
      await act(
        (op_id) => app.propAnswerFinalSet({ op_id, ...target, answer_ids }),
        () =>
          undoable(finalText(answers, answer_ids), (op_id) =>
            app.propAnswerFinalSet({ op_id, ...target, answer_ids: before }),
          ),
      );
    });
  }

  async function archive(id: string): Promise<boolean> {
    const target = keyOf(id);
    const question =
      board.propositions.find(({ proposition_id }) => proposition_id === id)
        ?.question ?? "";
    let archived = false;
    await act(
      (op_id) => app.propArchive({ op_id, ...target }),
      () => {
        archived = true;
        undoable(t("propositions.toast.archived", { question }), (op_id) =>
          app.propRestore({ op_id, ...target }),
        );
      },
    );
    return archived;
  }

  // Chỗ của cảnh đọc lúc bấm, vì bài có thể vừa đổi từ khi màn này đọc.
  async function openScene(sceneId: string): Promise<void> {
    const { chapters, context_id } = current();
    const at = placeOf(sceneId, chapters);
    if (!studio || story === null || !at?.chapter_id) return;
    const { chapter_id, scene_id } = at;
    const back = t("propositions.back_from_scene");
    try {
      if (scene_id !== null) {
        const { scenes } = await app.tlChapterScenesGet({
          context_id,
          chapter_id,
        });
        const part = scenes
          .find((scene) => scene.scene_id === scene_id)
          ?.parts.find(({ place }) => place !== null);
        if (part) {
          const doc = { context_id, doc_id: part.doc_id };
          await studio.openScene(doc, { chapter_id, scene_id }, back);
          return;
        }
      }
      const { chapters: docs } = await app.libChapterList({
        story_id: story as StoryId,
        context_id,
        scope: "story",
        volume_id: null,
      });
      const doc_id = docs.find(
        (chapter) => chapter.chapter_id === chapter_id,
      )?.doc_id;
      if (!doc_id) return;
      await studio.openScene({ context_id, doc_id }, null, back);
      if (scene_id !== null)
        showToast({ message: t("propositions.scene_unplaced") });
    } catch (cause) {
      notify({ message: message(cause) });
    }
  }

  async function saveNote(id: string, note: string): Promise<void> {
    const target = keyOf(id);
    const before = detail?.note ?? "";
    await send([id, "note", note], (op_id) =>
      app.propNoteSet({ op_id, ...target, note }),
    );
    undoable(t("propositions.toast.note"), (op_id) =>
      app.propNoteSet({ op_id, ...target, note: before }),
    );
    await load();
  }

  async function moveTurn(
    id: string,
    turn_id: string,
    sceneId: string,
  ): Promise<void> {
    const target = keyOf(id);
    const old = current().turns.get(turn_id);
    if (!old) return;
    await send([id, turn_id, sceneId], (op_id) =>
      app.propTurnUpdate({
        op_id,
        ...target,
        turn_id,
        turn: movedTo(old, sentPlace(sceneId)),
      }),
    );
    const scene = detail?.held_scenes?.get(turn_id);
    const text = t("propositions.toast.turn_moved", {
      place: placeName(sceneId),
    });
    if (isLost(old)) {
      // Chỗ cũ không còn nên không dời về được: thay lượt bằng đúng hàng cũ, lỗi giữa chừng thì đặt lại lượt vừa gỡ.
      const removeOp = newOpId();
      const backOp = newOpId();
      undoable(text, async (op_id) => {
        const { turn } = await app.propTurnRemove({
          op_id: removeOp,
          ...target,
          turn_id,
        });
        try {
          await app.propTurnRestore({ op_id, ...target, turn: old });
        } catch (cause) {
          if (turn && !(isAppError(cause) && cause.retry))
            await app.propTurnRestore({ op_id: backOp, ...target, turn });
          throw cause;
        }
      });
    } else {
      // Timeline tắt thì lõi chỉ nhận chỗ theo Chương, nên cảnh cũ chưa gắn lại được.
      const back = byChapter
        ? { ...old.stored_place, scene_id: null }
        : old.stored_place;
      undoable(
        text,
        (op_id) =>
          app.propTurnUpdate({
            op_id,
            ...target,
            turn_id,
            turn: movedTo(old, back, old.sort),
          }),
        scene === undefined
          ? {}
          : {
              undone: t("propositions.toast.undone_without_scene", {
                place: turnPlace(turn_id),
                scene,
              }),
            },
      );
    }
    await load();
  }

  function putAway(id: string, turn_id: string, hidden: boolean): void {
    const { context_id } = keyOf(id);
    const set = (op_id: OpId, value: boolean) =>
      app.propOrphanHiddenSet({ op_id, context_id, turn_id, hidden: value });
    void act(
      (op_id) => set(op_id, hidden),
      () =>
        undoable(
          t(`propositions.toast.lost_${hidden ? "hidden" : "shown"}`),
          (op_id) => set(op_id, !hidden),
        ),
    );
  }

  function removeAnswer(id: string, answer_id: string): void {
    const target = keyOf(id);
    const answers = detail?.answers ?? [];
    const old = answers.find((answer) => answer.answer_id === answer_id);
    if (!old) return;
    // Hồ sơ đã đổi tên thì đáp án về bằng chữ cũ, vì lõi luôn lấy tên hiện nay của hồ sơ.
    const linked = board.profiles.find(
      ({ id: profile, name }) =>
        profile === old.profile_id && name === old.text,
    );
    const finals = answers.flatMap((answer) =>
      answer.is_final && answer !== old ? [answer.answer_id] : [],
    );
    void act(
      (op_id) =>
        app
          .propAnswerRemove({ op_id, ...target, answer_id })
          .catch((cause: unknown) => {
            throw isAppError(cause) && cause.code === "conflict.state"
              ? new Refusal(t("propositions.answers.in_use"))
              : cause;
          }),
      () => {
        const finalOp = newOpId();
        // Đáp án về với ID mới, nên đáp án cuối phải đặt lại.
        undoable(
          t("propositions.toast.answer_removed", { answer: old.text }),
          async (op_id) => {
            const added = await app.propAnswerAdd({
              op_id,
              ...target,
              ...(linked ? { profile_id: linked.id } : { text: old.text }),
            });
            if (old.is_final)
              await app.propAnswerFinalSet({
                op_id: finalOp,
                ...target,
                answer_ids: [...finals, added.answer_id],
              });
          },
        );
      },
    );
  }

  // Bản riêng nhận luôn các chỗ của Truyện đang nối với hồ sơ Dùng chung (P-G82).
  async function copyProfile(
    profile_id: string,
    confirm: (uses: number) => Promise<boolean>,
  ): Promise<string | null> {
    const source = { profile_id, story_id: story ?? "" };
    const name = board.shared?.find(({ id }) => id === profile_id)?.name ?? "";
    const { text_links, attribute_refs } =
      await app.wikiProfileTakeOverPreview(source);
    const uses = text_links + attribute_refs;
    if (uses > 0 && !(await confirm(uses))) return null;
    let copy_op_id: OpId | undefined;
    const copy = await send(["copy", profile_id], (op_id) => {
      copy_op_id = op_id;
      return app.wikiProfileCopy({ op_id, ...source, take_over: true });
    });
    const names = [
      ...copy.omitted_refs.map(({ title }) => title),
      ...copy.omitted_fields.map((field) => field.name),
    ]
      .filter((part) => part.trim() !== "")
      .join(", ");
    undoable(
      t(`propositions.toast.copied${names ? "_without" : ""}`, { name, names }),
      async (op_id) => {
        if (copy_op_id)
          await app.wikiProfileTakeOverUndo({ op_id, copy_op_id });
      },
    );
    await load();
    return copy.profile_id;
  }

  const { addTurn, ...writes } = liveWrites({
    app,
    current,
    load,
    noticeOff,
    keyOf,
    placeName,
    sentPlace,
    send,
    undoable,
    isEarly: (id, sceneId) => {
      const start = board.propositions.find(
        ({ proposition_id }) => proposition_id === id,
      )?.start_scene_id;
      return (
        start !== undefined &&
        isBeforeStart(board.scenes, sceneId, start, byChapter)
      );
    },
  });
  const actions: LiveActions = {
    ...writes,
    saveNote,
    moveTurn,
    putAway,
    removeAnswer,
    copyProfile,
    archive,
    ...(studio && { openScene: (id: string) => void openScene(id) }),
  };

  // ---------- điểm kết thúc ----------

  async function suggestClosing(
    id: string,
    at: ClosingPlace,
    options: ClosingOptions,
  ): Promise<ClosingSuggestion | null> {
    const place = closingPlaceOf(at, current().chapters);
    if (!place) return null;
    const { suggestion } = await app.propClosingSuggest({
      ...keyOf(id),
      place,
      ...options,
    });
    lastOptions = options;
    return suggestionOf(suggestion);
  }
  // Lõi xét lại lượt đóng theo đúng tùy chọn đã dùng khi hỏi gợi ý.
  let lastOptions: ClosingOptions = { count_reader: true, count_lucky: true };

  // Đóng, mở lại, giữ đóng có chung đường về: đặt lại bản ghi đọc được trước thao tác.
  async function changeClosing(
    id: string,
    text: string,
    run: (
      op: OpId,
      target: ReturnType<typeof keyOf>,
    ) => Promise<{ current: PropClosingRecord | null }>,
  ): Promise<void> {
    const target = keyOf(id);
    const previous = current().closings.get(id) ?? null;
    // Ghi xong mới đánh dấu: lượt đọc chen giữa chừng còn thấy điểm đóng cũ.
    const touch = () => touched.push(id);
    await act(
      (op) => run(op, target).finally(touch),
      ({ current: seen }) =>
        undoable(
          text,
          (op_id) =>
            app
              .propClosingRestore({ op_id, ...target, previous, seen })
              .finally(touch),
          { focus: "closing" },
        ),
    );
  }

  function close(id: string, closingAt: ClosingPlace, kind: ClosingKind): void {
    const at = closingPlaceOf(closingAt, current().chapters);
    if (!at) return;
    const options = lastOptions;
    void changeClosing(
      id,
      t("propositions.toast.closed", {
        place: closingPlaceLabel(board, closingAt, byChapter),
        kind: t(`propositions.closing.kind.${kind}`),
      }),
      (op_id, target) => app.propClose({ op_id, ...target, at, kind, options }),
    );
  }
</script>

{#if story === null}
  <EmptyState
    title={t("propositions.no_story")}
    description={t("propositions.no_story_hint")}
  />
{:else}
  {#if error && !off}
    <div class="failed" role="alert" data-read-failed>
      <p>{error}</p>
      <Button
        label={t("ui.basic.error_state.retry")}
        onclick={() => void load()}
      />
    </div>
  {/if}
  {#if !error || opened || off}
    <PropositionsTab
      bind:this={tab}
      {board}
      {situation}
      {byChapter}
      currentSceneId={startPlace ?? ""}
      writingSceneId={writingChapter ? (startPlace ?? "") : ""}
      {initialId}
      {onopened}
      {onfilter}
      {savedView}
      readableOff
      onview={(view: ListView) => {
        if (opened) rememberView(story, opened.chapters, view);
      }}
      {reading}
      onreading={(chapter: string) =>
        (pickedReading =
          opened?.chapters[Number(chapter) - 1]?.chapter_id ?? null)}
      {actions}
      oncreate={create}
      onaddturn={addTurn}
      onremoveturn={removeTurn}
      onswitchturn={switchTurn}
      onsetfinal={setFinal}
      {suggestClosing}
      onclose={close}
      onreopen={(id: string) =>
        void changeClosing(
          id,
          t("propositions.toast.reopened"),
          (op_id, target) => app.propReopen({ op_id, ...target }),
        )}
      onkeepclosed={(id: string) =>
        void changeClosing(id, t("propositions.toast.kept"), (op_id, target) =>
          app.propClosingKeep({ op_id, ...target }),
        )}
    />
  {/if}
{/if}

<style>
  .failed {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    margin: var(--space-5) var(--space-5) 0;
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-error);
    border-radius: var(--radius-control);
    background: var(--color-error-bg);
    color: var(--color-error-text);
  }

  .failed p {
    flex: 1;
    min-inline-size: 0;
    margin: 0;
  }
</style>
