import type { Metadata } from "next";
import type { CSSProperties } from "react";
import { brand } from "../../../../packages/design-tokens/src/tokens";
import "./globals.css";

export const metadata: Metadata = {
  title: "OI — Connect. Create. Discover.",
  description: "A privacy-first home for your people, stories, and shared memories.",
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  const colors = Object.fromEntries(
    Object.entries(brand).map(([name, value]) => [`--brand-${name}`, value]),
  ) as CSSProperties;
  return <html lang="en" style={colors}><body>{children}</body></html>;
}
