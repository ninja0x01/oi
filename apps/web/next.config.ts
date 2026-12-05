import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  poweredByHeader: false,
  async rewrites() {
    const apiOrigin = process.env.OI_API_ORIGIN ?? "http://127.0.0.1:8080";
    return [{ source: "/api/oi/:path*", destination: `${apiOrigin}/api/v1/:path*` }];
  },
  experimental: {
    turbopackPluginRuntimeStrategy: "workerThreads",
  },
};

export default nextConfig;
