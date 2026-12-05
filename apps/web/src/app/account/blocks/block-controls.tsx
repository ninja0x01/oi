"use client";

import { useRouter } from "next/navigation";
import { type FormEvent, useState } from "react";
import { blockUsername } from "@/lib/block-username";

export function BlockControls({ usernames }: { usernames: string[] }) {
  const router = useRouter();
  const [username, setUsername] = useState("");
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState<{ text: string; error: boolean } | null>(null);

  async function changeBlock(method: "PUT" | "DELETE", value: string) {
    if (busy) return;
    const handle = blockUsername(value);
    if (!handle) {
      setStatus({ text: "Enter a valid OI username without the @.", error: true });
      return;
    }
    setBusy(true);
    setStatus(null);
    try {
      const response = await fetch(`/api/web/blocks/${handle}`, { method });
      if (response.status === 204) {
        setStatus({ text: method === "PUT" ? "Block request processed." : "Unblock request processed.", error: false });
        setUsername("");
        router.refresh();
      } else {
        setStatus({
          text: response.status === 401 ? "Your session expired. Sign in and try again." : "Couldn’t update the block. Try again shortly.",
          error: true,
        });
      }
    } catch {
      setStatus({ text: "Couldn’t reach OI. Check your connection and try again.", error: true });
    } finally {
      setBusy(false);
    }
  }

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const button = (event.nativeEvent as SubmitEvent).submitter;
    void changeBlock(button?.getAttribute("value") === "unblock" ? "DELETE" : "PUT", username);
  }

  return (
    <>
      <form className="auth-form block-form" method="post" onSubmit={submit}>
        <label htmlFor="block-username">Username</label>
        <input id="block-username" autoCapitalize="none" autoComplete="off" maxLength={30}
          value={username} onChange={(event) => setUsername(event.target.value)} aria-required="true" />
        <div className="account-controls">
          <button className="create-button auth-submit" type="submit" value="block" disabled={busy}>Block username</button>
          <button className="account-secondary" type="submit" value="unblock" disabled={busy}>Unblock username</button>
        </div>
      </form>
      {status && <p className={`auth-message ${status.error ? "error" : "success"}`} role={status.error ? "alert" : "status"}>{status.text}</p>}
      {usernames.length === 0 ? <p>No visible blocked profiles on this page.</p> : (
        <ul className="device-list">
          {usernames.map((item) => (
            <li key={item}>
              <h2>@{item}</h2>
              <button className="account-secondary" type="button" disabled={busy}
                aria-label={`Unblock @${item}`} onClick={() => changeBlock("DELETE", item)}>Unblock</button>
            </li>
          ))}
        </ul>
      )}
    </>
  );
}
