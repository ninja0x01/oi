import Link from "next/link";
import { cookies } from "next/headers";
import { accessCookie, identityRequest, validToken } from "@/lib/web-session";
import { SessionControls } from "./session-controls";

type Profile = { username: string; visibility: "private" | "public" };

async function readAccount(): Promise<Profile | "unavailable" | null> {
  const token = (await cookies()).get(accessCookie)?.value;
  if (!validToken(token)) return null;

  try {
    const response = await identityRequest("me/profile", { headers: { Authorization: `Bearer ${token}` } });
    if (response.status === 401) return null;
    if (!response.ok) return "unavailable";
    const data: unknown = await response.json();
    if (!data || typeof data !== "object" || !("profile" in data)) return "unavailable";
    const { profile } = data;
    if (!profile || typeof profile !== "object" || !("username" in profile) || !("visibility" in profile)) return "unavailable";
    const { username, visibility } = profile;
    if (typeof username !== "string" || (visibility !== "private" && visibility !== "public")) return "unavailable";
    return { username, visibility };
  } catch {
    return "unavailable";
  }
}

export default async function AccountPage() {
  const account = await readAccount();
  return (
    <main className="auth-page">
      <header className="auth-header">
        <Link className="app-logo" href="/" aria-label="OI home">oi<span>.</span></Link>
        <Link className="account-link" href="/">Collections</Link>
      </header>
      <section className="account-card" aria-labelledby="account-title">
        <h1 id="account-title">Your account</h1>
        {account === "unavailable" ? (
          <p role="alert">Your profile couldn’t load. Refresh the page to try again.</p>
        ) : account ? (
          <dl className="account-details">
            <div><dt>Username</dt><dd>@{account.username}</dd></div>
            <div><dt>Profile visibility</dt><dd>{account.visibility === "private" ? "Private" : "Public"}</dd></div>
          </dl>
        ) : (
          <p>Continue your session or sign in to view your account.</p>
        )}
        <SessionControls signedIn={account !== null} />
      </section>
    </main>
  );
}
