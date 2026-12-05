import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { ImageResponse } from "next/og";
import { brand } from "../../../../packages/design-tokens/src/tokens";

export const size = { width: 64, height: 64 };
export const contentType = "image/png";

export default async function Icon() {
  const image = await readFile(resolve("../../docs/references/OI.png"));
  const source = `data:image/png;base64,${image.toString("base64")}`;

  return new ImageResponse(
    (
      <div style={{ display: "flex", width: "100%", height: "100%", background: brand.paper }}>
        {/* Native img keeps the supplied artwork intact inside this generated metadata icon. */}
        {/* eslint-disable-next-line @next/next/no-img-element */}
        <img src={source} alt="" width={172} height={172} style={{ position: "absolute", left: -54, top: -51.5 }} />
      </div>
    ),
    size,
  );
}
