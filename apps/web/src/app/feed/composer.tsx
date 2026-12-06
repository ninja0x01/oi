"use client";

import { useRouter } from "next/navigation";
import { useRef, useState, type FormEvent } from "react";
import styles from "./feed.module.css";

const limit = 2000;

export function Composer() {
  const router = useRouter();
  const [body, setBody] = useState("");
  const [pending, setPending] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const attempt = useRef<{ body: string; id: string } | null>(null);
  const locked = useRef(false);
  const length = Array.from(body.trim()).length;

  async function publish(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (locked.current || length === 0 || length > limit) return;
    locked.current = true;
    setPending(true);
    setError(null);
    setNotice(null);
    const text = body.trim();
    try {
      if (attempt.current?.body !== text) attempt.current = { body: text, id: crypto.randomUUID() };
      const response = await fetch("/api/web/posts", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ body: text, client_request_id: attempt.current.id }),
      });
      if (response.status === 204) {
        attempt.current = null;
        setBody("");
        setNotice("Post published.");
        router.refresh();
      } else if (response.status === 401) {
        setError("Your session expired. Continue your session from your account and try again.");
      } else if (response.status === 409) {
        attempt.current = null;
        setError("That post is no longer available. Submit again to create a new post.");
      } else {
        setError("Couldn’t publish the post. Check your text and try again.");
      }
    } catch {
      setError("Couldn’t reach OI. Try again when you’re connected.");
    } finally {
      setPending(false);
      locked.current = false;
    }
  }

  return (
    <form className={styles.composer} onSubmit={publish}>
      <label htmlFor="post-body">Write a post</label>
      <textarea id="post-body" value={body} onChange={(event) => setBody(event.target.value)}
        placeholder="What’s on your mind?" rows={3} maxLength={4000} disabled={pending} aria-describedby="post-length" />
      <div className={styles.composerControls}>
        <span id="post-length">{length.toLocaleString("en-US")} / 2,000</span>
        <button className="create-button auth-submit" type="submit" disabled={pending || length === 0 || length > limit}>
          {pending ? "Posting…" : "Post"}
        </button>
      </div>
      {notice && <p className="auth-message success" role="status">{notice}</p>}
      {error && <p className="auth-message error" role="alert">{error}</p>}
    </form>
  );
}
