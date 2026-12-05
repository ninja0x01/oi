"use client";

import Link from "next/link";
import { useRouter } from "next/navigation";
import { useState } from "react";

type Action = "refresh" | "logout";

export function SessionControls({ signedIn }: { signedIn: boolean }) {
  const router = useRouter();
  const [pending, setPending] = useState<Action | null>(null);
  const [error, setError] = useState("");

  async function changeSession(action: Action) {
    if (pending) return;
    setPending(action);
    setError("");
    try {
      const submit = () => fetch(`/api/web/session/${action}`, { method: "POST" });
      const response = navigator.locks
        ? await navigator.locks.request("oi-web-session", submit)
        : action === "logout" ? await submit() : null;
      if (response?.status === 204) {
        if (action === "logout") router.replace("/signin");
        router.refresh();
      } else if (!response || response.status === 401) {
        router.replace("/signin");
      } else {
        setError("Couldn’t update your session. Try again shortly.");
      }
    } catch {
      setError("Couldn’t reach the account service. Check your connection and try again.");
    } finally {
      setPending(null);
    }
  }

  return (
    <div className="account-controls">
      {error && <p className="auth-message error" role="alert">{error}</p>}
      {signedIn ? (
        <button className="account-secondary" type="button" onClick={() => changeSession("logout")} disabled={pending !== null}>
          {pending === "logout" ? "Signing out…" : "Sign out"}
        </button>
      ) : (
        <>
          <button className="create-button auth-submit" type="button" onClick={() => changeSession("refresh")} disabled={pending !== null}>
            {pending === "refresh" ? "Checking your session…" : "Continue session"}
          </button>
          <Link className="account-link" href="/signin">Sign in with email</Link>
        </>
      )}
    </div>
  );
}
