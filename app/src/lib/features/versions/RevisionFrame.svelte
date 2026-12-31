<!-- Khung chỉ đọc của Soạn thảo (phiếu P-E25): một mốc, hoặc hai mốc cạnh nhau. Không mở Doc bằng `ed_doc_open`, nên
     không bao giờ nhận quyền sửa và không lưu gì (Bất biến 4). Tên mốc, «Khôi phục…» và nút đóng ở đầu khung. -->
<script lang="ts">
  import type { WritingCommands } from "../../bridge/commands";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { VerListRes } from "../../types/gen/VerListRes";
  import type { AppError } from "../../types/gen/AppError";
  import type { JsonValue } from "../../types/gen/serde_json/JsonValue";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import { toAppError } from "../../workspace/autosave";
  import { buildPlaces, type Place } from "./compare";
  import { liveVersions } from "./live-versions.svelte";
  import { versionOf } from "./version-book";
  import VersionCompare from "./VersionCompare.svelte";

  interface Props {
    commands: WritingCommands;
    target: DocTarget;
    revisionId: string;
    compareWith: string | null;
    onclose: () => void;
  }

  let { commands, target, revisionId, compareWith, onclose }: Props = $props();

  interface Loaded {
    readonly before: JsonValue;
    readonly after: JsonValue;
    readonly places: readonly Place[];
  }

  const book = liveVersions();
  const list = $derived(book.listOf(target));
  let loaded = $state.raw<Loaded | null>(null);
  let error = $state.raw<AppError | null>(null);
  let attempt = $state(0);

  const missing = $derived(error?.code === "notfound.object");
  // Chuỗi, để đối tượng đích dựng lại mà cùng mốc thì không đọc lại.
  const readKey = $derived(
    JSON.stringify([target.context_id, target.doc_id, revisionId, compareWith]),
  );

  $effect(() => {
    void attempt;
    const [context_id, doc_id, before, after] = JSON.parse(readKey) as [
      DocTarget["context_id"],
      DocTarget["doc_id"],
      string,
      string | null,
    ];
    const doc = { context_id, doc_id };
    let stopped = false;
    const read = async (revision_id: string) =>
      (await commands.verRevisionGet({ ...doc, revision_id })).content;
    void Promise.all([
      read(before),
      after === null ? null : read(after),
      after === null
        ? null
        : commands.verCompare({
            ...doc,
            before_revision_id: before,
            after_revision_id: after,
          }),
    ]).then(
      ([first, second, compared]) => {
        if (stopped) return;
        error = null;
        loaded = {
          before: first,
          after: second,
          places: compared ? buildPlaces(compared) : [],
        };
      },
      (reason: unknown) => {
        if (stopped) return;
        error = toAppError(reason);
        // Mốc đã bị dọn: cột còn kê nó thì đọc lại.
        if (error.code !== "notfound.object") return;
        if (after === null) book.gone.add(before);
        void book.load(doc);
      },
    );
    return () => {
      stopped = true;
    };
  });

  function sideOf(
    versions: VerListRes | undefined,
    revision: string,
    content: JsonValue,
  ) {
    const id = versions?.revisions.find(
      (item) => item.revision_id === revision,
    )?.version_id;
    const version =
      versions &&
      (versionOf(versions, id ?? "") ??
        versions.versions.find((item) => item.tip_revision_id === revision));
    return version && { version, content };
  }

  // Danh sách đọc lại sau khi mốc bị dọn thì bài đang đọc vẫn còn trên màn: giữ tên lấy lúc đầu.
  let first = $state.raw<VerListRes>();
  $effect(() => {
    first ??= list;
  });
  const before = $derived(
    loaded && !missing
      ? sideOf(first ?? list, revisionId, loaded.before)
      : undefined,
  );
  const after = $derived(
    loaded && !missing && compareWith !== null
      ? sideOf(first ?? list, compareWith, loaded.after)
      : undefined,
  );
</script>

{#if error && !missing}
  <ErrorState {error} onretry={() => (attempt += 1)} />
{:else}
  <VersionCompare
    framed
    situation={loaded || missing ? "normal" : "loading"}
    {before}
    {after}
    comparing={compareWith !== null}
    places={loaded?.places ?? []}
    {onclose}
  />
{/if}
