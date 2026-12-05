"use client";

import { FormEvent, useState } from "react";
import Link from "next/link";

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
    const registration = {
      email: String(values.get("email") ?? "").trim(),
      username: String(values.get("username") ?? "").trim(),
      password: String(values.get("password") ?? ""),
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
        setError("Check your email, username, and password, then try again.");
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
      } else {
        setError("We couldn’t reach the verification service. Please try again shortly.");
      }
    } catch {
      setError("We couldn’t reach the verification service. Please try again shortly.");
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="auth-page">
      <header className="auth-header">
        <Link className="app-logo" href="/" aria-label="OI home">oi<span>.</span></Link>
        <Link className="account-link" href="/signin">Sign in</Link>
      </header>
      <div className="auth-layout">
        <section className="auth-story" aria-label="About OI">
          <div className="auth-orbit orbit-one" />
          <div className="auth-orbit orbit-two" />
          <div className="auth-story-copy">
            <p className="section-kicker">A LITTLE CLOSER, EVERY DAY</p>
            <h1>Your people.<br />Your moments.</h1>
            <p>Make room for the memories you want to keep together.</p>
          </div>
          <div className="auth-photo-stack" aria-hidden="true">
            <div className="auth-photo photo-back"><span /></div>
            <div className="auth-photo photo-front"><span /></div>
            <span className="auth-photo-dot" />
          </div>
          <span className="auth-story-caption">Made for the moments in between.</span>
        </section>

        <section className="auth-panel" aria-labelledby="auth-title">
          <div className="auth-panel-inner">
            <p className="section-kicker">{step === "register" ? "START YOUR OI SPACE" : "ONE QUICK CHECK"}</p>
            <h2 id="auth-title">{step === "register" ? "Create your account" : "Check your email"}</h2>
            <p className="auth-intro">{step === "register" ? "A calm place to collect the little things." : `We’ll verify ${email} with a short code.`}</p>

            {step === "register" ? (
              <form className="auth-form" method="post" onSubmit={submitRegistration}>
                <label htmlFor="signup-email">Email address</label>
                <input id="signup-email" name="email" type="email" autoComplete="email" placeholder="you@example.com" maxLength={254} required />
                <label htmlFor="signup-username">Username</label>
                <input id="signup-username" name="username" autoComplete="username" placeholder="your.name" minLength={3} maxLength={30} required />
                <label htmlFor="signup-password">Password</label>
                <input id="signup-password" name="password" type="password" autoComplete="new-password" placeholder="At least 12 characters" minLength={12} maxLength={128} required />
                <p className="auth-helper">Use a long passphrase you don’t use elsewhere (12–128 characters).</p>
                {error && <p className="auth-message error" role="alert">{error}</p>}
                {notice && <p className="auth-message success" role="status">{notice}</p>}
                <button className="create-button auth-submit" type="submit" disabled={busy}>{busy ? "Creating your space…" : "Create account"}<span aria-hidden="true">→</span></button>
              </form>
            ) : (
              <form className="auth-form" method="post" onSubmit={submitVerification}>
                <label htmlFor="verification-code">Six digit email code</label>
                <input id="verification-code" name="code" inputMode="numeric" autoComplete="one-time-code" pattern="[0-9]{6}" minLength={6} maxLength={6} placeholder="000000" required />
                {error && <p className="auth-message error" role="alert">{error}</p>}
                {notice && <p className="auth-message success" role="status">{notice}</p>}
                <button className="create-button auth-submit" type="submit" disabled={busy}>{busy ? "Verifying…" : "Verify email"}<span aria-hidden="true">→</span></button>
                <button className="auth-back" type="button" disabled={busy} onClick={resendVerification}>{busy ? "Please wait…" : "Resend code"}</button>
                <button className="auth-back" type="button" onClick={() => { setStep("register"); setNotice(""); setError(""); }}>Use a different email</button>
              </form>
            )}
            <p className="auth-privacy">By continuing, you agree to use OI respectfully. Profile visibility starts private.</p>
          </div>
        </section>
      </div>
    </main>
  );
}
