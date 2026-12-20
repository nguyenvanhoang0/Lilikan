// Sinh bởi tools/gen_ts.py. Không sửa tay.
// docs/phat-trien/hop-dong/lenh_nen_v0.toml · SHA-256 7771d6ef1b66ce4dc53030adc078c826e726ca737c9c564020173ed4e9ab4e5c
// docs/phat-trien/hop-dong/loi.toml · SHA-256 f3b9ca16482582f1497198098ddfa142a81ebbf789fc7dd53dde53e74b423ef0

import { invoke } from "@tauri-apps/api/core";
import type { AppError } from "../../types/gen/AppError";
import type { FieldError } from "../../types/gen/FieldError";
import { ERROR_CODE, ERROR_RETRY } from "../../types/gen/codes";
import type { CfgActivityMarkReq } from "../../types/gen/CfgActivityMarkReq";
import type { CfgActivityMarkRes } from "../../types/gen/CfgActivityMarkRes";
import type { CfgDiagMarkReq } from "../../types/gen/CfgDiagMarkReq";
import type { CfgDiagMarkRes } from "../../types/gen/CfgDiagMarkRes";
import type { CfgIncidentGetReq } from "../../types/gen/CfgIncidentGetReq";
import type { CfgIncidentGetRes } from "../../types/gen/CfgIncidentGetRes";
import type { EdDocCreateReq } from "../../types/gen/EdDocCreateReq";
import type { EdDocCreateRes } from "../../types/gen/EdDocCreateRes";
import type { EdDocOpenReq } from "../../types/gen/EdDocOpenReq";
import type { EdDocOpenRes } from "../../types/gen/EdDocOpenRes";
import type { EdDocSaveReq } from "../../types/gen/EdDocSaveReq";
import type { EdDocSaveRes } from "../../types/gen/EdDocSaveRes";
import type { EdResumeGetReq } from "../../types/gen/EdResumeGetReq";
import type { EdResumeGetRes } from "../../types/gen/EdResumeGetRes";
import type { EdResumeSetReq } from "../../types/gen/EdResumeSetReq";
import type { EdResumeSetRes } from "../../types/gen/EdResumeSetRes";
import type { LibChapterCreateReq } from "../../types/gen/LibChapterCreateReq";
import type { LibChapterCreateRes } from "../../types/gen/LibChapterCreateRes";
import type { LibChapterListReq } from "../../types/gen/LibChapterListReq";
import type { LibChapterListRes } from "../../types/gen/LibChapterListRes";
import type { LibChapterMoveReq } from "../../types/gen/LibChapterMoveReq";
import type { LibChapterMoveRes } from "../../types/gen/LibChapterMoveRes";
import type { LibShelfListReq } from "../../types/gen/LibShelfListReq";
import type { LibShelfListRes } from "../../types/gen/LibShelfListRes";
import type { LibStoryCreateReq } from "../../types/gen/LibStoryCreateReq";
import type { LibStoryCreateRes } from "../../types/gen/LibStoryCreateRes";
import type { LibStoryGetReq } from "../../types/gen/LibStoryGetReq";
import type { LibStoryGetRes } from "../../types/gen/LibStoryGetRes";
import type { LibVolumeCreateReq } from "../../types/gen/LibVolumeCreateReq";
import type { LibVolumeCreateRes } from "../../types/gen/LibVolumeCreateRes";
import type { LibVolumeDeleteReq } from "../../types/gen/LibVolumeDeleteReq";
import type { LibVolumeDeleteRes } from "../../types/gen/LibVolumeDeleteRes";
import type { SearchQueryReq } from "../../types/gen/SearchQueryReq";
import type { SearchQueryRes } from "../../types/gen/SearchQueryRes";
import type { SearchStatusReq } from "../../types/gen/SearchStatusReq";
import type { SearchStatusRes } from "../../types/gen/SearchStatusRes";
import type { SearchTargetResolveReq } from "../../types/gen/SearchTargetResolveReq";
import type { SearchTargetResolveRes } from "../../types/gen/SearchTargetResolveRes";
import type { VaultLastGetReq } from "../../types/gen/VaultLastGetReq";
import type { VaultLastGetRes } from "../../types/gen/VaultLastGetRes";
import type { VaultOpenReq } from "../../types/gen/VaultOpenReq";
import type { VaultOpenRes } from "../../types/gen/VaultOpenRes";
import type { VaultStatusReq } from "../../types/gen/VaultStatusReq";
import type { VaultStatusRes } from "../../types/gen/VaultStatusRes";
import type { VerCompareReq } from "../../types/gen/VerCompareReq";
import type { VerCompareRes } from "../../types/gen/VerCompareRes";
import type { VerCreateReq } from "../../types/gen/VerCreateReq";
import type { VerCreateRes } from "../../types/gen/VerCreateRes";
import type { VerListReq } from "../../types/gen/VerListReq";
import type { VerListRes } from "../../types/gen/VerListRes";
import type { VerRestoreReq } from "../../types/gen/VerRestoreReq";
import type { VerRestoreRes } from "../../types/gen/VerRestoreRes";
import type { VerSetMainReq } from "../../types/gen/VerSetMainReq";
import type { VerSetMainRes } from "../../types/gen/VerSetMainRes";

