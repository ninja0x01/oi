"use client";

import { useRouter } from "next/navigation";
import { useRef, useState, useTransition } from "react";
import styles from "./profiles.module.css";

export function FollowButton({ username, accepted }: { username: string; accepted: boolean | null }) {
  const router = useRouter();
  const [sending, setSending] = useState(false);
  const [refreshing, startTransition] = useTransition();
  const [error, setError] = useState("");
  const activeRequest = useRef(false);
  const pending = sending || refreshing;
  const label = accepted === true ? "Unfollow" : accepted === false ? "Cancel request" : "Follow";

  async function update() {
    if (pending || activeRequest.current) return;
    activeRequest.current = true;
    setSending(true);
    setError("");
    try {
      const response = await fetch(`/api/web/follows/${encodeURIComponent(username)}`, {
        method: accepted === null ? "PUT" : "DELETE",
      });
      if (response.status === 204) {
        startTransition(() => router.refresh());
      } else {
        setError(response.status === 401
          ? "Your session expired. Continue from Account."
          : "Couldn’t update this follow. Try again.");
      }
    } catch {
      setError("Couldn’t reach OI. Try again when you’re connected.");
    } finally {
      activeRequest.current = false;
      setSending(false);
    }
  }

  return (
    <div className={styles.relationship}>
      {accepted !== null && <span role="status">{accepted ? "Following" : "Request pending"}</span>}
      <button className={`create-button ${styles.follow}`} type="button" onClick={update} disabled={pending}>
        {pending ? "Updating…" : label}
      </button>
      {error && <p role="alert">{error}</p>}
    </div>
  );
}
