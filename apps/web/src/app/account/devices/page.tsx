import Link from "next/link";
import { cookies } from "next/headers";
import { listDevices } from "@/lib/devices";
import { accessCookie } from "@/lib/web-session";
import { BrandHome } from "../../_brand/brand-mark";
import { DeviceList } from "./device-list";

export default async function DevicesPage() {
  const result = await listDevices((await cookies()).get(accessCookie)?.value);
  return (
    <main className="auth-page">
      <header className="auth-header">
        <BrandHome />
        <Link className="account-link" href="/account">Your account</Link>
      </header>
      <section className="account-card device-card" aria-labelledby="devices-title">
        <h1 id="devices-title">Active devices</h1>
        {result.status === 200 ? (
          <DeviceList devices={result.devices} />
        ) : result.status === 401 ? (
          <p>Continue your session from <Link className="account-link" href="/account">your account</Link> to manage devices.</p>
        ) : (
          <p role="alert">Couldn’t load your devices. Refresh the page to try again.</p>
        )}
      </section>
    </main>
  );
}
