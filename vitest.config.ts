import { defineConfig } from "vitest/config";

// Extensions and Toolkits are other repositories with tests of their own.
export default defineConfig({ test: { include: ["src/**/*.test.ts", "packages/ui/src/**/*.test.ts"] } });
