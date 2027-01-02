// Sinh bởi tools/gen_ts.py. Không sửa tay.
// docs/phat-trien/hop-dong/lenh_nen_v0.toml · SHA-256 c38c487f9f92d212ce3fbf15de0ed9b790711d4935e982a19eaf0371c445468d
// docs/phat-trien/hop-dong/loi.toml · SHA-256 71d0c748e9677299fff7e46f729b35aac3018015f607a26d8d337e790d6f014f

import { invoke } from "@tauri-apps/api/core";
import type { AppError } from "../../types/gen/AppError";
import type { FieldError } from "../../types/gen/FieldError";
import { ERROR_CODE, ERROR_RETRY } from "../../types/gen/codes";
import type { CalConvertReq } from "../../types/gen/CalConvertReq";
import type { CalConvertRes } from "../../types/gen/CalConvertRes";
import type { CalCreateReq } from "../../types/gen/CalCreateReq";
import type { CalCreateRes } from "../../types/gen/CalCreateRes";
import type { CalEventArchiveReq } from "../../types/gen/CalEventArchiveReq";
import type { CalEventArchiveRes } from "../../types/gen/CalEventArchiveRes";
import type { CalEventConflictGetReq } from "../../types/gen/CalEventConflictGetReq";
import type { CalEventConflictGetRes } from "../../types/gen/CalEventConflictGetRes";
import type { CalEventCreateReq } from "../../types/gen/CalEventCreateReq";
import type { CalEventCreateRes } from "../../types/gen/CalEventCreateRes";
import type { CalEventListReq } from "../../types/gen/CalEventListReq";
import type { CalEventListRes } from "../../types/gen/CalEventListRes";
import type { CalEventOrderSetReq } from "../../types/gen/CalEventOrderSetReq";
import type { CalEventOrderSetRes } from "../../types/gen/CalEventOrderSetRes";
import type { CalEventRestoreReq } from "../../types/gen/CalEventRestoreReq";
import type { CalEventRestoreRes } from "../../types/gen/CalEventRestoreRes";
import type { CalEventSceneLinkReq } from "../../types/gen/CalEventSceneLinkReq";
import type { CalEventSceneLinkRes } from "../../types/gen/CalEventSceneLinkRes";
import type { CalEventSceneUnlinkReq } from "../../types/gen/CalEventSceneUnlinkReq";
import type { CalEventSceneUnlinkRes } from "../../types/gen/CalEventSceneUnlinkRes";
import type { CalEventTimeSetReq } from "../../types/gen/CalEventTimeSetReq";
import type { CalEventTimeSetRes } from "../../types/gen/CalEventTimeSetRes";
import type { CalEventUpdateReq } from "../../types/gen/CalEventUpdateReq";
import type { CalEventUpdateRes } from "../../types/gen/CalEventUpdateRes";
import type { CalGetReq } from "../../types/gen/CalGetReq";
import type { CalGetRes } from "../../types/gen/CalGetRes";
import type { CalListReq } from "../../types/gen/CalListReq";
import type { CalListRes } from "../../types/gen/CalListRes";
import type { CalOriginGetReq } from "../../types/gen/CalOriginGetReq";
import type { CalOriginGetRes } from "../../types/gen/CalOriginGetRes";
import type { CalOriginSetReq } from "../../types/gen/CalOriginSetReq";
import type { CalOriginSetRes } from "../../types/gen/CalOriginSetRes";
import type { CalRebuildReq } from "../../types/gen/CalRebuildReq";
import type { CalRebuildRes } from "../../types/gen/CalRebuildRes";
import type { CalRebuildUndoReq } from "../../types/gen/CalRebuildUndoReq";
import type { CalRebuildUndoRes } from "../../types/gen/CalRebuildUndoRes";
import type { CalRemovalPreviewReq } from "../../types/gen/CalRemovalPreviewReq";
import type { CalRemovalPreviewRes } from "../../types/gen/CalRemovalPreviewRes";
import type { CalRemoveReq } from "../../types/gen/CalRemoveReq";
import type { CalRemoveRes } from "../../types/gen/CalRemoveRes";
import type { CalRestoreReq } from "../../types/gen/CalRestoreReq";
import type { CalRestoreRes } from "../../types/gen/CalRestoreRes";
import type { CalSceneTimeClearReq } from "../../types/gen/CalSceneTimeClearReq";
import type { CalSceneTimeClearRes } from "../../types/gen/CalSceneTimeClearRes";
import type { CalSceneTimeListReq } from "../../types/gen/CalSceneTimeListReq";
import type { CalSceneTimeListRes } from "../../types/gen/CalSceneTimeListRes";
import type { CalSceneTimePreviewReq } from "../../types/gen/CalSceneTimePreviewReq";
import type { CalSceneTimePreviewRes } from "../../types/gen/CalSceneTimePreviewRes";
import type { CalSceneTimeRestoreReq } from "../../types/gen/CalSceneTimeRestoreReq";
import type { CalSceneTimeRestoreRes } from "../../types/gen/CalSceneTimeRestoreRes";
import type { CalSceneTimeSetReq } from "../../types/gen/CalSceneTimeSetReq";
import type { CalSceneTimeSetRes } from "../../types/gen/CalSceneTimeSetRes";
import type { CalTemplateListReq } from "../../types/gen/CalTemplateListReq";
import type { CalTemplateListRes } from "../../types/gen/CalTemplateListRes";
import type { CalUpdateReq } from "../../types/gen/CalUpdateReq";
import type { CalUpdateRes } from "../../types/gen/CalUpdateRes";
import type { CfgActivityMarkReq } from "../../types/gen/CfgActivityMarkReq";
import type { CfgActivityMarkRes } from "../../types/gen/CfgActivityMarkRes";
import type { CfgDiagMarkReq } from "../../types/gen/CfgDiagMarkReq";
import type { CfgDiagMarkRes } from "../../types/gen/CfgDiagMarkRes";
import type { CfgDiagReportGetReq } from "../../types/gen/CfgDiagReportGetReq";
import type { CfgDiagReportGetRes } from "../../types/gen/CfgDiagReportGetRes";
import type { CfgIncidentGetReq } from "../../types/gen/CfgIncidentGetReq";
import type { CfgIncidentGetRes } from "../../types/gen/CfgIncidentGetRes";
import type { CfgLocalGetReq } from "../../types/gen/CfgLocalGetReq";
import type { CfgLocalGetRes } from "../../types/gen/CfgLocalGetRes";
import type { CfgLocalSetReq } from "../../types/gen/CfgLocalSetReq";
import type { CfgLocalSetRes } from "../../types/gen/CfgLocalSetRes";
import type { CfgScopeGetReq } from "../../types/gen/CfgScopeGetReq";
import type { CfgScopeGetRes } from "../../types/gen/CfgScopeGetRes";
import type { CfgScopeSetReq } from "../../types/gen/CfgScopeSetReq";
import type { CfgScopeSetRes } from "../../types/gen/CfgScopeSetRes";
import type { CfgToolsChangeReq } from "../../types/gen/CfgToolsChangeReq";
import type { CfgToolsChangeRes } from "../../types/gen/CfgToolsChangeRes";
import type { CfgToolsGetReq } from "../../types/gen/CfgToolsGetReq";
import type { CfgToolsGetRes } from "../../types/gen/CfgToolsGetRes";
import type { EdCheckDismissalAddReq } from "../../types/gen/EdCheckDismissalAddReq";
import type { EdCheckDismissalAddRes } from "../../types/gen/EdCheckDismissalAddRes";
import type { EdCheckDismissalListReq } from "../../types/gen/EdCheckDismissalListReq";
import type { EdCheckDismissalListRes } from "../../types/gen/EdCheckDismissalListRes";
import type { EdCheckDismissalRemoveReq } from "../../types/gen/EdCheckDismissalRemoveReq";
import type { EdCheckDismissalRemoveRes } from "../../types/gen/EdCheckDismissalRemoveRes";
import type { EdDocCreateReq } from "../../types/gen/EdDocCreateReq";
import type { EdDocCreateRes } from "../../types/gen/EdDocCreateRes";
import type { EdDocLanguageSetReq } from "../../types/gen/EdDocLanguageSetReq";
import type { EdDocLanguageSetRes } from "../../types/gen/EdDocLanguageSetRes";
import type { EdDocOpenReq } from "../../types/gen/EdDocOpenReq";
import type { EdDocOpenRes } from "../../types/gen/EdDocOpenRes";
import type { EdDocRenameReq } from "../../types/gen/EdDocRenameReq";
import type { EdDocRenameRes } from "../../types/gen/EdDocRenameRes";
import type { EdDocSaveReq } from "../../types/gen/EdDocSaveReq";
import type { EdDocSaveRes } from "../../types/gen/EdDocSaveRes";
import type { EdLayoutGetReq } from "../../types/gen/EdLayoutGetReq";
import type { EdLayoutGetRes } from "../../types/gen/EdLayoutGetRes";
import type { EdLayoutSetReq } from "../../types/gen/EdLayoutSetReq";
import type { EdLayoutSetRes } from "../../types/gen/EdLayoutSetRes";
import type { EdResumeGetReq } from "../../types/gen/EdResumeGetReq";
import type { EdResumeGetRes } from "../../types/gen/EdResumeGetRes";
import type { EdResumeSetReq } from "../../types/gen/EdResumeSetReq";
import type { EdResumeSetRes } from "../../types/gen/EdResumeSetRes";
import type { IdeaArchiveReq } from "../../types/gen/IdeaArchiveReq";
import type { IdeaArchiveRes } from "../../types/gen/IdeaArchiveRes";
import type { IdeaCopyReq } from "../../types/gen/IdeaCopyReq";
import type { IdeaCopyRes } from "../../types/gen/IdeaCopyRes";
import type { IdeaCreateReq } from "../../types/gen/IdeaCreateReq";
import type { IdeaCreateRes } from "../../types/gen/IdeaCreateRes";
import type { IdeaDraftCreateReq } from "../../types/gen/IdeaDraftCreateReq";
import type { IdeaDraftCreateRes } from "../../types/gen/IdeaDraftCreateRes";
import type { IdeaGetReq } from "../../types/gen/IdeaGetReq";
import type { IdeaGetRes } from "../../types/gen/IdeaGetRes";
import type { IdeaLifecycleSetReq } from "../../types/gen/IdeaLifecycleSetReq";
import type { IdeaLifecycleSetRes } from "../../types/gen/IdeaLifecycleSetRes";
import type { IdeaListReq } from "../../types/gen/IdeaListReq";
import type { IdeaListRes } from "../../types/gen/IdeaListRes";
import type { IdeaRestoreReq } from "../../types/gen/IdeaRestoreReq";
import type { IdeaRestoreRes } from "../../types/gen/IdeaRestoreRes";
import type { IdeaReviewBeginReq } from "../../types/gen/IdeaReviewBeginReq";
import type { IdeaReviewBeginRes } from "../../types/gen/IdeaReviewBeginRes";
import type { IdeaReviewCloseReq } from "../../types/gen/IdeaReviewCloseReq";
import type { IdeaReviewCloseRes } from "../../types/gen/IdeaReviewCloseRes";
import type { IdeaReviewNextReq } from "../../types/gen/IdeaReviewNextReq";
import type { IdeaReviewNextRes } from "../../types/gen/IdeaReviewNextRes";
import type { IdeaReviewOpenReq } from "../../types/gen/IdeaReviewOpenReq";
import type { IdeaReviewOpenRes } from "../../types/gen/IdeaReviewOpenRes";
import type { IdeaReviewRateReq } from "../../types/gen/IdeaReviewRateReq";
import type { IdeaReviewRateRes } from "../../types/gen/IdeaReviewRateRes";
import type { IdeaReviewUndoReq } from "../../types/gen/IdeaReviewUndoReq";
import type { IdeaReviewUndoRes } from "../../types/gen/IdeaReviewUndoRes";
import type { IdeaShareReq } from "../../types/gen/IdeaShareReq";
import type { IdeaShareRes } from "../../types/gen/IdeaShareRes";
import type { IdeaTagCreateReq } from "../../types/gen/IdeaTagCreateReq";
import type { IdeaTagCreateRes } from "../../types/gen/IdeaTagCreateRes";
import type { IdeaTagLinkReq } from "../../types/gen/IdeaTagLinkReq";
import type { IdeaTagLinkRes } from "../../types/gen/IdeaTagLinkRes";
import type { IdeaTagListReq } from "../../types/gen/IdeaTagListReq";
import type { IdeaTagListRes } from "../../types/gen/IdeaTagListRes";
import type { IdeaTagRemoveReq } from "../../types/gen/IdeaTagRemoveReq";
import type { IdeaTagRemoveRes } from "../../types/gen/IdeaTagRemoveRes";
import type { IdeaTagRenameReq } from "../../types/gen/IdeaTagRenameReq";
import type { IdeaTagRenameRes } from "../../types/gen/IdeaTagRenameRes";
import type { IdeaUnshareReq } from "../../types/gen/IdeaUnshareReq";
import type { IdeaUnshareRes } from "../../types/gen/IdeaUnshareRes";
import type { IdeaUpdateReq } from "../../types/gen/IdeaUpdateReq";
import type { IdeaUpdateRes } from "../../types/gen/IdeaUpdateRes";
import type { IdeaUseAttachReq } from "../../types/gen/IdeaUseAttachReq";
import type { IdeaUseAttachRes } from "../../types/gen/IdeaUseAttachRes";
import type { IdeaUseDetachReq } from "../../types/gen/IdeaUseDetachReq";
import type { IdeaUseDetachRes } from "../../types/gen/IdeaUseDetachRes";
import type { IdeaUseListReq } from "../../types/gen/IdeaUseListReq";
import type { IdeaUseListRes } from "../../types/gen/IdeaUseListRes";
import type { IdeaUseRestoreReq } from "../../types/gen/IdeaUseRestoreReq";
import type { IdeaUseRestoreRes } from "../../types/gen/IdeaUseRestoreRes";
import type { IdeaUseSetReq } from "../../types/gen/IdeaUseSetReq";
import type { IdeaUseSetRes } from "../../types/gen/IdeaUseSetRes";
import type { JourGoalArchiveReq } from "../../types/gen/JourGoalArchiveReq";
import type { JourGoalArchiveRes } from "../../types/gen/JourGoalArchiveRes";
import type { JourGoalCreateReq } from "../../types/gen/JourGoalCreateReq";
import type { JourGoalCreateRes } from "../../types/gen/JourGoalCreateRes";
import type { JourGoalListReq } from "../../types/gen/JourGoalListReq";
import type { JourGoalListRes } from "../../types/gen/JourGoalListRes";
import type { JourGoalPausedSetReq } from "../../types/gen/JourGoalPausedSetReq";
import type { JourGoalPausedSetRes } from "../../types/gen/JourGoalPausedSetRes";
import type { JourGoalPinAddReq } from "../../types/gen/JourGoalPinAddReq";
import type { JourGoalPinAddRes } from "../../types/gen/JourGoalPinAddRes";
import type { JourGoalPinListReq } from "../../types/gen/JourGoalPinListReq";
import type { JourGoalPinListRes } from "../../types/gen/JourGoalPinListRes";
import type { JourGoalPinRemoveReq } from "../../types/gen/JourGoalPinRemoveReq";
import type { JourGoalPinRemoveRes } from "../../types/gen/JourGoalPinRemoveRes";
import type { JourGoalPinSortReq } from "../../types/gen/JourGoalPinSortReq";
import type { JourGoalPinSortRes } from "../../types/gen/JourGoalPinSortRes";
import type { JourGoalProgressGetReq } from "../../types/gen/JourGoalProgressGetReq";
import type { JourGoalProgressGetRes } from "../../types/gen/JourGoalProgressGetRes";
import type { JourGoalRestoreReq } from "../../types/gen/JourGoalRestoreReq";
import type { JourGoalRestoreRes } from "../../types/gen/JourGoalRestoreRes";
import type { JourGoalTargetSetReq } from "../../types/gen/JourGoalTargetSetReq";
import type { JourGoalTargetSetRes } from "../../types/gen/JourGoalTargetSetRes";
import type { JourMilestoneCreateReq } from "../../types/gen/JourMilestoneCreateReq";
import type { JourMilestoneCreateRes } from "../../types/gen/JourMilestoneCreateRes";
import type { JourMilestoneHiddenSetReq } from "../../types/gen/JourMilestoneHiddenSetReq";
import type { JourMilestoneHiddenSetRes } from "../../types/gen/JourMilestoneHiddenSetRes";
import type { JourMilestoneListReq } from "../../types/gen/JourMilestoneListReq";
import type { JourMilestoneListRes } from "../../types/gen/JourMilestoneListRes";
import type { JourMilestoneReachedSetReq } from "../../types/gen/JourMilestoneReachedSetReq";
import type { JourMilestoneReachedSetRes } from "../../types/gen/JourMilestoneReachedSetRes";
import type { JourMilestoneRenameReq } from "../../types/gen/JourMilestoneRenameReq";
import type { JourMilestoneRenameRes } from "../../types/gen/JourMilestoneRenameRes";
import type { JourNoteAddReq } from "../../types/gen/JourNoteAddReq";
import type { JourNoteAddRes } from "../../types/gen/JourNoteAddRes";
import type { JourNoteDeleteReq } from "../../types/gen/JourNoteDeleteReq";
import type { JourNoteDeleteRes } from "../../types/gen/JourNoteDeleteRes";
import type { JourNoteEditReq } from "../../types/gen/JourNoteEditReq";
import type { JourNoteEditRes } from "../../types/gen/JourNoteEditRes";
import type { JourNoteLatestGetReq } from "../../types/gen/JourNoteLatestGetReq";
import type { JourNoteLatestGetRes } from "../../types/gen/JourNoteLatestGetRes";
import type { JourNoteListReq } from "../../types/gen/JourNoteListReq";
import type { JourNoteListRes } from "../../types/gen/JourNoteListRes";
import type { JourOutputGetReq } from "../../types/gen/JourOutputGetReq";
import type { JourOutputGetRes } from "../../types/gen/JourOutputGetRes";
import type { JourPinAddReq } from "../../types/gen/JourPinAddReq";
import type { JourPinAddRes } from "../../types/gen/JourPinAddRes";
import type { JourPinListReq } from "../../types/gen/JourPinListReq";
import type { JourPinListRes } from "../../types/gen/JourPinListRes";
import type { JourPinRemoveReq } from "../../types/gen/JourPinRemoveReq";
import type { JourPinRemoveRes } from "../../types/gen/JourPinRemoveRes";
import type { JourPinSortReq } from "../../types/gen/JourPinSortReq";
import type { JourPinSortRes } from "../../types/gen/JourPinSortRes";
import type { JourSessionListReq } from "../../types/gen/JourSessionListReq";
import type { JourSessionListRes } from "../../types/gen/JourSessionListRes";
import type { LibChapterCreateReq } from "../../types/gen/LibChapterCreateReq";
import type { LibChapterCreateRes } from "../../types/gen/LibChapterCreateRes";
import type { LibChapterListReq } from "../../types/gen/LibChapterListReq";
import type { LibChapterListRes } from "../../types/gen/LibChapterListRes";
import type { LibChapterMoveReq } from "../../types/gen/LibChapterMoveReq";
import type { LibChapterMoveRes } from "../../types/gen/LibChapterMoveRes";
import type { LibChapterSplitReq } from "../../types/gen/LibChapterSplitReq";
import type { LibChapterSplitRes } from "../../types/gen/LibChapterSplitRes";
import type { LibChapterSplitPreviewReq } from "../../types/gen/LibChapterSplitPreviewReq";
import type { LibChapterSplitPreviewRes } from "../../types/gen/LibChapterSplitPreviewRes";
import type { LibChapterSplitUndoReq } from "../../types/gen/LibChapterSplitUndoReq";
import type { LibChapterSplitUndoRes } from "../../types/gen/LibChapterSplitUndoRes";
import type { LibChapterStagesGetReq } from "../../types/gen/LibChapterStagesGetReq";
import type { LibChapterStagesGetRes } from "../../types/gen/LibChapterStagesGetRes";
import type { LibChapterUpdateReq } from "../../types/gen/LibChapterUpdateReq";
import type { LibChapterUpdateRes } from "../../types/gen/LibChapterUpdateRes";
import type { LibChaptersMoveReq } from "../../types/gen/LibChaptersMoveReq";
import type { LibChaptersMoveRes } from "../../types/gen/LibChaptersMoveRes";
import type { LibChaptersMoveUndoReq } from "../../types/gen/LibChaptersMoveUndoReq";
import type { LibChaptersMoveUndoRes } from "../../types/gen/LibChaptersMoveUndoRes";
import type { LibDocOriginGetReq } from "../../types/gen/LibDocOriginGetReq";
import type { LibDocOriginGetRes } from "../../types/gen/LibDocOriginGetRes";
import type { LibDocPlaceGetReq } from "../../types/gen/LibDocPlaceGetReq";
import type { LibDocPlaceGetRes } from "../../types/gen/LibDocPlaceGetRes";
import type { LibDraftCopyReq } from "../../types/gen/LibDraftCopyReq";
import type { LibDraftCopyRes } from "../../types/gen/LibDraftCopyRes";
import type { LibDraftCopyUndoReq } from "../../types/gen/LibDraftCopyUndoReq";
import type { LibDraftCopyUndoRes } from "../../types/gen/LibDraftCopyUndoRes";
import type { LibDraftListReq } from "../../types/gen/LibDraftListReq";
import type { LibDraftListRes } from "../../types/gen/LibDraftListRes";
import type { LibDraftMoveReq } from "../../types/gen/LibDraftMoveReq";
import type { LibDraftMoveRes } from "../../types/gen/LibDraftMoveRes";
import type { LibDraftToChapterReq } from "../../types/gen/LibDraftToChapterReq";
import type { LibDraftToChapterRes } from "../../types/gen/LibDraftToChapterRes";
import type { LibDraftToChapterUndoReq } from "../../types/gen/LibDraftToChapterUndoReq";
import type { LibDraftToChapterUndoRes } from "../../types/gen/LibDraftToChapterUndoRes";
import type { LibDraftsMoveReq } from "../../types/gen/LibDraftsMoveReq";
import type { LibDraftsMoveRes } from "../../types/gen/LibDraftsMoveRes";
import type { LibDraftsMoveUndoReq } from "../../types/gen/LibDraftsMoveUndoReq";
import type { LibDraftsMoveUndoRes } from "../../types/gen/LibDraftsMoveUndoRes";
import type { LibImageImportReq } from "../../types/gen/LibImageImportReq";
import type { LibImageImportRes } from "../../types/gen/LibImageImportRes";
import type { LibImageListReq } from "../../types/gen/LibImageListReq";
import type { LibImageListRes } from "../../types/gen/LibImageListRes";
import type { LibImageReadReq } from "../../types/gen/LibImageReadReq";
import type { LibProgressConfirmReq } from "../../types/gen/LibProgressConfirmReq";
import type { LibProgressConfirmRes } from "../../types/gen/LibProgressConfirmRes";
import type { LibProgressConfirmManyReq } from "../../types/gen/LibProgressConfirmManyReq";
import type { LibProgressConfirmManyRes } from "../../types/gen/LibProgressConfirmManyRes";
import type { LibProgressConfirmManyPreviewReq } from "../../types/gen/LibProgressConfirmManyPreviewReq";
import type { LibProgressConfirmManyPreviewRes } from "../../types/gen/LibProgressConfirmManyPreviewRes";
import type { LibProgressConfirmManyUndoReq } from "../../types/gen/LibProgressConfirmManyUndoReq";
import type { LibProgressConfirmManyUndoRes } from "../../types/gen/LibProgressConfirmManyUndoRes";
import type { LibProgressGetReq } from "../../types/gen/LibProgressGetReq";
import type { LibProgressGetRes } from "../../types/gen/LibProgressGetRes";
import type { LibProgressRevokeReq } from "../../types/gen/LibProgressRevokeReq";
import type { LibProgressRevokeRes } from "../../types/gen/LibProgressRevokeRes";
import type { LibProgressUndoReq } from "../../types/gen/LibProgressUndoReq";
import type { LibProgressUndoRes } from "../../types/gen/LibProgressUndoRes";
import type { LibReviewListReq } from "../../types/gen/LibReviewListReq";
import type { LibReviewListRes } from "../../types/gen/LibReviewListRes";
import type { LibReviewResolveReq } from "../../types/gen/LibReviewResolveReq";
import type { LibReviewResolveRes } from "../../types/gen/LibReviewResolveRes";
import type { LibShelfListReq } from "../../types/gen/LibShelfListReq";
import type { LibShelfListRes } from "../../types/gen/LibShelfListRes";
import type { LibStoryCreateReq } from "../../types/gen/LibStoryCreateReq";
import type { LibStoryCreateRes } from "../../types/gen/LibStoryCreateRes";
import type { LibStoryGetReq } from "../../types/gen/LibStoryGetReq";
import type { LibStoryGetRes } from "../../types/gen/LibStoryGetRes";
import type { LibStoryUpdateReq } from "../../types/gen/LibStoryUpdateReq";
import type { LibStoryUpdateRes } from "../../types/gen/LibStoryUpdateRes";
import type { LibVolumeChaptersMoveReq } from "../../types/gen/LibVolumeChaptersMoveReq";
import type { LibVolumeChaptersMoveRes } from "../../types/gen/LibVolumeChaptersMoveRes";
import type { LibVolumeCreateReq } from "../../types/gen/LibVolumeCreateReq";
import type { LibVolumeCreateRes } from "../../types/gen/LibVolumeCreateRes";
import type { LibVolumeDeleteReq } from "../../types/gen/LibVolumeDeleteReq";
import type { LibVolumeDeleteRes } from "../../types/gen/LibVolumeDeleteRes";
import type { LibVolumeDeleteUndoReq } from "../../types/gen/LibVolumeDeleteUndoReq";
import type { LibVolumeDeleteUndoRes } from "../../types/gen/LibVolumeDeleteUndoRes";
import type { LibVolumeMoveReq } from "../../types/gen/LibVolumeMoveReq";
import type { LibVolumeMoveRes } from "../../types/gen/LibVolumeMoveRes";
import type { LibVolumeUpdateReq } from "../../types/gen/LibVolumeUpdateReq";
import type { LibVolumeUpdateRes } from "../../types/gen/LibVolumeUpdateRes";
import type { PropAnswerAddReq } from "../../types/gen/PropAnswerAddReq";
import type { PropAnswerAddRes } from "../../types/gen/PropAnswerAddRes";
import type { PropAnswerFinalSetReq } from "../../types/gen/PropAnswerFinalSetReq";
import type { PropAnswerFinalSetRes } from "../../types/gen/PropAnswerFinalSetRes";
import type { PropAnswerRemoveReq } from "../../types/gen/PropAnswerRemoveReq";
import type { PropAnswerRemoveRes } from "../../types/gen/PropAnswerRemoveRes";
import type { PropAnswerReviseReq } from "../../types/gen/PropAnswerReviseReq";
import type { PropAnswerReviseRes } from "../../types/gen/PropAnswerReviseRes";
import type { PropArchiveReq } from "../../types/gen/PropArchiveReq";
import type { PropArchiveRes } from "../../types/gen/PropArchiveRes";
import type { PropChapterTurnsCountReq } from "../../types/gen/PropChapterTurnsCountReq";
import type { PropChapterTurnsCountRes } from "../../types/gen/PropChapterTurnsCountRes";
import type { PropCloseReq } from "../../types/gen/PropCloseReq";
import type { PropCloseRes } from "../../types/gen/PropCloseRes";
import type { PropClosingGetReq } from "../../types/gen/PropClosingGetReq";
import type { PropClosingGetRes } from "../../types/gen/PropClosingGetRes";
import type { PropClosingKeepReq } from "../../types/gen/PropClosingKeepReq";
import type { PropClosingKeepRes } from "../../types/gen/PropClosingKeepRes";
import type { PropClosingRestoreReq } from "../../types/gen/PropClosingRestoreReq";
import type { PropClosingRestoreRes } from "../../types/gen/PropClosingRestoreRes";
import type { PropClosingSuggestReq } from "../../types/gen/PropClosingSuggestReq";
import type { PropClosingSuggestRes } from "../../types/gen/PropClosingSuggestRes";
import type { PropCreateReq } from "../../types/gen/PropCreateReq";
import type { PropCreateRes } from "../../types/gen/PropCreateRes";
import type { PropGetReq } from "../../types/gen/PropGetReq";
import type { PropGetRes } from "../../types/gen/PropGetRes";
import type { PropListReq } from "../../types/gen/PropListReq";
import type { PropListRes } from "../../types/gen/PropListRes";
import type { PropNoteSetReq } from "../../types/gen/PropNoteSetReq";
import type { PropNoteSetRes } from "../../types/gen/PropNoteSetRes";
import type { PropOrphanHiddenSetReq } from "../../types/gen/PropOrphanHiddenSetReq";
import type { PropOrphanHiddenSetRes } from "../../types/gen/PropOrphanHiddenSetRes";
import type { PropParticipantAddReq } from "../../types/gen/PropParticipantAddReq";
import type { PropParticipantAddRes } from "../../types/gen/PropParticipantAddRes";
import type { PropParticipantRemoveReq } from "../../types/gen/PropParticipantRemoveReq";
import type { PropParticipantRemoveRes } from "../../types/gen/PropParticipantRemoveRes";
import type { PropQuestionSetReq } from "../../types/gen/PropQuestionSetReq";
import type { PropQuestionSetRes } from "../../types/gen/PropQuestionSetRes";
import type { PropReopenReq } from "../../types/gen/PropReopenReq";
import type { PropReopenRes } from "../../types/gen/PropReopenRes";
import type { PropRestoreReq } from "../../types/gen/PropRestoreReq";
import type { PropRestoreRes } from "../../types/gen/PropRestoreRes";
import type { PropTableGetReq } from "../../types/gen/PropTableGetReq";
import type { PropTableGetRes } from "../../types/gen/PropTableGetRes";
import type { PropTurnCreateReq } from "../../types/gen/PropTurnCreateReq";
import type { PropTurnCreateRes } from "../../types/gen/PropTurnCreateRes";
import type { PropTurnHiddenSetReq } from "../../types/gen/PropTurnHiddenSetReq";
import type { PropTurnHiddenSetRes } from "../../types/gen/PropTurnHiddenSetRes";
import type { PropTurnListReq } from "../../types/gen/PropTurnListReq";
import type { PropTurnListRes } from "../../types/gen/PropTurnListRes";
import type { PropTurnOrderSetReq } from "../../types/gen/PropTurnOrderSetReq";
import type { PropTurnOrderSetRes } from "../../types/gen/PropTurnOrderSetRes";
import type { PropTurnRemoveReq } from "../../types/gen/PropTurnRemoveReq";
import type { PropTurnRemoveRes } from "../../types/gen/PropTurnRemoveRes";
import type { PropTurnRestoreReq } from "../../types/gen/PropTurnRestoreReq";
import type { PropTurnRestoreRes } from "../../types/gen/PropTurnRestoreRes";
import type { PropTurnUpdateReq } from "../../types/gen/PropTurnUpdateReq";
import type { PropTurnUpdateRes } from "../../types/gen/PropTurnUpdateRes";
import type { PubProgressGetReq } from "../../types/gen/PubProgressGetReq";
import type { PubProgressGetRes } from "../../types/gen/PubProgressGetRes";
import type { PubReadinessConfirmReq } from "../../types/gen/PubReadinessConfirmReq";
import type { PubReadinessConfirmRes } from "../../types/gen/PubReadinessConfirmRes";
import type { PubReadinessRevokeReq } from "../../types/gen/PubReadinessRevokeReq";
import type { PubReadinessRevokeRes } from "../../types/gen/PubReadinessRevokeRes";
import type { PubRecordAddReq } from "../../types/gen/PubRecordAddReq";
import type { PubRecordAddRes } from "../../types/gen/PubRecordAddRes";
import type { PubRecordAddManyReq } from "../../types/gen/PubRecordAddManyReq";
import type { PubRecordAddManyRes } from "../../types/gen/PubRecordAddManyRes";
import type { PubRecordBindReq } from "../../types/gen/PubRecordBindReq";
import type { PubRecordBindRes } from "../../types/gen/PubRecordBindRes";
import type { PubRecordListReq } from "../../types/gen/PubRecordListReq";
import type { PubRecordListRes } from "../../types/gen/PubRecordListRes";
import type { PubRecordRestoreReq } from "../../types/gen/PubRecordRestoreReq";
import type { PubRecordRestoreRes } from "../../types/gen/PubRecordRestoreRes";
import type { PubRecordUpdateReq } from "../../types/gen/PubRecordUpdateReq";
import type { PubRecordUpdateRes } from "../../types/gen/PubRecordUpdateRes";
import type { PubRecordVoidReq } from "../../types/gen/PubRecordVoidReq";
import type { PubRecordVoidRes } from "../../types/gen/PubRecordVoidRes";
import type { PubStoryProgressGetReq } from "../../types/gen/PubStoryProgressGetReq";
import type { PubStoryProgressGetRes } from "../../types/gen/PubStoryProgressGetRes";
import type { PubTargetCreateReq } from "../../types/gen/PubTargetCreateReq";
import type { PubTargetCreateRes } from "../../types/gen/PubTargetCreateRes";
import type { PubTargetDefaultGetReq } from "../../types/gen/PubTargetDefaultGetReq";
import type { PubTargetDefaultGetRes } from "../../types/gen/PubTargetDefaultGetRes";
import type { PubTargetDefaultSetReq } from "../../types/gen/PubTargetDefaultSetReq";
import type { PubTargetDefaultSetRes } from "../../types/gen/PubTargetDefaultSetRes";
import type { PubTargetRenameReq } from "../../types/gen/PubTargetRenameReq";
import type { PubTargetRenameRes } from "../../types/gen/PubTargetRenameRes";
import type { RelCreateReq } from "../../types/gen/RelCreateReq";
import type { RelCreateRes } from "../../types/gen/RelCreateRes";
import type { RelFamilyGetReq } from "../../types/gen/RelFamilyGetReq";
import type { RelFamilyGetRes } from "../../types/gen/RelFamilyGetRes";
import type { RelKinshipGetReq } from "../../types/gen/RelKinshipGetReq";
import type { RelKinshipGetRes } from "../../types/gen/RelKinshipGetRes";
import type { RelListReq } from "../../types/gen/RelListReq";
import type { RelListRes } from "../../types/gen/RelListRes";
import type { RelOccupantsListReq } from "../../types/gen/RelOccupantsListReq";
import type { RelOccupantsListRes } from "../../types/gen/RelOccupantsListRes";
import type { RelPlaceTreeReq } from "../../types/gen/RelPlaceTreeReq";
import type { RelPlaceTreeRes } from "../../types/gen/RelPlaceTreeRes";
import type { RelRankAtGetReq } from "../../types/gen/RelRankAtGetReq";
import type { RelRankAtGetRes } from "../../types/gen/RelRankAtGetRes";
import type { RelRankHistoryGetReq } from "../../types/gen/RelRankHistoryGetReq";
import type { RelRankHistoryGetRes } from "../../types/gen/RelRankHistoryGetRes";
import type { RelRankHoldersGetReq } from "../../types/gen/RelRankHoldersGetReq";
import type { RelRankHoldersGetRes } from "../../types/gen/RelRankHoldersGetRes";
import type { RelRankHoldingAddReq } from "../../types/gen/RelRankHoldingAddReq";
import type { RelRankHoldingAddRes } from "../../types/gen/RelRankHoldingAddRes";
import type { RelRankHoldingRemoveReq } from "../../types/gen/RelRankHoldingRemoveReq";
import type { RelRankHoldingRemoveRes } from "../../types/gen/RelRankHoldingRemoveRes";
import type { RelRankHoldingUpdateReq } from "../../types/gen/RelRankHoldingUpdateReq";
import type { RelRankHoldingUpdateRes } from "../../types/gen/RelRankHoldingUpdateRes";
import type { RelRankLevelsSetReq } from "../../types/gen/RelRankLevelsSetReq";
import type { RelRankLevelsSetRes } from "../../types/gen/RelRankLevelsSetRes";
import type { RelRankSystemArchiveReq } from "../../types/gen/RelRankSystemArchiveReq";
import type { RelRankSystemArchiveRes } from "../../types/gen/RelRankSystemArchiveRes";
import type { RelRankSystemCreateReq } from "../../types/gen/RelRankSystemCreateReq";
import type { RelRankSystemCreateRes } from "../../types/gen/RelRankSystemCreateRes";
import type { RelRankSystemListReq } from "../../types/gen/RelRankSystemListReq";
import type { RelRankSystemListRes } from "../../types/gen/RelRankSystemListRes";
import type { RelRankSystemRenameReq } from "../../types/gen/RelRankSystemRenameReq";
import type { RelRankSystemRenameRes } from "../../types/gen/RelRankSystemRenameRes";
import type { RelRankSystemRestoreReq } from "../../types/gen/RelRankSystemRestoreReq";
import type { RelRankSystemRestoreRes } from "../../types/gen/RelRankSystemRestoreRes";
import type { RelRemovalPreviewReq } from "../../types/gen/RelRemovalPreviewReq";
import type { RelRemovalPreviewRes } from "../../types/gen/RelRemovalPreviewRes";
import type { RelRemoveReq } from "../../types/gen/RelRemoveReq";
import type { RelRemoveRes } from "../../types/gen/RelRemoveRes";
import type { RelRemovedListReq } from "../../types/gen/RelRemovedListReq";
import type { RelRemovedListRes } from "../../types/gen/RelRemovedListRes";
import type { RelRestoreReq } from "../../types/gen/RelRestoreReq";
import type { RelRestoreRes } from "../../types/gen/RelRestoreRes";
import type { RelSkillAtGetReq } from "../../types/gen/RelSkillAtGetReq";
import type { RelSkillAtGetRes } from "../../types/gen/RelSkillAtGetRes";
import type { RelSkillHistoryGetReq } from "../../types/gen/RelSkillHistoryGetReq";
import type { RelSkillHistoryGetRes } from "../../types/gen/RelSkillHistoryGetRes";
import type { RelSkillLearnersGetReq } from "../../types/gen/RelSkillLearnersGetReq";
import type { RelSkillLearnersGetRes } from "../../types/gen/RelSkillLearnersGetRes";
import type { RelSkillPrereqsSetReq } from "../../types/gen/RelSkillPrereqsSetReq";
import type { RelSkillPrereqsSetRes } from "../../types/gen/RelSkillPrereqsSetRes";
import type { RelSkillRecordAddReq } from "../../types/gen/RelSkillRecordAddReq";
import type { RelSkillRecordAddRes } from "../../types/gen/RelSkillRecordAddRes";
import type { RelSkillRecordRemoveReq } from "../../types/gen/RelSkillRecordRemoveReq";
import type { RelSkillRecordRemoveRes } from "../../types/gen/RelSkillRecordRemoveRes";
import type { RelSkillRemoveReq } from "../../types/gen/RelSkillRemoveReq";
import type { RelSkillRemoveRes } from "../../types/gen/RelSkillRemoveRes";
import type { RelSkillSaveReq } from "../../types/gen/RelSkillSaveReq";
import type { RelSkillSaveRes } from "../../types/gen/RelSkillSaveRes";
import type { RelSkillTreeArchiveReq } from "../../types/gen/RelSkillTreeArchiveReq";
import type { RelSkillTreeArchiveRes } from "../../types/gen/RelSkillTreeArchiveRes";
import type { RelSkillTreeCreateReq } from "../../types/gen/RelSkillTreeCreateReq";
import type { RelSkillTreeCreateRes } from "../../types/gen/RelSkillTreeCreateRes";
import type { RelSkillTreeGetReq } from "../../types/gen/RelSkillTreeGetReq";
import type { RelSkillTreeGetRes } from "../../types/gen/RelSkillTreeGetRes";
import type { RelSkillTreeListReq } from "../../types/gen/RelSkillTreeListReq";
import type { RelSkillTreeListRes } from "../../types/gen/RelSkillTreeListRes";
import type { RelSkillTreeRenameReq } from "../../types/gen/RelSkillTreeRenameReq";
import type { RelSkillTreeRenameRes } from "../../types/gen/RelSkillTreeRenameRes";
import type { RelSkillTreeRestoreReq } from "../../types/gen/RelSkillTreeRestoreReq";
import type { RelSkillTreeRestoreRes } from "../../types/gen/RelSkillTreeRestoreRes";
import type { RelSpansSetReq } from "../../types/gen/RelSpansSetReq";
import type { RelSpansSetRes } from "../../types/gen/RelSpansSetRes";
import type { RelTransferReq } from "../../types/gen/RelTransferReq";
import type { RelTransferRes } from "../../types/gen/RelTransferRes";
import type { RelTransferUndoReq } from "../../types/gen/RelTransferUndoReq";
import type { RelTransferUndoRes } from "../../types/gen/RelTransferUndoRes";
import type { RelTypeCreateReq } from "../../types/gen/RelTypeCreateReq";
import type { RelTypeCreateRes } from "../../types/gen/RelTypeCreateRes";
import type { RelTypeListReq } from "../../types/gen/RelTypeListReq";
import type { RelTypeListRes } from "../../types/gen/RelTypeListRes";
import type { RelTypeRemovalPreviewReq } from "../../types/gen/RelTypeRemovalPreviewReq";
import type { RelTypeRemovalPreviewRes } from "../../types/gen/RelTypeRemovalPreviewRes";
import type { RelTypeRemoveReq } from "../../types/gen/RelTypeRemoveReq";
import type { RelTypeRemoveRes } from "../../types/gen/RelTypeRemoveRes";
import type { RelTypeRestoreReq } from "../../types/gen/RelTypeRestoreReq";
import type { RelTypeRestoreRes } from "../../types/gen/RelTypeRestoreRes";
import type { RelTypeSeedReq } from "../../types/gen/RelTypeSeedReq";
import type { RelTypeSeedRes } from "../../types/gen/RelTypeSeedRes";
import type { RelUpdateReq } from "../../types/gen/RelUpdateReq";
import type { RelUpdateRes } from "../../types/gen/RelUpdateRes";
import type { SearchQueryReq } from "../../types/gen/SearchQueryReq";
import type { SearchQueryRes } from "../../types/gen/SearchQueryRes";
import type { SearchStatusReq } from "../../types/gen/SearchStatusReq";
import type { SearchStatusRes } from "../../types/gen/SearchStatusRes";
import type { SearchTargetResolveReq } from "../../types/gen/SearchTargetResolveReq";
import type { SearchTargetResolveRes } from "../../types/gen/SearchTargetResolveRes";
import type { TlArcArchiveReq } from "../../types/gen/TlArcArchiveReq";
import type { TlArcArchiveRes } from "../../types/gen/TlArcArchiveRes";
import type { TlArcCreateReq } from "../../types/gen/TlArcCreateReq";
import type { TlArcCreateRes } from "../../types/gen/TlArcCreateRes";
import type { TlArcMemberAddReq } from "../../types/gen/TlArcMemberAddReq";
import type { TlArcMemberAddRes } from "../../types/gen/TlArcMemberAddRes";
import type { TlArcMemberRemoveReq } from "../../types/gen/TlArcMemberRemoveReq";
import type { TlArcMemberRemoveRes } from "../../types/gen/TlArcMemberRemoveRes";
import type { TlArcRestoreReq } from "../../types/gen/TlArcRestoreReq";
import type { TlArcRestoreRes } from "../../types/gen/TlArcRestoreRes";
import type { TlArcSaveReq } from "../../types/gen/TlArcSaveReq";
import type { TlArcSaveRes } from "../../types/gen/TlArcSaveRes";
import type { TlArcUpdateReq } from "../../types/gen/TlArcUpdateReq";
import type { TlArcUpdateRes } from "../../types/gen/TlArcUpdateRes";
import type { TlChapterScenesGetReq } from "../../types/gen/TlChapterScenesGetReq";
import type { TlChapterScenesGetRes } from "../../types/gen/TlChapterScenesGetRes";
import type { TlLastScenesReq } from "../../types/gen/TlLastScenesReq";
import type { TlLastScenesRes } from "../../types/gen/TlLastScenesRes";
import type { TlNarrativeListReq } from "../../types/gen/TlNarrativeListReq";
import type { TlNarrativeListRes } from "../../types/gen/TlNarrativeListRes";
import type { TlSceneArchiveReq } from "../../types/gen/TlSceneArchiveReq";
import type { TlSceneArchiveRes } from "../../types/gen/TlSceneArchiveRes";
import type { TlSceneCreateReq } from "../../types/gen/TlSceneCreateReq";
import type { TlSceneCreateRes } from "../../types/gen/TlSceneCreateRes";
import type { TlSceneCreateFromTextReq } from "../../types/gen/TlSceneCreateFromTextReq";
import type { TlSceneCreateFromTextRes } from "../../types/gen/TlSceneCreateFromTextRes";
import type { TlSceneMoveReq } from "../../types/gen/TlSceneMoveReq";
import type { TlSceneMoveRes } from "../../types/gen/TlSceneMoveRes";
import type { TlSceneRestoreReq } from "../../types/gen/TlSceneRestoreReq";
import type { TlSceneRestoreRes } from "../../types/gen/TlSceneRestoreRes";
import type { TlSceneUpdateReq } from "../../types/gen/TlSceneUpdateReq";
import type { TlSceneUpdateRes } from "../../types/gen/TlSceneUpdateRes";
import type { TlScenesMoveReq } from "../../types/gen/TlScenesMoveReq";
import type { TlScenesMoveRes } from "../../types/gen/TlScenesMoveRes";
import type { TlTimelineAllListReq } from "../../types/gen/TlTimelineAllListReq";
import type { TlTimelineAllListRes } from "../../types/gen/TlTimelineAllListRes";
import type { TlTimelineCreateReq } from "../../types/gen/TlTimelineCreateReq";
import type { TlTimelineCreateRes } from "../../types/gen/TlTimelineCreateRes";
import type { TlTimelineListReq } from "../../types/gen/TlTimelineListReq";
import type { TlTimelineListRes } from "../../types/gen/TlTimelineListRes";
import type { TlTimelineRenameReq } from "../../types/gen/TlTimelineRenameReq";
import type { TlTimelineRenameRes } from "../../types/gen/TlTimelineRenameRes";
import type { TlViewGetReq } from "../../types/gen/TlViewGetReq";
import type { TlViewGetRes } from "../../types/gen/TlViewGetRes";
import type { TrDraftListReq } from "../../types/gen/TrDraftListReq";
import type { TrDraftListRes } from "../../types/gen/TrDraftListRes";
import type { TrReviewRecordReq } from "../../types/gen/TrReviewRecordReq";
import type { TrReviewRecordRes } from "../../types/gen/TrReviewRecordRes";
import type { TrReviewUndoReq } from "../../types/gen/TrReviewUndoReq";
import type { TrReviewUndoRes } from "../../types/gen/TrReviewUndoRes";
import type { TrSourceClearReq } from "../../types/gen/TrSourceClearReq";
import type { TrSourceClearRes } from "../../types/gen/TrSourceClearRes";
import type { TrSourceClearUndoReq } from "../../types/gen/TrSourceClearUndoReq";
import type { TrSourceClearUndoRes } from "../../types/gen/TrSourceClearUndoRes";
import type { TrSourceListReq } from "../../types/gen/TrSourceListReq";
import type { TrSourceListRes } from "../../types/gen/TrSourceListRes";
import type { TrSourceSetReq } from "../../types/gen/TrSourceSetReq";
import type { TrSourceSetRes } from "../../types/gen/TrSourceSetRes";
import type { TrStoryStatusReq } from "../../types/gen/TrStoryStatusReq";
import type { TrStoryStatusRes } from "../../types/gen/TrStoryStatusRes";
import type { TrTermCopyReq } from "../../types/gen/TrTermCopyReq";
import type { TrTermCopyRes } from "../../types/gen/TrTermCopyRes";
import type { TrTermCopyPreviewReq } from "../../types/gen/TrTermCopyPreviewReq";
import type { TrTermCopyPreviewRes } from "../../types/gen/TrTermCopyPreviewRes";
import type { TrTermListReq } from "../../types/gen/TrTermListReq";
import type { TrTermListRes } from "../../types/gen/TrTermListRes";
import type { TrTermMissingListReq } from "../../types/gen/TrTermMissingListReq";
import type { TrTermMissingListRes } from "../../types/gen/TrTermMissingListRes";
import type { TrTermRemoveReq } from "../../types/gen/TrTermRemoveReq";
import type { TrTermRemoveRes } from "../../types/gen/TrTermRemoveRes";
import type { TrTermSaveReq } from "../../types/gen/TrTermSaveReq";
import type { TrTermSaveRes } from "../../types/gen/TrTermSaveRes";
import type { TrTermStatusSetReq } from "../../types/gen/TrTermStatusSetReq";
import type { TrTermStatusSetRes } from "../../types/gen/TrTermStatusSetRes";
import type { TrTranslationCreateReq } from "../../types/gen/TrTranslationCreateReq";
import type { TrTranslationCreateRes } from "../../types/gen/TrTranslationCreateRes";
import type { TrTranslationListReq } from "../../types/gen/TrTranslationListReq";
import type { TrTranslationListRes } from "../../types/gen/TrTranslationListRes";
import type { VaultAppInfoGetReq } from "../../types/gen/VaultAppInfoGetReq";
import type { VaultAppInfoGetRes } from "../../types/gen/VaultAppInfoGetRes";
import type { VaultArchiveReq } from "../../types/gen/VaultArchiveReq";
import type { VaultArchiveRes } from "../../types/gen/VaultArchiveRes";
import type { VaultArchiveDocGetReq } from "../../types/gen/VaultArchiveDocGetReq";
import type { VaultArchiveDocGetRes } from "../../types/gen/VaultArchiveDocGetRes";
import type { VaultArchiveListReq } from "../../types/gen/VaultArchiveListReq";
import type { VaultArchiveListRes } from "../../types/gen/VaultArchiveListRes";
import type { VaultArchivePreviewReq } from "../../types/gen/VaultArchivePreviewReq";
import type { VaultArchivePreviewRes } from "../../types/gen/VaultArchivePreviewRes";
import type { VaultBackupAutoReq } from "../../types/gen/VaultBackupAutoReq";
import type { VaultBackupAutoRes } from "../../types/gen/VaultBackupAutoRes";
import type { VaultBackupListReq } from "../../types/gen/VaultBackupListReq";
import type { VaultBackupListRes } from "../../types/gen/VaultBackupListRes";
import type { VaultBackupNowReq } from "../../types/gen/VaultBackupNowReq";
import type { VaultBackupNowRes } from "../../types/gen/VaultBackupNowRes";
import type { VaultBackupRestoreReq } from "../../types/gen/VaultBackupRestoreReq";
import type { VaultBackupRestoreRes } from "../../types/gen/VaultBackupRestoreRes";
import type { VaultChapterMarkdownGetReq } from "../../types/gen/VaultChapterMarkdownGetReq";
import type { VaultChapterMarkdownGetRes } from "../../types/gen/VaultChapterMarkdownGetRes";
import type { VaultExportReq } from "../../types/gen/VaultExportReq";
import type { VaultExportRes } from "../../types/gen/VaultExportRes";
import type { VaultFileImportReq } from "../../types/gen/VaultFileImportReq";
import type { VaultFileImportRes } from "../../types/gen/VaultFileImportRes";
import type { VaultFileImportDiscardReq } from "../../types/gen/VaultFileImportDiscardReq";
import type { VaultFileImportDiscardRes } from "../../types/gen/VaultFileImportDiscardRes";
import type { VaultFileImportPreviewReq } from "../../types/gen/VaultFileImportPreviewReq";
import type { VaultFileImportPreviewRes } from "../../types/gen/VaultFileImportPreviewRes";
import type { VaultFolderRelinkReq } from "../../types/gen/VaultFolderRelinkReq";
import type { VaultFolderRelinkRes } from "../../types/gen/VaultFolderRelinkRes";
import type { VaultImportReq } from "../../types/gen/VaultImportReq";
import type { VaultImportRes } from "../../types/gen/VaultImportRes";
import type { VaultImportPreviewReq } from "../../types/gen/VaultImportPreviewReq";
import type { VaultImportPreviewRes } from "../../types/gen/VaultImportPreviewRes";
import type { VaultJobCancelReq } from "../../types/gen/VaultJobCancelReq";
import type { VaultJobCancelRes } from "../../types/gen/VaultJobCancelRes";
import type { VaultJobFolderShowReq } from "../../types/gen/VaultJobFolderShowReq";
import type { VaultJobFolderShowRes } from "../../types/gen/VaultJobFolderShowRes";
import type { VaultJobStatusReq } from "../../types/gen/VaultJobStatusReq";
import type { VaultJobStatusRes } from "../../types/gen/VaultJobStatusRes";
import type { VaultLastGetReq } from "../../types/gen/VaultLastGetReq";
import type { VaultLastGetRes } from "../../types/gen/VaultLastGetRes";
import type { VaultOpenReq } from "../../types/gen/VaultOpenReq";
import type { VaultOpenRes } from "../../types/gen/VaultOpenRes";
import type { VaultPackageExportReq } from "../../types/gen/VaultPackageExportReq";
import type { VaultPackageExportRes } from "../../types/gen/VaultPackageExportRes";
import type { VaultRebuildFolderReq } from "../../types/gen/VaultRebuildFolderReq";
import type { VaultRebuildFolderRes } from "../../types/gen/VaultRebuildFolderRes";
import type { VaultRegistryListReq } from "../../types/gen/VaultRegistryListReq";
import type { VaultRegistryListRes } from "../../types/gen/VaultRegistryListRes";
import type { VaultRegistrySetPrimaryReq } from "../../types/gen/VaultRegistrySetPrimaryReq";
import type { VaultRegistrySetPrimaryRes } from "../../types/gen/VaultRegistrySetPrimaryRes";
import type { VaultReplacedFolderShowReq } from "../../types/gen/VaultReplacedFolderShowReq";
import type { VaultReplacedFolderShowRes } from "../../types/gen/VaultReplacedFolderShowRes";
import type { VaultRestoreReq } from "../../types/gen/VaultRestoreReq";
import type { VaultRestoreRes } from "../../types/gen/VaultRestoreRes";
import type { VaultStatusReq } from "../../types/gen/VaultStatusReq";
import type { VaultStatusRes } from "../../types/gen/VaultStatusRes";
import type { VaultWorkspaceCheckReq } from "../../types/gen/VaultWorkspaceCheckReq";
import type { VaultWorkspaceCheckRes } from "../../types/gen/VaultWorkspaceCheckRes";
import type { VerCompareReq } from "../../types/gen/VerCompareReq";
import type { VerCompareRes } from "../../types/gen/VerCompareRes";
import type { VerCreateReq } from "../../types/gen/VerCreateReq";
import type { VerCreateRes } from "../../types/gen/VerCreateRes";
import type { VerCreateUndoReq } from "../../types/gen/VerCreateUndoReq";
import type { VerCreateUndoRes } from "../../types/gen/VerCreateUndoRes";
import type { VerListReq } from "../../types/gen/VerListReq";
import type { VerListRes } from "../../types/gen/VerListRes";
import type { VerRenameReq } from "../../types/gen/VerRenameReq";
import type { VerRenameRes } from "../../types/gen/VerRenameRes";
import type { VerRestoreReq } from "../../types/gen/VerRestoreReq";
import type { VerRestoreRes } from "../../types/gen/VerRestoreRes";
import type { VerRevisionGetReq } from "../../types/gen/VerRevisionGetReq";
import type { VerRevisionGetRes } from "../../types/gen/VerRevisionGetRes";
import type { VerSetMainReq } from "../../types/gen/VerSetMainReq";
import type { VerSetMainRes } from "../../types/gen/VerSetMainRes";
import type { VerSetWorkingReq } from "../../types/gen/VerSetWorkingReq";
import type { VerSetWorkingRes } from "../../types/gen/VerSetWorkingRes";
import type { WikiAliasAddReq } from "../../types/gen/WikiAliasAddReq";
import type { WikiAliasAddRes } from "../../types/gen/WikiAliasAddRes";
import type { WikiAliasEditReq } from "../../types/gen/WikiAliasEditReq";
import type { WikiAliasEditRes } from "../../types/gen/WikiAliasEditRes";
import type { WikiAliasRemoveReq } from "../../types/gen/WikiAliasRemoveReq";
import type { WikiAliasRemoveRes } from "../../types/gen/WikiAliasRemoveRes";
import type { WikiAttributeSetReq } from "../../types/gen/WikiAttributeSetReq";
import type { WikiAttributeSetRes } from "../../types/gen/WikiAttributeSetRes";
import type { WikiCandidateDecideReq } from "../../types/gen/WikiCandidateDecideReq";
import type { WikiCandidateDecideRes } from "../../types/gen/WikiCandidateDecideRes";
import type { WikiCandidateListReq } from "../../types/gen/WikiCandidateListReq";
import type { WikiCandidateListRes } from "../../types/gen/WikiCandidateListRes";
import type { WikiCitationAddReq } from "../../types/gen/WikiCitationAddReq";
import type { WikiCitationAddRes } from "../../types/gen/WikiCitationAddRes";
import type { WikiCitationListReq } from "../../types/gen/WikiCitationListReq";
import type { WikiCitationListRes } from "../../types/gen/WikiCitationListRes";
import type { WikiCitationRemoveReq } from "../../types/gen/WikiCitationRemoveReq";
import type { WikiCitationRemoveRes } from "../../types/gen/WikiCitationRemoveRes";
import type { WikiDefinitionCreateReq } from "../../types/gen/WikiDefinitionCreateReq";
import type { WikiDefinitionCreateRes } from "../../types/gen/WikiDefinitionCreateRes";
import type { WikiDefinitionListReq } from "../../types/gen/WikiDefinitionListReq";
import type { WikiDefinitionListRes } from "../../types/gen/WikiDefinitionListRes";
import type { WikiIdeaAdoptReq } from "../../types/gen/WikiIdeaAdoptReq";
import type { WikiIdeaAdoptRes } from "../../types/gen/WikiIdeaAdoptRes";
import type { WikiIdeaAdoptionListReq } from "../../types/gen/WikiIdeaAdoptionListReq";
import type { WikiIdeaAdoptionListRes } from "../../types/gen/WikiIdeaAdoptionListRes";
import type { WikiMergeListReq } from "../../types/gen/WikiMergeListReq";
import type { WikiMergeListRes } from "../../types/gen/WikiMergeListRes";
import type { WikiMergePreviewReq } from "../../types/gen/WikiMergePreviewReq";
import type { WikiMergePreviewRes } from "../../types/gen/WikiMergePreviewRes";
import type { WikiMergeUndoReq } from "../../types/gen/WikiMergeUndoReq";
import type { WikiMergeUndoRes } from "../../types/gen/WikiMergeUndoRes";
import type { WikiOptionAddReq } from "../../types/gen/WikiOptionAddReq";
import type { WikiOptionAddRes } from "../../types/gen/WikiOptionAddRes";
import type { WikiOptionListReq } from "../../types/gen/WikiOptionListReq";
import type { WikiOptionListRes } from "../../types/gen/WikiOptionListRes";
import type { WikiProfileArchiveReq } from "../../types/gen/WikiProfileArchiveReq";
import type { WikiProfileArchiveRes } from "../../types/gen/WikiProfileArchiveRes";
import type { WikiProfileCopyReq } from "../../types/gen/WikiProfileCopyReq";
import type { WikiProfileCopyRes } from "../../types/gen/WikiProfileCopyRes";
import type { WikiProfileCreateReq } from "../../types/gen/WikiProfileCreateReq";
import type { WikiProfileCreateRes } from "../../types/gen/WikiProfileCreateRes";
import type { WikiProfileFindReq } from "../../types/gen/WikiProfileFindReq";
import type { WikiProfileFindRes } from "../../types/gen/WikiProfileFindRes";
import type { WikiProfileGetReq } from "../../types/gen/WikiProfileGetReq";
import type { WikiProfileGetRes } from "../../types/gen/WikiProfileGetRes";
import type { WikiProfileListReq } from "../../types/gen/WikiProfileListReq";
import type { WikiProfileListRes } from "../../types/gen/WikiProfileListRes";
import type { WikiProfileMergeReq } from "../../types/gen/WikiProfileMergeReq";
import type { WikiProfileMergeRes } from "../../types/gen/WikiProfileMergeRes";
import type { WikiProfileRenameReq } from "../../types/gen/WikiProfileRenameReq";
import type { WikiProfileRenameRes } from "../../types/gen/WikiProfileRenameRes";
import type { WikiProfileRenamePreviewReq } from "../../types/gen/WikiProfileRenamePreviewReq";
import type { WikiProfileRenamePreviewRes } from "../../types/gen/WikiProfileRenamePreviewRes";
import type { WikiProfileRenameUndoReq } from "../../types/gen/WikiProfileRenameUndoReq";
import type { WikiProfileRenameUndoRes } from "../../types/gen/WikiProfileRenameUndoRes";
import type { WikiProfileRestoreReq } from "../../types/gen/WikiProfileRestoreReq";
import type { WikiProfileRestoreRes } from "../../types/gen/WikiProfileRestoreRes";
import type { WikiProfileSearchReq } from "../../types/gen/WikiProfileSearchReq";
import type { WikiProfileSearchRes } from "../../types/gen/WikiProfileSearchRes";
import type { WikiProfileShareReq } from "../../types/gen/WikiProfileShareReq";
import type { WikiProfileShareRes } from "../../types/gen/WikiProfileShareRes";
import type { WikiProfileSummarySetReq } from "../../types/gen/WikiProfileSummarySetReq";
import type { WikiProfileSummarySetRes } from "../../types/gen/WikiProfileSummarySetRes";
import type { WikiProfileTagSetReq } from "../../types/gen/WikiProfileTagSetReq";
import type { WikiProfileTagSetRes } from "../../types/gen/WikiProfileTagSetRes";
import type { WikiProfileTakeOverPreviewReq } from "../../types/gen/WikiProfileTakeOverPreviewReq";
import type { WikiProfileTakeOverPreviewRes } from "../../types/gen/WikiProfileTakeOverPreviewRes";
import type { WikiProfileTakeOverUndoReq } from "../../types/gen/WikiProfileTakeOverUndoReq";
import type { WikiProfileTakeOverUndoRes } from "../../types/gen/WikiProfileTakeOverUndoRes";
import type { WikiProfileTypesSetReq } from "../../types/gen/WikiProfileTypesSetReq";
import type { WikiProfileTypesSetRes } from "../../types/gen/WikiProfileTypesSetRes";
import type { WikiProfileUnshareReq } from "../../types/gen/WikiProfileUnshareReq";
import type { WikiProfileUnshareRes } from "../../types/gen/WikiProfileUnshareRes";
import type { WikiProfileVolumeSetReq } from "../../types/gen/WikiProfileVolumeSetReq";
import type { WikiProfileVolumeSetRes } from "../../types/gen/WikiProfileVolumeSetRes";
import type { WikiReviewNextReq } from "../../types/gen/WikiReviewNextReq";
import type { WikiReviewNextRes } from "../../types/gen/WikiReviewNextRes";
import type { WikiSectionAddReq } from "../../types/gen/WikiSectionAddReq";
import type { WikiSectionAddRes } from "../../types/gen/WikiSectionAddRes";
import type { WikiSectionBodyCreateReq } from "../../types/gen/WikiSectionBodyCreateReq";
import type { WikiSectionBodyCreateRes } from "../../types/gen/WikiSectionBodyCreateRes";
import type { WikiSectionCreateReq } from "../../types/gen/WikiSectionCreateReq";
import type { WikiSectionCreateRes } from "../../types/gen/WikiSectionCreateRes";
import type { WikiSectionHiddenSetReq } from "../../types/gen/WikiSectionHiddenSetReq";
import type { WikiSectionHiddenSetRes } from "../../types/gen/WikiSectionHiddenSetRes";
import type { WikiSectionMoveReq } from "../../types/gen/WikiSectionMoveReq";
import type { WikiSectionMoveRes } from "../../types/gen/WikiSectionMoveRes";
import type { WikiSectionRenameReq } from "../../types/gen/WikiSectionRenameReq";
import type { WikiSectionRenameRes } from "../../types/gen/WikiSectionRenameRes";
import type { WikiTagListReq } from "../../types/gen/WikiTagListReq";
import type { WikiTagListRes } from "../../types/gen/WikiTagListRes";
import type { WikiTextLinkDecideReq } from "../../types/gen/WikiTextLinkDecideReq";
import type { WikiTextLinkDecideRes } from "../../types/gen/WikiTextLinkDecideRes";
import type { WikiTextLinkListReq } from "../../types/gen/WikiTextLinkListReq";
import type { WikiTextLinkListRes } from "../../types/gen/WikiTextLinkListRes";
import type { WikiTextLinkRelinkReq } from "../../types/gen/WikiTextLinkRelinkReq";
import type { WikiTextLinkRelinkRes } from "../../types/gen/WikiTextLinkRelinkRes";

