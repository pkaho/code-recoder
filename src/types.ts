export interface WorkRow {
  id: number;
  author: string;
  code: string;
  done: boolean;
  created_at: string;
  done_at: string | null;
}

export interface Filter {
  keyword: string;
  author: string;
  scope: string;
  sort_col: "created" | "author" | "code" | "done";
  sort_dir: "asc" | "desc";
}

export interface Stats {
  total: number;
  pending: number;
  done: number;
  authors: number;
}

export interface AuthorCount { author: string; count: number }

export interface QueryResult {
  rows: WorkRow[];
  stats: Stats;
  authors: AuthorCount[];
  filter_subtotal: number;
  author_subtotal: number;
}

export interface HistoryEntry { time: string; label: string; detail: string }

export interface InitData {
  db_path: string;
  app_dir: string;
  author: string;
  theme: string;
  recent_dbs: string[];
  stats: Stats;
  history: HistoryEntry[];
}

export interface ParsedItem {
  author: string;
  code: string;
  status: "new" | "exists" | "similar";
  exists_author: string | null;
  exists_done: boolean | null;
  similar_to: string | null;
}

export interface SimilarHit {
  new_code: string;
  existing_code: string;
  author: string;
  done: boolean;
}

export interface PreviewResult {
  mode: "pure" | "first_line" | "per_line" | "section";
  mode_label: string;
  items: ParsedItem[];
  writable: number;
  existing: number;
  similar: SimilarHit[];
  underscore_fixed: number;
  default_anonymous: string | null;
  ignored_tokens: number;
}

export interface WriteResult {
  written: number;
  skipped: number;
  skipped_details: string[];
  ids: number[];
  author_display: string;
  status_text: string;
  new_author_box: string | null;
  underscore_fixed: number;
  needs_similar_confirm: boolean;
  similar: SimilarHit[];
}

export interface CopyResult {
  text: string;
  count: number;
  marked: number;
  clipboard_ok: boolean;
}

export interface CopyItem { author: string; code: string }

export interface LastCopy {
  time: string;
  count: number;
  marked: boolean;
  text: string;
  items: CopyItem[];
}

export interface UndoResult {
  label: string;
  count: number;
  skipped: number;
  message: string;
}

export interface BackupInfo {
  name: string;
  path: string;
  modified: string;
  size: number;
  records: number | null;
}

export interface ImportPreview {
  items: ParsedItem[];
  writable: number;
  existing: number;
  similar: SimilarHit[];
  underscore_fixed: number;
  total_lines: number;
  encoding: string;
}

export const SCOPES = ["待下载", "已下载", "全部", "今天录入", "最近7天录入", "最近标记"] as const;
export const SEPARATORS = ["换行", "逗号", "空格"] as const;
export const THEME_NAMES = [
  "nord-light", "bootstrap-light", "catppuccin-light", "one-light", "solarized-light", "gruvbox-light", "minty-light",
  "nord-dark", "bootstrap-dark", "catppuccin-dark", "one-dark", "solarized-dark", "gruvbox-dark", "minty-dark",
] as const;
