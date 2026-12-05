export const color = {
  obsidian: "#101114",
  white: "#FFFFFF",
  cloud: "#F5F6F8",
  electricBlue: "#2563EB",
  sunsetOrange: "#FF793F",
  violet: "#8B5CF6",
} as const;

export const semantic = {
  light: {
    background: color.cloud,
    surface: color.white,
    elevatedSurface: color.white,
    primaryText: color.obsidian,
    secondaryText: "#65676E",
    border: "#E4E5E8",
    primaryAction: color.electricBlue,
    success: "#16834A",
    warning: "#A85B00",
    error: "#C32632",
    focus: color.electricBlue,
  },
  dark: {
    background: color.obsidian,
    surface: "#191A1F",
    elevatedSurface: "#222329",
    primaryText: color.white,
    secondaryText: "#B5B6BE",
    border: "#35363D",
    primaryAction: "#739BFF",
    success: "#45C47A",
    warning: "#FFB454",
    error: "#FF727A",
    focus: "#A7BDFF",
  },
} as const;

export const spacing = { 1: 4, 2: 8, 3: 12, 4: 16, 6: 24, 8: 32, 12: 48 } as const;
export const radius = { control: 12, card: 18, pill: 999 } as const;
export const typography = {
  display: "Manrope, Inter, system-ui, sans-serif",
  body: "Inter, system-ui, sans-serif",
  editorial: "Georgia, 'Times New Roman', serif",
} as const;