type EdNoteAddReq = unknown; // Chờ ts-rs sinh kiểu.
type EdNoteAddRes = unknown; // Chờ ts-rs sinh kiểu.
type LibImageReadRes = unknown; // Chờ ts-rs sinh kiểu.
type SearchIndexRebuildReq = unknown; // Chờ ts-rs sinh kiểu.
type SearchIndexRebuildRes = unknown; // Chờ ts-rs sinh kiểu.
type TlArcListReq = unknown; // Chờ ts-rs sinh kiểu.
type TlArcListRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultFolderPickReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultFolderPickRes = unknown; // Chờ ts-rs sinh kiểu.
type VaultFolderShowReq = unknown; // Chờ ts-rs sinh kiểu.
type VaultFolderShowRes = unknown; // Chờ ts-rs sinh kiểu.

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

export function calConvert(req: CalConvertReq): Promise<CalConvertRes> {
  return invoke<CalConvertRes>("cal_convert", { req }).catch(throwAppError);
}

export function calCreate(req: CalCreateReq): Promise<CalCreateRes> {
  return invoke<CalCreateRes>("cal_create", { req }).catch(throwAppError);
}

export function calEventArchive(req: CalEventArchiveReq): Promise<CalEventArchiveRes> {
  return invoke<CalEventArchiveRes>("cal_event_archive", { req }).catch(throwAppError);
}

