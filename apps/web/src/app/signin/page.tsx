"use client";

import Link from "next/link";
import { type FormEvent, useState } from "react";
import { useRouter } from "next/navigation";

export default function SignInPage() {
  const router = useRouter();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  async function signIn(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy) return;
    const form = new FormData(event.currentTarget);
    setBusy(true);
    setError("");
    try {
      const response = await fetch("/api/web/session/login", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(Object.fromEntries(form)),
      });
      if (response.status === 204) {
        router.replace("/account");
        router.refresh();
        return;
      }
      if (response.status === 400 || response.status === 401) {
        setError("Check your email and password and make sure you’ve verified your email.");
      } else if (response.status === 429) {
        setError("Too many attempts. Wait a minute and try again.");
      } else {
        setError("Sign-in is temporarily unavailable. Try again shortly.");
      }
    } catch {
      setError("Couldn’t reach the sign-in service. Check your connection and try again.");
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="auth-page">
      <header className="auth-header">
        <Link className="app-logo" href="/" aria-label="OI home">oi<span>.</span></Link>
        <Link className="account-link" href="/signup">Create an account</Link>
      </header>
      <section className="account-card" aria-labelledby="signin-title">
        <h1 id="signin-title">Sign in to OI</h1>
        <form className="auth-form" method="post" onSubmit={signIn}>
          <label htmlFor="signin-email">Email address</label>
          <input id="signin-email" name="email" type="email" autoComplete="username" maxLength={254} required />
          <label htmlFor="signin-password">Password</label>
          <input id="signin-password" name="password" type="password" autoComplete="current-password" required />
          {error && <p className="auth-message error" role="alert">{error}</p>}
          <button className="create-button auth-submit" disabled={busy} type="submit">
            {busy ? "Signing in…" : "Sign in"}
          </button>
        </form>
      </section>
    </main>
  );
}