type CfgKitApplyReq = unknown; // Chờ ts-rs sinh kiểu.
type CfgKitApplyRes = unknown; // Chờ ts-rs sinh kiểu.
type CfgLocalGetReq = unknown; // Chờ ts-rs sinh kiểu.
type CfgLocalGetRes = unknown; // Chờ ts-rs sinh kiểu.
type CfgLocalSetReq = unknown; // Chờ ts-rs sinh kiểu.
type CfgLocalSetRes = unknown; // Chờ ts-rs sinh kiểu.
type CfgModuleSetReq = unknown; // Chờ ts-rs sinh kiểu.
type CfgModuleSetRes = unknown; // Chờ ts-rs sinh kiểu.
type CfgScopeGetReq = unknown; // Chờ ts-rs sinh kiểu.
type CfgScopeGetRes = unknown; // Chờ ts-rs sinh kiểu.
type EdNoteAddReq = unknown; // Chờ ts-rs sinh kiểu.
type EdNoteAddRes = unknown; // Chờ ts-rs sinh kiểu.
type LibDraftToChapterReq = unknown; // Chờ ts-rs sinh kiểu.
type LibDraftToChapterRes = unknown; // Chờ ts-rs sinh kiểu.
type LibReviewListReq = unknown; // Chờ ts-rs sinh kiểu.
type LibReviewListRes = unknown; // Chờ ts-rs sinh kiểu.
type LibReviewResolveReq = unknown; // Chờ ts-rs sinh kiểu.
type LibReviewResolveRes = unknown; // Chờ ts-rs sinh kiểu.
type LibStoryUpdateReq = unknown; // Chờ ts-rs sinh kiểu.
type LibStoryUpdateRes = unknown; // Chờ ts-rs sinh kiểu.
type SearchIndexRebuildReq = unknown; // Chờ ts-rs sinh kiểu.
type SearchIndexRebuildRes = unknown; // Chờ ts-rs sinh kiểu.
type TrSourceListReq = unknown; // Chờ ts-rs sinh kiểu.
type TrSourceListRes = unknown; // Chờ ts-rs sinh kiểu.
type TrSourceSetReq = unknown; // Chờ ts-rs sinh kiểu.
type TrSourceSetRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultArchiveReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultArchiveRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultBackupListReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultBackupListRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultBackupNowReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultBackupNowRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultBackupRestoreReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultBackupRestoreRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultChapterMarkdownGetReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultChapterMarkdownGetRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultExportReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultExportRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultFolderPickReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultFolderPickRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultFolderRelinkReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultFolderRelinkRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultImportReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultImportRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultImportPreviewReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultImportPreviewRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultJobCancelReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultJobCancelRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultJobStatusReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultJobStatusRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultRebuildFolderReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultRebuildFolderRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultRestoreReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultRestoreRes = unknown; // Chờ ts-rs sinh kiểu.