export function calEventConflictGet(req: CalEventConflictGetReq): Promise<CalEventConflictGetRes> {
  return invoke<CalEventConflictGetRes>("cal_event_conflict_get", { req }).catch(throwAppError);
}

export function calEventCreate(req: CalEventCreateReq): Promise<CalEventCreateRes> {
  return invoke<CalEventCreateRes>("cal_event_create", { req }).catch(throwAppError);
}

export function calEventList(req: CalEventListReq): Promise<CalEventListRes> {
  return invoke<CalEventListRes>("cal_event_list", { req }).catch(throwAppError);
}

export function calEventOrderSet(req: CalEventOrderSetReq): Promise<CalEventOrderSetRes> {
  return invoke<CalEventOrderSetRes>("cal_event_order_set", { req }).catch(throwAppError);
}

export function calEventRestore(req: CalEventRestoreReq): Promise<CalEventRestoreRes> {
  return invoke<CalEventRestoreRes>("cal_event_restore", { req }).catch(throwAppError);
}

export function calEventSceneLink(req: CalEventSceneLinkReq): Promise<CalEventSceneLinkRes> {
  return invoke<CalEventSceneLinkRes>("cal_event_scene_link", { req }).catch(throwAppError);
}

export function calEventSceneUnlink(req: CalEventSceneUnlinkReq): Promise<CalEventSceneUnlinkRes> {
  return invoke<CalEventSceneUnlinkRes>("cal_event_scene_unlink", { req }).catch(throwAppError);
}

