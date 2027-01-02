#!/usr/bin/env python3
"""Lệnh ghi ở giao diện phải có hạn chờ: lõi im lặng thì hộp, hàng lưu không được khóa mãi (phiếu P-F77, hàng 8c3).

Dùng: python3 tools/check_deadlines.py · bộ thử: python3 -m unittest tools/test_check_boundaries.py

HC-01  Lệnh có `op_id` gọi thẳng, không nằm trong một lời gọi có hạn chờ, thì phải có trong EXEMPT kèm lý do.
HC-02  EXEMPT không giữ chỗ đã hết.

Nhận biết theo chữ trong tệp: chỗ nhắc `.tenLenh` phải nằm trong ngoặc của một hàm có hạn chờ (WRAPPERS, SENDERS).
"""
import os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, 'app', 'src')

# `answered`, `withDeadline`: hạn chờ trực tiếp.
WRAPPERS = {'answered', 'withDeadline'}

# Hàm gửi chung nhận lệnh qua tham số, và bọc hạn chờ ở bên trong. Theo từng tệp, vì tên trùng ở màn khác không bảo đảm
# điều đó. `run`, `write`, `#write`, `#change`, `apply`, `offerUndo` của ý và Wiki đều tới `PendingOp.run`.
SENDERS = {
    'lib/features/idea-capture/LiveIdeaPanel.svelte': {'run'},
    'lib/features/ideas/IdeaDraft.svelte': {'run'},
    'lib/features/ideas/VaultSharing.svelte': {'run', 'offerUndo'},
    'lib/features/ideas/VaultTagManager.svelte': {'write'},
    'lib/features/ideas/VaultUses.svelte': {'run', 'write', 'offerUndo'},
    'lib/features/propositions/LivePropositions.svelte': {'send', 'act', 'undoable', 'changeClosing'},
    'lib/features/scene-forms/Timelines.svelte': {'save'},  # `PendingWrite.save`
    'lib/features/timeline/LiveTimeline.svelte': {'write', 'overwrite', 'undoable'},  # `sceneWriter`
    'lib/features/translation-terms/CopyTerms.svelte': {'run'},
    'lib/features/wiki-browse/NamesDialog.svelte': {'write'},
    'lib/features/wiki-browse/TypesDialog.svelte': {'write'},
    'lib/features/wiki-browse/WikiNewView.svelte': {'run'},
    'lib/features/wiki-browse/merge.ts': {'run'},
    'lib/features/wiki-browse/profile-writer.ts': {'run', 'write'},
    'lib/features/wiki-edit/edit-session.svelte.ts': {'#write', '#change', 'apply'},
    'lib/workspace/scene-writer.ts': {'overwrite', 'undoable'},
    'lib/workspace/writing-session.ts': {'sendWithResends'},
}

ELSEWHERE = 'dựng yêu cầu thôi, nơi gửi có hạn chờ'
PICKS_FILE = 'chờ tác giả chọn ở hộp của hệ điều hành'
OPENING = 'mở kho có thể lâu hơn hạn chờ, màn khởi động nói đang mở'
SILENT = 'gửi nền, không khóa gì trên màn'
NOT_YET = 'chưa có hạn chờ; ghi ở Bàn giao P-F77, phiếu sau bọc'

