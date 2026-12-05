"use client";

import Link from "next/link";
import { type FormEvent, useState } from "react";
import { useRouter } from "next/navigation";
import { AuthScene } from "../_auth/auth-scene";
import styles from "../_auth/auth-scene.module.css";

export default function SignInPage() {
  const router = useRouter();
  const [showForm, setShowForm] = useState(false);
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

  if (!showForm) {
    return (
      <AuthScene welcome title="Welcome" description="Sign in or create your OI account.">
        <div className={styles.actions}>
          <button type="button" className={`${styles.pill} ${styles.primary}`} onClick={() => setShowForm(true)}>
            Continue with email
          </button>
          <Link href="/signup" className={`${styles.pill} ${styles.secondary}`}>Create an account</Link>
        </div>
        <p className={styles.footer}>New profiles start private.</p>
      </AuthScene>
    );
  }

  return (
    <AuthScene title="Sign in" description="Use the email address on your OI account.">
      <form className={styles.form} method="post" onSubmit={signIn}>
        <div className={styles.field}>
          <label htmlFor="signin-email">Email address</label>
          <input id="signin-email" name="email" type="email" autoComplete="username" placeholder="you@example.com" maxLength={254} required />
        </div>
        <div className={styles.field}>
          <label htmlFor="signin-password">Password</label>
          <input id="signin-password" name="password" type="password" autoComplete="current-password" required />
        </div>
        {error && <p className={`${styles.message} ${styles.error}`} role="alert">{error}</p>}
        <button className={`${styles.pill} ${styles.primary}`} disabled={busy} type="submit">
          {busy ? "Signing in…" : "Sign in"}
        </button>
      </form>
      <div className={styles.footer}>
        <Link className={styles.textButton} href="/password-reset">Forgot password?</Link>
        <button type="button" className={styles.textButton} disabled={busy} onClick={() => { setError(""); setShowForm(false); }}>
          Back to welcome
        </button>
      </div>
    </AuthScene>
  );
}