export function calEventTimeSet(req: CalEventTimeSetReq): Promise<CalEventTimeSetRes> {
  return invoke<CalEventTimeSetRes>("cal_event_time_set", { req }).catch(throwAppError);
}

export function calEventUpdate(req: CalEventUpdateReq): Promise<CalEventUpdateRes> {
  return invoke<CalEventUpdateRes>("cal_event_update", { req }).catch(throwAppError);
}

export function calGet(req: CalGetReq): Promise<CalGetRes> {
  return invoke<CalGetRes>("cal_get", { req }).catch(throwAppError);
}

export function calList(req: CalListReq): Promise<CalListRes> {
  return invoke<CalListRes>("cal_list", { req }).catch(throwAppError);
}

export function calOriginGet(req: CalOriginGetReq): Promise<CalOriginGetRes> {
  return invoke<CalOriginGetRes>("cal_origin_get", { req }).catch(throwAppError);
}

export function calOriginSet(req: CalOriginSetReq): Promise<CalOriginSetRes> {
  return invoke<CalOriginSetRes>("cal_origin_set", { req }).catch(throwAppError);
}

export function calRebuild(req: CalRebuildReq): Promise<CalRebuildRes> {
  return invoke<CalRebuildRes>("cal_rebuild", { req }).catch(throwAppError);
}

