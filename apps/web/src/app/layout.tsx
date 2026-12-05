import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "OI — Connect. Create. Discover.",
  description: "A privacy-first home for your people, stories, and shared memories.",
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return <html lang="en"><body>{children}</body></html>;
}
