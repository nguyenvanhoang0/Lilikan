// Bộ lệnh của luồng viết mà giao diện dùng (phiếu P-B10). Trong Tauri gọi lõi qua wrapper sinh từ hợp đồng;
// trên trình duyệt dùng bản mẫu `sample-commands.ts` cùng kiểu, nên Thư viện, Studio và khởi động đi chung
// một đường mã. Chỉ gồm lệnh đã có ở adapter `src-tauri/` (Bàn giao P-B05); `cfgActivityMark` thêm ở P-B14.
import {
  pubStoryProgressGet,
  pubTargetCreate,
  pubTargetDefaultSet,
  pubTargetRename,
  pubRecordAdd,
  pubRecordAddMany,
  pubRecordBind,
  pubRecordUpdate,
  pubRecordVoid,
  pubReadinessConfirm,
  pubReadinessRevoke,
  libProgressRevoke,
  cfgActivityMark,
  cfgDiagMark,
  cfgIncidentGet,
  cfgScopeGet,
  cfgScopeSet,
  cfgToolsChange,
  cfgToolsGet,
  edDocCreate,
  edDocOpen,
  edDocRename,
  edDocSave,
  edLayoutGet,
  edLayoutSet,
  edResumeGet,
  verCompare,
  verCreate,
  verCreateUndo,
  verList,
  verRename,
  verRestore,
  verRevisionGet,
  verSetMain,
  verSetWorking,
  edResumeSet,
  jourGoalList,
  jourGoalPinList,
  jourGoalProgressGet,
  jourGoalCreate,
  jourGoalTargetSet,
  jourGoalArchive,
  jourGoalRestore,
  jourGoalPausedSet,
  jourSessionList,
  jourNoteList,
  jourNoteLatestGet,
  jourNoteAdd,
  jourNoteEdit,
  jourNoteDelete,
  jourOutputGet,
  jourMilestoneList,
  jourMilestoneCreate,
  jourMilestoneRename,
  jourMilestoneHiddenSet,
  jourPinList,
  jourPinAdd,
  jourPinRemove,
  libChapterCreate,
  libChapterList,
  libChapterMove,
  libChapterStagesGet,
  libChapterUpdate,
  libProgressUndo,
  libProgressConfirm,
  libProgressConfirmManyPreview,
  libProgressConfirmMany,
  libProgressConfirmManyUndo,
  libChaptersMove,
  libChaptersMoveUndo,
  libChapterSplit,
  libChapterSplitPreview,
  libChapterSplitUndo,
  libDocPlaceGet,
  libDraftList,
  libDraftMove,
  libDraftToChapter,
  libImageImport,
  libImageList,
  libImageRead,
  ideaList,
  ideaGet,
  ideaCreate,
  ideaUpdate,
  ideaTagList,
  ideaTagCreate,
  ideaTagLink,
  ideaLifecycleSet,
  ideaArchive,
  ideaRestore,
  ideaUseList,
  ideaUseAttach,
  ideaUseSet,
  ideaUseDetach,
  ideaUseRestore,
  ideaShare,
  ideaUnshare,
  ideaCopy,
  ideaDraftCreate,
  ideaTagRename,
  ideaTagRemove,
  tlTimelineAllList,
  tlTimelineCreate,
  tlTimelineRename,
  tlTimelineList,
  tlViewGet,
  tlChapterScenesGet,
  propAnswerAdd,
  propAnswerRemove,
  propChapterTurnsCount,
  propOrphanHiddenSet,
  propTurnUpdate,
  propAnswerFinalSet,
  propArchive,
  propClose,
  propClosingGet,
  propClosingKeep,
  propClosingRestore,
  propClosingSuggest,
  propCreate,
  propGet,
  propList,
  propNoteSet,
  propReopen,
  propRestore,
  propTableGet,
  propTurnCreate,
  propTurnHiddenSet,
  propTurnList,
  propTurnRemove,
  propTurnRestore,
  tlNarrativeList,
  tlLastScenes,
  tlSceneCreate,
  tlSceneCreateFromText,
  tlSceneUpdate,
  tlSceneMove,
  tlScenesMove,
  tlSceneArchive,
  tlSceneRestore,
  tlArcSave,
  tlArcMemberAdd,
  tlArcMemberRemove,
  tlArcArchive,
  tlArcRestore,
  trTermCopy,
  trTermCopyPreview,
  trTermList,
  trTermMissingList,
  trTermRemove,
  trTermSave,
  trTermStatusSet,
  wikiProfileFind,
  wikiProfileSearch,
  wikiCitationList,
  wikiProfileGet,
  wikiProfileList,
  wikiTagList,
  libShelfList,
  libStoryCreate,
  libReviewList,
  libReviewResolve,
  libStoryGet,
  libStoryUpdate,
  libVolumeChaptersMove,
  libVolumeCreate,
  libVolumeDelete,
  libVolumeDeleteUndo,
  libVolumeMove,
  libVolumeUpdate,
  vaultArchive,
  vaultArchiveList,
  vaultArchivePreview,
  vaultRestore,
  wikiProfileArchive,
  wikiProfileRestore,
  wikiMergePreview,
  wikiMergeList,
  wikiProfileMerge,
  wikiMergeUndo,
  wikiProfileShare,
  wikiProfileUnshare,
  wikiProfileCopy,
  wikiProfileTakeOverPreview,
  wikiProfileTakeOverUndo,
  wikiProfileCreate,
  wikiProfileRename,
  wikiProfileRenamePreview,
  wikiProfileRenameUndo,
  wikiProfileTypesSet,
  wikiProfileTagSet,
  wikiAliasAdd,
  wikiAliasEdit,
  wikiAliasRemove,
  wikiProfileSummarySet,
  wikiSectionAdd,
  wikiSectionCreate,
  wikiSectionMove,
  wikiSectionRename,
  wikiSectionHiddenSet,
  wikiAttributeSet,
  wikiDefinitionList,
  wikiDefinitionCreate,
  wikiOptionList,
  wikiOptionAdd,
  vaultBackupAuto,
  vaultChapterMarkdownGet,
  vaultExport,
  vaultImport,
  vaultImportPreview,
  vaultJobCancel,
  vaultJobFolderShow,
  vaultJobStatus,
  vaultPackageExport,
  vaultAppInfoGet,
  vaultLastGet,
  cfgDiagReportGet,
  cfgLocalGet,
  cfgLocalSet,
  edCheckDismissalAdd,
  edCheckDismissalList,
  edCheckDismissalRemove,
  vaultOpen,
  vaultRegistryList,
  vaultReplacedFolderShow,
  vaultWorkspaceCheck,
  vaultRegistrySetPrimary,
} from "./gen/commands";
import { SEARCH_TAURI_COMMANDS } from "./search";
import type { OpId } from "../types/gen/OpId";