function isFieldError(field: unknown): field is FieldError {
  return (
    typeof field === "object" &&
    field !== null &&
    "field" in field &&
    typeof field.field === "string" &&
    "reason_key" in field &&
    typeof field.reason_key === "string"
  );
}

// MHT-03: giá trị lỗi IPC phải khớp danh mục, kể cả cờ thử lại.
export function isAppError(error: unknown): error is AppError {
  return (
    typeof error === "object" &&
    error !== null &&
    "code" in error &&
    typeof error.code === "string" &&
    Object.prototype.hasOwnProperty.call(ERROR_RETRY, error.code) &&
    "retry" in error &&
    error.retry === ERROR_RETRY[error.code as keyof typeof ERROR_RETRY] &&
    "detail" in error &&
    (error.detail === null || typeof error.detail === "string") &&
    "fields" in error &&
    (error.fields === null ||
      (Array.isArray(error.fields) && Array.from(error.fields).every(isFieldError)))
  );
}

function throwAppError(error: unknown): never {
  if (isAppError(error)) throw error;

  // Lỗi vận chuyển IPC có thể là chuỗi hoặc đối tượng ngoài hợp đồng.
  throw {
    code: ERROR_CODE["internal.bug"],
    retry: ERROR_RETRY["internal.bug"],
    detail: error instanceof Error ? error.message : typeof error === "string" ? error : null,
    fields: null,
  } satisfies AppError;
}

export function cfgActivityMark(req: CfgActivityMarkReq): Promise<CfgActivityMarkRes> {
  return invoke<CfgActivityMarkRes>("cfg_activity_mark", { req }).catch(throwAppError);
}

export function cfgDiagMark(req: CfgDiagMarkReq): Promise<CfgDiagMarkRes> {
  return invoke<CfgDiagMarkRes>("cfg_diag_mark", { req }).catch(throwAppError);
}

export function cfgIncidentGet(req: CfgIncidentGetReq): Promise<CfgIncidentGetRes> {
  return invoke<CfgIncidentGetRes>("cfg_incident_get", { req }).catch(throwAppError);
}

export function cfgKitApply(req: CfgKitApplyReq): Promise<CfgKitApplyRes> {
  return invoke<CfgKitApplyRes>("cfg_kit_apply", { req }).catch(throwAppError);
}

export function cfgLocalGet(req: CfgLocalGetReq): Promise<CfgLocalGetRes> {
  return invoke<CfgLocalGetRes>("cfg_local_get", { req }).catch(throwAppError);
}

export function cfgLocalSet(req: CfgLocalSetReq): Promise<CfgLocalSetRes> {
  return invoke<CfgLocalSetRes>("cfg_local_set", { req }).catch(throwAppError);
}

export function cfgModuleSet(req: CfgModuleSetReq): Promise<CfgModuleSetRes> {
  return invoke<CfgModuleSetRes>("cfg_module_set", { req }).catch(throwAppError);
}

export function cfgScopeGet(req: CfgScopeGetReq): Promise<CfgScopeGetRes> {
  return invoke<CfgScopeGetRes>("cfg_scope_get", { req }).catch(throwAppError);
}

export function edDocCreate(req: EdDocCreateReq): Promise<EdDocCreateRes> {
  return invoke<EdDocCreateRes>("ed_doc_create", { req }).catch(throwAppError);
}

export function edDocOpen(req: EdDocOpenReq): Promise<EdDocOpenRes> {
  return invoke<EdDocOpenRes>("ed_doc_open", { req }).catch(throwAppError);
}

export function edDocSave(req: EdDocSaveReq): Promise<EdDocSaveRes> {
  return invoke<EdDocSaveRes>("ed_doc_save", { req }).catch(throwAppError);
}

export function edNoteAdd(req: EdNoteAddReq): Promise<EdNoteAddRes> {
  return invoke<EdNoteAddRes>("ed_note_add", { req }).catch(throwAppError);
}

export function edResumeGet(req: EdResumeGetReq): Promise<EdResumeGetRes> {
  return invoke<EdResumeGetRes>("ed_resume_get", { req }).catch(throwAppError);
}

