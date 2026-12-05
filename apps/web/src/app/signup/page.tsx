"use client";

import { type FormEvent, useState } from "react";
import type { components } from "@oi/api-client";
import Link from "next/link";
import { AuthScene } from "../_auth/auth-scene";
import styles from "../_auth/auth-scene.module.css";

type Step = "register" | "verify";

export default function SignupPage() {
  const [step, setStep] = useState<Step>("register");
  const [email, setEmail] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");

  async function submitRegistration(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setBusy(true);
    setError("");
    setNotice("");
    const values = new FormData(event.currentTarget);
    const registration: components["schemas"]["RegisterRequest"] = {
      email: String(values.get("email") ?? "").trim(),
      username: String(values.get("username") ?? "").trim(),
      password: String(values.get("password") ?? ""),
      confirms_age_16_plus: values.has("confirms_age_16_plus"),
    };
    try {
      const response = await fetch("/api/oi/auth/register", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(registration),
      });
      if (response.status === 202) {
        setEmail(registration.email);
        setStep("verify");
        setNotice("If your details are eligible, we’ll send the next step to your email.");
      } else if (response.status === 400) {
        setError("Check your account details and age confirmation, then try again.");
      } else if (response.status === 429) {
        setError("Too many attempts. Please wait before trying again.");
      } else {
        setError("We couldn’t reach the account service. Please try again shortly.");
      }
    } catch {
      setError("We couldn’t reach the account service. Please try again shortly.");
    } finally {
      setBusy(false);
    }
  }

  async function submitVerification(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setBusy(true);
    setError("");
    setNotice("");
    const values = new FormData(event.currentTarget);
    try {
      const response = await fetch("/api/oi/auth/verify-email", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ email, code: String(values.get("code") ?? "").trim() }),
      });
      if (response.status === 202) {
        setNotice("If the account and code are valid, your email is verified. You can try signing in.");
      } else if (response.status === 400) {
        setError("Enter the six digit code from your email.");
      } else if (response.status === 429) {
        setError("Too many attempts. Wait a minute and try again.");
      } else {
        setError("We couldn’t reach the verification service. Please try again shortly.");
      }
    } catch {
      setError("We couldn’t reach the verification service. Please try again shortly.");
    } finally {
      setBusy(false);
    }
  }

  async function resendVerification() {
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const response = await fetch("/api/oi/auth/verification/resend", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ email }),
      });
      if (response.status === 202) {
        setNotice("If the account can receive a code, a new email will arrive shortly.");
      } else if (response.status === 429) {
        setError("Too many requests. Please wait before asking for another code.");
      } else {
        setError("We couldn’t reach the verification service. Please try again shortly.");
      }
    } catch {
      setError("We couldn’t reach the verification service. Please try again shortly.");
    } finally {
      setBusy(false);
    }
  }

  const verifying = step === "verify";
  return (
    <AuthScene
      title={verifying ? "Check your email" : "Create your account"}
      description={verifying ? `Enter the code sent to ${email}.` : "Your profile starts private."}
    >
      <form key={step} className={styles.form} method="post" onSubmit={verifying ? submitVerification : submitRegistration}>
        {verifying ? (
          <div className={styles.field}>
            <label htmlFor="verification-code">Six digit email code</label>
            <input id="verification-code" name="code" inputMode="numeric" autoComplete="one-time-code" pattern="[0-9]{6}" minLength={6} maxLength={6} placeholder="000000" required />
          </div>
        ) : (
          <>
            <div className={styles.field}>
              <label htmlFor="signup-email">Email address</label>
              <input id="signup-email" name="email" type="email" autoComplete="email" placeholder="you@example.com" maxLength={254} required />
            </div>
            <div className={styles.field}>
              <label htmlFor="signup-username">Username</label>
              <input id="signup-username" name="username" autoComplete="username" placeholder="your.name" minLength={3} maxLength={30} required />
            </div>
            <div className={styles.field}>
              <label htmlFor="signup-password">Password</label>
              <input id="signup-password" name="password" type="password" autoComplete="new-password" minLength={12} maxLength={128} aria-describedby="signup-password-hint" required />
              <p id="signup-password-hint" className={styles.hint}>Use 12–128 characters.</p>
            </div>
            <label className={styles.confirmation}>
              <input name="confirms_age_16_plus" type="checkbox" required />
              <span>I confirm I’m at least 16 years old.</span>
            </label>
          </>
        )}
        {error && <p className={`${styles.message} ${styles.error}`} role="alert">{error}</p>}
        {notice && <p className={styles.message} role="status">{notice}</p>}
        <button className={`${styles.pill} ${styles.primary}`} type="submit" disabled={busy}>
          {busy ? "Please wait…" : verifying ? "Verify email" : "Create account"}
        </button>
        {verifying && (
          <button className={`${styles.pill} ${styles.secondary}`} type="button" disabled={busy} onClick={resendVerification}>
            Resend code
          </button>
        )}
      </form>
      <div className={styles.footer}>
        {verifying ? (
          <button className={styles.textButton} type="button" disabled={busy} onClick={() => { setStep("register"); setNotice(""); setError(""); }}>
            Use a different email
          </button>
        ) : (
          <>Already have an account? <Link className={styles.textButton} href="/signin">Sign in</Link></>
        )}
      </div>
    </AuthScene>
  );
}
