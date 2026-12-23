import { invoke } from "@tauri-apps/api/core";
import type {
  BackupInfo, CopyResult, Filter, HistoryEntry, ImportPreview, InitData,
  LastCopy, PreviewResult, QueryResult, UndoResult, WorkRow, WriteResult,
} from "./types";

export const api = {
  bootstrap: () => invoke<InitData>("bootstrap"),
  queryWorks: (filter: Filter) => invoke<QueryResult>("query_works", { filter }),
  previewInput: (text: string, author: string) =>
    invoke<PreviewResult>("preview_input", { text, author }),
  writeInput: (text: string, author: string, allowSimilar: boolean) =>
    invoke<WriteResult>("write_input", { text, author, allowSimilar }),
  nextAnonymous: () => invoke<string>("next_anonymous"),
  toggleDone: (ids: number[], done: boolean) =>
    invoke<WorkRow[]>("toggle_done", { ids, done }),
  setPageDone: (filter: Filter, done: boolean) =>
    invoke<number>("set_page_done", { filter, done }),
  copyCodes: (ids: number[] | null, filter: Filter | null, separator: string, withAuthor: boolean, markDone: boolean) =>
    invoke<CopyResult>("copy_codes", { ids, filter, separator, withAuthor, markDone }),
  getLastCopy: () => invoke<LastCopy | null>("get_last_copy"),
  updateWork: (id: number, code: string, author: string) =>
    invoke<WorkRow>("update_work", { id, code, author }),
  replaceAuthors: (ids: number[], author: string) =>
    invoke<number>("replace_authors", { ids, author }),
  getWorkAuthors: (id: number) => invoke<string[]>("get_work_authors", { id }),
  setWorkAuthors: (id: number, authors: string[]) =>
    invoke<WorkRow>("set_work_authors", { id, authors }),
  renameAuthor: (old: string, newName: string) =>
    invoke<number>("rename_author", { old, newName }),
  mergeAuthors: (olds: string[], target: string) =>
    invoke<number>("merge_authors", { olds, target }),
  deleteWorks: (ids: number[]) => invoke<number>("delete_works", { ids }),
  undoLabel: () => invoke<string | null>("undo_label"),
  undo: () => invoke<UndoResult>("undo"),
  unknownWorks: (keyword: string, datePrefix: string) =>
    invoke<WorkRow[]>("unknown_works", { keyword, datePrefix }),
  backfillUnknown: (ids: number[], author: string) =>
    invoke<number>("backfill_unknown", { ids, author }),
  previewImport: (path: string, fallbackAuthor: string) =>
    invoke<ImportPreview>("preview_import", { path, fallbackAuthor }),
  commitImport: (items: [string, string][], allowSimilar: boolean) =>
    invoke<WriteResult>("commit_import", { items, allowSimilar }),
  exportWorks: (scope: "pending" | "all", path: string) =>
    invoke<number>("export_works", { scope, path }),
  listBackups: () => invoke<BackupInfo[]>("list_backups"),
  createBackup: (name: string | null) => invoke<string>("create_backup", { name }),
  restoreBackup: (path: string) => invoke<number>("restore_backup", { path }),
  switchDb: (path: string) => invoke<InitData>("switch_db", { path }),
  setConfigAuthor: (author: string) => invoke<void>("set_config_author", { author }),
  setTheme: (theme: string) => invoke<void>("set_theme", { theme }),
  getHistory: () => invoke<HistoryEntry[]>("get_history"),
  logError: (message: string) => invoke<void>("log_frontend_error", { message }),
  applyCaption: (hex: string) => invoke<void>("apply_theme_caption", { hex }),
};
