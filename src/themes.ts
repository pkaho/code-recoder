import { api } from "./api";

export interface ThemeTokens {
  bgApp: string;
  bgSurface: string;
  bgElevated: string;
  bgSubtle: string;
  bgHover: string;
  bgSelected: string;
  rowAlt: string;
  doneBg: string;
  doneText: string;
  border: string;
  borderStrong: string;
  text: string;
  textSecondary: string;
  textMuted: string;
  accent: string;
  accentHover: string;
  accentSoft: string;
  accentText: string;
  ok: string;
  okSoft: string;
  warn: string;
  warnSoft: string;
  danger: string;
  dangerSoft: string;
  shadow: string;
  shadowLg: string;
  scrollbar: string;
}

export interface ThemeDef {
  label: string;
  mode: "light" | "dark";
  caption: string;
  tokens: ThemeTokens;
}

const make = (
  label: string, mode: "light" | "dark", caption: string, t: ThemeTokens
): ThemeDef => ({ label, mode, caption, tokens: t });

export const THEMES: Record<string, ThemeDef> = {
  // ---------- Nord ----------
  "nord-light": make("Nord 浅色", "light", "#ECEFF4", {
    bgApp: "#ECEFF4", bgSurface: "#FFFFFF", bgElevated: "#FFFFFF", bgSubtle: "#F4F6F9",
    bgHover: "#E9EEF5", bgSelected: "#DCE7F3", rowAlt: "#F7F9FC", doneBg: "#F2F4F8",
    doneText: "#8A96A8", border: "#D8DEE9", borderStrong: "#C2CBD9", text: "#2E3440",
    textSecondary: "#4C566A", textMuted: "#7B88A1", accent: "#5E81AC", accentHover: "#4C6E99",
    accentSoft: "#E2ECF7", accentText: "#FFFFFF", ok: "#2E8B57", okSoft: "#E3F3E9",
    warn: "#B7791F", warnSoft: "#FCF1DE", danger: "#C6505D", dangerSoft: "#FBE8EB",
    shadow: "0 2px 8px rgba(46,52,64,.07)", shadowLg: "0 16px 40px rgba(46,52,64,.16)",
    scrollbar: "#C8D0DC",
  }),
  "nord-dark": make("Nord 深色", "dark", "#262B36", {
    bgApp: "#262B36", bgSurface: "#2E3440", bgElevated: "#353C4A", bgSubtle: "#333A47",
    bgHover: "#3B4252", bgSelected: "#3E5168", rowAlt: "#323946", doneBg: "#2A303B",
    doneText: "#7B879B", border: "#434C5E", borderStrong: "#4C566A", text: "#ECEFF4",
    textSecondary: "#D8DEE9", textMuted: "#909CB2", accent: "#88C0D0", accentHover: "#9BD0DE",
    accentSoft: "#334B57", accentText: "#1D2430", ok: "#A3BE8C", okSoft: "#3A4A3B",
    warn: "#EBCB8B", warnSoft: "#4C4434", danger: "#E4848E", dangerSoft: "#4D353A",
    shadow: "0 2px 8px rgba(0,0,0,.25)", shadowLg: "0 16px 40px rgba(0,0,0,.45)",
    scrollbar: "#4C566A",
  }),

  // ---------- Bootstrap ----------
  "bootstrap-light": make("Bootstrap 浅色", "light", "#F8F9FA", {
    bgApp: "#F3F5F8", bgSurface: "#FFFFFF", bgElevated: "#FFFFFF", bgSubtle: "#F8F9FA",
    bgHover: "#EEF2F6", bgSelected: "#E1ECFB", rowAlt: "#FAFBFC", doneBg: "#F4F5F7",
    doneText: "#9AA3AE", border: "#DEE2E6", borderStrong: "#CED4DA", text: "#212529",
    textSecondary: "#495057", textMuted: "#868E96", accent: "#3B6FD4", accentHover: "#2F5EB8",
    accentSoft: "#E8F0FC", accentText: "#FFFFFF", ok: "#2B8A3E", okSoft: "#E6F4EA",
    warn: "#B07A16", warnSoft: "#FFF4DE", danger: "#C92A2A", dangerSoft: "#FCE8E8",
    shadow: "0 2px 8px rgba(33,37,41,.06)", shadowLg: "0 16px 40px rgba(33,37,41,.15)",
    scrollbar: "#CED4DA",
  }),
  "bootstrap-dark": make("Bootstrap 深色", "dark", "#1E2125", {
    bgApp: "#1E2125", bgSurface: "#252930", bgElevated: "#2C313A", bgSubtle: "#292E36",
    bgHover: "#333944", bgSelected: "#304462", rowAlt: "#282D35", doneBg: "#22262C",
    doneText: "#78818D", border: "#3D444D", borderStrong: "#49515C", text: "#F1F3F5",
    textSecondary: "#DEE2E6", textMuted: "#9199A3", accent: "#6EA8FE", accentHover: "#86BAFF",
    accentSoft: "#2C3E58", accentText: "#141C29", ok: "#75B798", okSoft: "#2B4238",
    warn: "#FFDA6A", warnSoft: "#49402B", danger: "#FF8787", dangerSoft: "#4A2E31",
    shadow: "0 2px 8px rgba(0,0,0,.28)", shadowLg: "0 16px 40px rgba(0,0,0,.5)",
    scrollbar: "#49515C",
  }),

  // ---------- Catppuccin ----------
  "catppuccin-light": make("Catppuccin 拿铁", "light", "#EFF1F5", {
    bgApp: "#EFF1F5", bgSurface: "#FFFFFF", bgElevated: "#FFFFFF", bgSubtle: "#F7F8FA",
    bgHover: "#E9ECF3", bgSelected: "#DCE6FA", rowAlt: "#FAFBFD", doneBg: "#F3F4F7",
    doneText: "#A0A4B4", border: "#CCD0DA", borderStrong: "#B8BCC9", text: "#4C4F69",
    textSecondary: "#5C5F77", textMuted: "#8C8FA1", accent: "#1E66F5", accentHover: "#1755D4",
    accentSoft: "#E4ECFD", accentText: "#FFFFFF", ok: "#40A02B", okSoft: "#E6F5E1",
    warn: "#DF8E1D", warnSoft: "#FDF1DE", danger: "#D20F39", dangerSoft: "#FCE5EC",
    shadow: "0 2px 8px rgba(76,79,105,.07)", shadowLg: "0 16px 40px rgba(76,79,105,.16)",
    scrollbar: "#BCC0CD",
  }),
  "catppuccin-dark": make("Catppuccin 摩卡", "dark", "#1E1E2E", {
    bgApp: "#1E1E2E", bgSurface: "#252537", bgElevated: "#2B2B40", bgSubtle: "#292940",
    bgHover: "#33334A", bgSelected: "#363E63", rowAlt: "#28283B", doneBg: "#222232",
    doneText: "#7A7D99", border: "#3F3F52", borderStrong: "#4C4C63", text: "#CDD6F4",
    textSecondary: "#BAC2DE", textMuted: "#8A8FA8", accent: "#89B4FA", accentHover: "#A2C6FF",
    accentSoft: "#30405D", accentText: "#1E1E2E", ok: "#A6E3A1", okSoft: "#2E4438",
    warn: "#FAB387", warnSoft: "#4E3B35", danger: "#F38BA8", dangerSoft: "#4E2F3C",
    shadow: "0 2px 8px rgba(0,0,0,.3)", shadowLg: "0 16px 40px rgba(0,0,0,.5)",
    scrollbar: "#4C4C63",
  }),

  // ---------- One ----------
  "one-light": make("One 浅色", "light", "#FAFAFA", {
    bgApp: "#F6F7F9", bgSurface: "#FFFFFF", bgElevated: "#FFFFFF", bgSubtle: "#F9FAFB",
    bgHover: "#EEF0F3", bgSelected: "#E4EBFB", rowAlt: "#FAFBFC", doneBg: "#F2F3F5",
    doneText: "#9CA3AF", border: "#E3E5E8", borderStrong: "#D1D5DB", text: "#383A42",
    textSecondary: "#4F525E", textMuted: "#8B90A0", accent: "#4078F2", accentHover: "#3167DE",
    accentSoft: "#E7EFFD", accentText: "#FFFFFF", ok: "#50A14F", okSoft: "#E8F5E7",
    warn: "#C18401", warnSoft: "#FBF2DC", danger: "#E45649", dangerSoft: "#FDEAE8",
    shadow: "0 2px 8px rgba(56,58,66,.06)", shadowLg: "0 16px 40px rgba(56,58,66,.15)",
    scrollbar: "#D1D5DB",
  }),
  "one-dark": make("One 深色", "dark", "#282C34", {
    bgApp: "#21252B", bgSurface: "#282C34", bgElevated: "#2F343F", bgSubtle: "#2C313A",
    bgHover: "#353B47", bgSelected: "#354A6B", rowAlt: "#2B3038", doneBg: "#242830",
    doneText: "#767D8C", border: "#3E4451", borderStrong: "#4B5261", text: "#ABB2BF",
    textSecondary: "#C7CCD6", textMuted: "#7C8494", accent: "#61AFEF", accentHover: "#7DC0F5",
    accentSoft: "#2C4158", accentText: "#1B2028", ok: "#98C379", okSoft: "#334635",
    warn: "#E5C07B", warnSoft: "#4A4130", danger: "#E06C75", dangerSoft: "#4B3236",
    shadow: "0 2px 8px rgba(0,0,0,.3)", shadowLg: "0 16px 40px rgba(0,0,0,.5)",
    scrollbar: "#4B5261",
  }),

  // ---------- Solarized ----------
  "solarized-light": make("Solarized 浅色", "light", "#FDF6E3", {
    bgApp: "#F3EBD8", bgSurface: "#FDF6E3", bgElevated: "#FFFDF5", bgSubtle: "#F8F1DE",
    bgHover: "#EDE4CC", bgSelected: "#D9E9EA", rowAlt: "#FAF3E2", doneBg: "#F1E9D6",
    doneText: "#9EA596", border: "#E0D6BC", borderStrong: "#CEC2A5", text: "#586E75",
    textSecondary: "#657B83", textMuted: "#93A1A1", accent: "#268BD2", accentHover: "#1E75B5",
    accentSoft: "#DCEEF6", accentText: "#FFFFFF", ok: "#859900", okSoft: "#EDF2D4",
    warn: "#B58900", warnSoft: "#F6EBCA", danger: "#DC322F", dangerSoft: "#F8DFDD",
    shadow: "0 2px 8px rgba(88,110,117,.08)", shadowLg: "0 16px 40px rgba(88,110,117,.18)",
    scrollbar: "#CEC2A5",
  }),
  "solarized-dark": make("Solarized 深色", "dark", "#002B36", {
    bgApp: "#00212B", bgSurface: "#002B36", bgElevated: "#073642", bgSubtle: "#04313D",
    bgHover: "#0C4452", bgSelected: "#175362", rowAlt: "#032E39", doneBg: "#01242E",
    doneText: "#6B8890", border: "#1B4B58", borderStrong: "#265C6B", text: "#EEE8D5",
    textSecondary: "#D8D2BE", textMuted: "#8B9C9E", accent: "#2AA198", accentHover: "#3DB9B0",
    accentSoft: "#12494B", accentText: "#002B36", ok: "#859900", okSoft: "#33431C",
    warn: "#B58900", warnSoft: "#4A3E17", danger: "#DC322F", dangerSoft: "#4C2727",
    shadow: "0 2px 8px rgba(0,0,0,.35)", shadowLg: "0 16px 40px rgba(0,0,0,.55)",
    scrollbar: "#265C6B",
  }),

  // ---------- Gruvbox ----------
  "gruvbox-light": make("Gruvbox 浅色", "light", "#FBF1C7", {
    bgApp: "#F2E7C2", bgSurface: "#FBF1C7", bgElevated: "#FFF8DC", bgSubtle: "#F7EDCA",
    bgHover: "#EADCB4", bgSelected: "#DDE9CF", rowAlt: "#F9EFC8", doneBg: "#EFE3BE",
    doneText: "#9C8F79", border: "#D5C4A1", borderStrong: "#C0AB85", text: "#3C3836",
    textSecondary: "#504945", textMuted: "#8C7F71", accent: "#076678", accentHover: "#075261",
    accentSoft: "#D4E8E9", accentText: "#FFFFFF", ok: "#79740E", okSoft: "#ECE7C5",
    warn: "#B57614", warnSoft: "#F3DFB8", danger: "#9D0006", dangerSoft: "#F0CFCA",
    shadow: "0 2px 8px rgba(60,56,54,.08)", shadowLg: "0 16px 40px rgba(60,56,54,.18)",
    scrollbar: "#C0AB85",
  }),
  "gruvbox-dark": make("Gruvbox 深色", "dark", "#282828", {
    bgApp: "#1D2021", bgSurface: "#282828", bgElevated: "#32302F", bgSubtle: "#2D2B2A",
    bgHover: "#3C3836", bgSelected: "#3C4E4A", rowAlt: "#2C2A29", doneBg: "#232322",
    doneText: "#7C706A", border: "#504945", borderStrong: "#665C54", text: "#EBDBB2",
    textSecondary: "#D5C4A1", textMuted: "#A89984", accent: "#83A598", accentHover: "#9DBBB0",
    accentSoft: "#324A44", accentText: "#1D2021", ok: "#B8BB26", okSoft: "#454A24",
    warn: "#FABD2F", warnSoft: "#4F4224", danger: "#FB4934", dangerSoft: "#51302B",
    shadow: "0 2px 8px rgba(0,0,0,.35)", shadowLg: "0 16px 40px rgba(0,0,0,.55)",
    scrollbar: "#665C54",
  }),

  // ---------- Minty ----------
  "minty-light": make("Minty 浅色", "light", "#F1F9F5", {
    bgApp: "#EAF4EF", bgSurface: "#FFFFFF", bgElevated: "#FFFFFF", bgSubtle: "#F4FAF7",
    bgHover: "#E5F2EC", bgSelected: "#D5F0E4", rowAlt: "#F9FCFA", doneBg: "#F0F5F2",
    doneText: "#94AAA0", border: "#D3E6DD", borderStrong: "#BBD6CA", text: "#1F3A32",
    textSecondary: "#3C5A50", textMuted: "#7B968C", accent: "#258A6B", accentHover: "#1D7057",
    accentSoft: "#DDF2E9", accentText: "#FFFFFF", ok: "#258A6B", okSoft: "#DDF2E9",
    warn: "#B47A16", warnSoft: "#FBF1DD", danger: "#C84B52", dangerSoft: "#FBE7E9",
    shadow: "0 2px 8px rgba(31,58,50,.07)", shadowLg: "0 16px 40px rgba(31,58,50,.16)",
    scrollbar: "#BBD6CA",
  }),
  "minty-dark": make("Minty 深色", "dark", "#14221E", {
    bgApp: "#101C19", bgSurface: "#172823", bgElevated: "#1E332C", bgSubtle: "#1B2E28",
    bgHover: "#253E36", bgSelected: "#275444", rowAlt: "#1A2B26", doneBg: "#14221E",
    doneText: "#6F8C81", border: "#2D473E", borderStrong: "#3A5B50", text: "#DCEBE5",
    textSecondary: "#BFD6CC", textMuted: "#81A095", accent: "#63D2A6", accentHover: "#7CE0BA",
    accentSoft: "#21493C", accentText: "#10211B", ok: "#7BD7A5", okSoft: "#234537",
    warn: "#EDC272", warnSoft: "#473B28", danger: "#F08A8A", dangerSoft: "#4A2C30",
    shadow: "0 2px 8px rgba(0,0,0,.35)", shadowLg: "0 16px 40px rgba(0,0,0,.55)",
    scrollbar: "#3A5B50",
  }),
};

export const THEME_GROUPS = [
  { name: "浅色", list: Object.keys(THEMES).filter((k) => THEMES[k].mode === "light") },
  { name: "深色", list: Object.keys(THEMES).filter((k) => THEMES[k].mode === "dark") },
];

export function applyTheme(theme: string) {
  const def = THEMES[theme] ?? THEMES["nord-light"];
  const root = document.documentElement;
  root.setAttribute("data-theme", theme);
  root.setAttribute("data-mode", def.mode);
  for (const [k, v] of Object.entries(def.tokens)) {
    root.style.setProperty(`--${k.replace(/[A-Z]/g, (m) => "-" + m.toLowerCase())}`, v);
  }
  void api.applyCaption(def.caption).catch(() => undefined);
}
