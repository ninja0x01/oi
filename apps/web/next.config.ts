import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  poweredByHeader: false,
  async rewrites() {
    const apiOrigin = process.env.OI_API_ORIGIN?.trim().replace(/\/$/, "") || "http://127.0.0.1:8080";
    return ["register", "verify-email", "verification/resend"].map((path) => ({
      source: `/api/oi/auth/${path}`,
      destination: `${apiOrigin}/api/v1/auth/${path}`,
    }));
  },
  experimental: {
    turbopackPluginRuntimeStrategy: "workerThreads",
  },
};

export default nextConfig;
