import { Suspense } from "react";
import Link from "next/link";
import { cookies } from "next/headers";
import { createIdentityClient } from "@oi/api-client";
import { blockUsername } from "@/lib/block-username";
import { accessCookie, identityOrigin, validToken } from "@/lib/web-session";
import { SocialNavigation } from "../_brand/social-navigation";
import theme from "../_brand/social-theme.module.css";
import { FollowButton } from "./follow-button";
import styles from "./profiles.module.css";

export const metadata = {
  title: "Find a profile | OI",
  robots: { index: false, follow: false },
};

function SignInMessage() {
  return <p>Sign in or continue your session from <Link href="/account" className="account-link">your account</Link> to look up profiles.</p>;
}

async function readProfile(username: string, token: string) {
  try {
    const client = createIdentityClient(identityOrigin());
    const { data, response } = await client.GET("/api/v1/profiles/{username}", {
      params: { path: { username } },
      headers: { Authorization: `Bearer ${token}` },
      signal: AbortSignal.timeout(10_000),
    });
    if (response.status === 401) return { status: "signed-out" } as const;
    if (response.status === 404) return { status: "not-found" } as const;
    if (data?.username === username
      && typeof data.display_name === "string" && typeof data.biography === "string"
      && typeof data.is_self === "boolean"
      && (data.follow_accepted === null || typeof data.follow_accepted === "boolean")) {
      return {
        status: "ready",
        displayName: data.display_name.trim(),
        biography: data.biography.trim(),
        isSelf: data.is_self,
        accepted: data.follow_accepted,
      } as const;
    }
  } catch {
    // Leave the search form available when the upstream service cannot respond.
  }
  return { status: "unavailable" } as const;
}

async function ProfileResult({ username, token }: { username: string; token: string }) {
  const profile = await readProfile(username, token);
  if (profile.status !== "ready") {
    return (
      <section className={styles.search}>
        <h1>Profile unavailable</h1>
        {profile.status === "signed-out" ? <SignInMessage />
          : profile.status === "not-found" ? <p role="status">No profile is available for that username.</p>
          : <p role="alert">Couldn’t load this profile. Search again to retry.</p>}
      </section>
    );
  }

  return (
    <article className={styles.identity} aria-labelledby="profile-name">
      <div className={styles.avatar} aria-hidden="true">{username.charAt(0).toUpperCase()}</div>
      <h1 id="profile-name">{profile.displayName || `@${username}`}</h1>
      {profile.displayName && <p className={styles.handle}>@{username}</p>}
      {profile.biography && <p className={styles.biography}>{profile.biography}</p>}
      {profile.isSelf
        ? <Link className={`create-button ${styles.follow}`} href="/account">Edit profile</Link>
        : <FollowButton username={username} accepted={profile.accepted} />}
    </article>
  );
}

export default async function ProfilesPage({ searchParams }: { searchParams: Promise<{ username?: string | string[] }> }) {
  const token = (await cookies()).get(accessCookie)?.value;
  const { username: query } = await searchParams;
  const searchValue = typeof query === "string" ? query.slice(0, 30) : "";
  const username = typeof query === "string" ? blockUsername(query) : null;

  return (
    <div className={theme.shell}>
      <SocialNavigation current="/profiles" />
      <main className={styles.main}>
        {validToken(token) ? (
          <>
            {username ? (
              <Suspense key={username} fallback={<p role="status">Looking up profile…</p>}>
                <ProfileResult username={username} token={token} />
              </Suspense>
            ) : query !== undefined && <p role="alert">Enter an OI username without the @.</p>}
            <form action="/profiles" method="get" className={styles.search} aria-label="Find a profile">
              {username ? <h2>Find a profile</h2> : <h1>Find a profile</h1>}
              <label htmlFor="profile-username">Username</label>
              <div className={styles.searchControls}>
                <input id="profile-username" name="username" defaultValue={searchValue} autoCapitalize="none"
                  autoComplete="off" spellCheck={false} maxLength={30} required />
                <button className="create-button" type="submit">Find profile</button>
              </div>
            </form>
          </>
        ) : <section className={styles.search}><h1>Find a profile</h1><SignInMessage /></section>}
      </main>
    </div>
  );
}