// `op_id` mới cho một mutation; giữ lại và gửi lại khi lượt trước chưa có kết quả (MHT-06).
export function newOpId(): OpId {
  return crypto.randomUUID() as OpId;
}

export interface WritingCommands {
  readonly pubStoryProgressGet: typeof pubStoryProgressGet;
  readonly pubTargetCreate: typeof pubTargetCreate;
  readonly pubTargetDefaultSet: typeof pubTargetDefaultSet;
  readonly pubTargetRename: typeof pubTargetRename;
  readonly pubRecordAdd: typeof pubRecordAdd;
  readonly pubRecordAddMany: typeof pubRecordAddMany;
  readonly pubRecordBind: typeof pubRecordBind;
  readonly pubRecordUpdate: typeof pubRecordUpdate;
  readonly pubRecordVoid: typeof pubRecordVoid;
  readonly pubReadinessConfirm: typeof pubReadinessConfirm;
  readonly pubReadinessRevoke: typeof pubReadinessRevoke;
  readonly libProgressRevoke: typeof libProgressRevoke;

  readonly vaultLastGet: typeof vaultLastGet;
  readonly vaultAppInfoGet: typeof vaultAppInfoGet;
  readonly cfgDiagReportGet: typeof cfgDiagReportGet;
  readonly cfgLocalGet: typeof cfgLocalGet;
  readonly cfgLocalSet: typeof cfgLocalSet;
  readonly edCheckDismissalAdd: typeof edCheckDismissalAdd;
  readonly edCheckDismissalList: typeof edCheckDismissalList;
  readonly edCheckDismissalRemove: typeof edCheckDismissalRemove;
  readonly vaultOpen: typeof vaultOpen;
  readonly vaultRegistryList: typeof vaultRegistryList;
  readonly vaultReplacedFolderShow: typeof vaultReplacedFolderShow;
  readonly vaultWorkspaceCheck: typeof vaultWorkspaceCheck;
  readonly vaultRegistrySetPrimary: typeof vaultRegistrySetPrimary;
  readonly vaultArchive: typeof vaultArchive;
  readonly vaultArchiveList: typeof vaultArchiveList;
  readonly vaultArchivePreview: typeof vaultArchivePreview;
  readonly vaultRestore: typeof vaultRestore;
  readonly wikiProfileArchive: typeof wikiProfileArchive;
  readonly wikiProfileRestore: typeof wikiProfileRestore;
  readonly wikiMergePreview: typeof wikiMergePreview;
  readonly wikiMergeList: typeof wikiMergeList;
  readonly wikiProfileMerge: typeof wikiProfileMerge;
  readonly wikiMergeUndo: typeof wikiMergeUndo;
  readonly wikiProfileShare: typeof wikiProfileShare;
  readonly wikiProfileUnshare: typeof wikiProfileUnshare;
  readonly wikiProfileCopy: typeof wikiProfileCopy;
  readonly wikiProfileTakeOverPreview: typeof wikiProfileTakeOverPreview;
  readonly wikiProfileTakeOverUndo: typeof wikiProfileTakeOverUndo;
  readonly wikiProfileCreate: typeof wikiProfileCreate;
  readonly wikiProfileRename: typeof wikiProfileRename;
  readonly wikiProfileRenamePreview: typeof wikiProfileRenamePreview;
  readonly wikiProfileRenameUndo: typeof wikiProfileRenameUndo;
  readonly wikiProfileTypesSet: typeof wikiProfileTypesSet;
  readonly wikiProfileTagSet: typeof wikiProfileTagSet;
  readonly wikiAliasAdd: typeof wikiAliasAdd;
  readonly wikiAliasEdit: typeof wikiAliasEdit;
  readonly wikiAliasRemove: typeof wikiAliasRemove;
  readonly wikiProfileSummarySet: typeof wikiProfileSummarySet;
  readonly wikiSectionAdd: typeof wikiSectionAdd;
  readonly wikiSectionCreate: typeof wikiSectionCreate;
  readonly wikiSectionMove: typeof wikiSectionMove;
  readonly wikiSectionRename: typeof wikiSectionRename;
  readonly wikiSectionHiddenSet: typeof wikiSectionHiddenSet;
  readonly wikiAttributeSet: typeof wikiAttributeSet;
  readonly wikiDefinitionList: typeof wikiDefinitionList;
  readonly wikiDefinitionCreate: typeof wikiDefinitionCreate;
  readonly wikiOptionList: typeof wikiOptionList;
  readonly wikiOptionAdd: typeof wikiOptionAdd;
  readonly vaultBackupAuto: typeof vaultBackupAuto;
  readonly vaultChapterMarkdownGet: typeof vaultChapterMarkdownGet;
  readonly vaultExport: typeof vaultExport;
  readonly vaultImport: typeof vaultImport;
  readonly vaultImportPreview: typeof vaultImportPreview;
  readonly vaultJobStatus: typeof vaultJobStatus;
  readonly vaultJobCancel: typeof vaultJobCancel;
  readonly vaultJobFolderShow: typeof vaultJobFolderShow;
  readonly vaultPackageExport: typeof vaultPackageExport;
  readonly ideaList: typeof ideaList;
  readonly ideaGet: typeof ideaGet;
  readonly ideaCreate: typeof ideaCreate;
  readonly ideaUpdate: typeof ideaUpdate;
  readonly ideaTagList: typeof ideaTagList;
  readonly ideaTagCreate: typeof ideaTagCreate;
  readonly ideaTagLink: typeof ideaTagLink;
  readonly ideaLifecycleSet: typeof ideaLifecycleSet;
  readonly ideaArchive: typeof ideaArchive;
  readonly ideaRestore: typeof ideaRestore;
  readonly ideaUseList: typeof ideaUseList;
  readonly ideaUseAttach: typeof ideaUseAttach;
  readonly ideaUseSet: typeof ideaUseSet;
  readonly ideaUseDetach: typeof ideaUseDetach;
  readonly ideaUseRestore: typeof ideaUseRestore;
  readonly ideaShare: typeof ideaShare;
  readonly ideaUnshare: typeof ideaUnshare;
  readonly ideaCopy: typeof ideaCopy;
  readonly ideaDraftCreate: typeof ideaDraftCreate;
  readonly ideaTagRename: typeof ideaTagRename;
  readonly ideaTagRemove: typeof ideaTagRemove;
  readonly tlTimelineAllList: typeof tlTimelineAllList;
  readonly tlTimelineCreate: typeof tlTimelineCreate;
  readonly tlTimelineRename: typeof tlTimelineRename;
  readonly tlTimelineList: typeof tlTimelineList;
  readonly tlViewGet: typeof tlViewGet;
  readonly tlChapterScenesGet: typeof tlChapterScenesGet;
  readonly propAnswerAdd: typeof propAnswerAdd;
  readonly propAnswerRemove: typeof propAnswerRemove;
  readonly propChapterTurnsCount: typeof propChapterTurnsCount;
  readonly propOrphanHiddenSet: typeof propOrphanHiddenSet;
  readonly propTurnUpdate: typeof propTurnUpdate;
  readonly propAnswerFinalSet: typeof propAnswerFinalSet;
  readonly propArchive: typeof propArchive;
  readonly propClose: typeof propClose;
  readonly propClosingGet: typeof propClosingGet;
  readonly propClosingKeep: typeof propClosingKeep;
  readonly propClosingRestore: typeof propClosingRestore;
  readonly propClosingSuggest: typeof propClosingSuggest;
  readonly propCreate: typeof propCreate;
  readonly propGet: typeof propGet;
  readonly propList: typeof propList;
  readonly propNoteSet: typeof propNoteSet;
  readonly propReopen: typeof propReopen;
  readonly propRestore: typeof propRestore;
  readonly propTableGet: typeof propTableGet;
  readonly propTurnCreate: typeof propTurnCreate;
  readonly propTurnHiddenSet: typeof propTurnHiddenSet;
  readonly propTurnList: typeof propTurnList;
  readonly propTurnRemove: typeof propTurnRemove;
  readonly propTurnRestore: typeof propTurnRestore;
  readonly tlNarrativeList: typeof tlNarrativeList;
  readonly tlLastScenes: typeof tlLastScenes;
  readonly tlSceneCreate: typeof tlSceneCreate;
  readonly tlSceneCreateFromText: typeof tlSceneCreateFromText;
  readonly tlSceneUpdate: typeof tlSceneUpdate;
  readonly tlSceneMove: typeof tlSceneMove;
  readonly tlScenesMove: typeof tlScenesMove;
  readonly tlSceneArchive: typeof tlSceneArchive;
  readonly tlSceneRestore: typeof tlSceneRestore;
  readonly tlArcSave: typeof tlArcSave;
  readonly tlArcMemberAdd: typeof tlArcMemberAdd;
  readonly tlArcMemberRemove: typeof tlArcMemberRemove;
  readonly tlArcArchive: typeof tlArcArchive;
  readonly tlArcRestore: typeof tlArcRestore;
  readonly trTermCopy: typeof trTermCopy;
  readonly trTermCopyPreview: typeof trTermCopyPreview;
  readonly trTermList: typeof trTermList;
  readonly trTermMissingList: typeof trTermMissingList;
  readonly trTermRemove: typeof trTermRemove;
  readonly trTermSave: typeof trTermSave;
  readonly trTermStatusSet: typeof trTermStatusSet;
  readonly wikiProfileFind: typeof wikiProfileFind;
  readonly wikiProfileSearch: typeof wikiProfileSearch;
  readonly libShelfList: typeof libShelfList;
  readonly libReviewList: typeof libReviewList;
  readonly libReviewResolve: typeof libReviewResolve;
  readonly libStoryGet: typeof libStoryGet;
  readonly libStoryCreate: typeof libStoryCreate;
  readonly libChapterList: typeof libChapterList;
  readonly libChapterMove: typeof libChapterMove;
  readonly libChapterStagesGet: typeof libChapterStagesGet;
  readonly libChaptersMove: typeof libChaptersMove;
  readonly libChaptersMoveUndo: typeof libChaptersMoveUndo;
  readonly libChapterSplit: typeof libChapterSplit;
  readonly libChapterSplitPreview: typeof libChapterSplitPreview;
  readonly libChapterSplitUndo: typeof libChapterSplitUndo;
  readonly libProgressConfirm: typeof libProgressConfirm;
  readonly libProgressUndo: typeof libProgressUndo;
  readonly libProgressConfirmManyPreview: typeof libProgressConfirmManyPreview;
  readonly libProgressConfirmMany: typeof libProgressConfirmMany;
  readonly libProgressConfirmManyUndo: typeof libProgressConfirmManyUndo;
  readonly jourGoalList: typeof jourGoalList;
  readonly jourGoalPinList: typeof jourGoalPinList;
  readonly jourGoalProgressGet: typeof jourGoalProgressGet;
  readonly jourGoalCreate: typeof jourGoalCreate;
  readonly jourGoalTargetSet: typeof jourGoalTargetSet;
  readonly jourGoalArchive: typeof jourGoalArchive;
  readonly jourGoalRestore: typeof jourGoalRestore;
  readonly jourGoalPausedSet: typeof jourGoalPausedSet;
  readonly jourSessionList: typeof jourSessionList;
  readonly jourNoteList: typeof jourNoteList;
  readonly jourNoteLatestGet: typeof jourNoteLatestGet;
  readonly jourNoteAdd: typeof jourNoteAdd;
  readonly jourNoteEdit: typeof jourNoteEdit;
  readonly jourNoteDelete: typeof jourNoteDelete;
  readonly jourOutputGet: typeof jourOutputGet;
  readonly jourMilestoneList: typeof jourMilestoneList;
  readonly jourMilestoneCreate: typeof jourMilestoneCreate;
  readonly jourMilestoneRename: typeof jourMilestoneRename;
  readonly jourMilestoneHiddenSet: typeof jourMilestoneHiddenSet;
  readonly jourPinList: typeof jourPinList;
  readonly jourPinAdd: typeof jourPinAdd;
  readonly jourPinRemove: typeof jourPinRemove;
  readonly libChapterCreate: typeof libChapterCreate;
  readonly libStoryUpdate: typeof libStoryUpdate;
  readonly libVolumeChaptersMove: typeof libVolumeChaptersMove;
  readonly libVolumeCreate: typeof libVolumeCreate;
  readonly libVolumeDelete: typeof libVolumeDelete;
  readonly libVolumeDeleteUndo: typeof libVolumeDeleteUndo;
  readonly libVolumeMove: typeof libVolumeMove;
  readonly libVolumeUpdate: typeof libVolumeUpdate;
  readonly libChapterUpdate: typeof libChapterUpdate;
  readonly libDocPlaceGet: typeof libDocPlaceGet;
  readonly libDraftList: typeof libDraftList;
  readonly libDraftMove: typeof libDraftMove;
  readonly libDraftToChapter: typeof libDraftToChapter;
  readonly libImageImport: typeof libImageImport;
  readonly libImageList: typeof libImageList;
  readonly libImageRead: typeof libImageRead;
  readonly edDocCreate: typeof edDocCreate;
  readonly edDocOpen: typeof edDocOpen;
  readonly edDocSave: typeof edDocSave;
  readonly edDocRename: typeof edDocRename;
  readonly verCompare: typeof verCompare;
  readonly verCreate: typeof verCreate;
  readonly verCreateUndo: typeof verCreateUndo;
  readonly verList: typeof verList;
  readonly verRename: typeof verRename;
  readonly verRestore: typeof verRestore;
  readonly verRevisionGet: typeof verRevisionGet;
  readonly verSetMain: typeof verSetMain;
  readonly verSetWorking: typeof verSetWorking;
  readonly edLayoutGet: typeof edLayoutGet;
  readonly edLayoutSet: typeof edLayoutSet;
  readonly edResumeGet: typeof edResumeGet;
  readonly edResumeSet: typeof edResumeSet;
  readonly cfgDiagMark: typeof cfgDiagMark;
  readonly cfgIncidentGet: typeof cfgIncidentGet;
  readonly cfgActivityMark: typeof cfgActivityMark;
  readonly cfgScopeGet: typeof cfgScopeGet;
  readonly cfgScopeSet: typeof cfgScopeSet;
  readonly cfgToolsChange: typeof cfgToolsChange;
  readonly cfgToolsGet: typeof cfgToolsGet;
  readonly wikiCitationList: typeof wikiCitationList;
  readonly wikiProfileGet: typeof wikiProfileGet;
  readonly wikiProfileList: typeof wikiProfileList;
  readonly wikiTagList: typeof wikiTagList;
}

