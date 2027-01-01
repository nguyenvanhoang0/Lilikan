<!-- Hộp «Thêm thuật ngữ» cho một hồ sơ Wiki (phiếu P-F76 Phần 2). Trang hồ sơ lấy màn này ở sổ màn, dựng ngay trên
     trang, và nhận tên mới qua bảng thuật ngữ dùng chung. Tham số: `story`, `profile`, `title`. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import { isAppError } from "../../bridge/gen/commands";
  import type { TermTable } from "../../bridge/story-terms";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { TrTermPair } from "../../types/gen/TrTermPair";
  import { errorText } from "./labels";
  import { TermWriter } from "./term-writer";
  import TermDialog from "./TermDialog.svelte";
  import {
    samePair,
    type TermCommands,
    type TermDraft,
    type TermFields,
  } from "./terms";

  let { params, onback }: FeatureViewProps = $props();

  const app = appCommands();
  // Mỗi lần mở là một hộp mới, nên chỉ đọc tham số một lần.
  const [story, profileId, title] = untrack(() => [
    params.get("story") as StoryId | null,
    params.get("profile"),
    params.get("title") ?? "",
  ]);
  const folder = app.vaultFolder();
  const commands: TermCommands = {
    ...app,
    storyTitle: async (story_id) =>
      (await app.libStoryGet({ story_id })).story.title,
  };

  let open = $state(true);
  let draft = $state.raw<TermDraft>();
  let tables = $state.raw<readonly TermTable[]>([]);
  let busy = $state(false);
  let error = $state("");
  let invalidFields = $state.raw<readonly string[]>([]);
  // Một hộp giữ một `op_id` tới khi thành công hoặc đóng: gửi lại sau khi hết giờ chờ không tạo mục thứ hai, kể cả khi
  // chữ đã đổi.
  const op_id = newOpId();
  let sent = false;

  // Chọn sẵn cặp đầu tiên mà hồ sơ chưa có tên; không đọc được bảng thì hộp vẫn mở với cặp mặc định.
  async function prepare(storyId: StoryId): Promise<void> {
    try {
      ({ tables } = await app.storyTerms.read(storyId));
    } catch {
      tables = [];
    }
    const lacking = tables.find(
      ({ terms }) =>
        !terms.some(
          (term) => (term.profile?.profile_id ?? term.profile_id) === profileId,
        ),
    );
    const languages = (lacking ?? tables[0])?.pair;
    draft = {
      row: null,
      profile: profileId ? { profile_id: profileId, title } : null,
      pickProfile: false,
      ...(languages ? { languages } : {}),
    };
  }
  if (story) void prepare(story);

  // Trang hồ sơ gỡ hộp ngay sau khi lưu; thông báo và Hoàn tác vẫn dùng được cho tới khi đổi kho.
  const writer =
    story &&
    new TermWriter({
      commands,
      story,
      notify: (request) => {
        if (app.vaultFolder() === folder) showToast(request);
      },
      onoff: () => app.features.invalidate({ kind: "story", id: story }),
    });

  // Chờ hộp đóng xong rồi trang hồ sơ mới gỡ nó, để focus về đúng nút đã mở hộp.
  async function leave(): Promise<void> {
    open = false;
    await tick();
    onback();
  }

  async function save(fields: TermFields, approve: boolean): Promise<void> {
    if (busy || !story || !writer) return;
    busy = true;
    error = "";
    invalidFields = [];
    const resent = sent;
    sent = true;
    try {
      const { term_id } = await commands.trTermSave({
        op_id,
        story_id: story,
        term_id: null,
        ...fields,
      });
      await leave();
      await writer.added(term_id, fields, approve);
    } catch (cause) {
      writer.noticeOff(cause);
      invalidFields =
        (isAppError(cause) && cause.fields?.map(({ field }) => field)) || [];
      error =
        resent && isAppError(cause) && cause.code === "conflict.state"
          ? t("translation_terms.dialog.already_saved")
          : errorText(cause);
    } finally {
      busy = false;
    }
  }
</script>

{#if draft && story}
  <TermDialog
    bind:open
    {draft}
    pair={null}
    termsOf={(pair: TrTermPair) =>
      tables.find((table) => samePair(table.pair, pair))?.terms ?? []}
    {commands}
    {story}
    wikiOff={false}
    {busy}
    {error}
    {invalidFields}
    onsave={(fields: TermFields, approve: boolean) =>
      void save(fields, approve)}
    onclose={() => void leave()}
  />
{/if}
