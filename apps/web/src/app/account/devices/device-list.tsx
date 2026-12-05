"use client";

import { useRouter } from "next/navigation";
import { useState } from "react";
import type { Device } from "@/lib/devices";

const timeFormat = new Intl.DateTimeFormat("en", { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" });

export function DeviceList({ devices }: { devices: Device[] }) {
  const router = useRouter();
  const [pending, setPending] = useState<string | null>(null);
  const [revoked, setRevoked] = useState<string[]>([]);
  const [status, setStatus] = useState<{ text: string; error: boolean } | null>(null);

  async function revoke(id: string) {
    if (pending) return;
    setPending(id);
    setStatus(null);
    try {
      const response = await fetch(`/api/web/devices/${id}`, { method: "DELETE" });
      if (response.status === 204 || response.status === 404) {
        setRevoked((items) => [...items, id]);
        setStatus({ text: response.status === 204 ? "Device signed out." : "This session is no longer active.", error: false });
        router.refresh();
      } else {
        setStatus({ text: response.status === 401 ? "Your session expired. Sign in and try again." : "Couldn’t sign out this device. Try again shortly.", error: true });
      }
    } catch {
      setStatus({ text: "Couldn’t reach the account service. Check your connection and try again.", error: true });
    } finally {
      setPending(null);
    }
  }

  const activeDevices = devices.filter((device) => !revoked.includes(device.session_id));
  return (
    <>
      {activeDevices.length === 0 ? <p>No active sessions.</p> : (
        <ul className="device-list">
          {activeDevices.map((device) => {
            const label = device.device_label?.trim() || "Unknown device";
            return (
              <li key={device.session_id}>
                <div>
                  <h2>{label}{device.current && <span>This device</span>}</h2>
                  <p>Signed in {timeFormat.format(device.created_at_epoch * 1000)} UTC</p>
                </div>
                {!device.current && (
                  <button className="account-secondary" type="button" disabled={pending !== null}
                    aria-label={`Sign out ${label}`} onClick={() => revoke(device.session_id)}>
                    {pending === device.session_id ? "Signing out…" : "Sign out"}
                  </button>
                )}
              </li>
            );
          })}
        </ul>
      )}
      {status && (
        <p className={`auth-message ${status.error ? "error" : "success"}`} role={status.error ? "alert" : "status"}>{status.text}</p>
      )}
    </>
  );
}