export function edResumeSet(req: EdResumeSetReq): Promise<EdResumeSetRes> {
  return invoke<EdResumeSetRes>("ed_resume_set", { req }).catch(throwAppError);
}

export function libChapterCreate(req: LibChapterCreateReq): Promise<LibChapterCreateRes> {
  return invoke<LibChapterCreateRes>("lib_chapter_create", { req }).catch(throwAppError);
}

export function libChapterList(req: LibChapterListReq): Promise<LibChapterListRes> {
  return invoke<LibChapterListRes>("lib_chapter_list", { req }).catch(throwAppError);
}

export function libChapterMove(req: LibChapterMoveReq): Promise<LibChapterMoveRes> {
  return invoke<LibChapterMoveRes>("lib_chapter_move", { req }).catch(throwAppError);
}

export function libDraftToChapter(req: LibDraftToChapterReq): Promise<LibDraftToChapterRes> {
  return invoke<LibDraftToChapterRes>("lib_draft_to_chapter", { req }).catch(throwAppError);
}

export function libReviewList(req: LibReviewListReq): Promise<LibReviewListRes> {
  return invoke<LibReviewListRes>("lib_review_list", { req }).catch(throwAppError);
}

export function libReviewResolve(req: LibReviewResolveReq): Promise<LibReviewResolveRes> {
  return invoke<LibReviewResolveRes>("lib_review_resolve", { req }).catch(throwAppError);
}

export function libShelfList(req: LibShelfListReq): Promise<LibShelfListRes> {
  return invoke<LibShelfListRes>("lib_shelf_list", { req }).catch(throwAppError);
}

export function libStoryCreate(req: LibStoryCreateReq): Promise<LibStoryCreateRes> {
  return invoke<LibStoryCreateRes>("lib_story_create", { req }).catch(throwAppError);
}

export function libStoryGet(req: LibStoryGetReq): Promise<LibStoryGetRes> {
  return invoke<LibStoryGetRes>("lib_story_get", { req }).catch(throwAppError);
}

export function libStoryUpdate(req: LibStoryUpdateReq): Promise<LibStoryUpdateRes> {
  return invoke<LibStoryUpdateRes>("lib_story_update", { req }).catch(throwAppError);
}

export function libVolumeCreate(req: LibVolumeCreateReq): Promise<LibVolumeCreateRes> {
  return invoke<LibVolumeCreateRes>("lib_volume_create", { req }).catch(throwAppError);
}

export function libVolumeDelete(req: LibVolumeDeleteReq): Promise<LibVolumeDeleteRes> {
  return invoke<LibVolumeDeleteRes>("lib_volume_delete", { req }).catch(throwAppError);
}

export function searchIndexRebuild(req: SearchIndexRebuildReq): Promise<SearchIndexRebuildRes> {
  return invoke<SearchIndexRebuildRes>("search_index_rebuild", { req }).catch(throwAppError);
}

export function searchQuery(req: SearchQueryReq): Promise<SearchQueryRes> {
  return invoke<SearchQueryRes>("search_query", { req }).catch(throwAppError);
}

export function searchStatus(req: SearchStatusReq): Promise<SearchStatusRes> {
  return invoke<SearchStatusRes>("search_status", { req }).catch(throwAppError);
}

export function searchTargetResolve(req: SearchTargetResolveReq): Promise<SearchTargetResolveRes> {
  return invoke<SearchTargetResolveRes>("search_target_resolve", { req }).catch(throwAppError);
}

export function trSourceList(req: TrSourceListReq): Promise<TrSourceListRes> {
  return invoke<TrSourceListRes>("tr_source_list", { req }).catch(throwAppError);
}

export function trSourceSet(req: TrSourceSetReq): Promise<TrSourceSetRes> {
  return invoke<TrSourceSetRes>("tr_source_set", { req }).catch(throwAppError);
}

export function vaultArchive(req: VaultArchiveReq): Promise<VaultArchiveRes> {
  return invoke<VaultArchiveRes>("vault_archive", { req }).catch(throwAppError);
}

