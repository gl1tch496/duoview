import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  // Tauri serves static files, so there is no Next.js server at runtime.
  output: "export",
  images: { unoptimized: true },
  turbopack: { root: import.meta.dirname },
  experimental: { optimizePackageImports: ["iconsax-reactjs"] },
  devIndicators: { position: "bottom-right" },
};

export default nextConfig;
