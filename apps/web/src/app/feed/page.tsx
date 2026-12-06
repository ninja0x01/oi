import { Suspense } from "react";
import Link from "next/link";
import { cookies } from "next/headers";
import { createIdentityClient } from "@oi/api-client";
import { accessCookie, identityOrigin, validToken } from "@/lib/web-session";
import { BrandHome } from "../_brand/brand-mark";
import { Composer } from "./composer";
import styles from "./feed.module.css";

export const metadata = {
  title: "Following | OI",
  robots: { index: false, follow: false },
};

const dateFormat = new Intl.DateTimeFormat("en-GB", {
  day: "numeric", month: "short", year: "numeric", timeZone: "UTC",
});

function SignInHint() {
  return (
    <section className={styles.panel}>
      <p>Sign in to see posts from accounts you follow.</p>
      <Link className="account-link" href="/account">Continue your session</Link>
      <Link className="account-link" href="/signin">Sign in</Link>
    </section>
  );
}

async function readFeed(token: string, cursor?: string) {
  try {
    const client = createIdentityClient(identityOrigin());
    const { data, response } = await client.GET("/api/v1/feed/following", {
      params: { query: { cursor } },
      headers: { Authorization: `Bearer ${token}` },
      signal: AbortSignal.timeout(10_000),
    });
    if (response.status === 401) return { status: "signed-out" } as const;
    if (response.status === 400) return { status: "invalid" } as const;
    if (data) return { status: "ready", ...data } as const;
  } catch {
    // Leave a retry link when the service is unavailable.
  }
  return { status: "unavailable" } as const;
}

function feedPath(cursor?: string) {
  return cursor ? `/feed?cursor=${encodeURIComponent(cursor)}` : "/feed";
}

async function Timeline({ token, cursor }: { token: string; cursor?: string }) {
  const feed = await readFeed(token, cursor);
  if (feed.status === "signed-out") return <SignInHint />;
  if (feed.status === "invalid" || feed.status === "unavailable") {
    return (
      <section className={styles.panel}>
        <p role="alert">{feed.status === "invalid" ? "This feed link is invalid." : "Couldn’t load your feed."}</p>
        <Link className="account-link" href={feedPath(feed.status === "invalid" ? undefined : cursor)} prefetch={false}>
          {feed.status === "invalid" ? "Back to latest posts" : "Try again"}
        </Link>
      </section>
    );
  }

  return (
    <>
      {!cursor && <Composer />}
      {feed.posts.length > 0 ? (
        <ol className={styles.timeline} aria-label="Following posts">
          {feed.posts.map((post) => {
            const date = new Date(post.created_at_epoch * 1000);
            return (
              <li key={post.id}>
                <article className={styles.post}>
                  <header className={styles.author}>
                    <span className={styles.avatar} aria-hidden="true">{post.author_username[0]?.toUpperCase()}</span>
                    <div>
                      <span className={styles.handle}>@{post.author_username}</span>
                      <time dateTime={date.toISOString()}>{dateFormat.format(date)}</time>
                    </div>
                  </header>
                  <p>{post.body}</p>
                </article>
              </li>
            );
          })}
        </ol>
      ) : <p className={styles.panel}>{cursor ? "You’re caught up." : "No posts yet. Write a post to start your feed."}</p>}
      {(cursor || feed.next_cursor) && (
        <nav className={styles.pages} aria-label="Feed pages">
          {cursor && <Link className="account-link" href="/feed" prefetch={false}>Latest posts</Link>}
          {feed.next_cursor && <Link className="account-link" href={feedPath(feed.next_cursor)} prefetch={false}>Older posts</Link>}
        </nav>
      )}
    </>
  );
}

export default async function FeedPage({ searchParams }: { searchParams: Promise<{ cursor?: string | string[] }> }) {
  const token = (await cookies()).get(accessCookie)?.value;
  const { cursor } = await searchParams;
  const invalid = cursor !== undefined && (typeof cursor !== "string" || cursor.length === 0 || cursor.length > 55);
  return (
    <div className={styles.shell}>
      <header className={styles.topbar}>
        <BrandHome />
        <nav aria-label="Main navigation">
          <Link href="/feed" aria-current="page" className="account-link">Following</Link>
          <Link href="/" className="account-link">Collections</Link>
          <Link href="/account" className="account-link">Account</Link>
        </nav>
      </header>
      <main className={styles.column}>
        <h1>Following</h1>
        {!validToken(token) ? <SignInHint /> : invalid ? (
          <section className={styles.panel}>
            <p role="alert">This feed link is invalid.</p>
            <Link className="account-link" href="/feed">Back to latest posts</Link>
          </section>
        ) : (
          <Suspense key={cursor} fallback={<p className={styles.panel} role="status">Loading posts…</p>}>
            <Timeline token={token} cursor={typeof cursor === "string" ? cursor : undefined} />
          </Suspense>
        )}
      </main>
    </div>
  );
}