export const TAURI_COMMANDS: WritingCommands & typeof SEARCH_TAURI_COMMANDS = {
  ...SEARCH_TAURI_COMMANDS,
  vaultAppInfoGet,
  vaultLastGet,
  cfgDiagReportGet,
  cfgLocalGet,
  cfgLocalSet,
  edCheckDismissalAdd,
  edCheckDismissalList,
  edCheckDismissalRemove,
  vaultOpen,
  vaultRegistryList,
  vaultReplacedFolderShow,
  vaultWorkspaceCheck,
  vaultRegistrySetPrimary,
  vaultArchive,
  vaultArchiveList,
  vaultArchivePreview,
  vaultRestore,
  wikiProfileArchive,
  wikiProfileRestore,
  wikiMergePreview,
  wikiMergeList,
  wikiProfileMerge,
  wikiMergeUndo,
  wikiProfileShare,
  wikiProfileUnshare,
  wikiProfileCopy,
  wikiProfileTakeOverPreview,
  wikiProfileTakeOverUndo,
  wikiProfileCreate,
  wikiProfileRename,
  wikiProfileRenamePreview,
  wikiProfileRenameUndo,
  wikiProfileTypesSet,
  wikiProfileTagSet,
  wikiAliasAdd,
  wikiAliasEdit,
  wikiAliasRemove,
  wikiProfileSummarySet,
  wikiSectionAdd,
  wikiSectionCreate,
  wikiSectionMove,
  wikiSectionRename,
  wikiSectionHiddenSet,
  wikiAttributeSet,
  wikiDefinitionList,
  wikiDefinitionCreate,
  wikiOptionList,
  wikiOptionAdd,
  vaultBackupAuto,
  vaultChapterMarkdownGet,
  vaultExport,
  vaultImport,
  vaultImportPreview,
  vaultJobStatus,
  vaultJobCancel,
  vaultJobFolderShow,
  vaultPackageExport,
  ideaList,
  ideaGet,
  ideaCreate,
  ideaUpdate,
  ideaTagList,
  ideaTagCreate,
  ideaTagLink,
  ideaLifecycleSet,
  ideaArchive,
  ideaRestore,
  ideaUseList,
  ideaUseAttach,
  ideaUseSet,
  ideaUseDetach,
  ideaUseRestore,
  ideaShare,
  ideaUnshare,
  ideaCopy,
  ideaDraftCreate,
  ideaTagRename,
  ideaTagRemove,
  tlTimelineAllList,
  tlTimelineCreate,
  tlTimelineRename,
  tlTimelineList,
  tlViewGet,
  tlChapterScenesGet,
  propAnswerAdd,
  propAnswerRemove,
  propChapterTurnsCount,
  propOrphanHiddenSet,
  propTurnUpdate,
  propAnswerFinalSet,
  propArchive,
  propClose,
  propClosingGet,
  propClosingKeep,
  propClosingRestore,
  propClosingSuggest,
  propCreate,
  propGet,
  propList,
  propNoteSet,
  propReopen,
  propRestore,
  propTableGet,
  propTurnCreate,
  propTurnHiddenSet,
  propTurnList,
  propTurnRemove,
  propTurnRestore,
  tlNarrativeList,
  tlLastScenes,
  tlSceneCreate,
  tlSceneCreateFromText,
  tlSceneUpdate,
  tlSceneMove,
  tlScenesMove,
  tlSceneArchive,
  tlSceneRestore,
  tlArcSave,
  tlArcMemberAdd,
  tlArcMemberRemove,
  tlArcArchive,
  tlArcRestore,
  trTermCopy,
  trTermCopyPreview,
  trTermList,
  trTermMissingList,
  trTermRemove,
  trTermSave,
  trTermStatusSet,
  wikiProfileFind,
  wikiProfileSearch,
  libShelfList,
  libReviewList,
  libReviewResolve,
  libStoryGet,
  libStoryCreate,
  libChapterList,
  libChapterMove,
  libChapterStagesGet,
  libChaptersMove,
  libChaptersMoveUndo,
  libChapterSplit,
  libChapterSplitPreview,
  libChapterSplitUndo,
  libProgressConfirm,
  libProgressUndo,
  libProgressConfirmManyPreview,
  libProgressConfirmMany,
  libProgressConfirmManyUndo,
  jourGoalList,
  jourGoalPinList,
  jourGoalProgressGet,
  jourGoalCreate,
  jourGoalTargetSet,
  jourGoalArchive,
  jourGoalRestore,
  jourGoalPausedSet,
  jourSessionList,
  jourNoteList,
  jourNoteLatestGet,
  jourNoteAdd,
  jourNoteEdit,
  jourNoteDelete,
  jourOutputGet,
  jourMilestoneList,
  jourMilestoneCreate,
  jourMilestoneRename,
  jourMilestoneHiddenSet,
  jourPinList,
  jourPinAdd,
  jourPinRemove,
  libChapterCreate,
  libStoryUpdate,
  libVolumeChaptersMove,
  libVolumeCreate,
  libVolumeDelete,
  libVolumeDeleteUndo,
  libVolumeMove,
  libVolumeUpdate,
  libChapterUpdate,
  libDocPlaceGet,
  libDraftList,
  libDraftMove,
  libDraftToChapter,
  libImageImport,
  libImageList,
  libImageRead,
  edDocCreate,
  edDocOpen,
  edDocSave,
  edDocRename,
  edLayoutGet,
  edLayoutSet,
  edResumeGet,
  verCompare,
  verCreate,
  verCreateUndo,
  verList,
  verRename,
  verRestore,
  verRevisionGet,
  verSetMain,
  verSetWorking,
  edResumeSet,
  cfgDiagMark,
  cfgIncidentGet,
  pubStoryProgressGet,
  pubTargetCreate,
  pubTargetDefaultSet,
  pubTargetRename,
  pubRecordAdd,
  pubRecordAddMany,
  pubRecordBind,
  pubRecordUpdate,
  pubRecordVoid,
  pubReadinessConfirm,
  pubReadinessRevoke,
  libProgressRevoke,
  cfgActivityMark,
  cfgScopeGet,
  cfgScopeSet,
  cfgToolsChange,
  cfgToolsGet,
  wikiCitationList,
  wikiProfileGet,
  wikiProfileList,
  wikiTagList,
};