# (tệp, lệnh) → vì sao gọi thẳng.
EXEMPT = {
    ('app/App.svelte', 'vaultBackupAuto'): SILENT,
    ('app/App.svelte', 'vaultOpen'): OPENING,
    ('app/App.svelte', 'cfgLocalSet'): NOT_YET,
    ('app/App.svelte', 'vaultRegistrySetPrimary'): NOT_YET,
    ('app/DocPane.svelte', 'edDocSave'): ELSEWHERE,  # vòng tự lưu
    ('app/DocTitle.svelte', 'edDocRename'): NOT_YET,
    ('app/DocTitle.svelte', 'libChapterUpdate'): NOT_YET,
    ('app/StudioPage.svelte', 'edResumeSet'): ELSEWHERE,  # `setResumePoint`
    ('app/StudioPage.svelte', 'verSetMain'): ELSEWHERE,  # `VersionWriter`
    ('app/StudioPage.svelte', 'vaultExport'): PICKS_FILE,
    ('app/StudioPage.svelte', 'vaultJobCancel'): NOT_YET,
    ('lib/features/idea-capture/LiveIdeaPanel.svelte', 'ideaUseDetach'): ELSEWHERE,  # `PendingOp.run`
    ('lib/features/ideas/VaultIdeas.svelte', 'ideaArchive'): NOT_YET,
    ('lib/features/ideas/VaultIdeas.svelte', 'ideaLifecycleSet'): NOT_YET,
    ('lib/features/ideas/VaultIdeas.svelte', 'ideaRestore'): NOT_YET,
    ('lib/features/ideas/VaultIdeas.svelte', 'ideaTagCreate'): NOT_YET,
    ('lib/features/ideas/VaultIdeas.svelte', 'ideaTagLink'): NOT_YET,
    ('lib/features/ideas/VaultUses.svelte', 'ideaUseRestore'): ELSEWHERE,  # `offerUndo`
    ('lib/features/library/library-adapter.ts', 'libImageImport'): PICKS_FILE,
    ('lib/features/progress/StoryProgress.svelte', 'pubTargetCreate'): ELSEWHERE,  # `attempt`
    ('lib/features/progress/progress-write.ts', 'libProgressRevoke'): ELSEWHERE,  # `attempt`
    ('lib/features/progress/progress-write.ts', 'pubReadinessConfirm'): ELSEWHERE,
    ('lib/features/progress/progress-write.ts', 'pubReadinessRevoke'): ELSEWHERE,
    ('lib/features/progress/progress-write.ts', 'pubRecordAdd'): ELSEWHERE,
    ('lib/features/progress/progress-write.ts', 'pubRecordBind'): ELSEWHERE,
    ('lib/features/propositions/LivePropositions.svelte', 'propOrphanHiddenSet'): ELSEWHERE,  # `act`, `undoable`
    ('lib/features/scene-forms/ChapterScenes.svelte', 'tlSceneArchive'): ELSEWHERE,  # `toastSceneMade`
    ('lib/features/settings/SettingsPage.svelte', 'cfgLocalSet'): NOT_YET,
    ('lib/features/settings/SettingsPage.svelte', 'vaultBackupNow'): NOT_YET,
    ('lib/features/settings/SettingsPage.svelte', 'vaultBackupRestore'): PICKS_FILE,
    ('lib/features/settings/SettingsPage.svelte', 'vaultJobCancel'): NOT_YET,
    ('lib/features/settings/VaultFolderRecovery.svelte', 'vaultFolderRelink'): PICKS_FILE,
    ('lib/features/settings/VaultFolderRecovery.svelte', 'vaultRebuildFolder'): PICKS_FILE,
    ('lib/features/settings/VaultRestore.svelte', 'cfgLocalSet'): NOT_YET,
    ('lib/features/settings/VaultRestore.svelte', 'vaultBackupRestore'): PICKS_FILE,
    ('lib/features/timeline/LiveTimeline.svelte', 'tlArcSave'): ELSEWHERE,  # `write`
    ('lib/features/timeline/LiveTimeline.svelte', 'tlSceneMove'): ELSEWHERE,  # `SceneMoves`
    ('lib/features/transfer/export-session.ts', 'vaultExport'): PICKS_FILE,
    ('lib/features/transfer/export-session.ts', 'vaultJobCancel'): NOT_YET,
    ('lib/features/transfer/export-session.ts', 'vaultPackageExport'): PICKS_FILE,
    ('lib/features/transfer/import-session.ts', 'vaultImport'): PICKS_FILE,
    ('lib/features/transfer/import-session.ts', 'vaultImportPreview'): PICKS_FILE,
    ('lib/features/transfer/import-session.ts', 'vaultJobCancel'): NOT_YET,
    ('lib/features/wiki-edit/edit-session.svelte.ts', 'wikiSectionHiddenSet'): ELSEWHERE,  # `#change`
    ('lib/workspace/diagnostics.ts', 'cfgDiagMark'): SILENT,
    ('lib/workspace/writing-session.ts', 'edDocSave'): ELSEWHERE,  # vòng tự lưu
}

