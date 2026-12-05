import Image from "next/image";
import Link from "next/link";
import brandArtwork from "../../../../../docs/references/OI.png";

export { brandArtwork };

export function BrandHome({ badge = false }: { badge?: boolean }) {
  return (
    <Link href="/" className={badge ? "brand-home brand-home-badge" : "brand-home"} aria-label="OI home">
      <span className="brand-mark">
        <Image src={brandArtwork} alt="" fill unoptimized />
      </span>
    </Link>
  );
}
