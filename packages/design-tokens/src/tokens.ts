export const color = {
  obsidian: "#101114",
  white: "#FFFFFF",
  cloud: "#F5F6F8",
  electricBlue: "#2563EB",
  sunsetOrange: "#FF793F",
  violet: "#8B5CF6",
} as const;

export const brand = {
  cobalt: "#004AAD",
  cobaltHover: "#003D91",
  onCobalt: "#FFFFFF",
  paper: "#EDECE8",
  surface: "#FAF9F6",
  tint: "#E1EAF8",
  ink: "#0D1B2E",
  muted: "#4E5D72",
  border: "#D2D7E0",
  controlBorder: "#75849A",
  errorSurface: "#FCEAE7",
  errorBorder: "#D7A09A",
  errorText: "#8D302C",
  successSurface: "#EAF3EC",
  successText: "#285D40",
  navy: "#071327",
  navySurface: "#11223C",
  navyAction: "#1D3354",
  navyHover: "#29476F",
  navyBorder: "#3D5576",
  onNavy: "#B9C9DF",
  focusOnNavy: "#9BC6FF",
} as const;

export const semantic = {
  light: {
    background: brand.paper,
    surface: brand.surface,
    elevatedSurface: color.white,
    primaryText: brand.ink,
    secondaryText: brand.muted,
    border: brand.border,
    primaryAction: brand.cobalt,
    success: "#16834A",
    warning: "#A85B00",
    error: "#C32632",
    focus: brand.cobalt,
  },
  dark: {
    background: brand.navy,
    surface: brand.navySurface,
    elevatedSurface: brand.navyAction,
    primaryText: color.white,
    secondaryText: brand.onNavy,
    border: brand.navyBorder,
    primaryAction: brand.focusOnNavy,
    success: "#45C47A",
    warning: "#FFB454",
    error: "#FF727A",
    focus: brand.focusOnNavy,
  },
} as const;

export const spacing = { 1: 4, 2: 8, 3: 12, 4: 16, 6: 24, 8: 32, 12: 48 } as const;
export const radius = { control: 12, card: 18, pill: 999 } as const;
export const typography = {
  display: "Manrope, Inter, system-ui, sans-serif",
  body: "Inter, system-ui, sans-serif",
  editorial: "Georgia, 'Times New Roman', serif",
} as const;
