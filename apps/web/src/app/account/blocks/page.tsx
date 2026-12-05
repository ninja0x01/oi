import Link from "next/link";
import { cookies } from "next/headers";
import { blockUsername } from "@/lib/block-username";
import { accessCookie, identityRequest, validToken } from "@/lib/web-session";
import { BrandHome } from "../../_brand/brand-mark";
import { BlockControls } from "./block-controls";

async function readBlocks(after: string | null) {
  const token = (await cookies()).get(accessCookie)?.value;
  if (!validToken(token)) return { status: "unauthorized" } as const;
  try {
    const response = await identityRequest(after ? `me/blocks?after=${after}` : "me/blocks", {
      headers: { Authorization: `Bearer ${token}` },
    });
    if (response.status === 401) return { status: "unauthorized" } as const;
    if (!response.ok) return { status: "unavailable" } as const;

    const data: unknown = await response.json();
    if (!data || typeof data !== "object") return { status: "unavailable" } as const;
    const { usernames, next_after } = data as Record<string, unknown>;
    if (!Array.isArray(usernames) || !usernames.every((value): value is string =>
      typeof value === "string" && blockUsername(value) === value)) return { status: "unavailable" } as const;
    if (next_after !== null && (typeof next_after !== "string" || blockUsername(next_after) !== next_after)) {
      return { status: "unavailable" } as const;
    }
    return { status: "ready", usernames, next: next_after } as const;
  } catch {
    return { status: "unavailable" } as const;
  }
}

export default async function BlocksPage({ searchParams }: { searchParams: Promise<{ after?: string | string[] }> }) {
  const cursor = (await searchParams).after;
  const after = typeof cursor === "string" ? blockUsername(cursor) : null;
  const blocks = await readBlocks(after);
  return (
    <main className="auth-page">
      <header className="auth-header">
        <BrandHome />
        <Link className="account-link" href="/account">Your account</Link>
      </header>
      <section className="account-card device-card" aria-labelledby="blocks-title">
        <h1 id="blocks-title">Blocked accounts</h1>
        {blocks.status === "ready" ? (
          <>
            <p>This list shows blocked profiles that are visible to you. You can also unblock a hidden profile by username.</p>
            <BlockControls usernames={blocks.usernames} />
            {(after || blocks.next) && (
              <nav className="account-controls" aria-label="Blocked accounts pages">
                {after && <Link className="account-link" href="/account/blocks">First page</Link>}
                {blocks.next && <Link className="account-link" href={`/account/blocks?after=${blocks.next}`}>Next page</Link>}
              </nav>
            )}
          </>
        ) : blocks.status === "unauthorized" ? (
          <p>Continue your session from <Link className="account-link" href="/account">your account</Link> to manage blocks.</p>
        ) : (
          <p role="alert">Couldn’t load your blocked accounts. Refresh the page to try again.</p>
        )}
      </section>
    </main>
  );
}
