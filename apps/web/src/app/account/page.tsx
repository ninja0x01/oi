import Link from "next/link";
import { cookies } from "next/headers";
import { accessCookie, identityRequest, validToken } from "@/lib/web-session";
import { ProfileEditor, type ProfileFields } from "./profile-editor";
import { SessionControls } from "./session-controls";
import { BrandHome } from "../_brand/brand-mark";

type Profile = { username: string; fields: ProfileFields };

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
    if (!profile || typeof profile !== "object") return "unavailable";
    const { username, display_name, biography, visibility } = profile as Record<string, unknown>;
    if (typeof username !== "string" || typeof display_name !== "string"
      || typeof biography !== "string" || (visibility !== "private" && visibility !== "public")) return "unavailable";
    return { username, fields: { display_name, biography, visibility } };
  } catch {
    return "unavailable";
  }
}

export default async function AccountPage() {
  const account = await readAccount();
  return (
    <main className="auth-page">
      <header className="auth-header">
        <BrandHome />
        <Link className="account-link" href="/">Collections</Link>
      </header>
      <section className="account-card" aria-labelledby="account-title">
        <h1 id="account-title">Your account</h1>
        {account === "unavailable" ? (
          <p role="alert">Your profile couldn’t load. Refresh the page to try again.</p>
        ) : account ? (
          <>
            <dl className="account-details">
              <div><dt>Username</dt><dd>@{account.username}</dd></div>
            </dl>
            <ProfileEditor profile={account.fields} />
          </>
        ) : (
          <p>Continue your session or sign in to view your account.</p>
        )}
        {account && account !== "unavailable" && (
          <div className="account-controls device-link">
            <Link className="account-link" href="/feed" prefetch={false}>Following feed</Link>
            <Link className="account-link" href="/profiles" prefetch={false}>Find a profile</Link>
            <Link className="account-link" href="/account/devices">Manage active devices</Link>
            <Link className="account-link" href="/account/blocks">Blocked accounts</Link>
          </div>
        )}
        <SessionControls signedIn={account !== null} />
      </section>
    </main>
  );
}
