import Link from "next/link";
import { BrandHome } from "./brand-mark";
import styles from "./social-navigation.module.css";

const destinations = [
  { href: "/feed", label: "Following" },
  { href: "/", label: "Collections" },
  { href: "/profiles", label: "Profiles" },
  { href: "/account", label: "Account" },
] as const;

export function SocialNavigation({ current }: { current: "/feed" | "/profiles" }) {
  return (
    <header className={styles.header}>
      <BrandHome badge />
      <nav aria-label="Main navigation" className={styles.navigation}>
        {destinations.map(({ href, label }) => (
          <Link key={href} href={href} aria-current={href === current ? "page" : undefined}>
            {label}
          </Link>
        ))}
      </nav>
    </header>
  );
}