export function calRebuildUndo(req: CalRebuildUndoReq): Promise<CalRebuildUndoRes> {
  return invoke<CalRebuildUndoRes>("cal_rebuild_undo", { req }).catch(throwAppError);
}

export function calRemovalPreview(req: CalRemovalPreviewReq): Promise<CalRemovalPreviewRes> {
  return invoke<CalRemovalPreviewRes>("cal_removal_preview", { req }).catch(throwAppError);
}

export function calRemove(req: CalRemoveReq): Promise<CalRemoveRes> {
  return invoke<CalRemoveRes>("cal_remove", { req }).catch(throwAppError);
}

export function calRestore(req: CalRestoreReq): Promise<CalRestoreRes> {
  return invoke<CalRestoreRes>("cal_restore", { req }).catch(throwAppError);
}

export function calSceneTimeClear(req: CalSceneTimeClearReq): Promise<CalSceneTimeClearRes> {
  return invoke<CalSceneTimeClearRes>("cal_scene_time_clear", { req }).catch(throwAppError);
}

export function calSceneTimeList(req: CalSceneTimeListReq): Promise<CalSceneTimeListRes> {
  return invoke<CalSceneTimeListRes>("cal_scene_time_list", { req }).catch(throwAppError);
}

export function calSceneTimePreview(req: CalSceneTimePreviewReq): Promise<CalSceneTimePreviewRes> {
  return invoke<CalSceneTimePreviewRes>("cal_scene_time_preview", { req }).catch(throwAppError);
}

export function calSceneTimeRestore(req: CalSceneTimeRestoreReq): Promise<CalSceneTimeRestoreRes> {
  return invoke<CalSceneTimeRestoreRes>("cal_scene_time_restore", { req }).catch(throwAppError);
}

export function calSceneTimeSet(req: CalSceneTimeSetReq): Promise<CalSceneTimeSetRes> {
  return invoke<CalSceneTimeSetRes>("cal_scene_time_set", { req }).catch(throwAppError);
}

export function calTemplateList(req: CalTemplateListReq): Promise<CalTemplateListRes> {
  return invoke<CalTemplateListRes>("cal_template_list", { req }).catch(throwAppError);
}

export function calUpdate(req: CalUpdateReq): Promise<CalUpdateRes> {
  return invoke<CalUpdateRes>("cal_update", { req }).catch(throwAppError);
}

export function cfgActivityMark(req: CfgActivityMarkReq): Promise<CfgActivityMarkRes> {
  return invoke<CfgActivityMarkRes>("cfg_activity_mark", { req }).catch(throwAppError);
}

export function cfgDiagMark(req: CfgDiagMarkReq): Promise<CfgDiagMarkRes> {
  return invoke<CfgDiagMarkRes>("cfg_diag_mark", { req }).catch(throwAppError);
}

export function cfgDiagReportGet(req: CfgDiagReportGetReq): Promise<CfgDiagReportGetRes> {
  return invoke<CfgDiagReportGetRes>("cfg_diag_report_get", { req }).catch(throwAppError);
}

export function cfgIncidentGet(req: CfgIncidentGetReq): Promise<CfgIncidentGetRes> {
  return invoke<CfgIncidentGetRes>("cfg_incident_get", { req }).catch(throwAppError);
}

export function cfgLocalGet(req: CfgLocalGetReq): Promise<CfgLocalGetRes> {
  return invoke<CfgLocalGetRes>("cfg_local_get", { req }).catch(throwAppError);
}

export function cfgLocalSet(req: CfgLocalSetReq): Promise<CfgLocalSetRes> {
  return invoke<CfgLocalSetRes>("cfg_local_set", { req }).catch(throwAppError);
}

export function cfgScopeGet(req: CfgScopeGetReq): Promise<CfgScopeGetRes> {
  return invoke<CfgScopeGetRes>("cfg_scope_get", { req }).catch(throwAppError);
}

export function cfgScopeSet(req: CfgScopeSetReq): Promise<CfgScopeSetRes> {
  return invoke<CfgScopeSetRes>("cfg_scope_set", { req }).catch(throwAppError);
}

export function cfgToolsChange(req: CfgToolsChangeReq): Promise<CfgToolsChangeRes> {
  return invoke<CfgToolsChangeRes>("cfg_tools_change", { req }).catch(throwAppError);
}

export function cfgToolsGet(req: CfgToolsGetReq): Promise<CfgToolsGetRes> {
  return invoke<CfgToolsGetRes>("cfg_tools_get", { req }).catch(throwAppError);
}

export function edCheckDismissalAdd(req: EdCheckDismissalAddReq): Promise<EdCheckDismissalAddRes> {
  return invoke<EdCheckDismissalAddRes>("ed_check_dismissal_add", { req }).catch(throwAppError);
}

export function edCheckDismissalList(req: EdCheckDismissalListReq): Promise<EdCheckDismissalListRes> {
  return invoke<EdCheckDismissalListRes>("ed_check_dismissal_list", { req }).catch(throwAppError);
}

export function edCheckDismissalRemove(req: EdCheckDismissalRemoveReq): Promise<EdCheckDismissalRemoveRes> {
  return invoke<EdCheckDismissalRemoveRes>("ed_check_dismissal_remove", { req }).catch(throwAppError);
}

export function edDocCreate(req: EdDocCreateReq): Promise<EdDocCreateRes> {
  return invoke<EdDocCreateRes>("ed_doc_create", { req }).catch(throwAppError);
}

export function edDocLanguageSet(req: EdDocLanguageSetReq): Promise<EdDocLanguageSetRes> {
  return invoke<EdDocLanguageSetRes>("ed_doc_language_set", { req }).catch(throwAppError);
}

export function edDocOpen(req: EdDocOpenReq): Promise<EdDocOpenRes> {
  return invoke<EdDocOpenRes>("ed_doc_open", { req }).catch(throwAppError);
}

export function edDocRename(req: EdDocRenameReq): Promise<EdDocRenameRes> {
  return invoke<EdDocRenameRes>("ed_doc_rename", { req }).catch(throwAppError);
}

export function edDocSave(req: EdDocSaveReq): Promise<EdDocSaveRes> {
  return invoke<EdDocSaveRes>("ed_doc_save", { req }).catch(throwAppError);
}

export function edLayoutGet(req: EdLayoutGetReq): Promise<EdLayoutGetRes> {
  return invoke<EdLayoutGetRes>("ed_layout_get", { req }).catch(throwAppError);
}

