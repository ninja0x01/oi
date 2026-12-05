"use client";

import { useRouter } from "next/navigation";
import { type FormEvent, useState } from "react";

export type ProfileFields = {
  display_name: string;
  biography: string;
  visibility: "private" | "public";
};

export function ProfileEditor({ profile }: { profile: ProfileFields }) {
  const router = useRouter();
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<{ text: string; error: boolean } | null>(null);

  async function saveProfile(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy) return;
    const fields = new FormData(event.currentTarget);
    setBusy(true);
    setMessage(null);
    try {
      const result = await fetch("/api/web/profile", {
        method: "PUT",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(Object.fromEntries(fields)),
      });
      if (result.status === 204) {
        setMessage({ text: "Profile saved.", error: false });
        router.refresh();
      } else if (result.status === 400) {
        setMessage({ text: "Use up to 60 characters for your name and 300 for your bio.", error: true });
      } else if (result.status === 401) {
        setMessage({ text: "Your session expired. Save a copy of your edits, then sign in and try again.", error: true });
      } else {
        setMessage({ text: "Couldn’t save your profile. Try again shortly.", error: true });
      }
    } catch {
      setMessage({ text: "Couldn’t reach the account service. Check your connection and try again.", error: true });
    } finally {
      setBusy(false);
    }
  }

  return (
    <form className="auth-form profile-editor" method="post" key={JSON.stringify(profile)} onSubmit={saveProfile}>
      <label htmlFor="profile-name">Display name</label>
      <input id="profile-name" name="display_name" defaultValue={profile.display_name} aria-describedby="profile-name-hint" />
      <p id="profile-name-hint" className="profile-hint">Up to 60 characters</p>
      <label htmlFor="profile-bio">Bio</label>
      <textarea id="profile-bio" name="biography" defaultValue={profile.biography} rows={3} aria-describedby="profile-bio-hint" />
      <p id="profile-bio-hint" className="profile-hint">Up to 300 characters</p>
      <label htmlFor="profile-visibility">Profile visibility</label>
      <select id="profile-visibility" name="visibility" defaultValue={profile.visibility}>
        <option value="private">Private</option>
        <option value="public">Public</option>
      </select>
      {message && <p className={`auth-message ${message.error ? "error" : "success"}`} role={message.error ? "alert" : "status"}>{message.text}</p>}
      <button className="create-button auth-submit" disabled={busy} type="submit">
        {busy ? "Saving…" : "Save profile"}
      </button>
    </form>
  );
}