OPENERS = {'(': ')', '[': ']', '{': '}'}


def command_names(source, types_dir):
    """Lệnh mà kiểu yêu cầu có `op_id`."""
    names = set()
    for name, req in re.findall(r'^export function (\w+)\(req: (\w+)\)', source, re.M):
        path = os.path.join(types_dir, f'{req}.ts')
        if not os.path.exists(path):
            continue  # lệnh ở hợp đồng mà lõi chưa có kiểu (LD-02 theo dõi)
        with open(path, encoding='utf-8') as file:
            if re.search(r'\bop_id\b', file.read()):
                names.add(name)
    return names


def blank(text):
    """Thay chú thích và chuỗi bằng khoảng trắng, giữ nguyên vị trí và dòng."""
    hide = lambda m: re.sub(r'[^\n]', ' ', m[0])
    return re.sub(r'<!--.*?-->|/\*.*?\*/|(?<!:)//[^\n]*|"(?:\\.|[^"\\\n])*"', hide, text, flags=re.S)


def direct_calls(text, commands, senders=frozenset()):
    """Các (dòng, lệnh) nhắc tới mà không nằm trong lời gọi có hạn chờ."""
    code, stack, found, bounded = blank(text), [], [], WRAPPERS | senders
    for token in re.finditer(r'[()\[\]{}]|\.(\w+)\b', code):
        sign = token[0]
        if sign in OPENERS:
            called = re.search(r'(#?[\w$]+)(?:<[^()]*>)?$', code[max(0, token.start() - 80):token.start()])
            stack.append(called[1] if sign == '(' and called else '')
        elif sign in OPENERS.values():
            if stack:
                stack.pop()
        elif token[1] in commands and not bounded.intersection(stack):
            found.append((code.count('\n', 0, token.start()) + 1, token[1]))
    return found


def compare(calls, exempt):
    """`calls`: tệp → các (dòng, lệnh) gọi thẳng."""
    seen = {(path, name) for path, found in calls.items() for _, name in found}
    failures = [f'HC-01 {path}:{line} {name} gọi thẳng, không có hạn chờ: bọc bằng `answered` ở bridge/deadline.ts'
                for path, found in sorted(calls.items()) for line, name in found if (path, name) not in exempt]
    failures += [f'HC-02 {path} {name} không còn gọi thẳng, gỡ khỏi EXEMPT' for path, name in sorted(set(exempt) - seen)]
    return failures


def main():
    bridge = os.path.join(SRC, 'lib', 'bridge', 'gen', 'commands.ts')
    with open(bridge, encoding='utf-8') as file:
        commands = command_names(file.read(), os.path.join(SRC, 'lib', 'types', 'gen'))
    calls = {}
    for folder, _, files in os.walk(SRC):
        for name in files:
            path = os.path.relpath(os.path.join(folder, name), SRC).replace(os.sep, '/')
            if not name.endswith(('.ts', '.svelte')) or '/gen/' in path or 'sample' in name.lower():
                continue
            with open(os.path.join(folder, name), encoding='utf-8') as file:
                found = direct_calls(file.read(), commands, SENDERS.get(path, set()))
            if found:
                calls[path] = found
    failures = compare(calls, EXEMPT) if commands else ['HC-01 không đọc được danh sách lệnh']
    print(f'{len(commands)} lệnh có op_id · miễn {len(EXEMPT)} · Lỗi {len(failures)}')
    for failure in failures:
        print('  LỖI', failure)
    sys.exit(1 if failures else 0)


if __name__ == '__main__':
    main()