export function edLayoutSet(req: EdLayoutSetReq): Promise<EdLayoutSetRes> {
  return invoke<EdLayoutSetRes>("ed_layout_set", { req }).catch(throwAppError);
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

export function ideaArchive(req: IdeaArchiveReq): Promise<IdeaArchiveRes> {
  return invoke<IdeaArchiveRes>("idea_archive", { req }).catch(throwAppError);
}

export function ideaCopy(req: IdeaCopyReq): Promise<IdeaCopyRes> {
  return invoke<IdeaCopyRes>("idea_copy", { req }).catch(throwAppError);
}

export function ideaCreate(req: IdeaCreateReq): Promise<IdeaCreateRes> {
  return invoke<IdeaCreateRes>("idea_create", { req }).catch(throwAppError);
}

export function ideaDraftCreate(req: IdeaDraftCreateReq): Promise<IdeaDraftCreateRes> {
  return invoke<IdeaDraftCreateRes>("idea_draft_create", { req }).catch(throwAppError);
}

export function ideaGet(req: IdeaGetReq): Promise<IdeaGetRes> {
  return invoke<IdeaGetRes>("idea_get", { req }).catch(throwAppError);
}

export function ideaLifecycleSet(req: IdeaLifecycleSetReq): Promise<IdeaLifecycleSetRes> {
  return invoke<IdeaLifecycleSetRes>("idea_lifecycle_set", { req }).catch(throwAppError);
}

export function ideaList(req: IdeaListReq): Promise<IdeaListRes> {
  return invoke<IdeaListRes>("idea_list", { req }).catch(throwAppError);
}

export function ideaRestore(req: IdeaRestoreReq): Promise<IdeaRestoreRes> {
  return invoke<IdeaRestoreRes>("idea_restore", { req }).catch(throwAppError);
}

export function ideaReviewBegin(req: IdeaReviewBeginReq): Promise<IdeaReviewBeginRes> {
  return invoke<IdeaReviewBeginRes>("idea_review_begin", { req }).catch(throwAppError);
}

export function ideaReviewClose(req: IdeaReviewCloseReq): Promise<IdeaReviewCloseRes> {
  return invoke<IdeaReviewCloseRes>("idea_review_close", { req }).catch(throwAppError);
}

export function ideaReviewNext(req: IdeaReviewNextReq): Promise<IdeaReviewNextRes> {
  return invoke<IdeaReviewNextRes>("idea_review_next", { req }).catch(throwAppError);
}

export function ideaReviewOpen(req: IdeaReviewOpenReq): Promise<IdeaReviewOpenRes> {
  return invoke<IdeaReviewOpenRes>("idea_review_open", { req }).catch(throwAppError);
}

export function ideaReviewRate(req: IdeaReviewRateReq): Promise<IdeaReviewRateRes> {
  return invoke<IdeaReviewRateRes>("idea_review_rate", { req }).catch(throwAppError);
}

export function ideaReviewUndo(req: IdeaReviewUndoReq): Promise<IdeaReviewUndoRes> {
  return invoke<IdeaReviewUndoRes>("idea_review_undo", { req }).catch(throwAppError);
}

export function ideaShare(req: IdeaShareReq): Promise<IdeaShareRes> {
  return invoke<IdeaShareRes>("idea_share", { req }).catch(throwAppError);
}

export function ideaTagCreate(req: IdeaTagCreateReq): Promise<IdeaTagCreateRes> {
  return invoke<IdeaTagCreateRes>("idea_tag_create", { req }).catch(throwAppError);
}

export function ideaTagLink(req: IdeaTagLinkReq): Promise<IdeaTagLinkRes> {
  return invoke<IdeaTagLinkRes>("idea_tag_link", { req }).catch(throwAppError);
}

export function ideaTagList(req: IdeaTagListReq): Promise<IdeaTagListRes> {
  return invoke<IdeaTagListRes>("idea_tag_list", { req }).catch(throwAppError);
}

export function ideaTagRemove(req: IdeaTagRemoveReq): Promise<IdeaTagRemoveRes> {
  return invoke<IdeaTagRemoveRes>("idea_tag_remove", { req }).catch(throwAppError);
}

export function ideaTagRename(req: IdeaTagRenameReq): Promise<IdeaTagRenameRes> {
  return invoke<IdeaTagRenameRes>("idea_tag_rename", { req }).catch(throwAppError);
}

export function ideaUnshare(req: IdeaUnshareReq): Promise<IdeaUnshareRes> {
  return invoke<IdeaUnshareRes>("idea_unshare", { req }).catch(throwAppError);
}

export function ideaUpdate(req: IdeaUpdateReq): Promise<IdeaUpdateRes> {
  return invoke<IdeaUpdateRes>("idea_update", { req }).catch(throwAppError);
}

export function ideaUseAttach(req: IdeaUseAttachReq): Promise<IdeaUseAttachRes> {
  return invoke<IdeaUseAttachRes>("idea_use_attach", { req }).catch(throwAppError);
}

export function ideaUseDetach(req: IdeaUseDetachReq): Promise<IdeaUseDetachRes> {
  return invoke<IdeaUseDetachRes>("idea_use_detach", { req }).catch(throwAppError);
}

export function ideaUseList(req: IdeaUseListReq): Promise<IdeaUseListRes> {
  return invoke<IdeaUseListRes>("idea_use_list", { req }).catch(throwAppError);
}

export function ideaUseRestore(req: IdeaUseRestoreReq): Promise<IdeaUseRestoreRes> {
  return invoke<IdeaUseRestoreRes>("idea_use_restore", { req }).catch(throwAppError);
}

export function ideaUseSet(req: IdeaUseSetReq): Promise<IdeaUseSetRes> {
  return invoke<IdeaUseSetRes>("idea_use_set", { req }).catch(throwAppError);
}

export function jourGoalArchive(req: JourGoalArchiveReq): Promise<JourGoalArchiveRes> {
  return invoke<JourGoalArchiveRes>("jour_goal_archive", { req }).catch(throwAppError);
}

export function jourGoalCreate(req: JourGoalCreateReq): Promise<JourGoalCreateRes> {
  return invoke<JourGoalCreateRes>("jour_goal_create", { req }).catch(throwAppError);
}

export function jourGoalList(req: JourGoalListReq): Promise<JourGoalListRes> {
  return invoke<JourGoalListRes>("jour_goal_list", { req }).catch(throwAppError);
}

export function jourGoalPausedSet(req: JourGoalPausedSetReq): Promise<JourGoalPausedSetRes> {
  return invoke<JourGoalPausedSetRes>("jour_goal_paused_set", { req }).catch(throwAppError);
}

export function jourGoalPinAdd(req: JourGoalPinAddReq): Promise<JourGoalPinAddRes> {
  return invoke<JourGoalPinAddRes>("jour_goal_pin_add", { req }).catch(throwAppError);
}

export function jourGoalPinList(req: JourGoalPinListReq): Promise<JourGoalPinListRes> {
  return invoke<JourGoalPinListRes>("jour_goal_pin_list", { req }).catch(throwAppError);
}

export function jourGoalPinRemove(req: JourGoalPinRemoveReq): Promise<JourGoalPinRemoveRes> {
  return invoke<JourGoalPinRemoveRes>("jour_goal_pin_remove", { req }).catch(throwAppError);
}

export function jourGoalPinSort(req: JourGoalPinSortReq): Promise<JourGoalPinSortRes> {
  return invoke<JourGoalPinSortRes>("jour_goal_pin_sort", { req }).catch(throwAppError);
}

export function jourGoalProgressGet(req: JourGoalProgressGetReq): Promise<JourGoalProgressGetRes> {
  return invoke<JourGoalProgressGetRes>("jour_goal_progress_get", { req }).catch(throwAppError);
}

export function jourGoalRestore(req: JourGoalRestoreReq): Promise<JourGoalRestoreRes> {
  return invoke<JourGoalRestoreRes>("jour_goal_restore", { req }).catch(throwAppError);
}

export function jourGoalTargetSet(req: JourGoalTargetSetReq): Promise<JourGoalTargetSetRes> {
  return invoke<JourGoalTargetSetRes>("jour_goal_target_set", { req }).catch(throwAppError);
}

export function jourMilestoneCreate(req: JourMilestoneCreateReq): Promise<JourMilestoneCreateRes> {
  return invoke<JourMilestoneCreateRes>("jour_milestone_create", { req }).catch(throwAppError);
}

export function jourMilestoneHiddenSet(req: JourMilestoneHiddenSetReq): Promise<JourMilestoneHiddenSetRes> {
  return invoke<JourMilestoneHiddenSetRes>("jour_milestone_hidden_set", { req }).catch(throwAppError);
}

export function jourMilestoneList(req: JourMilestoneListReq): Promise<JourMilestoneListRes> {
  return invoke<JourMilestoneListRes>("jour_milestone_list", { req }).catch(throwAppError);
}

export function jourMilestoneReachedSet(req: JourMilestoneReachedSetReq): Promise<JourMilestoneReachedSetRes> {
  return invoke<JourMilestoneReachedSetRes>("jour_milestone_reached_set", { req }).catch(throwAppError);
}

export function jourMilestoneRename(req: JourMilestoneRenameReq): Promise<JourMilestoneRenameRes> {
  return invoke<JourMilestoneRenameRes>("jour_milestone_rename", { req }).catch(throwAppError);
}

export function jourNoteAdd(req: JourNoteAddReq): Promise<JourNoteAddRes> {
  return invoke<JourNoteAddRes>("jour_note_add", { req }).catch(throwAppError);
}

export function jourNoteDelete(req: JourNoteDeleteReq): Promise<JourNoteDeleteRes> {
  return invoke<JourNoteDeleteRes>("jour_note_delete", { req }).catch(throwAppError);
}

export function jourNoteEdit(req: JourNoteEditReq): Promise<JourNoteEditRes> {
  return invoke<JourNoteEditRes>("jour_note_edit", { req }).catch(throwAppError);
}

export function jourNoteLatestGet(req: JourNoteLatestGetReq): Promise<JourNoteLatestGetRes> {
  return invoke<JourNoteLatestGetRes>("jour_note_latest_get", { req }).catch(throwAppError);
}

export function jourNoteList(req: JourNoteListReq): Promise<JourNoteListRes> {
  return invoke<JourNoteListRes>("jour_note_list", { req }).catch(throwAppError);
}

export function jourOutputGet(req: JourOutputGetReq): Promise<JourOutputGetRes> {
  return invoke<JourOutputGetRes>("jour_output_get", { req }).catch(throwAppError);
}

export function jourPinAdd(req: JourPinAddReq): Promise<JourPinAddRes> {
  return invoke<JourPinAddRes>("jour_pin_add", { req }).catch(throwAppError);
}

export function jourPinList(req: JourPinListReq): Promise<JourPinListRes> {
  return invoke<JourPinListRes>("jour_pin_list", { req }).catch(throwAppError);
}

export function jourPinRemove(req: JourPinRemoveReq): Promise<JourPinRemoveRes> {
  return invoke<JourPinRemoveRes>("jour_pin_remove", { req }).catch(throwAppError);
}

export function jourPinSort(req: JourPinSortReq): Promise<JourPinSortRes> {
  return invoke<JourPinSortRes>("jour_pin_sort", { req }).catch(throwAppError);
}

export function jourSessionList(req: JourSessionListReq): Promise<JourSessionListRes> {
  return invoke<JourSessionListRes>("jour_session_list", { req }).catch(throwAppError);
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

export function libChapterSplit(req: LibChapterSplitReq): Promise<LibChapterSplitRes> {
  return invoke<LibChapterSplitRes>("lib_chapter_split", { req }).catch(throwAppError);
}

export function libChapterSplitPreview(req: LibChapterSplitPreviewReq): Promise<LibChapterSplitPreviewRes> {
  return invoke<LibChapterSplitPreviewRes>("lib_chapter_split_preview", { req }).catch(throwAppError);
}

export function libChapterSplitUndo(req: LibChapterSplitUndoReq): Promise<LibChapterSplitUndoRes> {
  return invoke<LibChapterSplitUndoRes>("lib_chapter_split_undo", { req }).catch(throwAppError);
}

export function libChapterStagesGet(req: LibChapterStagesGetReq): Promise<LibChapterStagesGetRes> {
  return invoke<LibChapterStagesGetRes>("lib_chapter_stages_get", { req }).catch(throwAppError);
}

export function libChapterUpdate(req: LibChapterUpdateReq): Promise<LibChapterUpdateRes> {
  return invoke<LibChapterUpdateRes>("lib_chapter_update", { req }).catch(throwAppError);
}

export function libChaptersMove(req: LibChaptersMoveReq): Promise<LibChaptersMoveRes> {
  return invoke<LibChaptersMoveRes>("lib_chapters_move", { req }).catch(throwAppError);
}

export function libChaptersMoveUndo(req: LibChaptersMoveUndoReq): Promise<LibChaptersMoveUndoRes> {
  return invoke<LibChaptersMoveUndoRes>("lib_chapters_move_undo", { req }).catch(throwAppError);
}

export function libDocOriginGet(req: LibDocOriginGetReq): Promise<LibDocOriginGetRes> {
  return invoke<LibDocOriginGetRes>("lib_doc_origin_get", { req }).catch(throwAppError);
}

export function libDocPlaceGet(req: LibDocPlaceGetReq): Promise<LibDocPlaceGetRes> {
  return invoke<LibDocPlaceGetRes>("lib_doc_place_get", { req }).catch(throwAppError);
}

export function libDraftCopy(req: LibDraftCopyReq): Promise<LibDraftCopyRes> {
  return invoke<LibDraftCopyRes>("lib_draft_copy", { req }).catch(throwAppError);
}

export function libDraftCopyUndo(req: LibDraftCopyUndoReq): Promise<LibDraftCopyUndoRes> {
  return invoke<LibDraftCopyUndoRes>("lib_draft_copy_undo", { req }).catch(throwAppError);
}

export function libDraftList(req: LibDraftListReq): Promise<LibDraftListRes> {
  return invoke<LibDraftListRes>("lib_draft_list", { req }).catch(throwAppError);
}

export function libDraftMove(req: LibDraftMoveReq): Promise<LibDraftMoveRes> {
  return invoke<LibDraftMoveRes>("lib_draft_move", { req }).catch(throwAppError);
}

export function libDraftToChapter(req: LibDraftToChapterReq): Promise<LibDraftToChapterRes> {
  return invoke<LibDraftToChapterRes>("lib_draft_to_chapter", { req }).catch(throwAppError);
}

export function libDraftToChapterUndo(req: LibDraftToChapterUndoReq): Promise<LibDraftToChapterUndoRes> {
  return invoke<LibDraftToChapterUndoRes>("lib_draft_to_chapter_undo", { req }).catch(throwAppError);
}

export function libDraftsMove(req: LibDraftsMoveReq): Promise<LibDraftsMoveRes> {
  return invoke<LibDraftsMoveRes>("lib_drafts_move", { req }).catch(throwAppError);
}

export function libDraftsMoveUndo(req: LibDraftsMoveUndoReq): Promise<LibDraftsMoveUndoRes> {
  return invoke<LibDraftsMoveUndoRes>("lib_drafts_move_undo", { req }).catch(throwAppError);
}

export function libImageImport(req: LibImageImportReq): Promise<LibImageImportRes> {
  return invoke<LibImageImportRes>("lib_image_import", { req }).catch(throwAppError);
}

export function libImageList(req: LibImageListReq): Promise<LibImageListRes> {
  return invoke<LibImageListRes>("lib_image_list", { req }).catch(throwAppError);
}

export function libImageRead(req: LibImageReadReq): Promise<LibImageReadRes> {
  return invoke<LibImageReadRes>("lib_image_read", { req }).catch(throwAppError);
}

export function libProgressConfirm(req: LibProgressConfirmReq): Promise<LibProgressConfirmRes> {
  return invoke<LibProgressConfirmRes>("lib_progress_confirm", { req }).catch(throwAppError);
}

export function libProgressConfirmMany(req: LibProgressConfirmManyReq): Promise<LibProgressConfirmManyRes> {
  return invoke<LibProgressConfirmManyRes>("lib_progress_confirm_many", { req }).catch(throwAppError);
}

export function libProgressConfirmManyPreview(req: LibProgressConfirmManyPreviewReq): Promise<LibProgressConfirmManyPreviewRes> {
  return invoke<LibProgressConfirmManyPreviewRes>("lib_progress_confirm_many_preview", { req }).catch(throwAppError);
}

export function libProgressConfirmManyUndo(req: LibProgressConfirmManyUndoReq): Promise<LibProgressConfirmManyUndoRes> {
  return invoke<LibProgressConfirmManyUndoRes>("lib_progress_confirm_many_undo", { req }).catch(throwAppError);
}

export function libProgressGet(req: LibProgressGetReq): Promise<LibProgressGetRes> {
  return invoke<LibProgressGetRes>("lib_progress_get", { req }).catch(throwAppError);
}

export function libProgressRevoke(req: LibProgressRevokeReq): Promise<LibProgressRevokeRes> {
  return invoke<LibProgressRevokeRes>("lib_progress_revoke", { req }).catch(throwAppError);
}

export function libProgressUndo(req: LibProgressUndoReq): Promise<LibProgressUndoRes> {
  return invoke<LibProgressUndoRes>("lib_progress_undo", { req }).catch(throwAppError);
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

export function libVolumeChaptersMove(req: LibVolumeChaptersMoveReq): Promise<LibVolumeChaptersMoveRes> {
  return invoke<LibVolumeChaptersMoveRes>("lib_volume_chapters_move", { req }).catch(throwAppError);
}

export function libVolumeCreate(req: LibVolumeCreateReq): Promise<LibVolumeCreateRes> {
  return invoke<LibVolumeCreateRes>("lib_volume_create", { req }).catch(throwAppError);
}

export function libVolumeDelete(req: LibVolumeDeleteReq): Promise<LibVolumeDeleteRes> {
  return invoke<LibVolumeDeleteRes>("lib_volume_delete", { req }).catch(throwAppError);
}

export function libVolumeDeleteUndo(req: LibVolumeDeleteUndoReq): Promise<LibVolumeDeleteUndoRes> {
  return invoke<LibVolumeDeleteUndoRes>("lib_volume_delete_undo", { req }).catch(throwAppError);
}

export function libVolumeMove(req: LibVolumeMoveReq): Promise<LibVolumeMoveRes> {
  return invoke<LibVolumeMoveRes>("lib_volume_move", { req }).catch(throwAppError);
}

export function libVolumeUpdate(req: LibVolumeUpdateReq): Promise<LibVolumeUpdateRes> {
  return invoke<LibVolumeUpdateRes>("lib_volume_update", { req }).catch(throwAppError);
}

export function propAnswerAdd(req: PropAnswerAddReq): Promise<PropAnswerAddRes> {
  return invoke<PropAnswerAddRes>("prop_answer_add", { req }).catch(throwAppError);
}

export function propAnswerFinalSet(req: PropAnswerFinalSetReq): Promise<PropAnswerFinalSetRes> {
  return invoke<PropAnswerFinalSetRes>("prop_answer_final_set", { req }).catch(throwAppError);
}

export function propAnswerRemove(req: PropAnswerRemoveReq): Promise<PropAnswerRemoveRes> {
  return invoke<PropAnswerRemoveRes>("prop_answer_remove", { req }).catch(throwAppError);
}

export function propAnswerRevise(req: PropAnswerReviseReq): Promise<PropAnswerReviseRes> {
  return invoke<PropAnswerReviseRes>("prop_answer_revise", { req }).catch(throwAppError);
}

export function propArchive(req: PropArchiveReq): Promise<PropArchiveRes> {
  return invoke<PropArchiveRes>("prop_archive", { req }).catch(throwAppError);
}

export function propChapterTurnsCount(req: PropChapterTurnsCountReq): Promise<PropChapterTurnsCountRes> {
  return invoke<PropChapterTurnsCountRes>("prop_chapter_turns_count", { req }).catch(throwAppError);
}

export function propClose(req: PropCloseReq): Promise<PropCloseRes> {
  return invoke<PropCloseRes>("prop_close", { req }).catch(throwAppError);
}

export function propClosingGet(req: PropClosingGetReq): Promise<PropClosingGetRes> {
  return invoke<PropClosingGetRes>("prop_closing_get", { req }).catch(throwAppError);
}

export function propClosingKeep(req: PropClosingKeepReq): Promise<PropClosingKeepRes> {
  return invoke<PropClosingKeepRes>("prop_closing_keep", { req }).catch(throwAppError);
}

export function propClosingRestore(req: PropClosingRestoreReq): Promise<PropClosingRestoreRes> {
  return invoke<PropClosingRestoreRes>("prop_closing_restore", { req }).catch(throwAppError);
}

export function propClosingSuggest(req: PropClosingSuggestReq): Promise<PropClosingSuggestRes> {
  return invoke<PropClosingSuggestRes>("prop_closing_suggest", { req }).catch(throwAppError);
}

export function propCreate(req: PropCreateReq): Promise<PropCreateRes> {
  return invoke<PropCreateRes>("prop_create", { req }).catch(throwAppError);
}

export function propGet(req: PropGetReq): Promise<PropGetRes> {
  return invoke<PropGetRes>("prop_get", { req }).catch(throwAppError);
}

export function propList(req: PropListReq): Promise<PropListRes> {
  return invoke<PropListRes>("prop_list", { req }).catch(throwAppError);
}

export function propNoteSet(req: PropNoteSetReq): Promise<PropNoteSetRes> {
  return invoke<PropNoteSetRes>("prop_note_set", { req }).catch(throwAppError);
}

export function propOrphanHiddenSet(req: PropOrphanHiddenSetReq): Promise<PropOrphanHiddenSetRes> {
  return invoke<PropOrphanHiddenSetRes>("prop_orphan_hidden_set", { req }).catch(throwAppError);
}

export function propParticipantAdd(req: PropParticipantAddReq): Promise<PropParticipantAddRes> {
  return invoke<PropParticipantAddRes>("prop_participant_add", { req }).catch(throwAppError);
}

export function propParticipantRemove(req: PropParticipantRemoveReq): Promise<PropParticipantRemoveRes> {
  return invoke<PropParticipantRemoveRes>("prop_participant_remove", { req }).catch(throwAppError);
}

export function propQuestionSet(req: PropQuestionSetReq): Promise<PropQuestionSetRes> {
  return invoke<PropQuestionSetRes>("prop_question_set", { req }).catch(throwAppError);
}

export function propReopen(req: PropReopenReq): Promise<PropReopenRes> {
  return invoke<PropReopenRes>("prop_reopen", { req }).catch(throwAppError);
}

export function propRestore(req: PropRestoreReq): Promise<PropRestoreRes> {
  return invoke<PropRestoreRes>("prop_restore", { req }).catch(throwAppError);
}

export function propTableGet(req: PropTableGetReq): Promise<PropTableGetRes> {
  return invoke<PropTableGetRes>("prop_table_get", { req }).catch(throwAppError);
}

export function propTurnCreate(req: PropTurnCreateReq): Promise<PropTurnCreateRes> {
  return invoke<PropTurnCreateRes>("prop_turn_create", { req }).catch(throwAppError);
}

export function propTurnHiddenSet(req: PropTurnHiddenSetReq): Promise<PropTurnHiddenSetRes> {
  return invoke<PropTurnHiddenSetRes>("prop_turn_hidden_set", { req }).catch(throwAppError);
}

export function propTurnList(req: PropTurnListReq): Promise<PropTurnListRes> {
  return invoke<PropTurnListRes>("prop_turn_list", { req }).catch(throwAppError);
}

export function propTurnOrderSet(req: PropTurnOrderSetReq): Promise<PropTurnOrderSetRes> {
  return invoke<PropTurnOrderSetRes>("prop_turn_order_set", { req }).catch(throwAppError);
}

export function propTurnRemove(req: PropTurnRemoveReq): Promise<PropTurnRemoveRes> {
  return invoke<PropTurnRemoveRes>("prop_turn_remove", { req }).catch(throwAppError);
}

export function propTurnRestore(req: PropTurnRestoreReq): Promise<PropTurnRestoreRes> {
  return invoke<PropTurnRestoreRes>("prop_turn_restore", { req }).catch(throwAppError);
}

export function propTurnUpdate(req: PropTurnUpdateReq): Promise<PropTurnUpdateRes> {
  return invoke<PropTurnUpdateRes>("prop_turn_update", { req }).catch(throwAppError);
}

export function pubProgressGet(req: PubProgressGetReq): Promise<PubProgressGetRes> {
  return invoke<PubProgressGetRes>("pub_progress_get", { req }).catch(throwAppError);
}

export function pubReadinessConfirm(req: PubReadinessConfirmReq): Promise<PubReadinessConfirmRes> {
  return invoke<PubReadinessConfirmRes>("pub_readiness_confirm", { req }).catch(throwAppError);
}

export function pubReadinessRevoke(req: PubReadinessRevokeReq): Promise<PubReadinessRevokeRes> {
  return invoke<PubReadinessRevokeRes>("pub_readiness_revoke", { req }).catch(throwAppError);
}

export function pubRecordAdd(req: PubRecordAddReq): Promise<PubRecordAddRes> {
  return invoke<PubRecordAddRes>("pub_record_add", { req }).catch(throwAppError);
}

export function pubRecordAddMany(req: PubRecordAddManyReq): Promise<PubRecordAddManyRes> {
  return invoke<PubRecordAddManyRes>("pub_record_add_many", { req }).catch(throwAppError);
}

export function pubRecordBind(req: PubRecordBindReq): Promise<PubRecordBindRes> {
  return invoke<PubRecordBindRes>("pub_record_bind", { req }).catch(throwAppError);
}

export function pubRecordList(req: PubRecordListReq): Promise<PubRecordListRes> {
  return invoke<PubRecordListRes>("pub_record_list", { req }).catch(throwAppError);
}

export function pubRecordRestore(req: PubRecordRestoreReq): Promise<PubRecordRestoreRes> {
  return invoke<PubRecordRestoreRes>("pub_record_restore", { req }).catch(throwAppError);
}

export function pubRecordUpdate(req: PubRecordUpdateReq): Promise<PubRecordUpdateRes> {
  return invoke<PubRecordUpdateRes>("pub_record_update", { req }).catch(throwAppError);
}

export function pubRecordVoid(req: PubRecordVoidReq): Promise<PubRecordVoidRes> {
  return invoke<PubRecordVoidRes>("pub_record_void", { req }).catch(throwAppError);
}

export function pubStoryProgressGet(req: PubStoryProgressGetReq): Promise<PubStoryProgressGetRes> {
  return invoke<PubStoryProgressGetRes>("pub_story_progress_get", { req }).catch(throwAppError);
}

export function pubTargetCreate(req: PubTargetCreateReq): Promise<PubTargetCreateRes> {
  return invoke<PubTargetCreateRes>("pub_target_create", { req }).catch(throwAppError);
}

export function pubTargetDefaultGet(req: PubTargetDefaultGetReq): Promise<PubTargetDefaultGetRes> {
  return invoke<PubTargetDefaultGetRes>("pub_target_default_get", { req }).catch(throwAppError);
}

export function pubTargetDefaultSet(req: PubTargetDefaultSetReq): Promise<PubTargetDefaultSetRes> {
  return invoke<PubTargetDefaultSetRes>("pub_target_default_set", { req }).catch(throwAppError);
}

export function pubTargetRename(req: PubTargetRenameReq): Promise<PubTargetRenameRes> {
  return invoke<PubTargetRenameRes>("pub_target_rename", { req }).catch(throwAppError);
}

export function relCreate(req: RelCreateReq): Promise<RelCreateRes> {
  return invoke<RelCreateRes>("rel_create", { req }).catch(throwAppError);
}

export function relFamilyGet(req: RelFamilyGetReq): Promise<RelFamilyGetRes> {
  return invoke<RelFamilyGetRes>("rel_family_get", { req }).catch(throwAppError);
}

export function relKinshipGet(req: RelKinshipGetReq): Promise<RelKinshipGetRes> {
  return invoke<RelKinshipGetRes>("rel_kinship_get", { req }).catch(throwAppError);
}

export function relList(req: RelListReq): Promise<RelListRes> {
  return invoke<RelListRes>("rel_list", { req }).catch(throwAppError);
}

export function relOccupantsList(req: RelOccupantsListReq): Promise<RelOccupantsListRes> {
  return invoke<RelOccupantsListRes>("rel_occupants_list", { req }).catch(throwAppError);
}

export function relPlaceTree(req: RelPlaceTreeReq): Promise<RelPlaceTreeRes> {
  return invoke<RelPlaceTreeRes>("rel_place_tree", { req }).catch(throwAppError);
}

export function relRankAtGet(req: RelRankAtGetReq): Promise<RelRankAtGetRes> {
  return invoke<RelRankAtGetRes>("rel_rank_at_get", { req }).catch(throwAppError);
}

export function relRankHistoryGet(req: RelRankHistoryGetReq): Promise<RelRankHistoryGetRes> {
  return invoke<RelRankHistoryGetRes>("rel_rank_history_get", { req }).catch(throwAppError);
}

export function relRankHoldersGet(req: RelRankHoldersGetReq): Promise<RelRankHoldersGetRes> {
  return invoke<RelRankHoldersGetRes>("rel_rank_holders_get", { req }).catch(throwAppError);
}

export function relRankHoldingAdd(req: RelRankHoldingAddReq): Promise<RelRankHoldingAddRes> {
  return invoke<RelRankHoldingAddRes>("rel_rank_holding_add", { req }).catch(throwAppError);
}

export function relRankHoldingRemove(req: RelRankHoldingRemoveReq): Promise<RelRankHoldingRemoveRes> {
  return invoke<RelRankHoldingRemoveRes>("rel_rank_holding_remove", { req }).catch(throwAppError);
}

export function relRankHoldingUpdate(req: RelRankHoldingUpdateReq): Promise<RelRankHoldingUpdateRes> {
  return invoke<RelRankHoldingUpdateRes>("rel_rank_holding_update", { req }).catch(throwAppError);
}

export function relRankLevelsSet(req: RelRankLevelsSetReq): Promise<RelRankLevelsSetRes> {
  return invoke<RelRankLevelsSetRes>("rel_rank_levels_set", { req }).catch(throwAppError);
}

export function relRankSystemArchive(req: RelRankSystemArchiveReq): Promise<RelRankSystemArchiveRes> {
  return invoke<RelRankSystemArchiveRes>("rel_rank_system_archive", { req }).catch(throwAppError);
}

export function relRankSystemCreate(req: RelRankSystemCreateReq): Promise<RelRankSystemCreateRes> {
  return invoke<RelRankSystemCreateRes>("rel_rank_system_create", { req }).catch(throwAppError);
}

export function relRankSystemList(req: RelRankSystemListReq): Promise<RelRankSystemListRes> {
  return invoke<RelRankSystemListRes>("rel_rank_system_list", { req }).catch(throwAppError);
}

export function relRankSystemRename(req: RelRankSystemRenameReq): Promise<RelRankSystemRenameRes> {
  return invoke<RelRankSystemRenameRes>("rel_rank_system_rename", { req }).catch(throwAppError);
}

export function relRankSystemRestore(req: RelRankSystemRestoreReq): Promise<RelRankSystemRestoreRes> {
  return invoke<RelRankSystemRestoreRes>("rel_rank_system_restore", { req }).catch(throwAppError);
}

export function relRemovalPreview(req: RelRemovalPreviewReq): Promise<RelRemovalPreviewRes> {
  return invoke<RelRemovalPreviewRes>("rel_removal_preview", { req }).catch(throwAppError);
}

export function relRemove(req: RelRemoveReq): Promise<RelRemoveRes> {
  return invoke<RelRemoveRes>("rel_remove", { req }).catch(throwAppError);
}

export function relRemovedList(req: RelRemovedListReq): Promise<RelRemovedListRes> {
  return invoke<RelRemovedListRes>("rel_removed_list", { req }).catch(throwAppError);
}

export function relRestore(req: RelRestoreReq): Promise<RelRestoreRes> {
  return invoke<RelRestoreRes>("rel_restore", { req }).catch(throwAppError);
}

export function relSkillAtGet(req: RelSkillAtGetReq): Promise<RelSkillAtGetRes> {
  return invoke<RelSkillAtGetRes>("rel_skill_at_get", { req }).catch(throwAppError);
}

export function relSkillHistoryGet(req: RelSkillHistoryGetReq): Promise<RelSkillHistoryGetRes> {
  return invoke<RelSkillHistoryGetRes>("rel_skill_history_get", { req }).catch(throwAppError);
}

export function relSkillLearnersGet(req: RelSkillLearnersGetReq): Promise<RelSkillLearnersGetRes> {
  return invoke<RelSkillLearnersGetRes>("rel_skill_learners_get", { req }).catch(throwAppError);
}

export function relSkillPrereqsSet(req: RelSkillPrereqsSetReq): Promise<RelSkillPrereqsSetRes> {
  return invoke<RelSkillPrereqsSetRes>("rel_skill_prereqs_set", { req }).catch(throwAppError);
}

export function relSkillRecordAdd(req: RelSkillRecordAddReq): Promise<RelSkillRecordAddRes> {
  return invoke<RelSkillRecordAddRes>("rel_skill_record_add", { req }).catch(throwAppError);
}

export function relSkillRecordRemove(req: RelSkillRecordRemoveReq): Promise<RelSkillRecordRemoveRes> {
  return invoke<RelSkillRecordRemoveRes>("rel_skill_record_remove", { req }).catch(throwAppError);
}

export function relSkillRemove(req: RelSkillRemoveReq): Promise<RelSkillRemoveRes> {
  return invoke<RelSkillRemoveRes>("rel_skill_remove", { req }).catch(throwAppError);
}

export function relSkillSave(req: RelSkillSaveReq): Promise<RelSkillSaveRes> {
  return invoke<RelSkillSaveRes>("rel_skill_save", { req }).catch(throwAppError);
}

export function relSkillTreeArchive(req: RelSkillTreeArchiveReq): Promise<RelSkillTreeArchiveRes> {
  return invoke<RelSkillTreeArchiveRes>("rel_skill_tree_archive", { req }).catch(throwAppError);
}

export function relSkillTreeCreate(req: RelSkillTreeCreateReq): Promise<RelSkillTreeCreateRes> {
  return invoke<RelSkillTreeCreateRes>("rel_skill_tree_create", { req }).catch(throwAppError);
}

export function relSkillTreeGet(req: RelSkillTreeGetReq): Promise<RelSkillTreeGetRes> {
  return invoke<RelSkillTreeGetRes>("rel_skill_tree_get", { req }).catch(throwAppError);
}

export function relSkillTreeList(req: RelSkillTreeListReq): Promise<RelSkillTreeListRes> {
  return invoke<RelSkillTreeListRes>("rel_skill_tree_list", { req }).catch(throwAppError);
}

export function relSkillTreeRename(req: RelSkillTreeRenameReq): Promise<RelSkillTreeRenameRes> {
  return invoke<RelSkillTreeRenameRes>("rel_skill_tree_rename", { req }).catch(throwAppError);
}

export function relSkillTreeRestore(req: RelSkillTreeRestoreReq): Promise<RelSkillTreeRestoreRes> {
  return invoke<RelSkillTreeRestoreRes>("rel_skill_tree_restore", { req }).catch(throwAppError);
}

export function relSpansSet(req: RelSpansSetReq): Promise<RelSpansSetRes> {
  return invoke<RelSpansSetRes>("rel_spans_set", { req }).catch(throwAppError);
}

export function relTransfer(req: RelTransferReq): Promise<RelTransferRes> {
  return invoke<RelTransferRes>("rel_transfer", { req }).catch(throwAppError);
}

export function relTransferUndo(req: RelTransferUndoReq): Promise<RelTransferUndoRes> {
  return invoke<RelTransferUndoRes>("rel_transfer_undo", { req }).catch(throwAppError);
}

export function relTypeCreate(req: RelTypeCreateReq): Promise<RelTypeCreateRes> {
  return invoke<RelTypeCreateRes>("rel_type_create", { req }).catch(throwAppError);
}

export function relTypeList(req: RelTypeListReq): Promise<RelTypeListRes> {
  return invoke<RelTypeListRes>("rel_type_list", { req }).catch(throwAppError);
}

export function relTypeRemovalPreview(req: RelTypeRemovalPreviewReq): Promise<RelTypeRemovalPreviewRes> {
  return invoke<RelTypeRemovalPreviewRes>("rel_type_removal_preview", { req }).catch(throwAppError);
}

export function relTypeRemove(req: RelTypeRemoveReq): Promise<RelTypeRemoveRes> {
  return invoke<RelTypeRemoveRes>("rel_type_remove", { req }).catch(throwAppError);
}

export function relTypeRestore(req: RelTypeRestoreReq): Promise<RelTypeRestoreRes> {
  return invoke<RelTypeRestoreRes>("rel_type_restore", { req }).catch(throwAppError);
}

export function relTypeSeed(req: RelTypeSeedReq): Promise<RelTypeSeedRes> {
  return invoke<RelTypeSeedRes>("rel_type_seed", { req }).catch(throwAppError);
}

export function relUpdate(req: RelUpdateReq): Promise<RelUpdateRes> {
  return invoke<RelUpdateRes>("rel_update", { req }).catch(throwAppError);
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

export function tlArcArchive(req: TlArcArchiveReq): Promise<TlArcArchiveRes> {
  return invoke<TlArcArchiveRes>("tl_arc_archive", { req }).catch(throwAppError);
}

export function tlArcCreate(req: TlArcCreateReq): Promise<TlArcCreateRes> {
  return invoke<TlArcCreateRes>("tl_arc_create", { req }).catch(throwAppError);
}

export function tlArcList(req: TlArcListReq): Promise<TlArcListRes> {
  return invoke<TlArcListRes>("tl_arc_list", { req }).catch(throwAppError);
}

export function tlArcMemberAdd(req: TlArcMemberAddReq): Promise<TlArcMemberAddRes> {
  return invoke<TlArcMemberAddRes>("tl_arc_member_add", { req }).catch(throwAppError);
}

export function tlArcMemberRemove(req: TlArcMemberRemoveReq): Promise<TlArcMemberRemoveRes> {
  return invoke<TlArcMemberRemoveRes>("tl_arc_member_remove", { req }).catch(throwAppError);
}

export function tlArcRestore(req: TlArcRestoreReq): Promise<TlArcRestoreRes> {
  return invoke<TlArcRestoreRes>("tl_arc_restore", { req }).catch(throwAppError);
}

export function tlArcSave(req: TlArcSaveReq): Promise<TlArcSaveRes> {
  return invoke<TlArcSaveRes>("tl_arc_save", { req }).catch(throwAppError);
}

export function tlArcUpdate(req: TlArcUpdateReq): Promise<TlArcUpdateRes> {
  return invoke<TlArcUpdateRes>("tl_arc_update", { req }).catch(throwAppError);
}

export function tlChapterScenesGet(req: TlChapterScenesGetReq): Promise<TlChapterScenesGetRes> {
  return invoke<TlChapterScenesGetRes>("tl_chapter_scenes_get", { req }).catch(throwAppError);
}

export function tlLastScenes(req: TlLastScenesReq): Promise<TlLastScenesRes> {
  return invoke<TlLastScenesRes>("tl_last_scenes", { req }).catch(throwAppError);
}

export function tlNarrativeList(req: TlNarrativeListReq): Promise<TlNarrativeListRes> {
  return invoke<TlNarrativeListRes>("tl_narrative_list", { req }).catch(throwAppError);
}

export function tlSceneArchive(req: TlSceneArchiveReq): Promise<TlSceneArchiveRes> {
  return invoke<TlSceneArchiveRes>("tl_scene_archive", { req }).catch(throwAppError);
}

export function tlSceneCreate(req: TlSceneCreateReq): Promise<TlSceneCreateRes> {
  return invoke<TlSceneCreateRes>("tl_scene_create", { req }).catch(throwAppError);
}

export function tlSceneCreateFromText(req: TlSceneCreateFromTextReq): Promise<TlSceneCreateFromTextRes> {
  return invoke<TlSceneCreateFromTextRes>("tl_scene_create_from_text", { req }).catch(throwAppError);
}

export function tlSceneMove(req: TlSceneMoveReq): Promise<TlSceneMoveRes> {
  return invoke<TlSceneMoveRes>("tl_scene_move", { req }).catch(throwAppError);
}

export function tlSceneRestore(req: TlSceneRestoreReq): Promise<TlSceneRestoreRes> {
  return invoke<TlSceneRestoreRes>("tl_scene_restore", { req }).catch(throwAppError);
}

export function tlSceneUpdate(req: TlSceneUpdateReq): Promise<TlSceneUpdateRes> {
  return invoke<TlSceneUpdateRes>("tl_scene_update", { req }).catch(throwAppError);
}

export function tlScenesMove(req: TlScenesMoveReq): Promise<TlScenesMoveRes> {
  return invoke<TlScenesMoveRes>("tl_scenes_move", { req }).catch(throwAppError);
}

export function tlTimelineAllList(req: TlTimelineAllListReq): Promise<TlTimelineAllListRes> {
  return invoke<TlTimelineAllListRes>("tl_timeline_all_list", { req }).catch(throwAppError);
}

export function tlTimelineCreate(req: TlTimelineCreateReq): Promise<TlTimelineCreateRes> {
  return invoke<TlTimelineCreateRes>("tl_timeline_create", { req }).catch(throwAppError);
}

export function tlTimelineList(req: TlTimelineListReq): Promise<TlTimelineListRes> {
  return invoke<TlTimelineListRes>("tl_timeline_list", { req }).catch(throwAppError);
}

export function tlTimelineRename(req: TlTimelineRenameReq): Promise<TlTimelineRenameRes> {
  return invoke<TlTimelineRenameRes>("tl_timeline_rename", { req }).catch(throwAppError);
}

export function tlViewGet(req: TlViewGetReq): Promise<TlViewGetRes> {
  return invoke<TlViewGetRes>("tl_view_get", { req }).catch(throwAppError);
}

export function trDraftList(req: TrDraftListReq): Promise<TrDraftListRes> {
  return invoke<TrDraftListRes>("tr_draft_list", { req }).catch(throwAppError);
}

export function trReviewRecord(req: TrReviewRecordReq): Promise<TrReviewRecordRes> {
  return invoke<TrReviewRecordRes>("tr_review_record", { req }).catch(throwAppError);
}

export function trReviewUndo(req: TrReviewUndoReq): Promise<TrReviewUndoRes> {
  return invoke<TrReviewUndoRes>("tr_review_undo", { req }).catch(throwAppError);
}

export function trSourceClear(req: TrSourceClearReq): Promise<TrSourceClearRes> {
  return invoke<TrSourceClearRes>("tr_source_clear", { req }).catch(throwAppError);
}

export function trSourceClearUndo(req: TrSourceClearUndoReq): Promise<TrSourceClearUndoRes> {
  return invoke<TrSourceClearUndoRes>("tr_source_clear_undo", { req }).catch(throwAppError);
}

export function trSourceList(req: TrSourceListReq): Promise<TrSourceListRes> {
  return invoke<TrSourceListRes>("tr_source_list", { req }).catch(throwAppError);
}

export function trSourceSet(req: TrSourceSetReq): Promise<TrSourceSetRes> {
  return invoke<TrSourceSetRes>("tr_source_set", { req }).catch(throwAppError);
}

export function trStoryStatus(req: TrStoryStatusReq): Promise<TrStoryStatusRes> {
  return invoke<TrStoryStatusRes>("tr_story_status", { req }).catch(throwAppError);
}

export function trTermCopy(req: TrTermCopyReq): Promise<TrTermCopyRes> {
  return invoke<TrTermCopyRes>("tr_term_copy", { req }).catch(throwAppError);
}

export function trTermCopyPreview(req: TrTermCopyPreviewReq): Promise<TrTermCopyPreviewRes> {
  return invoke<TrTermCopyPreviewRes>("tr_term_copy_preview", { req }).catch(throwAppError);
}

export function trTermList(req: TrTermListReq): Promise<TrTermListRes> {
  return invoke<TrTermListRes>("tr_term_list", { req }).catch(throwAppError);
}

export function trTermMissingList(req: TrTermMissingListReq): Promise<TrTermMissingListRes> {
  return invoke<TrTermMissingListRes>("tr_term_missing_list", { req }).catch(throwAppError);
}

export function trTermRemove(req: TrTermRemoveReq): Promise<TrTermRemoveRes> {
  return invoke<TrTermRemoveRes>("tr_term_remove", { req }).catch(throwAppError);
}

export function trTermSave(req: TrTermSaveReq): Promise<TrTermSaveRes> {
  return invoke<TrTermSaveRes>("tr_term_save", { req }).catch(throwAppError);
}

export function trTermStatusSet(req: TrTermStatusSetReq): Promise<TrTermStatusSetRes> {
  return invoke<TrTermStatusSetRes>("tr_term_status_set", { req }).catch(throwAppError);
}

export function trTranslationCreate(req: TrTranslationCreateReq): Promise<TrTranslationCreateRes> {
  return invoke<TrTranslationCreateRes>("tr_translation_create", { req }).catch(throwAppError);
}

export function trTranslationList(req: TrTranslationListReq): Promise<TrTranslationListRes> {
  return invoke<TrTranslationListRes>("tr_translation_list", { req }).catch(throwAppError);
}

export function vaultAppInfoGet(req: VaultAppInfoGetReq): Promise<VaultAppInfoGetRes> {
  return invoke<VaultAppInfoGetRes>("vault_app_info_get", { req }).catch(throwAppError);
}

export function vaultArchive(req: VaultArchiveReq): Promise<VaultArchiveRes> {
  return invoke<VaultArchiveRes>("vault_archive", { req }).catch(throwAppError);
}

export function vaultArchiveDocGet(req: VaultArchiveDocGetReq): Promise<VaultArchiveDocGetRes> {
  return invoke<VaultArchiveDocGetRes>("vault_archive_doc_get", { req }).catch(throwAppError);
}

export function vaultArchiveList(req: VaultArchiveListReq): Promise<VaultArchiveListRes> {
  return invoke<VaultArchiveListRes>("vault_archive_list", { req }).catch(throwAppError);
}

export function vaultArchivePreview(req: VaultArchivePreviewReq): Promise<VaultArchivePreviewRes> {
  return invoke<VaultArchivePreviewRes>("vault_archive_preview", { req }).catch(throwAppError);
}

export function vaultBackupAuto(req: VaultBackupAutoReq): Promise<VaultBackupAutoRes> {
  return invoke<VaultBackupAutoRes>("vault_backup_auto", { req }).catch(throwAppError);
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

export function vaultFileImport(req: VaultFileImportReq): Promise<VaultFileImportRes> {
  return invoke<VaultFileImportRes>("vault_file_import", { req }).catch(throwAppError);
}

export function vaultFileImportDiscard(req: VaultFileImportDiscardReq): Promise<VaultFileImportDiscardRes> {
  return invoke<VaultFileImportDiscardRes>("vault_file_import_discard", { req }).catch(throwAppError);
}

export function vaultFileImportPreview(req: VaultFileImportPreviewReq): Promise<VaultFileImportPreviewRes> {
  return invoke<VaultFileImportPreviewRes>("vault_file_import_preview", { req }).catch(throwAppError);
}

export function vaultFolderPick(req: VaultFolderPickReq): Promise<VaultFolderPickRes> {
  return invoke<VaultFolderPickRes>("vault_folder_pick", { req }).catch(throwAppError);
}

export function vaultFolderRelink(req: VaultFolderRelinkReq): Promise<VaultFolderRelinkRes> {
  return invoke<VaultFolderRelinkRes>("vault_folder_relink", { req }).catch(throwAppError);
}

export function vaultFolderShow(req: VaultFolderShowReq): Promise<VaultFolderShowRes> {
  return invoke<VaultFolderShowRes>("vault_folder_show", { req }).catch(throwAppError);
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

export function vaultJobFolderShow(req: VaultJobFolderShowReq): Promise<VaultJobFolderShowRes> {
  return invoke<VaultJobFolderShowRes>("vault_job_folder_show", { req }).catch(throwAppError);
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

export function vaultPackageExport(req: VaultPackageExportReq): Promise<VaultPackageExportRes> {
  return invoke<VaultPackageExportRes>("vault_package_export", { req }).catch(throwAppError);
}

export function vaultRebuildFolder(req: VaultRebuildFolderReq): Promise<VaultRebuildFolderRes> {
  return invoke<VaultRebuildFolderRes>("vault_rebuild_folder", { req }).catch(throwAppError);
}

export function vaultRegistryList(req: VaultRegistryListReq): Promise<VaultRegistryListRes> {
  return invoke<VaultRegistryListRes>("vault_registry_list", { req }).catch(throwAppError);
}

export function vaultRegistrySetPrimary(req: VaultRegistrySetPrimaryReq): Promise<VaultRegistrySetPrimaryRes> {
  return invoke<VaultRegistrySetPrimaryRes>("vault_registry_set_primary", { req }).catch(throwAppError);
}

export function vaultReplacedFolderShow(req: VaultReplacedFolderShowReq): Promise<VaultReplacedFolderShowRes> {
  return invoke<VaultReplacedFolderShowRes>("vault_replaced_folder_show", { req }).catch(throwAppError);
}

export function vaultRestore(req: VaultRestoreReq): Promise<VaultRestoreRes> {
  return invoke<VaultRestoreRes>("vault_restore", { req }).catch(throwAppError);
}

export function vaultStatus(req: VaultStatusReq): Promise<VaultStatusRes> {
  return invoke<VaultStatusRes>("vault_status", { req }).catch(throwAppError);
}

export function vaultWorkspaceCheck(req: VaultWorkspaceCheckReq): Promise<VaultWorkspaceCheckRes> {
  return invoke<VaultWorkspaceCheckRes>("vault_workspace_check", { req }).catch(throwAppError);
}

export function verCompare(req: VerCompareReq): Promise<VerCompareRes> {
  return invoke<VerCompareRes>("ver_compare", { req }).catch(throwAppError);
}

export function verCreate(req: VerCreateReq): Promise<VerCreateRes> {
  return invoke<VerCreateRes>("ver_create", { req }).catch(throwAppError);
}

export function verCreateUndo(req: VerCreateUndoReq): Promise<VerCreateUndoRes> {
  return invoke<VerCreateUndoRes>("ver_create_undo", { req }).catch(throwAppError);
}

export function verList(req: VerListReq): Promise<VerListRes> {
  return invoke<VerListRes>("ver_list", { req }).catch(throwAppError);
}

export function verRename(req: VerRenameReq): Promise<VerRenameRes> {
  return invoke<VerRenameRes>("ver_rename", { req }).catch(throwAppError);
}

export function verRestore(req: VerRestoreReq): Promise<VerRestoreRes> {
  return invoke<VerRestoreRes>("ver_restore", { req }).catch(throwAppError);
}

export function verRevisionGet(req: VerRevisionGetReq): Promise<VerRevisionGetRes> {
  return invoke<VerRevisionGetRes>("ver_revision_get", { req }).catch(throwAppError);
}

export function verSetMain(req: VerSetMainReq): Promise<VerSetMainRes> {
  return invoke<VerSetMainRes>("ver_set_main", { req }).catch(throwAppError);
}

export function verSetWorking(req: VerSetWorkingReq): Promise<VerSetWorkingRes> {
  return invoke<VerSetWorkingRes>("ver_set_working", { req }).catch(throwAppError);
}

export function wikiAliasAdd(req: WikiAliasAddReq): Promise<WikiAliasAddRes> {
  return invoke<WikiAliasAddRes>("wiki_alias_add", { req }).catch(throwAppError);
}

export function wikiAliasEdit(req: WikiAliasEditReq): Promise<WikiAliasEditRes> {
  return invoke<WikiAliasEditRes>("wiki_alias_edit", { req }).catch(throwAppError);
}

export function wikiAliasRemove(req: WikiAliasRemoveReq): Promise<WikiAliasRemoveRes> {
  return invoke<WikiAliasRemoveRes>("wiki_alias_remove", { req }).catch(throwAppError);
}

export function wikiAttributeSet(req: WikiAttributeSetReq): Promise<WikiAttributeSetRes> {
  return invoke<WikiAttributeSetRes>("wiki_attribute_set", { req }).catch(throwAppError);
}

export function wikiCandidateDecide(req: WikiCandidateDecideReq): Promise<WikiCandidateDecideRes> {
  return invoke<WikiCandidateDecideRes>("wiki_candidate_decide", { req }).catch(throwAppError);
}

export function wikiCandidateList(req: WikiCandidateListReq): Promise<WikiCandidateListRes> {
  return invoke<WikiCandidateListRes>("wiki_candidate_list", { req }).catch(throwAppError);
}

export function wikiCitationAdd(req: WikiCitationAddReq): Promise<WikiCitationAddRes> {
  return invoke<WikiCitationAddRes>("wiki_citation_add", { req }).catch(throwAppError);
}

export function wikiCitationList(req: WikiCitationListReq): Promise<WikiCitationListRes> {
  return invoke<WikiCitationListRes>("wiki_citation_list", { req }).catch(throwAppError);
}

export function wikiCitationRemove(req: WikiCitationRemoveReq): Promise<WikiCitationRemoveRes> {
  return invoke<WikiCitationRemoveRes>("wiki_citation_remove", { req }).catch(throwAppError);
}

export function wikiDefinitionCreate(req: WikiDefinitionCreateReq): Promise<WikiDefinitionCreateRes> {
  return invoke<WikiDefinitionCreateRes>("wiki_definition_create", { req }).catch(throwAppError);
}

export function wikiDefinitionList(req: WikiDefinitionListReq): Promise<WikiDefinitionListRes> {
  return invoke<WikiDefinitionListRes>("wiki_definition_list", { req }).catch(throwAppError);
}

export function wikiIdeaAdopt(req: WikiIdeaAdoptReq): Promise<WikiIdeaAdoptRes> {
  return invoke<WikiIdeaAdoptRes>("wiki_idea_adopt", { req }).catch(throwAppError);
}

export function wikiIdeaAdoptionList(req: WikiIdeaAdoptionListReq): Promise<WikiIdeaAdoptionListRes> {
  return invoke<WikiIdeaAdoptionListRes>("wiki_idea_adoption_list", { req }).catch(throwAppError);
}

export function wikiMergeList(req: WikiMergeListReq): Promise<WikiMergeListRes> {
  return invoke<WikiMergeListRes>("wiki_merge_list", { req }).catch(throwAppError);
}

export function wikiMergePreview(req: WikiMergePreviewReq): Promise<WikiMergePreviewRes> {
  return invoke<WikiMergePreviewRes>("wiki_merge_preview", { req }).catch(throwAppError);
}

export function wikiMergeUndo(req: WikiMergeUndoReq): Promise<WikiMergeUndoRes> {
  return invoke<WikiMergeUndoRes>("wiki_merge_undo", { req }).catch(throwAppError);
}

export function wikiOptionAdd(req: WikiOptionAddReq): Promise<WikiOptionAddRes> {
  return invoke<WikiOptionAddRes>("wiki_option_add", { req }).catch(throwAppError);
}

export function wikiOptionList(req: WikiOptionListReq): Promise<WikiOptionListRes> {
  return invoke<WikiOptionListRes>("wiki_option_list", { req }).catch(throwAppError);
}

export function wikiProfileArchive(req: WikiProfileArchiveReq): Promise<WikiProfileArchiveRes> {
  return invoke<WikiProfileArchiveRes>("wiki_profile_archive", { req }).catch(throwAppError);
}

export function wikiProfileCopy(req: WikiProfileCopyReq): Promise<WikiProfileCopyRes> {
  return invoke<WikiProfileCopyRes>("wiki_profile_copy", { req }).catch(throwAppError);
}

export function wikiProfileCreate(req: WikiProfileCreateReq): Promise<WikiProfileCreateRes> {
  return invoke<WikiProfileCreateRes>("wiki_profile_create", { req }).catch(throwAppError);
}

export function wikiProfileFind(req: WikiProfileFindReq): Promise<WikiProfileFindRes> {
  return invoke<WikiProfileFindRes>("wiki_profile_find", { req }).catch(throwAppError);
}

export function wikiProfileGet(req: WikiProfileGetReq): Promise<WikiProfileGetRes> {
  return invoke<WikiProfileGetRes>("wiki_profile_get", { req }).catch(throwAppError);
}

export function wikiProfileList(req: WikiProfileListReq): Promise<WikiProfileListRes> {
  return invoke<WikiProfileListRes>("wiki_profile_list", { req }).catch(throwAppError);
}

export function wikiProfileMerge(req: WikiProfileMergeReq): Promise<WikiProfileMergeRes> {
  return invoke<WikiProfileMergeRes>("wiki_profile_merge", { req }).catch(throwAppError);
}

export function wikiProfileRename(req: WikiProfileRenameReq): Promise<WikiProfileRenameRes> {
  return invoke<WikiProfileRenameRes>("wiki_profile_rename", { req }).catch(throwAppError);
}

export function wikiProfileRenamePreview(req: WikiProfileRenamePreviewReq): Promise<WikiProfileRenamePreviewRes> {
  return invoke<WikiProfileRenamePreviewRes>("wiki_profile_rename_preview", { req }).catch(throwAppError);
}

export function wikiProfileRenameUndo(req: WikiProfileRenameUndoReq): Promise<WikiProfileRenameUndoRes> {
  return invoke<WikiProfileRenameUndoRes>("wiki_profile_rename_undo", { req }).catch(throwAppError);
}

export function wikiProfileRestore(req: WikiProfileRestoreReq): Promise<WikiProfileRestoreRes> {
  return invoke<WikiProfileRestoreRes>("wiki_profile_restore", { req }).catch(throwAppError);
}

export function wikiProfileSearch(req: WikiProfileSearchReq): Promise<WikiProfileSearchRes> {
  return invoke<WikiProfileSearchRes>("wiki_profile_search", { req }).catch(throwAppError);
}

export function wikiProfileShare(req: WikiProfileShareReq): Promise<WikiProfileShareRes> {
  return invoke<WikiProfileShareRes>("wiki_profile_share", { req }).catch(throwAppError);
}

export function wikiProfileSummarySet(req: WikiProfileSummarySetReq): Promise<WikiProfileSummarySetRes> {
  return invoke<WikiProfileSummarySetRes>("wiki_profile_summary_set", { req }).catch(throwAppError);
}

export function wikiProfileTagSet(req: WikiProfileTagSetReq): Promise<WikiProfileTagSetRes> {
  return invoke<WikiProfileTagSetRes>("wiki_profile_tag_set", { req }).catch(throwAppError);
}

export function wikiProfileTakeOverPreview(req: WikiProfileTakeOverPreviewReq): Promise<WikiProfileTakeOverPreviewRes> {
  return invoke<WikiProfileTakeOverPreviewRes>("wiki_profile_take_over_preview", { req }).catch(throwAppError);
}

export function wikiProfileTakeOverUndo(req: WikiProfileTakeOverUndoReq): Promise<WikiProfileTakeOverUndoRes> {
  return invoke<WikiProfileTakeOverUndoRes>("wiki_profile_take_over_undo", { req }).catch(throwAppError);
}

export function wikiProfileTypesSet(req: WikiProfileTypesSetReq): Promise<WikiProfileTypesSetRes> {
  return invoke<WikiProfileTypesSetRes>("wiki_profile_types_set", { req }).catch(throwAppError);
}

export function wikiProfileUnshare(req: WikiProfileUnshareReq): Promise<WikiProfileUnshareRes> {
  return invoke<WikiProfileUnshareRes>("wiki_profile_unshare", { req }).catch(throwAppError);
}

export function wikiProfileVolumeSet(req: WikiProfileVolumeSetReq): Promise<WikiProfileVolumeSetRes> {
  return invoke<WikiProfileVolumeSetRes>("wiki_profile_volume_set", { req }).catch(throwAppError);
}

export function wikiReviewNext(req: WikiReviewNextReq): Promise<WikiReviewNextRes> {
  return invoke<WikiReviewNextRes>("wiki_review_next", { req }).catch(throwAppError);
}

export function wikiSectionAdd(req: WikiSectionAddReq): Promise<WikiSectionAddRes> {
  return invoke<WikiSectionAddRes>("wiki_section_add", { req }).catch(throwAppError);
}

export function wikiSectionBodyCreate(req: WikiSectionBodyCreateReq): Promise<WikiSectionBodyCreateRes> {
  return invoke<WikiSectionBodyCreateRes>("wiki_section_body_create", { req }).catch(throwAppError);
}

export function wikiSectionCreate(req: WikiSectionCreateReq): Promise<WikiSectionCreateRes> {
  return invoke<WikiSectionCreateRes>("wiki_section_create", { req }).catch(throwAppError);
}

export function wikiSectionHiddenSet(req: WikiSectionHiddenSetReq): Promise<WikiSectionHiddenSetRes> {
  return invoke<WikiSectionHiddenSetRes>("wiki_section_hidden_set", { req }).catch(throwAppError);
}

export function wikiSectionMove(req: WikiSectionMoveReq): Promise<WikiSectionMoveRes> {
  return invoke<WikiSectionMoveRes>("wiki_section_move", { req }).catch(throwAppError);
}

export function wikiSectionRename(req: WikiSectionRenameReq): Promise<WikiSectionRenameRes> {
  return invoke<WikiSectionRenameRes>("wiki_section_rename", { req }).catch(throwAppError);
}

export function wikiTagList(req: WikiTagListReq): Promise<WikiTagListRes> {
  return invoke<WikiTagListRes>("wiki_tag_list", { req }).catch(throwAppError);
}

export function wikiTextLinkDecide(req: WikiTextLinkDecideReq): Promise<WikiTextLinkDecideRes> {
  return invoke<WikiTextLinkDecideRes>("wiki_text_link_decide", { req }).catch(throwAppError);
}

export function wikiTextLinkList(req: WikiTextLinkListReq): Promise<WikiTextLinkListRes> {
  return invoke<WikiTextLinkListRes>("wiki_text_link_list", { req }).catch(throwAppError);
}

export function wikiTextLinkRelink(req: WikiTextLinkRelinkReq): Promise<WikiTextLinkRelinkRes> {
  return invoke<WikiTextLinkRelinkRes>("wiki_text_link_relink", { req }).catch(throwAppError);
}
