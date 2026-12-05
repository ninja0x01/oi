import { Suspense } from "react";
import Link from "next/link";
import { cookies } from "next/headers";
import { createIdentityClient } from "@oi/api-client";
import { blockUsername } from "@/lib/block-username";
import { accessCookie, identityOrigin, validToken } from "@/lib/web-session";
import { BrandHome } from "../_brand/brand-mark";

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
      && typeof data.display_name === "string" && typeof data.biography === "string") {
      return { status: "ready", displayName: data.display_name.trim(), biography: data.biography.trim() } as const;
    }
  } catch {
    // Leave the search form available when the upstream service cannot respond.
  }
  return { status: "unavailable" } as const;
}

async function ProfileResult({ username, token }: { username: string; token: string }) {
  const profile = await readProfile(username, token);
  if (profile.status === "signed-out") return <SignInMessage />;
  if (profile.status === "not-found") return <p role="status">No profile is available for that username.</p>;
  if (profile.status === "unavailable") return <p role="alert">Couldn’t load this profile. Search again to retry.</p>;

  return (
    <article className="profile-result" aria-labelledby="profile-name">
      <div className="profile-avatar" aria-hidden="true">{username.charAt(0).toUpperCase()}</div>
      <h2 id="profile-name">{profile.displayName || `@${username}`}</h2>
      {profile.displayName && <p className="profile-handle">@{username}</p>}
      {profile.biography && <p className="profile-biography">{profile.biography}</p>}
    </article>
  );
}

export default async function ProfilesPage({ searchParams }: { searchParams: Promise<{ username?: string | string[] }> }) {
  const token = (await cookies()).get(accessCookie)?.value;
  const { username: query } = await searchParams;
  const searchValue = typeof query === "string" ? query.slice(0, 30) : "";
  const username = typeof query === "string" ? blockUsername(query) : null;

  return (
    <main className="auth-page">
      <header className="auth-header">
        <BrandHome />
        <Link className="account-link" href="/account">Your account</Link>
      </header>
      <section className="account-card profile-lookup" aria-labelledby="lookup-title">
        <h1 id="lookup-title">Find a profile</h1>
        {validToken(token) ? (
          <>
            <form action="/profiles" method="get" className="auth-form">
              <label htmlFor="profile-username">Username</label>
              <input id="profile-username" name="username" defaultValue={searchValue} autoCapitalize="none"
                autoComplete="off" spellCheck={false} maxLength={30} required />
              <button className="create-button auth-submit" type="submit">Find profile</button>
            </form>
            {username ? (
              <Suspense key={username} fallback={<p role="status">Looking up profile…</p>}>
                <ProfileResult username={username} token={token} />
              </Suspense>
            ) : query !== undefined && <p role="alert">Enter an OI username without the @.</p>}
          </>
        ) : <SignInMessage />}
      </section>
    </main>
  );
}