export function vaultBackupList(req: VaultBackupListReq): Promise<VaultBackupListRes> {
  return invoke<VaultBackupListRes>("vault_backup_list", { req }).catch(throwAppError);
}

export function vaultBackupNow(req: VaultBackupNowReq): Promise<VaultBackupNowRes> {
  return invoke<VaultBackupNowRes>("vault_backup_now", { req }).catch(throwAppError);
}

export function vaultBackupRestore(req: VaultBackupRestoreReq): Promise<VaultBackupRestoreRes> {
  return invoke<VaultBackupRestoreRes>("vault_backup_restore", { req }).catch(throwAppError);
}

export function vaultChapterMarkdownGet(req: VaultChapterMarkdownGetReq): Promise<VaultChapterMarkdownGetRes> {
  return invoke<VaultChapterMarkdownGetRes>("vault_chapter_markdown_get", { req }).catch(throwAppError);
}

export function vaultExport(req: VaultExportReq): Promise<VaultExportRes> {
  return invoke<VaultExportRes>("vault_export", { req }).catch(throwAppError);
}

export function vaultFolderPick(req: VaultFolderPickReq): Promise<VaultFolderPickRes> {
  return invoke<VaultFolderPickRes>("vault_folder_pick", { req }).catch(throwAppError);
}

export function vaultFolderRelink(req: VaultFolderRelinkReq): Promise<VaultFolderRelinkRes> {
  return invoke<VaultFolderRelinkRes>("vault_folder_relink", { req }).catch(throwAppError);
}

export function vaultImport(req: VaultImportReq): Promise<VaultImportRes> {
  return invoke<VaultImportRes>("vault_import", { req }).catch(throwAppError);
}

export function vaultImportPreview(req: VaultImportPreviewReq): Promise<VaultImportPreviewRes> {
  return invoke<VaultImportPreviewRes>("vault_import_preview", { req }).catch(throwAppError);
}

export function vaultJobCancel(req: VaultJobCancelReq): Promise<VaultJobCancelRes> {
  return invoke<VaultJobCancelRes>("vault_job_cancel", { req }).catch(throwAppError);
}

export function vaultJobStatus(req: VaultJobStatusReq): Promise<VaultJobStatusRes> {
  return invoke<VaultJobStatusRes>("vault_job_status", { req }).catch(throwAppError);
}

export function vaultLastGet(req: VaultLastGetReq): Promise<VaultLastGetRes> {
  return invoke<VaultLastGetRes>("vault_last_get", { req }).catch(throwAppError);
}

export function vaultOpen(req: VaultOpenReq): Promise<VaultOpenRes> {
  return invoke<VaultOpenRes>("vault_open", { req }).catch(throwAppError);
}

export function vaultRebuildFolder(req: VaultRebuildFolderReq): Promise<VaultRebuildFolderRes> {
  return invoke<VaultRebuildFolderRes>("vault_rebuild_folder", { req }).catch(throwAppError);
}

export function vaultRestore(req: VaultRestoreReq): Promise<VaultRestoreRes> {
  return invoke<VaultRestoreRes>("vault_restore", { req }).catch(throwAppError);
}

export function vaultStatus(req: VaultStatusReq): Promise<VaultStatusRes> {
  return invoke<VaultStatusRes>("vault_status", { req }).catch(throwAppError);
}

export function verCompare(req: VerCompareReq): Promise<VerCompareRes> {
  return invoke<VerCompareRes>("ver_compare", { req }).catch(throwAppError);
}

export function verCreate(req: VerCreateReq): Promise<VerCreateRes> {
  return invoke<VerCreateRes>("ver_create", { req }).catch(throwAppError);
}

export function verList(req: VerListReq): Promise<VerListRes> {
  return invoke<VerListRes>("ver_list", { req }).catch(throwAppError);
}

export function verRestore(req: VerRestoreReq): Promise<VerRestoreRes> {
  return invoke<VerRestoreRes>("ver_restore", { req }).catch(throwAppError);
}

export function verSetMain(req: VerSetMainReq): Promise<VerSetMainRes> {
  return invoke<VerSetMainRes>("ver_set_main", { req }).catch(throwAppError);
}
