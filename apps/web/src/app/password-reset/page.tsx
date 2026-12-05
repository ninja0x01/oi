"use client";

import Link from "next/link";
import { type FormEvent, useState } from "react";
import { AuthScene } from "../_auth/auth-scene";
import styles from "../_auth/auth-scene.module.css";

type Step = "request" | "confirm" | "result";

const copy = {
  request: { title: "Reset your password", description: "Enter the email address on your OI account." },
  confirm: { title: "Enter your reset code", description: "If your account is eligible, we’ll send a six-digit code." },
  result: { title: "Request processed", description: "If your code was valid, you can sign in with your new password." },
} satisfies Record<Step, { title: string; description: string }>;

export default function PasswordResetPage() {
  const [step, setStep] = useState<Step>("request");
  const [email, setEmail] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy || step === "result") return;
    const form = new FormData(event.currentTarget);
    const address = step === "request" ? String(form.get("email") ?? "").trim() : email;
    const body = step === "request" ? { email: address } : {
      email: address,
      code: String(form.get("code") ?? ""),
      new_password: String(form.get("new_password") ?? ""),
    };
    setBusy(true);
    setError("");
    try {
      const response = await fetch(`/api/web/password-reset/${step}`, {
        method: "POST",
        credentials: "omit",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(body),
      });
      if (response.status === 202) {
        setEmail(address);
        setStep(step === "request" ? "confirm" : "result");
      } else if (response.status === 400) {
        setError(step === "request"
          ? "Check the email address and try again."
          : "Enter a six-digit code and a password of 12–128 characters.");
      } else {
        setError("Password reset is temporarily unavailable. Try again shortly.");
      }
    } catch {
      setError("Couldn’t reach OI. Check your connection and try again.");
    } finally {
      setBusy(false);
    }
  }

  function goTo(next: Step) {
    setError("");
    setStep(next);
  }

  const action = step === "request" ? "Send reset code" : "Reset password";
  return (
    <AuthScene title={copy[step].title} description={copy[step].description}>
      {step === "result" ? (
        <div className={styles.actions}>
          <Link className={`${styles.pill} ${styles.primary}`} href="/signin">Back to sign in</Link>
          <button className={`${styles.pill} ${styles.secondary}`} type="button" onClick={() => goTo("confirm")}>
            Try another code
          </button>
        </div>
      ) : (
        <>
          <form key={step} className={styles.form} method="post" onSubmit={submit}>
            {step === "request" ? (
              <div className={styles.field}>
                <label htmlFor="reset-email">Email address</label>
                <input id="reset-email" name="email" type="email" autoComplete="email" defaultValue={email} maxLength={254} required />
              </div>
            ) : (
              <>
                <p className={styles.hint}>Email address: {email}</p>
                <div className={styles.field}>
                  <label htmlFor="reset-code">Reset code</label>
                  <input id="reset-code" name="code" inputMode="numeric" autoComplete="one-time-code" pattern="[0-9]{6}" maxLength={6} required />
                </div>
                <div className={styles.field}>
                  <label htmlFor="reset-password">New password</label>
                  <input id="reset-password" name="new_password" type="password" autoComplete="new-password" aria-describedby="reset-password-hint" required />
                  <p id="reset-password-hint" className={styles.hint}>Use 12–128 characters.</p>
                </div>
              </>
            )}
            {error && <p className={`${styles.message} ${styles.error}`} role="alert">{error}</p>}
            <button className={`${styles.pill} ${styles.primary}`} disabled={busy} type="submit">
              {busy ? "Please wait…" : action}
            </button>
          </form>
          <div className={styles.footer}>
            {step === "confirm" && (
              <button className={styles.textButton} disabled={busy} type="button" onClick={() => goTo("request")}>
                Request a new code
              </button>
            )}
            <Link className={styles.textButton} href="/signin">Back to sign in</Link>
          </div>
        </>
      )}
    </AuthScene>
  );
}
